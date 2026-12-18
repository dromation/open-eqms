//! Measurement system analysis: gauge repeatability and reproducibility (Gage R&R) by the
//! average and range method of the AIAG MSA manual, for a study in which several appraisers
//! measure the same parts several times each.
//!
//! Plain arithmetic with the manual's constants: the same values give the same figures.
//! Demo-level, like `spc_model` (the Baseline's Statistics Engine has no SPEC yet).
//!
//! A study is kept as one record (`quality.msa-study`), added and never changed, like the
//! evidence a study can be: it says which control's gauge was studied, when, by how many
//! appraisers on how many parts, and the values.

use crate::evidence_model::{definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

pub const MSA_STUDY_TYPE: &str = "quality.msa-study";

pub const TYPE1_STUDY_TYPE: &str = "quality.msa-type1";

pub fn msa_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    let type1 = definition(
        TYPE1_STUDY_TYPE,
        vec![
            text("title", true),
            prop("gauge", PropertyValueKind::Reference, true),
            prop("control", PropertyValueKind::Reference, false),
            // The value of the reference part (the master) that was measured.
            prop("reference", PropertyValueKind::Number, true),
            prop("tolerance", PropertyValueKind::Number, true),
            // The smallest step the gauge shows.
            prop("resolution", PropertyValueKind::Number, false),
            text("values", true),
            text("date", true),
        ],
    );
    let crossed = definition(
        MSA_STUDY_TYPE,
        vec![
            text("title", true),
            // The control whose gauge was studied.
            prop("control", PropertyValueKind::Reference, false),
            // The gauge itself, when the readings were taken from it.
            prop("gauge", PropertyValueKind::Reference, false),
            prop("appraisers", PropertyValueKind::Number, true),
            prop("parts", PropertyValueKind::Number, true),
            prop("trials", PropertyValueKind::Number, true),
            // The values as the user gave them, in the order of `Study`.
            text("values", true),
            // What the part may vary by (the tolerance), for the share of it the system uses.
            prop("tolerance", PropertyValueKind::Number, false),
            text("date", true),
        ],
    );
    let attribute = definition(
        crate::attribute_model::ATTRIBUTE_STUDY_TYPE,
        vec![
            text("title", true),
            prop("gauge", PropertyValueKind::Reference, false),
            prop("control", PropertyValueKind::Reference, false),
            prop("appraisers", PropertyValueKind::Number, true),
            prop("parts", PropertyValueKind::Number, true),
            prop("trials", PropertyValueKind::Number, true),
            // What each part really is, then the answers, `1` OK and `0` not OK.
            text("reference", true),
            text("values", true),
            text("date", true),
        ],
    );
    vec![crossed, type1, attribute]
}

/// The convention of a type 1 study used here: the gauge may take 20% of the tolerance with six
/// of its standard deviations, and it is capable when Cg and Cgk reach 1.33. Companies differ;
/// the figures are said beside the result.
pub const TYPE1_SHARE: f64 = 0.2;
pub const TYPE1_SPREAD: f64 = 6.0;
pub const CAPABLE_GAUGE: f64 = 1.33;
/// Fewer readings than the first say too little; with fewer than the second the study is small.
pub const LEAST_TYPE1: usize = 10;
pub const USUAL_TYPE1: usize = 25;

/// One gauge measuring one reference part again and again (a type 1 gage study).
#[derive(Clone, Debug, PartialEq)]
pub struct Type1 {
    pub reference: f64,
    pub tolerance: f64,
    pub values: Vec<f64>,
}

/// What a type 1 study says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaugeCapability {
    pub mean: f64,
    pub std_dev: f64,
    /// The mean less the reference value.
    pub bias: f64,
    /// Neither is worked out when every reading is the same: the gauge then shows too coarsely
    /// to say how much it scatters.
    pub cg: Option<f64>,
    pub cgk: Option<f64>,
}

impl GaugeCapability {
    pub fn reading(&self) -> &'static str {
        match (self.cg, self.cgk) {
            (Some(cg), Some(cgk)) if cg >= CAPABLE_GAUGE && cgk >= CAPABLE_GAUGE => "capable",
            (Some(_), Some(_)) => "not capable",
            _ => "cannot be judged",
        }
    }
}

impl Type1 {
    pub fn new(reference: f64, tolerance: f64, values: Vec<f64>) -> Result<Self, String> {
        if !reference.is_finite() || values.iter().any(|value| !value.is_finite()) {
            return Err("the reference value and the readings must be numbers".to_owned());
        }
        if !(tolerance.is_finite() && tolerance > 0.0) {
            return Err("the tolerance must be a number above 0".to_owned());
        }
        if values.len() < LEAST_TYPE1 {
            return Err(format!(
                "a type 1 study needs at least {LEAST_TYPE1} readings, got {}",
                values.len()
            ));
        }
        Ok(Self {
            reference,
            tolerance,
            values,
        })
    }

