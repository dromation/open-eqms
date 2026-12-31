//! Measurement reports as PDF files: the values of one characteristic, everything measured on
//! one part or batch, and one measurement system study with all its readings. Like the other
//! reports they are worked out from the records when asked for; they carry no date of the day,
//! so the same records give the same report.

use super::fmea::is_calendar_date;
use super::reports::{dash, draw_page, file_name, pair};
use super::sending::recipient_field;
use super::workspace::{field, fixed, form};
use super::*;
use crate::attribute_model::{judgements, ATTRIBUTE_STUDY_TYPE};
use crate::measurement_query_adapter::{recorded_values, Measurement};
use crate::msa_model::{parse_values, Type1, MSA_STUDY_TYPE, TYPE1_STUDY_TYPE};
use crate::pdf::Document;
use crate::view_model::{ActionForm, FieldArg, FieldKind};

/// What the requirement says of a value.
#[derive(Default)]
struct Judged {
    counted: usize,
    outside: usize,
    /// The requirement does not say what would meet it.
    open: usize,
}

impl Judged {
    fn add(&mut self, value: &Measurement, requirement: &str) {
        if value.wrong.is_some() {
            return;
        }
        self.counted += 1;
        match crate::tolerance::within(&value.value, requirement) {
            Some(true) => {}
            Some(false) => self.outside += 1,
            None => self.open += 1,
        }
    }

    /// Never "all meet it" while one of them cannot be judged.
    fn verdict(&self) -> String {
        let mut said = Vec::new();
        if self.outside > 0 {
            said.push(format!(
                "{} of {} counted values are OUTSIDE the requirement.",
                self.outside, self.counted
            ));
        }
        if self.open > 0 {
            said.push(format!(
                "{} of {} counted values cannot be judged by the requirement as written.",
                self.open, self.counted
            ));
        }
        if said.is_empty() {
            said.push(if self.counted == 0 {
                "No value counts: every one is marked wrong.".to_owned()
            } else {
                format!("All {} counted values meet the requirement.", self.counted)
            });
        }
        said.join(" ")
    }
}

fn meets(value: &str, requirement: &str) -> String {
    match crate::tolerance::within(value, requirement) {
        Some(true) => "yes",
        Some(false) => "NO",
        None => "-",
    }
    .to_owned()
}

fn counted(value: &Measurement) -> String {
    value
        .wrong
        .as_ref()
        .map_or("yes".to_owned(), |reason| format!("no, wrong: {reason}"))
}

/// The day the calibration was due, as the value kept it when it was measured.
fn due_of(value: &Measurement) -> Option<&str> {
    let state = value.gauge_state.as_deref()?;
    let due = state.split("calibration due ").nth(1)?.trim();
    is_calendar_date(due).then_some(due)
}

/// What one characteristic on one part or process is called, and what it asks.
struct Asked {
    characteristic: String,
    place: String,
    requirement: String,
    unit: String,
}

fn joined(values: impl Iterator<Item = String>) -> String {
    let mut seen = Vec::<String>::new();
    for value in values {
        if !value.is_empty() && !seen.contains(&value) {
            seen.push(value);
        }
    }
    seen.join(", ")
}

impl DemoApp {
    fn asked_of(&self, assignment_id: &str) -> Result<Asked, String> {
        let assignment = self.fetch_quality(ASSIGNMENT_TYPE, assignment_id)?;
        let characteristic = self.fetch_quality(
            CHARACTERISTIC_TYPE,
            &assignment.text("characteristic").unwrap_or_default(),
        )?;
        let place = self.fetch_quality(
            SUBJECT_TYPE,
            &assignment.text("subject").unwrap_or_default(),
        )?;
        Ok(Asked {
            characteristic: characteristic.text("name").unwrap_or_default(),
            place: place.text("name").unwrap_or_default(),
            requirement: assignment.text("requirement").unwrap_or_default(),
            unit: characteristic.text("unit").unwrap_or_default(),
        })
    }

    fn all_values(&self) -> Vec<Measurement> {
        recorded_values(&self.history, self.history.last_position())
    }

