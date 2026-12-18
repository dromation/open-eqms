//! Measuring with a gauge: one reading after another on one characteristic of one element.
//! The window and the browser show the same sheet and send the same command line for a
//! reading, so a reading is recorded, journaled and audited like any other value. Beside it,
//! what was measured with a gauge can be asked of the gauge, so that the values in question
//! are found when a gauge turns out to be wrong (PRS-000 Appendix A.15).

use super::workspace::field;
use super::*;
use crate::attribute_model::{ATTRIBUTE_STUDY_TYPE, LEAST_PARTS, MOST_PARTS};
use crate::gage_session::{GageSession, Setup};
use crate::gauge_input::gauge_reading;
use crate::measurement_query_adapter::recorded_values;
use crate::msa_model::{LEAST_TYPE1, MSA_STUDY_TYPE, TYPE1_STUDY_TYPE};
use crate::quality_model::{ASSIGNMENT_TYPE, CHARACTERISTIC_TYPE, CONTROL_TYPE, SUBJECT_TYPE};
use crate::spc_model::{figure, parse_requirement};
use crate::view_model::{
    ActionForm, FieldArg, FieldKind, FormArg, MeasureSheet, MeasuredLine, MEASURE_ATTRIBUTE_VERB,
    MEASURE_STUDY_VERB, MEASURE_TYPE1_VERB, MEASURE_VERB,
};
use std::fmt::Write;

/// How many of the latest values the sheet lists.
const LINES: usize = 12;

/// The parts or batches named on a gauge's record, at most this many.
const SAMPLES_NAMED: usize = 30;

impl DemoApp {
    /// The kind of values and the unit of a characteristic, as recorded.
    pub(crate) fn space_and_unit(&self, characteristic: &str) -> (String, String) {
        let row = self.fetch_quality(CHARACTERISTIC_TYPE, characteristic).ok();
        let text = |name: &str| row.as_ref().and_then(|row| row.text(name));
        (
            text("value_space").unwrap_or_default(),
            text("unit").unwrap_or_default(),
        )
    }

    pub(crate) fn requirement_of(&self, assignment: &str) -> String {
        self.fetch_quality(ASSIGNMENT_TYPE, assignment)
            .ok()
            .and_then(|row| row.text("requirement"))
            .unwrap_or_default()
    }

    /// Each value of an assignment with what it was recorded with, the wrong ones too.
    pub(crate) fn values_with_reference(&self, assignment: &str) -> BTreeSet<(String, String)> {
        recorded_values(&self.history, self.history.last_position())
            .into_iter()
            .filter(|value| value.assignment == assignment)
            .map(|value| (value.value, value.reference))
            .collect()
    }

    /// The registered equipment a value can be read from.
    pub(super) fn measuring_equipment(&self) -> Result<Vec<Row>, String> {
        Ok(rows(&self.query_assets_where(None)?)
            .into_iter()
            .filter(|asset| asset.text("asset_class").as_deref() == Some("measuring_equipment"))
            .collect())
    }

    /// The "Measure" button of an element's characteristic: an active one whose values are
    /// numbers. It is not a command: who shows it opens the measuring sheet of the identity
    /// it carries.
    pub(super) fn measure_form_of(&self, assignment_id: &str) -> Option<ActionForm> {
        let assignment = self.fetch_quality(ASSIGNMENT_TYPE, assignment_id).ok()?;
        let characteristic = self
            .fetch_quality(CHARACTERISTIC_TYPE, &assignment.text("characteristic")?)
            .ok()?;
        (assignment.text("ended_at").is_none()
            && characteristic.text("value_space").as_deref() == Some("quantitative"))
        .then(|| ActionForm {
            label: "Measure with a gauge".to_owned(),
            verb: MEASURE_VERB.to_owned(),
            args: vec![FormArg::Fixed(assignment_id.to_owned())],
        })
    }

    /// The same for a page button: the selection is an assignment, or the characteristic or
    /// the element of one; without one, it is asked which is measured.
    pub(super) fn measure_form(&mut self, select: Option<&str>) -> Result<ActionForm, String> {
        let Some(select) = select else {
            return self.first_measure_form();
        };
        let view = self.load_quality_view()?;
        let found = view
            .assignments
            .iter()
            .filter(|assignment| {
                assignment.id == select
                    || assignment.text("characteristic").as_deref() == Some(select)
                    || assignment.text("subject").as_deref() == Some(select)
            })
            .find_map(|assignment| self.measure_form_of(&assignment.id));
        match found {
            Some(form) => Ok(form),
            None => self.first_measure_form(),
        }
    }

