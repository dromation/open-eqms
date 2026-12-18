//! Adding a measurement system study (Gage R&R), the record `msa_model` describes. The
//! figures are worked out when a page shows the study; nothing derived is stored.

use super::fmea::is_calendar_date;
use super::*;
use crate::attribute_model::{judgements, AttributeStudy, ATTRIBUTE_STUDY_TYPE};
use crate::msa_model::{parse_values, Study, Type1, MSA_STUDY_TYPE, TYPE1_STUDY_TYPE};
use crate::quality_model::CONTROL_TYPE;

fn whole(options: &BTreeMap<String, String>, name: &str) -> Result<usize, String> {
    let text = options
        .get(name)
        .ok_or_else(|| format!("--{name} is required"))?;
    text.parse::<usize>()
        .map_err(|_| format!("--{name} must be a whole number, got {text}"))
}

impl DemoApp {
    /// The form of "New study": what to ask for to record a study, in the order the values
    /// are expected.
    pub fn msa_form(&mut self) -> Result<crate::view_model::ActionForm, String> {
        use crate::view_model::{FieldArg, FieldKind};
        use workspace::{field, form, text_arg, text_opt};
        self.ensure_metadata_registered()?;
        let controls = self
            .query_quality(CONTROL_TYPE, None, None)?
            .items
            .iter()
            .filter_map(|item| {
                let id = item.provenance.source_record_ids.iter().next()?.clone();
                let technique = match item.fields.get("technique") {
                    Some(PropertyValue::Text { value, .. }) => value.clone(),
                    _ => String::new(),
                };
                Some((id.clone(), format!("{id} {technique}").trim().to_owned()))
            })
            .collect::<Vec<_>>();
        let numbers = |from: usize, to: usize| {
            FieldKind::Choice(
                (from..=to)
                    .map(|n| (n.to_string(), n.to_string()))
                    .collect(),
            )
        };
        let mut args = vec![
            text_arg("Study"),
            field(
                "Appraisers",
                FieldArg::Option("appraisers"),
                numbers(2, 5),
                "3",
                true,
            ),
            field(
                "Parts",
                FieldArg::Option("parts"),
                numbers(2, 10),
                "10",
                true,
            ),
            field(
                "Trials each",
                FieldArg::Option("trials"),
                numbers(2, 5),
                "3",
                true,
            ),
            text_opt(
                "Values: appraiser by appraiser, part by part, trial by trial",
                "values",
                true,
            ),
            text_opt("Date (YYYY-MM-DD)", "date", true),
            text_opt(
                "Tolerance of the characteristic (optional)",
                "tolerance",
                false,
            ),
        ];
        if !controls.is_empty() {
            args.push(field(
                "Control whose gauge is studied (optional)",
                FieldArg::Option("control"),
                FieldKind::Choice(controls),
                "",
                false,
            ));
        }
        Ok(form("New study", "add-msa-study", args))
    }