    /// The gauges a set of values was read from, with what their record said then.
    fn gauges_table(&mut self, doc: &mut Document, values: &[&Measurement]) -> Result<(), String> {
        let names = self
            .measuring_equipment()?
            .into_iter()
            .map(|row| {
                (
                    row.id.clone(),
                    row.text("identity_label").unwrap_or_default(),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let mut used = BTreeMap::<String, Vec<&Measurement>>::new();
        for value in values.iter().filter(|value| value.wrong.is_none()) {
            used.entry(value.gauge.clone().unwrap_or_default())
                .or_default()
                .push(value);
        }
        if used.is_empty() {
            return Ok(());
        }
        doc.heading("What was measured with");
        let lines = used
            .iter()
            .map(|(gauge, values)| {
                let late = values
                    .iter()
                    .filter(|value| {
                        matches!((&value.date, due_of(value)), (Some(day), Some(due)) if day.as_str() > due)
                    })
                    .count();
                vec![
                    if gauge.is_empty() {
                        "no gauge named".to_owned()
                    } else {
                        gauge.clone()
                    },
                    dash(names.get(gauge).cloned().unwrap_or_default()),
                    values.len().to_string(),
                    dash(joined(
                        values.iter().filter_map(|value| value.gauge_state.clone()),
                    )),
                    if gauge.is_empty() {
                        "-".to_owned()
                    } else {
                        late.to_string()
                    },
                ]
            })
            .collect::<Vec<_>>();
        doc.table(
            &[
                "Gauge",
                "Name",
                "Values",
                "Record of the gauge then",
                "After calibration was due",
            ]
            .map(String::from),
            &lines,
        );
        Ok(())
    }

    /// Every value of one characteristic, with the figures and charts of its SPC page.
    pub(super) fn report_characteristic(
        &mut self,
        assignment_id: &str,
    ) -> Result<(String, Vec<u8>), String> {
        let asked = self.asked_of(assignment_id)?;
        let values = self
            .all_values()
            .into_iter()
            .filter(|value| value.assignment == assignment_id)
            .collect::<Vec<_>>();
        if values.is_empty() {
            return Err(format!("{assignment_id} has no recorded value to report"));
        }
        let mut judged = Judged::default();
        for value in &values {
            judged.add(value, &asked.requirement);
        }
        let good = || values.iter().filter(|value| value.wrong.is_none());
        let days = || good().filter_map(|value| value.date.as_deref());
        let span = match (days().min(), days().max()) {
            (Some(first), Some(last)) if first == last => first.to_owned(),
            (Some(first), Some(last)) => format!("{first} to {last}"),
            _ => String::new(),
        };

        let mut doc = Document::new(&format!("Measurement report {assignment_id}"));
        doc.title(&format!(
            "Measurement report: {} @ {}",
            asked.characteristic, asked.place
        ));
        doc.pairs(&[
            pair("Record", assignment_id),
            pair("Characteristic", asked.characteristic.clone()),
            pair("Measured on", asked.place.clone()),
            pair("Requirement", asked.requirement.clone()),
            pair("Unit", asked.unit.clone()),
            pair("Values counted", judged.counted.to_string()),
            pair("Marked wrong", (values.len() - judged.counted).to_string()),
            pair("Days measured", span),
            pair(
                "Parts or batches",
                joined(good().filter_map(|value| value.sample.clone())),
            ),
        ]);
        doc.paragraph(&judged.verdict());
        // The figures and charts are those the SPC page works out; a characteristic it
        // cannot chart still has its values reported.
        if let Ok(mut page) = self.page("spc", Some(assignment_id)) {
            page.description = String::new();
            page.detail = None;
            page.tables.clear();
            draw_page(&mut doc, &page, None);
        }
        doc.heading("Recorded values");
        let lines = values
            .iter()
            .map(|value| {
                vec![
                    value.reading.to_string(),
                    value.value.clone(),
                    meets(&value.value, &asked.requirement),
                    dash(value.date.clone().unwrap_or_default()),
                    dash(value.sample.clone().unwrap_or_default()),
                    dash(value.gauge.clone().unwrap_or_default()),
                    counted(value),
                ]
            })
            .collect::<Vec<_>>();
        doc.table(
            &[
                "No.",
                "Value",
                "Meets it",
                "Day",
                "Part / batch",
                "Gauge",
                "Counted",
            ]
            .map(String::from),
            &lines,
        );
        self.gauges_table(&mut doc, &values.iter().collect::<Vec<_>>())?;
        doc.space(24.0);
        doc.signatures(&["Measured by".to_owned(), "Checked by".to_owned()]);
        Ok((file_name(&["measurement", assignment_id]), doc.finish()))
    }

    /// The parts and batches something was measured on, the latest first.
    pub fn measured_samples(&self) -> Vec<String> {
        let mut found = Vec::<String>::new();
        for value in self.all_values() {
            if let (Some(sample), None) = (value.sample, value.wrong) {
                found.retain(|known| *known != sample);
                found.push(sample);
            }
        }
        found.reverse();
        found
    }

    /// Everything measured on one part or batch.
    pub(super) fn report_batch(&mut self, sample: &str) -> Result<(String, Vec<u8>), String> {
        let sample = sample.trim();
        let values = self
            .all_values()
            .into_iter()
            .filter(|value| value.sample.as_deref() == Some(sample))
            .collect::<Vec<_>>();
        if values.is_empty() {
            return Err(format!("nothing was measured on {sample}"));
        }
        let mut of = BTreeMap::<&str, Vec<&Measurement>>::new();
        for value in &values {
            of.entry(&value.assignment).or_default().push(value);
        }
        let mut all = Judged::default();
        let (mut summary, mut lines) = (Vec::new(), Vec::new());
        for (assignment, values) in &of {
            let asked = self.asked_of(assignment)?;
            let mut judged = Judged::default();
            let mut numbers = Vec::new();
            for value in values {
                judged.add(value, &asked.requirement);
                all.add(value, &asked.requirement);
                if value.wrong.is_none() {
                    numbers.extend(value.numeric.map(|number| (number, value.value.clone())));
                }
                lines.push(vec![
                    asked.characteristic.clone(),
                    value.value.clone(),
                    dash(asked.unit.clone()),
                    meets(&value.value, &asked.requirement),
                    dash(value.date.clone().unwrap_or_default()),
                    dash(value.gauge.clone().unwrap_or_default()),
                    counted(value),
                ]);
            }
            numbers.sort_by(|a, b| a.0.total_cmp(&b.0));
            summary.push(vec![
                asked.characteristic,
                asked.place,
                dash(asked.requirement),
                judged.counted.to_string(),
                numbers.first().map_or("-".to_owned(), |n| n.1.clone()),
                numbers.last().map_or("-".to_owned(), |n| n.1.clone()),
                judged.outside.to_string(),
                if judged.counted == 0 {
                    "-"
                } else if judged.outside > 0 {
                    "OUTSIDE"
                } else if judged.open > 0 {
                    "not judged"
                } else {
                    "meets"
                }
                .to_owned(),
            ]);
        }

        let mut doc = Document::new(&format!("Measurement report {sample}"));
        doc.title(&format!("Measurement report: part / batch {sample}"));
        doc.pairs(&[
            pair("Part or batch", sample),
            pair("Characteristics measured", of.len().to_string()),
            pair("Values counted", all.counted.to_string()),
            pair(
                "Days measured",
                joined(values.iter().filter_map(|value| value.date.clone())),
            ),
        ]);
        doc.paragraph(&all.verdict());
        doc.heading("Characteristics");
        doc.table(
            &[
                "Characteristic",
                "Measured on",
                "Requirement",
                "Values",
                "Smallest",
                "Largest",
                "Outside",
                "Result",
            ]
            .map(String::from),
            &summary,
        );
        doc.heading("Values");
        doc.table(
            &[
                "Characteristic",
                "Value",
                "Unit",
                "Meets it",
                "Day",
                "Gauge",
                "Counted",
            ]
            .map(String::from),
            &lines,
        );
        self.gauges_table(&mut doc, &values.iter().collect::<Vec<_>>())?;
        doc.space(24.0);
        doc.signatures(&["Measured by".to_owned(), "Checked by".to_owned()]);
        Ok((file_name(&["batch", sample]), doc.finish()))
    }

    /// The report of a measurement system study; `None` when the record is no study.
    pub(super) fn report_study(&mut self, id: &str) -> Result<Option<(String, Vec<u8>)>, String> {
        let (row, kind) = if let Ok(row) = self.fetch_quality(MSA_STUDY_TYPE, id) {
            (row, MSA_STUDY_TYPE)
        } else if let Ok(row) = self.fetch_quality(TYPE1_STUDY_TYPE, id) {
            (row, TYPE1_STUDY_TYPE)
        } else if let Ok(row) = self.fetch_quality(ATTRIBUTE_STUDY_TYPE, id) {
            (row, ATTRIBUTE_STUDY_TYPE)
        } else {
            return Ok(None);
        };
        let text = |name: &str| row.text(name).unwrap_or_default();
        let number = |name: &str| row.number(name).map_or(String::new(), |n| n.to_string());
        let whole = |name: &str| row.number(name).unwrap_or(0.0) as usize;
        let (name, method) = match kind {
            MSA_STUDY_TYPE => ("Gage R&R study", "Average and range method."),
            TYPE1_STUDY_TYPE => ("Type 1 gage study", "One gauge on one reference part."),
            _ => (
                "Attribute agreement study",
                "OK / not OK judgements against what each part is.",
            ),
        };
        let gauge = text("gauge");
        let gauge_name = self
            .measuring_equipment()?
            .into_iter()
            .find(|equipment| equipment.id == gauge)
            .and_then(|equipment| equipment.text("identity_label"))
            .unwrap_or_default();
        let (appraisers, parts, trials) = (whole("appraisers"), whole("parts"), whole("trials"));

        // The readings as they were taken, every one of them.
        let columns_of = |first: &[&str]| {
            let mut columns = first.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>();
            for appraiser in 1..=appraisers {
                for trial in 1..=trials {
                    columns.push(format!("A{appraiser} T{trial}"));
                }
            }
            columns
        };
        let of_part = |values: &[String], part: usize| {
            (0..appraisers)
                .flat_map(|appraiser| {
                    let from = (appraiser * parts + part) * trials;
                    (from..from + trials).map(|at| values.get(at).cloned().unwrap_or_default())
                })
                .collect::<Vec<_>>()
        };
        let (columns, readings) = match kind {
            TYPE1_STUDY_TYPE => {
                let values = parse_values(&text("values"))?;
                let study = Type1::new(
                    row.number("reference").unwrap_or(f64::NAN),
                    row.number("tolerance").unwrap_or(0.0),
                    values.clone(),
                )?;
                let (low, high) = study.band();
                let lines = values
                    .iter()
                    .enumerate()
                    .map(|(at, value)| {
                        vec![
                            (at + 1).to_string(),
                            value.to_string(),
                            if *value < low || *value > high {
                                "outside the band"
                            } else {
                                "in the band"
                            }
                            .to_owned(),
                        ]
                    })
                    .collect::<Vec<_>>();
                (
                    ["No.", "Reading", "Reference +/- 10% of tolerance"]
                        .map(String::from)
                        .to_vec(),
                    lines,
                )
            }
            MSA_STUDY_TYPE => {
                let values = parse_values(&text("values"))?
                    .iter()
                    .map(|value| value.to_string())
                    .collect::<Vec<_>>();
                let lines = (0..parts)
                    .map(|part| {
                        let mut line = vec![(part + 1).to_string()];
                        line.extend(of_part(&values, part));
                        line
                    })
                    .collect::<Vec<_>>();
                (columns_of(&["Part"]), lines)
            }
            _ => {
                let said = |list: &str| -> Result<Vec<String>, String> {
                    Ok(judgements(list)?
                        .into_iter()
                        .map(|ok| if ok { "OK" } else { "NOK" }.to_owned())
                        .collect())
                };
                let (truth, values) = (said(&text("reference"))?, said(&text("values"))?);
                let lines = (0..parts)
                    .map(|part| {
                        let mut line = vec![
                            (part + 1).to_string(),
                            truth.get(part).cloned().unwrap_or_default(),
                        ];
                        line.extend(of_part(&values, part));
                        line
                    })
                    .collect::<Vec<_>>();
                (columns_of(&["Part", "Is"]), lines)
            }
        };

        let title = format!("{name}: {}", text("title"));
        // Many appraisers and trials are read with the paper on its side.
        let mut doc = if columns.len() > 9 {
            Document::landscape(&title)
        } else {
            Document::new(&title)
        };
        doc.title(&title);
        doc.paragraph(method);
        let mut head = vec![
            pair("Record", id),
            pair("Date", text("date")),
            pair("Gauge", format!("{gauge} {gauge_name}").trim().to_owned()),
            pair("Control", text("control")),
        ];
        if kind == TYPE1_STUDY_TYPE {
            head.extend([
                pair("Reference value", number("reference")),
                pair("Tolerance", number("tolerance")),
                pair("Resolution", number("resolution")),
            ]);
        } else {
            head.push(pair(
                "Appraisers x parts x trials",
                format!("{appraisers} x {parts} x {trials}"),
            ));
            if kind == MSA_STUDY_TYPE {
                head.push(pair("Tolerance", number("tolerance")));
            }
        }
        doc.pairs(&head);

        // What the MSA page says of this study, without its lists of all the studies.
        let mut page = self.page("msa", Some(id))?;
        page.description = String::new();
        page.detail = None;
        page.tables.retain(|table| {
            table.title != "Studies"
                && !table.title.starts_with("Type 1 studies")
                && !table.title.starts_with("Attribute studies")
        });
        draw_page(&mut doc, &page, None);
        // A short table of readings stays with the lines to sign on.
        if readings.len() <= 30 {
            doc.keep(120.0 + 13.0 * readings.len() as f32);
        }
        doc.heading("Readings as taken");
        doc.table(&columns, &readings);
        doc.space(24.0);
        doc.signatures(&["Study led by".to_owned(), "Approved by".to_owned()]);
        Ok(Some((file_name(&["study", id]), doc.finish())))
    }

    /// What has a measurement report, as (identity, words): the studies, the newest first,
    /// then every characteristic with a value.
    pub fn measurement_records(&mut self) -> Result<Vec<(String, String)>, String> {
        self.ensure_metadata_registered()?;
        let mut found = Vec::new();
        for (kind, word) in [
            (MSA_STUDY_TYPE, "Gage R&R"),
            (TYPE1_STUDY_TYPE, "Type 1"),
            (ATTRIBUTE_STUDY_TYPE, "Attribute"),
        ] {
            let mut studies = rows(&self.query_quality(kind, None, None)?);
            studies.reverse();
            found.extend(studies.into_iter().map(|row| {
                let title = row.text("title").unwrap_or_default();
                let date = row.text("date").unwrap_or_default();
                (
                    row.id.clone(),
                    format!("{word}: {title}, {date} ({})", row.id),
                )
            }));
        }
        let measured = self
            .all_values()
            .into_iter()
            .map(|value| value.assignment)
            .collect::<std::collections::BTreeSet<_>>();
        for assignment in measured {
            let asked = self.asked_of(&assignment)?;
            found.push((
                assignment.clone(),
                format!("{} @ {} ({assignment})", asked.characteristic, asked.place),
            ));
        }
        Ok(found)
    }

    /// The form of "PDF report": which study or characteristic, the line picked first.
    pub(super) fn report_form(&mut self, select: Option<&str>) -> Result<ActionForm, String> {
        let found = self.measurement_records()?;
        let Some((first, _)) = found.first() else {
            return Err("Nothing is measured yet: there is no measurement report".to_owned());
        };
        let preset = select
            .filter(|id| found.iter().any(|(known, _)| known == id))
            .unwrap_or(first)
            .to_owned();
        Ok(form(
            "Measurement report as PDF",
            "report",
            vec![
                fixed("record"),
                field(
                    "Report of",
                    FieldArg::Positional,
                    FieldKind::Choice(found),
                    &preset,
                    true,
                ),
                recipient_field("owner"),
            ],
        ))
    }

    /// The form of "Batch report": which part or batch.
    pub(super) fn batch_report_form(&mut self) -> Result<ActionForm, String> {
        let samples = self.measured_samples();
        let Some(latest) = samples.first().cloned() else {
            return Err("No value says which part or batch it was measured on yet".to_owned());
        };
        Ok(form(
            "Measurement report of a part or batch",
            "report",
            vec![
                fixed("batch"),
                field(
                    "Part / batch",
                    FieldArg::Positional,
                    FieldKind::Choice(
                        samples
                            .into_iter()
                            .map(|sample| (sample.clone(), sample))
                            .collect(),
                    ),
                    &latest,
                    true,
                ),
                recipient_field("owner"),
            ],
        ))
    }
}
