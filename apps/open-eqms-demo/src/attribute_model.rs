//! Attribute agreement analysis (PRS-000 Sections 44.3 and 44.4): appraisers judge the same
//! parts OK or not OK several times, and what they say is compared with what each part really
//! is. Plain counting; the same answers give the same figures.
//!
//! The limits are those the AIAG MSA manual (4th edition) suggests for an appraiser:
//! acceptable from 90 % effectiveness with at most 2 % misses and 5 % false alarms, marginal
//! from 80 % with at most 5 % and 10 %.
//!
//! A study is kept as one record (`quality.msa-attribute`), added and never changed.

pub const ATTRIBUTE_STUDY_TYPE: &str = "quality.msa-attribute";

pub const MOST_APPRAISERS: usize = 10;
pub const LEAST_PARTS: usize = 5;
pub const MOST_PARTS: usize = 200;
pub const MOST_TRIALS: usize = 5;
/// The usual study has at least this many parts and appraisers (the AIAG manual's example
/// takes 50 parts; 30 is common practice).
pub const USUAL_PARTS: usize = 30;
pub const USUAL_APPRAISERS: usize = 3;

/// A judgement as it is typed or written: `true` is OK.
pub fn judgement(text: &str) -> Result<bool, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "1" | "o" | "ok" | "y" | "+" => Ok(true),
        "0" | "n" | "nok" | "not ok" | "-" => Ok(false),
        other => Err(format!("answer OK (1) or not OK (0), got \"{other}\"")),
    }
}

/// The judgements of a list separated by commas or spaces.
pub fn judgements(text: &str) -> Result<Vec<bool>, String> {
    text.split([',', ' ', ';'])
        .filter(|word| !word.is_empty())
        .map(judgement)
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeStudy {
    pub appraisers: usize,
    pub parts: usize,
    pub trials: usize,
    /// What each part really is.
    pub reference: Vec<bool>,
    /// Appraiser after appraiser, part after part, trial after trial.
    pub decisions: Vec<bool>,
}

/// What one appraiser did. The shares are per cent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appraiser {
    /// Parts judged right every time.
    pub effectiveness: f64,
    /// Parts judged the same every time, right or not.
    pub consistency: f64,
    /// Judgements of bad parts that said OK.
    pub misses: f64,
    /// Judgements of good parts that said not OK.
    pub false_alarms: f64,
    /// Cohen's kappa against the reference; none when chance alone would agree always.
    pub kappa: Option<f64>,
}

impl Appraiser {
    pub fn reading(&self) -> &'static str {
        if self.effectiveness >= 90.0 && self.misses <= 2.0 && self.false_alarms <= 5.0 {
            "acceptable"
        } else if self.effectiveness >= 80.0 && self.misses <= 5.0 && self.false_alarms <= 10.0 {
            "marginal"
        } else {
            "not acceptable"
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Agreement {
    pub appraisers: Vec<Appraiser>,
    /// Parts every appraiser judged the same way every time.
    pub between: f64,
    /// Parts everyone judged right every time.
    pub all_right: f64,
    pub misses: f64,
    pub false_alarms: f64,
}

impl Agreement {
    /// The weakest appraiser speaks for the inspection.
    pub fn reading(&self) -> &'static str {
        ["not acceptable", "marginal"]
            .into_iter()
            .find(|word| self.appraisers.iter().any(|a| a.reading() == *word))
            .unwrap_or("acceptable")
    }
}

fn share(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        0.0
    } else {
        100.0 * part as f64 / whole as f64
    }
}

impl AttributeStudy {
    pub fn new(
        appraisers: usize,
        parts: usize,
        trials: usize,
        reference: Vec<bool>,
        decisions: Vec<bool>,
    ) -> Result<Self, String> {
        if !(1..=MOST_APPRAISERS).contains(&appraisers) {
            return Err(format!("appraisers must be 1 to {MOST_APPRAISERS}"));
        }
        if !(LEAST_PARTS..=MOST_PARTS).contains(&parts) {
            return Err(format!("parts must be {LEAST_PARTS} to {MOST_PARTS}"));
        }
        if !(2..=MOST_TRIALS).contains(&trials) {
            return Err(format!("trials must be 2 to {MOST_TRIALS}"));
        }
        if reference.len() != parts {
            return Err(format!(
                "the reference must say what each of the {parts} parts is, got {}",
                reference.len()
            ));
        }
        if reference.iter().all(|ok| *ok) || reference.iter().all(|ok| !*ok) {
            return Err(
                "the parts must include both good and bad ones, or misses and false alarms cannot be counted"
                    .to_owned(),
            );
        }
        let wanted = appraisers * parts * trials;
        if decisions.len() != wanted {
            return Err(format!(
                "{appraisers} appraisers x {parts} parts x {trials} trials need {wanted} answers, got {}",
                decisions.len()
            ));
        }
        Ok(Self {
            appraisers,
            parts,
            trials,
            reference,
            decisions,
        })
    }