    /// Records a type 1 study: one gauge, one reference part, the readings in order.
    pub(in crate::scenario) fn add_type1_study_inner(
        &mut self,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "gauge",
                "reference",
                "tolerance",
                "values",
                "date",
                "control",
                "resolution",
            ],
        )?;
        let required = |name: &str| {
            options
                .get(name)
                .ok_or_else(|| format!("--{name} is required"))
        };
        let number = |name: &str| {
            let text = required(name)?;
            text.replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
                .ok_or_else(|| format!("--{name} must be a number, got {text}"))
        };
        let gauge = required("gauge")?;
        self.check_gauge(gauge)?;
        let study = Type1::new(
            number("reference")?,
            number("tolerance")?,
            parse_values(required("values")?)?,
        )?;
        let date = required("date")?;
        if !is_calendar_date(date) {
            return Err(format!("--date must be a date YYYY-MM-DD, got {date}"));
        }
        let resolution = match options.get("resolution") {
            Some(_) => Some(number("resolution").and_then(|step| {
                (step > 0.0)
                    .then_some(step)
                    .ok_or_else(|| "--resolution must be above 0".to_owned())
            })?),
            None => None,
        };
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(title)),
            ("gauge".to_owned(), reference_value(gauge)),
            (
                "reference".to_owned(),
                PropertyValue::Number(study.reference),
            ),
            (
                "tolerance".to_owned(),
                PropertyValue::Number(study.tolerance),
            ),
            (
                "values".to_owned(),
                text_value(
                    &study
                        .values
                        .iter()
                        .map(|value| value.to_string())
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
            ),
            ("date".to_owned(), text_value(date)),
        ]);
        if let Some(control) = options.get("control") {
            self.fetch_quality(CONTROL_TYPE, control)
                .map_err(|_| format!("{control} is not a Control Plan control"))?;
            properties.insert("control".to_owned(), reference_value(control));
        }
        if let Some(resolution) = resolution {
            properties.insert("resolution".to_owned(), PropertyValue::Number(resolution));
        }
        let count = study.values.len();
        let id = self.create_quality_object(
            TYPE1_STUDY_TYPE,
            properties,
            BTreeSet::new(),
            format!("type 1 gage study {title}"),
        )?;
        Ok(format!(
            "created {TYPE1_STUDY_TYPE} {id}: {title} ({count} readings of {gauge}, {date})"
        ))
    }

    /// Records an attribute study: what each part really is, and every answer.
    pub(in crate::scenario) fn add_attribute_study_inner(
        &mut self,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "appraisers",
                "parts",
                "trials",
                "reference",
                "values",
                "date",
                "gauge",
                "control",
            ],
        )?;
        let required = |name: &str| {
            options
                .get(name)
                .ok_or_else(|| format!("--{name} is required"))
        };
        let study = AttributeStudy::new(
            whole(&options, "appraisers")?,
            whole(&options, "parts")?,
            whole(&options, "trials")?,
            judgements(required("reference")?)?,
            judgements(required("values")?)?,
        )?;
        let date = required("date")?;
        if !is_calendar_date(date) {
            return Err(format!("--date must be a date YYYY-MM-DD, got {date}"));
        }
        let written = |answers: &[bool]| {
            text_value(
                &answers
                    .iter()
                    .map(|ok| if *ok { "1" } else { "0" })
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        };
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(title)),
            (
                "appraisers".to_owned(),
                PropertyValue::Number(study.appraisers as f64),
            ),
            (
                "parts".to_owned(),
                PropertyValue::Number(study.parts as f64),
            ),
            (
                "trials".to_owned(),
                PropertyValue::Number(study.trials as f64),
            ),
            ("reference".to_owned(), written(&study.reference)),
            ("values".to_owned(), written(&study.decisions)),
            ("date".to_owned(), text_value(date)),
        ]);
        if let Some(gauge) = options.get("gauge") {
            self.check_gauge(gauge)?;
            properties.insert("gauge".to_owned(), reference_value(gauge));
        }
        if let Some(control) = options.get("control") {
            self.fetch_quality(CONTROL_TYPE, control)
                .map_err(|_| format!("{control} is not a Control Plan control"))?;
            properties.insert("control".to_owned(), reference_value(control));
        }
        let id = self.create_quality_object(
            ATTRIBUTE_STUDY_TYPE,
            properties,
            BTreeSet::new(),
            format!("attribute agreement study {title}"),
        )?;
        Ok(format!(
            "created {ATTRIBUTE_STUDY_TYPE} {id}: {title} ({} appraisers, {} parts, {} trials, {date})",
            study.appraisers, study.parts, study.trials
        ))
    }

    /// Records a study: appraisers x parts x trials values, appraiser after appraiser, part
    /// after part, trial after trial.
    pub(in crate::scenario) fn add_msa_study_inner(
        &mut self,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "appraisers",
                "parts",
                "trials",
                "values",
                "date",
                "control",
                "gauge",
                "tolerance",
            ],
        )?;
        let study = Study::new(
            whole(&options, "appraisers")?,
            whole(&options, "parts")?,
            whole(&options, "trials")?,
            parse_values(options.get("values").ok_or("--values is required")?)?,
        )?;
        let date = options.get("date").cloned().ok_or("--date is required")?;
        if !is_calendar_date(&date) {
            return Err(format!("--date must be a date YYYY-MM-DD, got {date}"));
        }
        let tolerance = match options.get("tolerance") {
            Some(text) => Some(
                text.parse::<f64>()
                    .ok()
                    .filter(|tolerance| tolerance.is_finite() && *tolerance > 0.0)
                    .ok_or_else(|| format!("--tolerance must be a number above 0, got {text}"))?,
            ),
            None => None,
        };
        if let Some(control) = options.get("control") {
            self.fetch_quality(CONTROL_TYPE, control)
                .map_err(|_| format!("{control} is not a Control Plan control"))?;
        }
        if let Some(gauge) = options.get("gauge") {
            self.check_gauge(gauge)?;
        }
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(title)),
            (
                "appraisers".to_owned(),
                PropertyValue::Number(study.appraisers as f64),
            ),
            (
                "parts".to_owned(),
                PropertyValue::Number(study.parts as f64),
            ),
            (
                "trials".to_owned(),
                PropertyValue::Number(study.trials as f64),
            ),
            (
                "values".to_owned(),
                text_value(
                    &study
                        .values
                        .iter()
                        .map(|value| value.to_string())
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
            ),
            ("date".to_owned(), text_value(&date)),
        ]);
        if let Some(control) = options.get("control") {
            properties.insert("control".to_owned(), reference_value(control));
        }
        if let Some(gauge) = options.get("gauge") {
            properties.insert("gauge".to_owned(), reference_value(gauge));
        }
        if let Some(tolerance) = tolerance {
            properties.insert("tolerance".to_owned(), PropertyValue::Number(tolerance));
        }
        let id = self.create_quality_object(
            MSA_STUDY_TYPE,
            properties,
            BTreeSet::new(),
            format!("measurement system study {title}"),
        )?;
        Ok(format!(
            "created {MSA_STUDY_TYPE} {id}: {title} ({} appraisers, {} parts, {} trials, {date})",
            study.appraisers, study.parts, study.trials
        ))
    }
}
