//! Problem solving pages after the owner's Open FMEA HTML application: 5 Why and Ishikawa
//! (6M). Both read the analysis entries of the 8D reports, so an entry added to an 8D shows on
//! the 8D page, the 5 Why page and the Ishikawa page alike.

use super::elements::priority_cell;
use super::*;
use crate::eight_d_model::ANALYSIS_KINDS;

/// The six Ishikawa categories, in the order of the analysis kinds.
fn six_m() -> impl Iterator<Item = &'static str> {
    ANALYSIS_KINDS.into_iter().filter(|kind| *kind != "why")
}

fn title_case(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn label_of(report: &Row) -> String {
    format!("{} {}", report.id, field(Some(report), "title"))
}

/// The 8D reports and their analysis entries, each report's entries in their order.
struct Analyses {
    reports: Vec<Row>,
    entries: BTreeMap<String, Vec<Row>>,
}

impl Analyses {
    fn of(&self, report: &Row, kind: &str) -> Vec<&Row> {
        self.entries
            .get(&report.id)
            .map(|entries| {
                entries
                    .iter()
                    .filter(|entry| field(Some(entry), "kind") == kind)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn select(&self, select: Option<&str>) -> Result<Option<&Row>, String> {
        match select {
            Some(id) => self
                .reports
                .iter()
                .find(|report| report.id == id)
                .map(Some)
                .ok_or_else(|| format!("{id} is not an 8D report")),
            None => Ok(self.reports.first()),
        }
    }
}

impl DemoApp {
    fn analyses(&self) -> Result<Analyses, String> {
        let mut entries = grouped(
            rows(&self.query_quality(ANALYSIS_ENTRY_TYPE, None, None)?),
            "eight_d",
        );
        for list in entries.values_mut() {
            list.sort_by_key(|entry| entry.number("order").unwrap_or(0.0) as u64);
        }
        Ok(Analyses {
            reports: rows(&self.query_quality(EIGHT_D_TYPE, None, None)?),
            entries,
        })
    }

    /// The 5 Why chain of every 8D report, ending in the PFMEA cause named as root cause.
    pub fn page_five_why(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let analyses = self.analyses()?;
        let lines = self
            .risk_lines()?
            .into_iter()
            .map(|line| (line.cause.id.clone(), line))
            .collect::<BTreeMap<_, _>>();
        let modes = by_id(rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?));
        let actions = grouped(rows(&self.query_quality(ACTION_TYPE, None, None)?), "cause");

        let (mut with_why, mut named, mut still_high, mut checked) = (0, 0, 0, 0);
        let (mut without_why, mut without_root) = (Vec::new(), Vec::new());
        let (mut unchecked, mut dead_end) = (Vec::new(), Vec::new());
        let mut table_rows = Vec::new();
        for report in &analyses.reports {
            let whys = analyses.of(report, "why");
            let root = report.text("root_cause");
            let line = root.as_ref().and_then(|root| lines.get(root));
            let open = field(Some(report), "status") != "closed";
            let label = format!("{} {}", report.id, field(Some(report), "title"));
            if !whys.is_empty() {
                with_why += 1;
            }
            if root.is_some() {
                named += 1;
            }
            if line.is_some_and(|line| line.priority() == "H") {
                still_high += 1;
            }
            checked += whys
                .iter()
                .filter(|why| why.text("gemba").is_some())
                .count();
            if open && whys.is_empty() {
                without_why.push(label);
            } else if open && root.is_none() {
                without_root.push(label);
            }
            // The last why of an open report: was the place looked at, and was the cause there?
            if open {
                match whys.last().map(|why| why.text("gemba")) {
                    Some(None) => unchecked.push(label_of(report)),
                    Some(Some(result)) if result == "ok" => dead_end.push(label_of(report)),
                    _ => {}
                }
            }
            table_rows.push(TableRow {
                id: report.id.clone(),
                cells: vec![
                    Cell::Link(report.id.clone()),
                    Cell::text(field(Some(report), "title")),
                    Cell::pill(field(Some(report), "status")),
                    Cell::Link(field(Some(report), "failure_mode")),
                    Cell::text(whys.len().to_string()),
                    Cell::text(
                        whys.last()
                            .map(|why| field(Some(why), "text"))
                            .unwrap_or_default(),
                    ),
                    Cell::text(match line {
                        Some(line) => {
                            format!("{} {}", line.cause.id, field(Some(&line.cause), "cause"))
                        }
                        None => root.unwrap_or_default(),
                    }),
                    priority_cell(line.map(RiskLine::priority).unwrap_or_default()),
                ],
            });
        }

        let detail = analyses.select(select)?.map(|report| {
            let mode = modes.get(&field(Some(report), "failure_mode"));
            let mut fields = vec![(
                "Problem".to_owned(),
                Cell::text(format!(
                    "{} ({} {})",
                    field(Some(report), "title"),
                    field(Some(report), "failure_mode"),
                    field(mode, "mode")
                )),
            )];
            let whys = analyses.of(report, "why");
            if whys.is_empty() {
                fields.push(("Why".to_owned(), Cell::text("not asked yet")));
            }
            for why in whys {
                let check = match why.text("gemba").as_deref() {
                    Some("nok") => " [Gemba NOK: the cause is there, ask one why deeper]",
                    Some(_) => " [Gemba OK: not the cause, this branch stops]",
                    None => " [not checked at the Gemba]",
                };
                fields.push((
                    format!("Why {}", field(Some(why), "order")),
                    Cell::text(format!("{}{check}", field(Some(why), "text"))),
                ));
            }
            match report
                .text("root_cause")
                .and_then(|root| lines.get(&root).map(|line| (root, line)))
            {
                Some((root, line)) => {
                    fields.push((
                        "Root cause".to_owned(),
                        Cell::text(format!(
                            "{root} {} [{}]: {}",
                            field(Some(&line.cause), "cause"),
                            field(Some(&line.cause), "cause_type"),
                            self.rating_text(line)
                        )),
                    ));
                    fields.push((
                        "Actions on it".to_owned(),
                        Cell::text(
                            actions
                                .get(&root)
                                .map(|list| {
                                    list.iter()
                                        .map(|action| {
                                            format!(
                                                "{} {} ({})",
                                                action.id,
                                                field(Some(action), "title"),
                                                field(Some(action), "status")
                                            )
                                        })
                                        .collect::<Vec<_>>()
                                        .join("; ")
                                })
                                .unwrap_or_else(|| "none".to_owned()),
                        ),
                    ));
                }
                None => fields.push(("Root cause".to_owned(), Cell::text("not named yet"))),
            }
            DetailPanel {
                title: format!("Selected 8D {}", report.id),
                fields,
            }
        });

        Ok(Page {
            charts: Vec::new(),
            id: "why".to_owned(),
            title: "5 Why".to_owned(),
            description:
                "Each 8D report's chain of whys, down to the PFMEA cause named as its root cause."
                    .to_owned(),
            actions: vec![
                PageAction {
                    label: "Ask why".to_owned(),
                    command: "add-8d-analysis <8d-id> why <text> [--gemba=ok|nok]".to_owned(),
                },
                PageAction {
                    label: "Name root cause".to_owned(),
                    command: "set-8d-root-cause".to_owned(),
                },
                PageAction {
                    label: "8D".to_owned(),
                    command: "page eightd".to_owned(),
                },
            ],
            kpis: vec![
                kpi("8D reports", analyses.reports.len(), "all", Tone::Blue),
                kpi("With 5 Why", with_why, "at least one why", Tone::Green),
                kpi("Checked at Gemba", checked, "whys seen at the place", Tone::Blue),
                kpi("Root cause named", named, "a PFMEA cause", Tone::Green),
                kpi(
                    "Root cause AP H",
                    still_high,
                    "still high priority",
                    Tone::Red,
                ),
            ],
            tables: vec![Table {
                title: "5 Why per 8D report".to_owned(),
                columns: [
                    "ID",
                    "Title",
                    "Status",
                    "Failure mode",
                    "Whys",
                    "Last answer",
                    "Root cause",
                    "AP",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: [
                ("open 8D reports without a 5 Why", without_why),
                (
                    "open 8D reports whose last why was not checked at the Gemba",
                    unchecked,
                ),
                (
                    "open 8D reports whose last why was OK at the Gemba: not the cause, try another branch",
                    dead_end,
                ),
                (
                    "open 8D reports with whys but no root cause named",
                    without_root,
                ),
            ]
            .into_iter()
            .filter(|(_, items)| !items.is_empty())
            .map(|(title, items)| Finding {
                title: title.to_owned(),
                items,
            })
            .collect(),
        })
    }

    /// The Ishikawa (6M) analysis of every 8D report: how many entries in each category, and
    /// the selected report's entries category by category.
    pub fn page_ishikawa(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let analyses = self.analyses()?;
        let mut totals = BTreeMap::<&str, usize>::new();
        let mut without = Vec::new();
        let mut with_any = 0;
        let mut table_rows = Vec::new();
        for report in &analyses.reports {
            let counts = six_m()
                .map(|kind| (kind, analyses.of(report, kind).len()))
                .collect::<Vec<_>>();
            let covered = counts.iter().filter(|(_, count)| *count > 0).count();
            for (kind, count) in &counts {
                *totals.entry(kind).or_default() += count;
            }
            if covered > 0 {
                with_any += 1;
            } else if field(Some(report), "status") != "closed" {
                without.push(format!("{} {}", report.id, field(Some(report), "title")));
            }
            let mut cells = vec![
                Cell::Link(report.id.clone()),
                Cell::text(field(Some(report), "title")),
                Cell::pill(field(Some(report), "status")),
            ];
            cells.extend(counts.iter().map(|(_, count)| match count {
                0 => Cell::text("."),
                count => Cell::text(count.to_string()),
            }));
            cells.push(Cell::text(format!("{covered}/6")));
            table_rows.push(TableRow {
                id: report.id.clone(),
                cells,
            });
        }
        let entry_total = totals.values().sum::<usize>();
        // Ties go to the category listed first.
        let most_named = six_m()
            .map(|kind| (kind, totals.get(kind).copied().unwrap_or(0)))
            .fold(None::<(&str, usize)>, |best, (kind, count)| match best {
                Some((_, top)) if top >= count => best,
                _ if count > 0 => Some((kind, count)),
                _ => best,
            });

        let detail = analyses.select(select)?.map(|report| {
            let mut fields = vec![(
                "Problem".to_owned(),
                Cell::text(format!(
                    "{} ({})",
                    field(Some(report), "title"),
                    field(Some(report), "failure_mode")
                )),
            )];
            for kind in six_m() {
                let entries = analyses.of(report, kind);
                fields.push((
                    title_case(kind),
                    Cell::text(if entries.is_empty() {
                        "none".to_owned()
                    } else {
                        entries
                            .iter()
                            .map(|entry| field(Some(entry), "text"))
                            .collect::<Vec<_>>()
                            .join("; ")
                    }),
                ));
            }
            fields.push((
                "Root cause".to_owned(),
                Cell::text(match report.text("root_cause") {
                    Some(root) => format!(
                        "{root} {}",
                        self.quality_text(FAILURE_CAUSE_TYPE, &root, "cause")
                            .unwrap_or_default()
                    ),
                    None => "not named yet".to_owned(),
                }),
            ));
            DetailPanel {
                title: format!("Selected 8D {} (fishbone)", report.id),
                fields,
            }
        });

        let charts = analyses
            .select(select)?
            .map(|report| {
                let bones = six_m()
                    .map(|kind| {
                        let causes = analyses
                            .of(report, kind)
                            .iter()
                            .map(|entry| field(Some(entry), "text").to_owned())
                            .collect();
                        (title_case(kind), causes)
                    })
                    .collect::<Vec<(String, Vec<String>)>>();
                crate::diagram::fishbone(
                    &format!("Fishbone of 8D {}", report.id),
                    &report.id,
                    &field(Some(report), "title"),
                    &bones,
                )
            })
            .into_iter()
            .collect();

        let mut columns = ["ID", "Title", "Status"].map(str::to_owned).to_vec();
        columns.extend(six_m().map(title_case));
        columns.push("Categories".to_owned());
        Ok(Page {
            charts,
            id: "ishikawa".to_owned(),
            title: "Ishikawa / 6M".to_owned(),
            description: "Possible causes of each 8D problem by category: man, machine, method, material, measurement, environment.".to_owned(),
            actions: vec![
                PageAction {
                    label: "Add entry".to_owned(),
                    command: "add-8d-analysis <8d-id> <man|machine|method|material|measurement|environment> <text>".to_owned(),
                },
                PageAction {
                    label: "8D".to_owned(),
                    command: "page eightd".to_owned(),
                },
            ],
            kpis: vec![
                kpi("8D reports", analyses.reports.len(), "all", Tone::Blue),
                kpi("With 6M", with_any, "at least one entry", Tone::Green),
                kpi("Entries", entry_total, "all categories", Tone::Blue),
                Kpi {
                    label: "Most named".to_owned(),
                    value: most_named
                        .map(|(kind, _)| title_case(kind))
                        .unwrap_or_else(|| "none".to_owned()),
                    foot: most_named
                        .map(|(_, count)| format!("{count} entries"))
                        .unwrap_or_default(),
                    tone: Tone::Orange,
                },
            ],
            tables: vec![Table {
                title: "6M entries per 8D report".to_owned(),
                columns,
                rows: table_rows,
            }],
            detail,
            findings: if without.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "open 8D reports without a 6M entry".to_owned(),
                    items: without,
                }]
            },
        })
    }
}