    /// What one appraiser said of one part, trial after trial.
    pub fn answers(&self, appraiser: usize, part: usize) -> &[bool] {
        let from = (appraiser * self.parts + part) * self.trials;
        &self.decisions[from..from + self.trials]
    }

    /// Why this study says less than the usual one, when it is smaller.
    pub fn reduced(&self) -> Option<String> {
        (self.parts < USUAL_PARTS || self.appraisers < USUAL_APPRAISERS).then(|| {
            format!(
                "{} parts by {} {}; {USUAL_PARTS} parts by {USUAL_APPRAISERS} is usual",
                self.parts,
                self.appraisers,
                if self.appraisers == 1 {
                    "appraiser"
                } else {
                    "appraisers"
                }
            )
        })
    }

    pub fn agreement(&self) -> Agreement {
        let bad = self.reference.iter().filter(|ok| !**ok).count();
        let good = self.parts - bad;
        let (mut all_misses, mut all_alarms) = (0, 0);
        let appraisers = (0..self.appraisers)
            .map(|appraiser| {
                let (mut right, mut same, mut misses, mut alarms, mut said_ok) = (0, 0, 0, 0, 0);
                for part in 0..self.parts {
                    let truth = self.reference[part];
                    let answers = self.answers(appraiser, part);
                    right += usize::from(answers.iter().all(|answer| *answer == truth));
                    same += usize::from(answers.iter().all(|answer| *answer == answers[0]));
                    for answer in answers {
                        said_ok += usize::from(*answer);
                        misses += usize::from(!truth && *answer);
                        alarms += usize::from(truth && !*answer);
                    }
                }
                all_misses += misses;
                all_alarms += alarms;
                let all = self.parts * self.trials;
                let observed = (all - misses - alarms) as f64 / all as f64;
                let (ok_truth, ok_said) =
                    (good as f64 / self.parts as f64, said_ok as f64 / all as f64);
                let chance = ok_truth * ok_said + (1.0 - ok_truth) * (1.0 - ok_said);
                Appraiser {
                    effectiveness: share(right, self.parts),
                    consistency: share(same, self.parts),
                    misses: share(misses, bad * self.trials),
                    false_alarms: share(alarms, good * self.trials),
                    kappa: (chance < 1.0).then(|| (observed - chance) / (1.0 - chance)),
                }
            })
            .collect();
        let everyone = |part: usize, wanted: bool| {
            (0..self.appraisers).all(|a| self.answers(a, part).iter().all(|x| *x == wanted))
        };
        let between = (0..self.parts)
            .filter(|&part| everyone(part, true) || everyone(part, false))
            .count();
        let all_right = (0..self.parts)
            .filter(|&part| everyone(part, self.reference[part]))
            .count();
        Agreement {
            appraisers,
            between: share(between, self.parts),
            all_right: share(all_right, self.parts),
            misses: share(all_misses, bad * self.trials * self.appraisers),
            false_alarms: share(all_alarms, good * self.trials * self.appraisers),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn answers_are_compared_with_what_the_parts_are() {
        // Five parts, the last two bad; two appraisers, two trials each.
        let reference = judgements("1 1 1 0 0").unwrap();
        // The first is always right. The second accepts part 4 once and rejects part 1 twice.
        let decisions = judgements(
            "1,1, 1,1, 1,1, 0,0, 0,0, \
             0,0, 1,1, 1,1, 1,0, 0,0",
        )
        .unwrap();
        let study = AttributeStudy::new(2, 5, 2, reference, decisions).unwrap();
        let found = study.agreement();
        let [first, second] = &found.appraisers[..] else {
            panic!("two appraisers");
        };
        assert!(close(first.effectiveness, 100.0) && close(first.kappa.unwrap(), 1.0));
        assert_eq!(first.reading(), "acceptable");
        assert!(close(second.effectiveness, 60.0));
        assert!(close(second.consistency, 80.0));
        assert!(close(second.misses, 25.0));
        assert!(close(second.false_alarms, 100.0 * 2.0 / 6.0));
        // 7 of 10 agree; 5 said OK: chance = 0.6*0.5 + 0.4*0.5 = 0.5, kappa = 0.4.
        assert!(close(second.kappa.unwrap(), 0.4), "{:?}", second.kappa);
        assert_eq!(second.reading(), "not acceptable");
        assert_eq!(found.reading(), "not acceptable");
        assert!(close(found.between, 60.0) && close(found.all_right, 60.0));
        assert!(close(found.misses, 12.5));
        assert!(study.reduced().is_some());
    }

    #[test]
    fn a_study_that_cannot_count_misses_is_refused() {
        let all_good = vec![true; 5];
        assert!(AttributeStudy::new(1, 5, 2, all_good, vec![true; 10])
            .unwrap_err()
            .contains("both good and bad"));
        let reference = judgements("1 1 1 1 0").unwrap();
        assert!(AttributeStudy::new(1, 5, 2, reference.clone(), vec![true; 9]).is_err());
        assert!(AttributeStudy::new(1, 5, 1, reference, vec![true; 5]).is_err());
        assert!(judgement("maybe").is_err());
        assert_eq!(judgement(" NOK "), Ok(false));
    }
}