    /// "Measure" when no line says of what: the only characteristic there is to measure, or
    /// a list to choose it from. Nothing is measured on a characteristic nobody picked.
    pub(super) fn first_measure_form(&self) -> Result<ActionForm, String> {
        let view = self.load_quality_view()?;
        let mut forms = view
            .assignments
            .iter()
            .filter_map(|assignment| self.measure_form_of(&assignment.id))
            .collect::<Vec<_>>();
        if forms.len() < 2 {
            return forms
                .pop()
                .ok_or_else(|| "There is nothing here whose value is a number".to_owned());
        }
        let places = forms
            .iter()
            .filter_map(|form| match form.args.first() {
                Some(FormArg::Fixed(id)) => Some((id.clone(), view.assignment_label(id))),
                _ => None,
            })
            .collect::<Vec<_>>();
        Ok(ActionForm {
            label: "Measure with a gauge".to_owned(),
            verb: MEASURE_VERB.to_owned(),
            args: vec![field(
                "Of what",
                FieldArg::Positional,
                FieldKind::Choice(places),
                "",
                true,
            )],
        })
    }

    /// The measuring sheet as text, for the shell.
    pub fn show_measure(&mut self, assignment_id: &str) -> Result<String, String> {
        let sheet = self.measure_sheet(assignment_id)?;
        let mut text = format!("{} ({})\n", sheet.title, sheet.assignment);
        if !sheet.requirement.is_empty() {
            let _ = writeln!(text, "requirement: {}", sheet.required());
        }
        for (id, label) in &sheet.gauges {
            let _ = writeln!(text, "gauge: {id} {label}");
        }
        if sheet.gauges.is_empty() {
            text.push_str("no gauge yet: add-equipment <name> --class=measuring_equipment\n");
        }
        for line in &sheet.lines {
            let (verdict, _) = line.verdict();
            let _ = writeln!(
                text,
                "  no. {}  {}  {verdict}  {} {}  {}",
                line.number, line.value, line.gauge, line.date, line.sample
            );
        }
        let _ = writeln!(
            text,
            "record one: record-value {assignment_id} <value> --gauge=<id> --date=YYYY-MM-DD"
        );
        Ok(text)
    }

    pub fn measure_sheet(&mut self, assignment_id: &str) -> Result<MeasureSheet, String> {
        self.ensure_metadata_registered()?;
        let assignment = self.fetch_quality(ASSIGNMENT_TYPE, assignment_id)?;
        if let Some(ended) = assignment.text("ended_at") {
            return Err(format!("{assignment_id} ended at {ended}"));
        }
        let characteristic = self.fetch_quality(
            CHARACTERISTIC_TYPE,
            &assignment.text("characteristic").unwrap_or_default(),
        )?;
        let name = characteristic.text("name").unwrap_or_default();
        if characteristic.text("value_space").as_deref() != Some("quantitative") {
            return Err(format!("{name} is not a number: a gauge does not read it"));
        }
        let place = self
            .fetch_quality(
                SUBJECT_TYPE,
                &assignment.text("subject").unwrap_or_default(),
            )?
            .text("name")
            .unwrap_or_default();
        let requirement = assignment.text("requirement").unwrap_or_default();
        let gauges = self
            .measuring_equipment()?
            .into_iter()
            .map(|row| {
                let label = row.text("identity_label").unwrap_or_default();
                (row.id, label)
            })
            .collect::<Vec<_>>();
        let values = recorded_values(&self.history, self.history.last_position())
            .into_iter()
            .filter(|value| value.assignment == assignment_id)
            .collect::<Vec<_>>();
        let named = rows(&self.query_quality(CONTROL_TYPE, None, None)?)
            .into_iter()
            .filter(|control| control.text("assignment").as_deref() == Some(assignment_id))
            .find_map(|control| control.text("gauge"));
        let gauge = values
            .iter()
            .rev()
            .find_map(|value| value.gauge.clone())
            .or(named)
            .filter(|id| gauges.iter().any(|(known, _)| known == id));
        let lines = values
            .into_iter()
            .rev()
            .take(LINES)
            .map(|value| MeasuredLine {
                number: value.reading,
                within: crate::tolerance::within(&value.value, &requirement),
                value: value.value,
                gauge: value.gauge.unwrap_or_default(),
                date: value.date.unwrap_or_default(),
                sample: value.sample.unwrap_or_default(),
                wrong: value.wrong,
            })
            .collect();
        Ok(MeasureSheet {
            assignment: assignment_id.to_owned(),
            title: format!("{name} @ {place}"),
            unit: characteristic.text("unit").unwrap_or_default(),
            requirement,
            gauges,
            gauge,
            lines,
        })
    }