    /// The band around the reference value that the gauge may use.
    pub fn band(&self) -> (f64, f64) {
        let half = self.tolerance * TYPE1_SHARE / 2.0;
        (self.reference - half, self.reference + half)
    }

    pub fn capability(&self) -> GaugeCapability {
        let mean = crate::spc_model::mean(&self.values);
        let same = self.values.iter().all(|value| *value == self.values[0]);
        let std_dev = if same {
            0.0
        } else {
            crate::spc_model::std_dev(&self.values)
        };
        let bias = mean - self.reference;
        let allowed = self.tolerance * TYPE1_SHARE;
        let scattering = (std_dev > 0.0).then_some(std_dev);
        GaugeCapability {
            mean,
            std_dev,
            bias,
            cg: scattering.map(|s| allowed / (TYPE1_SPREAD * s)),
            cgk: scattering.map(|s| (allowed / 2.0 - bias.abs()) / (TYPE1_SPREAD / 2.0 * s)),
        }
    }
}

/// The usual crossed study (AIAG MSA 4th edition): 10 parts by 3 appraisers, 2 or 3 trials.
pub const USUAL_PARTS: usize = 10;
pub const USUAL_APPRAISERS: usize = 3;

/// The values of a study, appraiser after appraiser, part after part, trial after trial.
#[derive(Clone, Debug, PartialEq)]
pub struct Study {
    pub appraisers: usize,
    pub parts: usize,
    pub trials: usize,
    pub values: Vec<f64>,
}

pub const MOST_APPRAISERS: usize = 10;
pub const MOST_PARTS: usize = 10;
pub const MOST_TRIALS: usize = 5;

/// K1 by number of trials (2 to 5).
const K1: [f64; 4] = [0.8862, 0.5908, 0.4857, 0.4299];
/// K2 by number of appraisers and K3 by number of parts (2 to 10). The manual's tabulated
/// values, which for 2 happens to be close to 1/sqrt(2) but is the table's figure.
#[allow(clippy::approx_constant)]
const K23: [f64; 9] = [
    0.7071, 0.5231, 0.4467, 0.4030, 0.3742, 0.3534, 0.3375, 0.3249, 0.3146,
];
/// D4 for ranges of 2 to 5 trials.
const D4: [f64; 4] = [3.267, 2.574, 2.282, 2.114];

impl Study {
    /// Why this study says less than the usual one, when it is smaller.
    pub fn reduced(&self) -> Option<String> {
        (self.parts < USUAL_PARTS || self.appraisers < USUAL_APPRAISERS).then(|| {
            format!(
                "{} parts x {} appraisers, where the usual study has {USUAL_PARTS} x {USUAL_APPRAISERS}",
                self.parts, self.appraisers
            )
        })
    }

    /// A study of this size, if the values are the right number of finite numbers and the
    /// size is one the constants cover.
    pub fn new(
        appraisers: usize,
        parts: usize,
        trials: usize,
        values: Vec<f64>,
    ) -> Result<Study, String> {
        if !(2..=MOST_APPRAISERS).contains(&appraisers) {
            return Err(format!("appraisers must be 2 to {MOST_APPRAISERS}"));
        }
        if !(2..=MOST_PARTS).contains(&parts) {
            return Err(format!("parts must be 2 to {MOST_PARTS}"));
        }
        if !(2..=MOST_TRIALS).contains(&trials) {
            return Err(format!("trials must be 2 to {MOST_TRIALS}"));
        }
        let expected = appraisers * parts * trials;
        if values.len() != expected {
            return Err(format!(
                "{appraisers} appraisers x {parts} parts x {trials} trials need {expected} values, got {}",
                values.len()
            ));
        }
        if values.iter().any(|value| !value.is_finite()) {
            return Err("every value must be a finite number".to_owned());
        }
        Ok(Study {
            appraisers,
            parts,
            trials,
            values,
        })
    }

    /// The trials of one appraiser measuring one part.
    pub fn cell(&self, appraiser: usize, part: usize) -> &[f64] {
        let start = (appraiser * self.parts + part) * self.trials;
        &self.values[start..start + self.trials]
    }
}

