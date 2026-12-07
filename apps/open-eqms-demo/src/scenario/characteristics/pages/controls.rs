//! Prevention and Detection Controls pages after the owner's Open FMEA HTML application.
//! A prevention control is the prevention text of a failure cause; a detection control is a
//! Control Plan control a cause names. Each page compares the rating the control acts on
//! (occurrence or detection) with its first value from the history library.

use super::elements::{highest_priority, priority_cell, Trend};
use super::*;

impl DemoApp {
    /// Current and first value of one rating summed over lines.
    fn rating_trend(&self, lines: &[&RiskLine], name: &str) -> Trend {
        let current = |line: &&RiskLine| match name {
            "occurrence" => u32::from(line.occurrence),
            _ => u32::from(line.detection),
        };
        let first = lines
            .iter()
            .map(|line| {
                self.first_rating(&line.cause.id, name)
                    .map(u32::from)
                    .unwrap_or_else(|| current(line))
            })
            .sum();
        Trend::of(first, lines.iter().map(current).sum())
    }

    /// Prevention controls with the causes they prevent and their occurrence, as in the Open
    /// FMEA HTML Prevention Controls page. A control is its text; `select` names one of its
    /// causes.
    pub fn page_prevention_controls(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let lines = self.risk_lines()?;
        let mut controls = BTreeMap::<String, Vec<&RiskLine>>::new();
        for line in &lines {
            if let Some(prevention) = line.cause.text("prevention") {
                controls.entry(prevention).or_default().push(line);
            }
        }
        let ids = |list: &[&RiskLine], of: &dyn Fn(&RiskLine) -> String| {
            list.iter()
                .map(|line| of(line))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>()
                .join(", ")
        };

        let (mut lowered, mut still_high) = (0, Vec::new());
        let mut table_rows = Vec::new();
        for (prevention, list) in &controls {
            let highest = list.iter().map(|line| line.occurrence).max().unwrap_or(0);
            let trend = self.rating_trend(list, "occurrence");
            if trend == Trend::Improved {
                lowered += 1;
            }
            if highest >= 7 {
                still_high.push(format!(
                    "{prevention}: {}",
                    list.iter()
                        .filter(|line| line.occurrence >= 7)
                        .map(|line| format!("{} O{}", line.cause.id, line.occurrence))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            let open = list
                .iter()
                .any(|line| field(Some(&line.cause), "status") != "closed");
            table_rows.push(TableRow {
                id: list[0].cause.id.clone(),
                cells: vec![
                    Cell::text(prevention.clone()),
                    Cell::text(ids(list, &|line| line.cause.id.clone())),
                    Cell::text(ids(list, &|line| field(Some(&line.cause), "cause_type"))),
                    Cell::text(ids(list, &|line| field(Some(&line.cause), "failure_mode"))),
                    Cell::text(highest.to_string()),
                    trend.cell(),
                    priority_cell(highest_priority(list.iter().copied())),
                    Cell::pill(if open { "open" } else { "closed" }),
                ],
            });
        }
        let without = lines
            .iter()
            .filter(|line| line.cause.text("prevention").is_none())
            .count();

        let selected = match select {
            Some(id) => Some(
                controls
                    .iter()
                    .find(|(_, list)| list.iter().any(|line| line.cause.id == id))
                    .ok_or_else(|| {
                        format!("{id} is not a failure cause with a prevention control")
                    })?,
            ),
            None => controls.iter().next(),
        };
        let detail = selected.map(|(prevention, list)| {
            let mut fields = vec![("Prevention".to_owned(), Cell::text(prevention.clone()))];
            for line in list {
                let first = self
                    .first_rating(&line.cause.id, "occurrence")
                    .filter(|first| *first != line.occurrence)
                    .map(|first| format!(", first O{first}"))
                    .unwrap_or_default();
                fields.push((
                    format!("Cause {}", line.cause.id),
                    Cell::text(format!(
                        "{} [{}] -> {} {}: O{}{first}, AP {}, {}",
                        field(Some(&line.cause), "cause"),
                        field(Some(&line.cause), "cause_type"),
                        field(Some(&line.cause), "failure_mode"),
                        field(line.mode.as_ref(), "mode"),
                        line.occurrence,
                        line.priority(),
                        field(Some(&line.cause), "status")
                    )),
                ));
            }
            DetailPanel {
                title: format!("Selected prevention control: {prevention}"),
                fields,
            }
        });

        Ok(Page {
            charts: Vec::new(),
            id: "prevention".to_owned(),
            title: "Prevention Controls".to_owned(),
            description:
                "What keeps each failure cause from happening, and the occurrence it leaves."
                    .to_owned(),
            actions: vec![
                PageAction {
                    label: "New cause".to_owned(),
                    command: "add-failure-cause".to_owned(),
                },
                PageAction {
                    label: "Re-rate occurrence".to_owned(),
                    command: "rate-failure-cause".to_owned(),
                },
            ],
            kpis: vec![
                kpi(
                    "Prevention controls",
                    controls.len(),
                    "distinct",
                    Tone::Blue,
                ),
                kpi(
                    "Causes covered",
                    lines.len() - without,
                    "with a prevention control",
                    Tone::Green,
                ),
                kpi(
                    "Causes without",
                    without,
                    "no prevention control",
                    Tone::Red,
                ),
                kpi(
                    "Occurrence lowered",
                    lowered,
                    "since first rated",
                    Tone::Green,
                ),
                kpi(
                    "Occurrence 7+",
                    still_high.len(),
                    "still high",
                    Tone::Orange,
                ),
            ],
            tables: vec![Table {
                title: "Prevention controls".to_owned(),
                columns: [
                    "Prevention",
                    "Causes",
                    "Cause type",
                    "Failure modes",
                    "Highest O",
                    "O trend",
                    "AP",
                    "Status",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: if still_high.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "prevention controls whose causes still have occurrence 7 or more"
                        .to_owned(),
                    items: still_high,
                }]
            },
        })
    }

    /// Control Plan controls that detect failure causes, with their gauge and the detection
    /// they give, as in the Open FMEA HTML Detection Controls page.
    pub fn page_detection_controls(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let lines = self.risk_lines()?;
        let controls = rows(&self.query_quality(CONTROL_TYPE, None, None)?);
        let places = self.places()?;
        let detects = |control: &Row| {
            lines
                .iter()
                .filter(|line| field(Some(&line.cause), "detection_control") == control.id)
                .collect::<Vec<_>>()
        };

        let mut gauge_findings = Vec::new();
        let mut lowered = 0;
        let mut table_rows = Vec::new();
        let mut unused_rows = Vec::new();
        for control in &controls {
            let list = detects(control);
            let place = places.of(&field(Some(control), "assignment"));
            if list.is_empty() {
                unused_rows.push(TableRow {
                    id: control.id.clone(),
                    cells: vec![
                        Cell::Link(control.id.clone()),
                        Cell::text(field(Some(control), "technique")),
                        Cell::text(field(Some(control), "method")),
                        Cell::text(place),
                    ],
                });
                continue;
            }
            let gauge = match self.control_gauge(control) {
                None => Cell::text(""),
                Some((gauge, None)) => Cell::text(format!("{gauge} (not readable)")),
                Some((gauge, Some(asset))) => {
                    let status = field(Some(&asset), "status");
                    if status != "in_service" {
                        gauge_findings.push(format!(
                            "{} uses {gauge} {} ({status})",
                            control.id,
                            field(Some(&asset), "identity_label")
                        ));
                    }
                    Cell::Pill(
                        format!("{gauge} {}", status.replace('_', " ")),
                        if status == "in_service" {
                            Tone::Green
                        } else {
                            Tone::Red
                        },
                    )
                }
            };
            let trend = self.rating_trend(&list, "detection");
            if trend == Trend::Improved {
                lowered += 1;
            }
            table_rows.push(TableRow {
                id: control.id.clone(),
                cells: vec![
                    Cell::Link(control.id.clone()),
                    Cell::text(field(Some(control), "technique")),
                    Cell::text(field(Some(control), "method")),
                    Cell::text(place),
                    gauge,
                    Cell::text(
                        list.iter()
                            .map(|line| line.cause.id.clone())
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                    Cell::text(
                        list.iter()
                            .map(|line| line.detection)
                            .min()
                            .unwrap_or(0)
                            .to_string(),
                    ),
                    trend.cell(),
                    priority_cell(highest_priority(list.iter().copied())),
                ],
            });
        }
        let used = table_rows.len();
        let without = lines
            .iter()
            .filter(|line| line.cause.text("detection_control").is_none())
            .count();

        let selected = match select {
            Some(id) => Some(
                controls
                    .iter()
                    .find(|control| control.id == id)
                    .ok_or_else(|| format!("{id} is not a Control Plan control"))?,
            ),
            None => controls.iter().find(|control| !detects(control).is_empty()),
        };
        let detail = selected.map(|control| {
            let mut fields = vec![
                (
                    "Control".to_owned(),
                    Cell::text(format!(
                        "{} ({}, sample {}, {})",
                        field(Some(control), "technique"),
                        field(Some(control), "method"),
                        field(Some(control), "sample_size"),
                        field(Some(control), "frequency")
                    )),
                ),
                (
                    "Characteristic".to_owned(),
                    Cell::text(places.of(&field(Some(control), "assignment"))),
                ),
                (
                    "Reaction".to_owned(),
                    Cell::text(field(Some(control), "reaction")),
                ),
            ];
            if let Some((gauge, asset)) = self.control_gauge(control) {
                fields.push((
                    "Gauge".to_owned(),
                    Cell::text(match asset {
                        Some(asset) => format!(
                            "{gauge} {} ({}, calibration due {})",
                            field(Some(&asset), "identity_label"),
                            field(Some(&asset), "status"),
                            asset
                                .text("next_calibration_due")
                                .unwrap_or_else(|| "not set".to_owned())
                        ),
                        None => format!("{gauge} (not readable)"),
                    }),
                ));
            }
            let list = detects(control);
            if list.is_empty() {
                fields.push(("Detects".to_owned(), Cell::text("no PFMEA cause")));
            }
            for line in list {
                let first = self
                    .first_rating(&line.cause.id, "detection")
                    .filter(|first| *first != line.detection)
                    .map(|first| format!(", first D{first}"))
                    .unwrap_or_default();
                fields.push((
                    format!("Detects {}", line.cause.id),
                    Cell::text(format!(
                        "{} ({} {}): D{}{first}, AP {}",
                        field(Some(&line.cause), "cause"),
                        field(Some(&line.cause), "failure_mode"),
                        field(line.mode.as_ref(), "mode"),
                        line.detection,
                        line.priority()
                    )),
                ));
            }
            DetailPanel {
                title: format!("Selected control {}", control.id),
                fields,
            }
        });

        Ok(Page {
charts: Vec::new(),
            id: "detection".to_owned(),
            title: "Detection Controls".to_owned(),
            description: "Control Plan controls that find failure causes before the part leaves, and the detection they give.".to_owned(),
            actions: vec![
                PageAction {
                    label: "New control".to_owned(),
                    command: "add-control".to_owned(),
                },
                PageAction {
                    label: "Link to cause".to_owned(),
                    command: "rate-failure-cause --detection-control=<control-id>".to_owned(),
                },
                PageAction {
                    label: "Name the gauge".to_owned(),
                    command: "set-control-gauge".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Detection controls", used, "detect a cause", Tone::Blue),
                kpi(
                    "Not used",
                    unused_rows.len(),
                    "Control Plan controls detecting no cause",
                    Tone::Blue,
                ),
                kpi("Causes without", without, "no detection control", Tone::Red),
                kpi("Detection improved", lowered, "since first rated", Tone::Green),
                kpi(
                    "Gauge not in service",
                    gauge_findings.len(),
                    "detection controls",
                    Tone::Red,
                ),
            ],
            tables: vec![
                Table {
                    title: "Detection controls".to_owned(),
                    columns: [
                        "ID",
                        "Technique",
                        "Method",
                        "Characteristic",
                        "Gauge",
                        "Detects",
                        "Best D",
                        "D trend",
                        "AP",
                    ]
                    .map(str::to_owned)
                    .to_vec(),
                    rows: table_rows,
                },
                Table {
                    title: "Control Plan controls not used for detection".to_owned(),
                    columns: ["ID", "Technique", "Method", "Characteristic"]
                        .map(str::to_owned)
                        .to_vec(),
                    rows: unused_rows,
                },
            ],
            detail,
            findings: if gauge_findings.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "detection controls use a gauge that is not in service".to_owned(),
                    items: gauge_findings,
                }]
            },
        })
    }
}