    /// The form of "Measure study": what is studied and by how many, before the first
    /// reading. The day may be left empty: it is then the day it is.
    pub(super) fn measure_study_form(&mut self) -> Result<ActionForm, String> {
        self.ensure_metadata_registered()?;
        let gauges = self
            .measuring_equipment()?
            .into_iter()
            .map(|row| {
                let label = row.text("identity_label").unwrap_or_default();
                (row.id.clone(), format!("{} {label}", row.id))
            })
            .collect::<Vec<_>>();
        if gauges.is_empty() {
            return Err("register the gauge first, with New gauge".to_owned());
        }
        let only = match gauges.as_slice() {
            [(id, _)] => id.clone(),
            _ => String::new(),
        };
        let view = self.load_quality_view()?;
        let controls = rows(&self.query_quality(CONTROL_TYPE, None, None)?)
            .into_iter()
            .map(|row| {
                let what = row
                    .text("assignment")
                    .map(|id| view.assignment_label(&id))
                    .unwrap_or_default();
                let technique = row.text("technique").unwrap_or_default();
                (row.id.clone(), format!("{} {technique}: {what}", row.id))
            })
            .collect::<Vec<_>>();
        let numbers = |from: usize, to: usize| {
            FieldKind::Choice(
                (from..=to)
                    .map(|n| (n.to_string(), n.to_string()))
                    .collect(),
            )
        };
        let text = |label: &str, name: &'static str| {
            field(label, FieldArg::Option(name), FieldKind::Text, "", false)
        };
        let mut args = vec![
            field("Study", FieldArg::Positional, FieldKind::Text, "", true),
            field(
                "Gauge",
                FieldArg::Option("gauge"),
                FieldKind::Choice(gauges),
                &only,
                true,
            ),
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
        args.push(text("Date (YYYY-MM-DD)", "date"));
        args.push(text(
            "Tolerance (from the requirement, if empty)",
            "tolerance",
        ));
        Ok(ActionForm {
            label: "Measure a study".to_owned(),
            verb: MEASURE_STUDY_VERB.to_owned(),
            args,
        })
    }

