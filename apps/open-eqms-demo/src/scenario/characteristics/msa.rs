//! Adding a measurement system study (Gage R&R), the record `msa_model` describes. The
//! figures are worked out when a page shows the study; nothing derived is stored.

use super::fmea::is_calendar_date;
use super::*;
use crate::msa_model::{parse_values, Study, MSA_STUDY_TYPE};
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
