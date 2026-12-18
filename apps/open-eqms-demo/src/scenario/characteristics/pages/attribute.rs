//! The attribute agreement studies on the MSA page: go / not-go inspection judged against what
//! the parts really are. Worked out when the page is shown; nothing derived is stored.

use super::super::*;
use super::{field, rows};
use crate::attribute_model::{judgements, AttributeStudy, ATTRIBUTE_STUDY_TYPE};
use crate::view_model::{Cell, Finding, Kpi, Page, Table, TableRow, Tone};

/// The parts named in a finding, at most this many.
const NAMED: usize = 20;

fn percent(value: f64) -> String {
    format!(
        "{}%",
        crate::spc_model::figure((value * 10.0).round() / 10.0)
    )
}

fn tone(reading: &str) -> Tone {
    match reading {
        "acceptable" => Tone::Green,
        "marginal" => Tone::Orange,
        _ => Tone::Red,
    }
}

fn study_of(row: &Row) -> Result<AttributeStudy, String> {
    let whole = |name: &str| row.number(name).unwrap_or(0.0) as usize;
    AttributeStudy::new(
        whole("appraisers"),
        whole("parts"),
        whole("trials"),
        judgements(&field(Some(row), "reference"))?,
        judgements(&field(Some(row), "values"))?,
    )
}

impl DemoApp {
    /// Adds the table of attribute studies to the MSA page, and what the selected one says.
    /// True when `select` names one of them.
    pub(super) fn show_attribute(
        &mut self,
        page: &mut Page,
        select: Option<&str>,
    ) -> Result<bool, String> {
        let studies = rows(&self.query_quality(ATTRIBUTE_STUDY_TYPE, None, None)?);
        if studies.is_empty() {
            return Ok(false);
        }
        let mut table_rows = Vec::new();
        let mut chosen = None;
        for row in &studies {
            let study = study_of(row)?;
            let found = study.agreement();
            table_rows.push(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(field(Some(row), "title")),
                    Cell::text(format!(
                        "{} x {} x {}",
                        study.appraisers, study.parts, study.trials
                    )),
                    Cell::text(field(Some(row), "date")),
                    Cell::text(percent(found.all_right)),
                    Cell::text(percent(found.misses)),
                    Cell::text(percent(found.false_alarms)),
                    Cell::Pill(found.reading().to_owned(), tone(found.reading())),
                ],
            });
            if select == Some(row.id.as_str()) {
                chosen = Some((row, study, found));
            }
        }
        page.tables.push(Table {
            title: "Attribute studies: OK / not OK against the truth".to_owned(),
            columns: [
                "ID",
                "Study",
                "Appraisers x parts x trials",
                "Date",
                "All right",
                "Misses",
                "False alarms",
                "Reading",
            ]
            .map(str::to_owned)
            .to_vec(),
            rows: table_rows,
        });
        let Some((row, study, found)) = chosen else {
            return Ok(false);
        };

        let kpi = |label: &str, value: String, foot: &str, tone: Tone| Kpi {
            label: label.to_owned(),
            value,
            foot: foot.to_owned(),
            tone,
        };
        let reduced = study.reduced();
        let said = match reduced {
            Some(_) => format!("{}, small study", found.reading()),
            None => found.reading().to_owned(),
        };
        page.kpis = vec![
            kpi(
                "All right",
                percent(found.all_right),
                &said,
                tone(found.reading()),
            ),
            kpi(
                "Misses",
                percent(found.misses),
                "bad parts passed",
                if found.misses <= 2.0 {
                    Tone::Green
                } else {
                    Tone::Red
                },
            ),
            kpi(
                "False alarms",
                percent(found.false_alarms),
                "good parts rejected",
                if found.false_alarms <= 5.0 {
                    Tone::Green
                } else {
                    Tone::Red
                },
            ),
            kpi(
                "Same answer",
                percent(found.between),
                "everyone, every time",
                Tone::Blue,
            ),
        ];
        page.tables.push(Table {
            title: format!("Appraisers in {}", field(Some(row), "title")),
            columns: [
                "Appraiser",
                "Effectiveness",
                "Same each time",
                "Misses",
                "False alarms",
                "Kappa",
                "Reading",
            ]
            .map(str::to_owned)
            .to_vec(),
            rows: found
                .appraisers
                .iter()
                .enumerate()
                .map(|(at, appraiser)| TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::text(format!("Appraiser {}", at + 1)),
                        Cell::text(percent(appraiser.effectiveness)),
                        Cell::text(percent(appraiser.consistency)),
                        Cell::text(percent(appraiser.misses)),
                        Cell::text(percent(appraiser.false_alarms)),
                        Cell::text(
                            appraiser
                                .kappa
                                .map_or("-".to_owned(), |kappa| format!("{kappa:.2}")),
                        ),
                        Cell::Pill(appraiser.reading().to_owned(), tone(appraiser.reading())),
                    ],
                })
                .collect(),
        });

        // Which parts were misjudged, and by whom: that is where to look.
        let mut wrong = Vec::new();
        for (part, truth) in study.reference.iter().enumerate() {
            let by = (0..study.appraisers)
                .filter_map(|appraiser| {
                    let answers = study.answers(appraiser, part);
                    let times = answers.iter().filter(|answer| *answer != truth).count();
                    (times > 0).then(|| {
                        format!("appraiser {} ({times} of {})", appraiser + 1, study.trials)
                    })
                })
                .collect::<Vec<_>>();
            if !by.is_empty() {
                let what = if *truth {
                    "good, rejected"
                } else {
                    "bad, passed"
                };
                wrong.push(format!("part {} ({what}) by {}", part + 1, by.join(", ")));
            }
        }
        if !wrong.is_empty() {
            let more = wrong.len().saturating_sub(NAMED);
            wrong.truncate(NAMED);
            if more > 0 {
                wrong.push(format!("and {more} more parts"));
            }
            page.findings.push(Finding {
                title: "parts judged wrongly".to_owned(),
                items: wrong,
            });
        }
        if let Some(reduced) = reduced {
            page.findings.push(Finding {
                title: "reduced confidence: a small study".to_owned(),
                items: vec![reduced],
            });
        }
        page.findings.push(Finding {
            title: "how it is read".to_owned(),
            items: vec![
                "acceptable: at least 90% effective, at most 2% misses and 5% false alarms; marginal: 80%, 5%, 10% (AIAG MSA 4th edition); the weakest appraiser speaks for the inspection".to_owned(),
            ],
        });
        Ok(true)
    }
}