    /// The form of "Type 1 study": the gauge alone against one reference part. It asks what
    /// "Measure study" asks, without the appraisers and parts.
    pub(super) fn measure_type1_form(&mut self) -> Result<ActionForm, String> {
        let crossed = self.measure_study_form()?;
        let text = |label: &str, name: &'static str, required: bool| {
            field(label, FieldArg::Option(name), FieldKind::Text, "", required)
        };
        let mut args = Vec::new();
        for arg in crossed.args {
            match &arg {
                FormArg::Field(asked)
                    if matches!(
                        asked.arg,
                        FieldArg::Option("appraisers" | "parts" | "trials" | "tolerance")
                    ) => {}
                _ => args.push(arg),
            }
        }
        // After the gauge: what it is compared with and how often it is read.
        args.insert(2, text("Value of the reference part", "reference", true));
        args.insert(
            3,
            field(
                "Readings",
                FieldArg::Option("readings"),
                FieldKind::Choice(
                    [50, 30, 25, LEAST_TYPE1]
                        .map(|n| (n.to_string(), n.to_string()))
                        .to_vec(),
                ),
                "50",
                true,
            ),
        );
        args.push(text(
            "Tolerance (from the requirement, if empty)",
            "tolerance",
            false,
        ));
        args.push(text(
            "Resolution of the gauge (optional)",
            "resolution",
            false,
        ));
        Ok(ActionForm {
            label: "Measure a type 1 study".to_owned(),
            verb: MEASURE_TYPE1_VERB.to_owned(),
            args,
        })
    }

    /// The form of "Attribute study": OK / not OK inspection. A gauge is not needed (a
    /// visual check has none).
    pub(super) fn measure_attribute_form(&mut self) -> Result<ActionForm, String> {
        self.ensure_metadata_registered()?;
        let gauges = self
            .measuring_equipment()?
            .into_iter()
            .map(|row| {
                let label = row.text("identity_label").unwrap_or_default();
                (
                    row.id.clone(),
                    format!("{} {label}", row.id).trim().to_owned(),
                )
            })
            .collect::<Vec<_>>();
        let controls = rows(&self.query_quality(CONTROL_TYPE, None, None)?)
            .into_iter()
            .map(|row| {
                let technique = row.text("technique").unwrap_or_default();
                (
                    row.id.clone(),
                    format!("{} {technique}", row.id).trim().to_owned(),
                )
            })
            .collect::<Vec<_>>();
        let numbers = |these: &[usize]| {
            FieldKind::Choice(
                these
                    .iter()
                    .map(|n| (n.to_string(), n.to_string()))
                    .collect(),
            )
        };
        let mut args = vec![
            field("Study", FieldArg::Positional, FieldKind::Text, "", true),
            field(
                "Appraisers",
                FieldArg::Option("appraisers"),
                numbers(&[1, 2, 3, 4, 5]),
                "3",
                true,
            ),
            field(
                "Parts",
                FieldArg::Option("parts"),
                numbers(&[30, 50, 20, 10, LEAST_PARTS]),
                "30",
                true,
            ),
            field(
                "Trials each",
                FieldArg::Option("trials"),
                numbers(&[2, 3]),
                "2",
                true,
            ),
        ];
        for (label, name, choices) in [
            ("Gauge (none for a visual check)", "gauge", gauges),
            ("Control that is checked (optional)", "control", controls),
        ] {
            if !choices.is_empty() {
                args.push(field(
                    label,
                    FieldArg::Option(name),
                    FieldKind::Choice(choices),
                    "",
                    false,
                ));
            }
        }
        args.push(field(
            "Date (YYYY-MM-DD)",
            FieldArg::Option("date"),
            FieldKind::Text,
            "",
            false,
        ));
        Ok(ActionForm {
            label: "Answer an attribute study".to_owned(),
            verb: MEASURE_ATTRIBUTE_VERB.to_owned(),
            args,
        })
    }

    /// The study the filled-in "Measure study" form asks for, ready for its first reading.
    /// `today` is used when the form names no day.
    pub fn gage_session(&mut self, line: &str, today: &str) -> Result<GageSession, String> {
        self.ensure_metadata_registered()?;
        let words = crate::cli::split_command_line(line)?;
        let (alone, title, rest) = match words.as_slice() {
            [verb, title, rest @ ..] if verb == MEASURE_STUDY_VERB => (false, title.trim(), rest),
            [verb, title, rest @ ..] if verb == MEASURE_TYPE1_VERB => (true, title.trim(), rest),
            [verb, title, rest @ ..] if verb == MEASURE_ATTRIBUTE_VERB => {
                return self.attribute_session(title.trim(), rest, today);
            }
            _ => return Err("name the study".to_owned()),
        };
        if title.is_empty() {
            return Err("name the study".to_owned());
        }
        let options = options(
            rest,
            &[
                "gauge",
                "appraisers",
                "parts",
                "trials",
                "control",
                "date",
                "tolerance",
                "reference",
                "readings",
                "resolution",
            ],
        )?;
        let size = |name: &str, most: usize| {
            options
                .get(name)
                .and_then(|text| text.parse::<usize>().ok())
                .filter(|number| (2..=most).contains(number))
                .ok_or_else(|| format!("{name} must be 2 to {most}"))
        };
        let gauge = options.get("gauge").ok_or("choose the gauge")?.clone();
        self.check_gauge(&gauge)?;
        let gauge_label = self
            .measuring_equipment()?
            .into_iter()
            .find(|row| row.id == gauge)
            .and_then(|row| row.text("identity_label"))
            .unwrap_or_default();
        let date = match options.get("date").map(|date| date.trim()) {
            Some(date) if !date.is_empty() => date.to_owned(),
            _ => today.to_owned(),
        };
        if !fmea::is_calendar_date(&date) {
            return Err(format!("the date must be YYYY-MM-DD, got {date}"));
        }
        // The control says what is measured: its unit, and what the part may vary by.
        let mut unit = String::new();
        let mut tolerance = None;
        let control = options.get("control").filter(|id| !id.is_empty()).cloned();
        if let Some(control) = &control {
            let row = self
                .fetch_quality(CONTROL_TYPE, control)
                .map_err(|_| format!("{control} is not a Control Plan control"))?;
            let assignment = row.text("assignment").unwrap_or_default();
            let assignment = self.fetch_quality(ASSIGNMENT_TYPE, &assignment)?;
            let characteristic = self.fetch_quality(
                CHARACTERISTIC_TYPE,
                &assignment.text("characteristic").unwrap_or_default(),
            )?;
            unit = characteristic.text("unit").unwrap_or_default();
            let limits = parse_requirement(&assignment.text("requirement").unwrap_or_default());
            if let (Some(lower), Some(upper)) = (limits.lower, limits.upper) {
                tolerance = Some(figure(upper - lower));
            }
        }
        if let Some(said) = options.get("tolerance").filter(|text| !text.is_empty()) {
            let number = said.trim().replace(',', ".");
            if !number
                .parse::<f64>()
                .is_ok_and(|value| value.is_finite() && value > 0.0)
            {
                return Err(format!(
                    "the tolerance must be a number above 0, got {said}"
                ));
            }
            tolerance = Some(number);
        }
        let number = |name: &str| {
            options
                .get(name)
                .map(|text| text.trim().replace(',', "."))
                .filter(|text| !text.is_empty())
                .map(|text| {
                    text.parse::<f64>()
                        .is_ok_and(f64::is_finite)
                        .then_some(text)
                        .ok_or_else(|| format!("the {name} must be a number"))
                })
                .transpose()
        };
        let (reference, resolution, appraisers, parts, trials) = if alone {
            let reference = number("reference")?.ok_or("give the value of the reference part")?;
            if tolerance.is_none() {
                return Err(
                    "give the tolerance, or a control whose requirement has both limits".to_owned(),
                );
            }
            let readings = options
                .get("readings")
                .and_then(|text| text.parse::<usize>().ok())
                .filter(|count| (LEAST_TYPE1..=200).contains(count))
                .ok_or_else(|| format!("readings must be {LEAST_TYPE1} to 200"))?;
            (Some(reference), number("resolution")?, 1, 1, readings)
        } else {
            (
                None,
                None,
                size("appraisers", 5)?,
                size("parts", 10)?,
                size("trials", 5)?,
            )
        };
        Ok(GageSession::new(Setup {
            title: title.to_owned(),
            appraisers,
            parts,
            trials,
            reference,
            resolution,
            date,
            gauge,
            gauge_label,
            control,
            tolerance,
            unit,
            judged: false,
        }))
    }

    fn attribute_session(
        &mut self,
        title: &str,
        rest: &[String],
        today: &str,
    ) -> Result<GageSession, String> {
        if title.is_empty() {
            return Err("name the study".to_owned());
        }
        let options = options(
            rest,
            &["appraisers", "parts", "trials", "gauge", "control", "date"],
        )?;
        let size = |name: &str, least: usize, most: usize| {
            options
                .get(name)
                .and_then(|text| text.parse::<usize>().ok())
                .filter(|number| (least..=most).contains(number))
                .ok_or_else(|| format!("{name} must be {least} to {most}"))
        };
        let chosen = |name: &str| options.get(name).filter(|id| !id.is_empty()).cloned();
        let gauge = chosen("gauge");
        let mut gauge_label = String::new();
        if let Some(gauge) = &gauge {
            self.check_gauge(gauge)?;
            gauge_label = self
                .measuring_equipment()?
                .into_iter()
                .find(|row| row.id == *gauge)
                .and_then(|row| row.text("identity_label"))
                .unwrap_or_default();
        }
        let control = chosen("control");
        if let Some(control) = &control {
            self.fetch_quality(CONTROL_TYPE, control)
                .map_err(|_| format!("{control} is not a Control Plan control"))?;
        }
        let date = match options.get("date").map(|date| date.trim()) {
            Some(date) if !date.is_empty() => date.to_owned(),
            _ => today.to_owned(),
        };
        if !fmea::is_calendar_date(&date) {
            return Err(format!("the date must be YYYY-MM-DD, got {date}"));
        }
        Ok(GageSession::new(Setup {
            title: title.to_owned(),
            appraisers: size("appraisers", 1, 5)?,
            parts: size("parts", LEAST_PARTS, MOST_PARTS)?,
            trials: size("trials", 2, 3)?,
            date,
            gauge: gauge.unwrap_or_default(),
            gauge_label,
            control,
            judged: true,
            ..Setup::default()
        }))
    }

    /// The studies a gauge was studied in: the identity of each, its title and day.
    pub(super) fn studies_of(&mut self, gauge: &str) -> Vec<(String, String)> {
        let mut studies = Vec::new();
        for type_name in [MSA_STUDY_TYPE, TYPE1_STUDY_TYPE, ATTRIBUTE_STUDY_TYPE] {
            if let Ok(found) = self.query_quality(type_name, None, None) {
                studies.extend(rows(&found));
            }
        }
        studies
            .into_iter()
            .filter(|study| study.text("gauge").as_deref() == Some(gauge))
            .map(|study| {
                let title = study.text("title").unwrap_or_default();
                let date = study.text("date").unwrap_or_default();
                (study.id.clone(), format!("{title}, {date}"))
            })
            .collect()
    }

    /// The command line that records what a gauge typed.
    pub fn measure_line(
        &mut self,
        assignment_id: &str,
        typed: &str,
        gauge: &str,
        date: &str,
        sample: &str,
    ) -> Result<String, String> {
        let sheet = self.measure_sheet(assignment_id)?;
        if !sheet.gauges.iter().any(|(id, _)| id == gauge) {
            return Err("choose the gauge the value is read from".to_owned());
        }
        let reading = gauge_reading(typed, &sheet.unit)?;
        let date = date.trim();
        if date.is_empty() || date.contains(char::is_whitespace) || date.contains('"') {
            return Err("give the day of the measurement as YYYY-MM-DD".to_owned());
        }
        let mut line =
            format!("record-value {assignment_id} {reading} --gauge={gauge} --date={date}");
        // A barcode may hold spaces; the command line keeps them inside quotes.
        let sample = sample.trim();
        if sample.contains(['"', '\n', '\r']) {
            return Err("the part or batch cannot hold a double quote".to_owned());
        }
        if !sample.is_empty() {
            line.push_str(&format!(" \"--sample={sample}\""));
        }
        Ok(line)
    }

    /// What was measured with a gauge, one line for each characteristic of an element: the
    /// identity of that, and how many values from which day to which. Values marked wrong
    /// are not counted. The parts and batches that were named are listed, the latest first.
    pub(super) fn measured_with(&self, gauge: &str, through: u64) -> Vec<(String, String)> {
        let mut found = BTreeMap::<String, (usize, Vec<String>, Vec<String>)>::new();
        for value in recorded_values(&self.history, through) {
            if value.wrong.is_some() || value.gauge.as_deref() != Some(gauge) {
                continue;
            }
            let (count, days, samples) = found.entry(value.assignment).or_default();
            *count += 1;
            days.extend(value.date);
            if let Some(sample) = value.sample {
                samples.retain(|known| *known != sample);
                samples.push(sample);
            }
        }
        found
            .into_iter()
            .map(|(assignment, (count, mut days, samples))| {
                days.sort();
                let span = match (days.first(), days.last()) {
                    (Some(first), Some(last)) if first == last => format!(" on {first}"),
                    (Some(first), Some(last)) => format!(" from {first} to {last}"),
                    _ => String::new(),
                };
                let values = if count == 1 { "value" } else { "values" };
                let mut said = format!("{count} {values}{span}");
                if !samples.is_empty() {
                    let named = samples.len().min(SAMPLES_NAMED);
                    let latest = samples
                        .iter()
                        .rev()
                        .take(named)
                        .cloned()
                        .collect::<Vec<_>>();
                    said.push_str(&format!("; parts or batches: {}", latest.join(", ")));
                    if samples.len() > named {
                        said.push_str(&format!(" and {} more", samples.len() - named));
                    }
                }
                (assignment, said)
            })
            .collect()
    }
}