/// The figures of a Gage R&R study.
#[derive(Clone, Debug, PartialEq)]
pub struct GageRr {
    /// Repeatability: variation of one appraiser measuring one part again.
    pub equipment: f64,
    /// Reproducibility: variation between appraisers.
    pub appraiser: f64,
    /// Repeatability and reproducibility together.
    pub grr: f64,
    /// Variation between the parts.
    pub part: f64,
    pub total: f64,
    /// Number of distinct categories the measurement system tells apart, rounded down.
    pub categories: Option<u32>,
    /// The mean of every appraiser.
    pub appraiser_means: Vec<f64>,
    /// The mean of every part over all appraisers and trials.
    pub part_means: Vec<f64>,
    /// The range of the trials of each appraiser and part, appraiser after appraiser.
    pub ranges: Vec<f64>,
    pub average_range: f64,
    /// Upper control limit of those ranges.
    pub range_limit: f64,
}

fn spread(values: &[f64]) -> f64 {
    values.iter().copied().fold(f64::MIN, f64::max)
        - values.iter().copied().fold(f64::MAX, f64::min)
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

pub fn gage_rr(study: &Study) -> GageRr {
    let ranges = (0..study.appraisers)
        .flat_map(|appraiser| (0..study.parts).map(move |part| (appraiser, part)))
        .map(|(appraiser, part)| spread(study.cell(appraiser, part)))
        .collect::<Vec<_>>();
    let average_range = mean(&ranges);
    let equipment = average_range * K1[study.trials - 2];

    let appraiser_means = (0..study.appraisers)
        .map(|appraiser| {
            let start = appraiser * study.parts * study.trials;
            mean(&study.values[start..start + study.parts * study.trials])
        })
        .collect::<Vec<_>>();
    let part_means = (0..study.parts)
        .map(|part| {
            let all = (0..study.appraisers)
                .flat_map(|appraiser| study.cell(appraiser, part).iter().copied())
                .collect::<Vec<_>>();
            mean(&all)
        })
        .collect::<Vec<_>>();

    let between = spread(&appraiser_means) * K23[study.appraisers - 2];
    let correction = equipment.powi(2) / (study.parts * study.trials) as f64;
    let appraiser = (between.powi(2) - correction).max(0.0).sqrt();
    let grr = (equipment.powi(2) + appraiser.powi(2)).sqrt();
    let part = spread(&part_means) * K23[study.parts - 2];
    let total = (grr.powi(2) + part.powi(2)).sqrt();
    let categories = (grr > 0.0).then(|| (1.41 * part / grr).floor() as u32);
    GageRr {
        equipment,
        appraiser,
        grr,
        part,
        total,
        categories,
        appraiser_means,
        part_means,
        ranges,
        average_range,
        range_limit: D4[study.trials - 2] * average_range,
    }
}

impl GageRr {
    /// A component as a percentage of the total variation.
    pub fn percent(&self, component: f64) -> f64 {
        if self.total > 0.0 {
            100.0 * component / self.total
        } else {
            0.0
        }
    }

    /// The Gage R&R as a percentage of a tolerance (6 standard deviations of the system).
    pub fn percent_of_tolerance(&self, tolerance: f64) -> Option<f64> {
        (tolerance > 0.0).then(|| 100.0 * 6.0 * self.grr / tolerance)
    }
}

/// How a Gage R&R percentage reads (AIAG): under 10 acceptable, up to 30 conditional,
/// above that not acceptable.
pub fn reading(percent: f64) -> &'static str {
    if percent < 10.0 {
        "acceptable"
    } else if percent <= 30.0 {
        "conditional"
    } else {
        "not acceptable"
    }
}

/// The values of a text such as `10.1 10.2, 10.3; 10.4`, in order.
pub fn parse_values(text: &str) -> Result<Vec<f64>, String> {
    text.split(|character: char| character == ',' || character == ';' || character.is_whitespace())
        .filter(|word| !word.is_empty())
        .map(|word| {
            word.parse::<f64>()
                .map_err(|_| format!("{word} is not a number"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-6
    }

    /// Two appraisers, three parts, two trials; worked out by hand.
    fn small() -> Study {
        Study::new(
            2,
            3,
            2,
            vec![
                10.0, 12.0, 20.0, 21.0, 30.0, 30.0, // appraiser 1
                11.0, 12.0, 20.0, 22.0, 31.0, 29.0, // appraiser 2
            ],
        )
        .unwrap()
    }

    #[test]
    fn gage_rr_follows_the_average_and_range_method() {
        let found = gage_rr(&small());
        // Ranges 2 1 0 and 1 2 2: average 8/6; EV = average range x K1(2 trials).
        assert!(close(found.average_range, 8.0 / 6.0));
        assert!(close(found.equipment, 8.0 / 6.0 * 0.8862));
        // The appraisers differ by 1/3, which the repeatability explains: AV is 0.
        assert!(close(found.appraiser_means[0], 20.5));
        assert!(close(found.appraiser_means[1], 125.0 / 6.0));
        assert!(close(found.appraiser, 0.0));
        assert!(close(found.grr, found.equipment));
        // Part means 11.25, 20.75, 30: range 18.75 x K3(3 parts).
        assert!(close(found.part, 18.75 * 0.5231));
        assert!(close(
            found.total,
            (found.grr.powi(2) + found.part.powi(2)).sqrt()
        ));
        assert_eq!(found.categories, Some(11));
        assert!(close(found.range_limit, 3.267 * 8.0 / 6.0));
        assert!((found.percent(found.grr) - 11.96).abs() < 0.01);
        assert_eq!(reading(found.percent(found.grr)), "conditional");
        assert!((found.percent_of_tolerance(60.0).unwrap() - 11.816).abs() < 0.01);
        assert!(found.percent_of_tolerance(0.0).is_none());
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn appraisers_who_disagree_add_reproducibility() {
        // The second appraiser reads 5 higher on every part, with no repeatability error.
        let study = Study::new(2, 2, 2, vec![1.0, 1.0, 3.0, 3.0, 6.0, 6.0, 8.0, 8.0]).unwrap();
        let found = gage_rr(&study);
        assert!(close(found.equipment, 0.0));
        // Appraiser means 2 and 7: AV = 5 x K2(2).
        assert!(close(found.appraiser, 5.0 * 0.7071));
        assert!(close(found.grr, found.appraiser));
        assert_eq!(reading(found.percent(found.grr)), "not acceptable");
    }

    #[test]
    fn a_system_with_no_error_has_no_categories() {
        let study = Study::new(2, 2, 2, vec![1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 2.0, 2.0]).unwrap();
        let found = gage_rr(&study);
        assert_eq!(found.grr, 0.0);
        assert_eq!(found.categories, None);
        assert_eq!(found.percent(found.grr), 0.0);
        assert_eq!(reading(0.0), "acceptable");
    }

    #[test]
    fn a_study_must_have_the_values_its_size_needs() {
        assert!(Study::new(1, 3, 2, vec![0.0; 6])
            .unwrap_err()
            .contains("appraisers"));
        assert!(Study::new(2, 11, 2, vec![0.0; 44])
            .unwrap_err()
            .contains("parts"));
        assert!(Study::new(2, 3, 1, vec![0.0; 6])
            .unwrap_err()
            .contains("trials"));
        assert!(Study::new(2, 3, 2, vec![0.0; 11])
            .unwrap_err()
            .contains("need 12"));
        assert!(Study::new(2, 3, 2, vec![f64::NAN; 12])
            .unwrap_err()
            .contains("finite"));
        assert_eq!(
            parse_values("1 2,3; 4.5").unwrap(),
            vec![1.0, 2.0, 3.0, 4.5]
        );
        assert!(parse_values("1 x")
            .unwrap_err()
            .contains("x is not a number"));
    }
}

#[cfg(test)]
mod type1_tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn a_gauge_is_judged_by_its_scatter_and_its_offset() {
        // Twelve readings around 10.002 with a standard deviation that can be worked by hand.
        let values = [10.001, 10.003].repeat(6);
        let study = Type1::new(10.0, 0.2, values).unwrap();
        let found = study.capability();
        let s = (12.0 * 0.001_f64.powi(2) / 11.0).sqrt();
        assert!(
            close(found.mean, 10.002) && close(found.std_dev, s),
            "{found:?}"
        );
        assert!(close(found.bias, 0.002));
        assert!(close(found.cg.unwrap(), 0.04 / (6.0 * s)));
        assert!(close(found.cgk.unwrap(), (0.02 - 0.002) / (3.0 * s)));
        assert_eq!(found.reading(), "capable");
        assert!(close(study.band().0, 9.98) && close(study.band().1, 10.02));

        // The same scatter far from the reference: repeatable but wrong.
        let off = Type1::new(9.98, 0.2, [10.001, 10.003].repeat(6)).unwrap();
        let found = off.capability();
        assert!(found.cg.unwrap() > CAPABLE_GAUGE && found.cgk.unwrap() < 0.0);
        assert_eq!(found.reading(), "not capable");

        let coarse = Type1::new(10.0, 0.2, vec![10.0; 12]).unwrap().capability();
        assert_eq!((coarse.cg, coarse.reading()), (None, "cannot be judged"));

        assert!(Type1::new(10.0, 0.0, vec![10.0; 12]).is_err());
        assert!(Type1::new(10.0, 0.2, vec![10.0; 9]).is_err());
    }
}
