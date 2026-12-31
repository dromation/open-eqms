//! Customer Claims: the list of claims with how far each is, and for the claim picked its
//! ten steps, its team and the table of causes. The state of a claim and what is still to be
//! done are worked out from its steps when the page is shown; nothing of it is stored.

use super::super::claim_notices::{decision_text, notice_text};
use super::super::claims::ClaimView;
use super::super::*;
use super::field;
use crate::claims_model::{
    needs_deep_analysis, next_step, pattern_name, progress, CLAIM_PATTERNS, DEEP_ANALYSIS_ABOVE,
    END_STEP, STEPS,
};
use crate::view_model::{
    Cell, Chart, DetailPanel, Finding, Kpi, Page, PageAction, Table, TableRow, Tone,
};

fn kpi(label: &str, value: impl ToString, foot: &str, tone: Tone) -> Kpi {
    Kpi {
        label: label.to_owned(),
        value: value.to_string(),
        foot: foot.to_owned(),
        tone,
    }
}

fn action(label: &str, command: &str) -> PageAction {
    PageAction {
        label: label.to_owned(),
        command: command.to_owned(),
    }
}

fn table(title: &str, columns: &[&str], rows: Vec<TableRow>) -> Table {
    Table {
        title: title.to_owned(),
        columns: columns.iter().map(|&column| column.to_owned()).collect(),
        rows,
    }
}

fn state_cell(state: &str) -> Cell {
    Cell::Pill(
        state.to_owned(),
        match state {
            "closed" => Tone::Green,
            "in progress" => Tone::Orange,
            _ => Tone::Blue,
        },
    )
}

fn status_cell(status: &str) -> Cell {
    Cell::Pill(
        status.replace('_', " "),
        match status {
            "done" => Tone::Green,
            "in_progress" => Tone::Orange,
            _ => Tone::Blue,
        },
    )
}

/// A bar of `|`, one per finished step, and how many of how many.
fn bar(done: usize, all: usize) -> String {
    format!("{:<10} {done} of {all}", "|".repeat(done.min(10)))
}

fn or_dash(text: String) -> String {
    if text.is_empty() {
        "-".to_owned()
    } else {
        text
    }
}

impl ClaimView {
    fn status_refs(statuses: &[String]) -> Vec<&str> {
        statuses.iter().map(String::as_str).collect()
    }

    /// (finished, all) steps.
    pub(in crate::scenario::characteristics) fn progress(&self) -> (usize, usize) {
        progress(&Self::status_refs(&self.statuses()))
    }

    /// The step to do next, in words.
    fn now(&self) -> String {
        let statuses = self.statuses();
        match next_step(&Self::status_refs(&statuses)) {
            Some(step) => format!("{} {}", step.id, step.short),
            None => "-".to_owned(),
        }
    }
}

/// The Failure Accumulation Chart: how many claims have come in by the end of each month, from
/// the first to the last. A line that keeps climbing says the failures go on; a flat one that
/// they stopped.
pub(super) fn accumulation(claims: &[ClaimView]) -> Option<Chart> {
    let mut months = claims
        .iter()
        .filter_map(|view| {
            let received = view.claim.text("received")?;
            let (year, month, _) = crate::calendar::parts(&received)?;
            Some((year, month))
        })
        .collect::<Vec<_>>();
    months.sort_unstable();
    let (first, last) = (*months.first()?, *months.last()?);
    let (mut points, mut labels) = (Vec::new(), Vec::new());
    let mut at = first;
    let mut in_month = Vec::new();
    while at <= last {
        in_month.push(months.iter().filter(|month| **month == at).count());
        points.push(months.iter().filter(|month| **month <= at).count() as f64);
        labels.push(format!("{:04}-{:02}", at.0, at.1));
        at = crate::calendar::shift_month(at.0, at.1, 1);
    }
    // Three months ahead at the recent rate, once there are enough months to speak of one.
    let forecast = crate::forecast::accumulating(&in_month, 3).unwrap_or_default();
    for _ in &forecast {
        labels.push(format!("{:04}-{:02}", at.0, at.1));
        at = crate::calendar::shift_month(at.0, at.1, 1);
    }
    Some(Chart {
        forecast,
        graph: None,
        across: Vec::new(),
        title: "Failure accumulation: claims received, month by month".to_owned(),
        points,
        lines: Vec::new(),
        flagged: Vec::new(),
        bars: Vec::new(),
        labels,
    })
}

impl DemoApp {
    pub(super) fn page_claims(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let claims = self.read_claims()?;
        let chosen = match select {
            None => None,
            Some(id) => Some(self.claim_of(id)?.claim.id),
        };
        let chosen = chosen.and_then(|id| claims.iter().find(|view| view.claim.id == id));
        let with = |state: &str| claims.iter().filter(|view| view.state() == state).count();
        // Sorted by the pattern of the defect, in the order of the quality team's table, then
        // by the day received: the claims of one pattern stand together.
        let pattern_rank = |view: &ClaimView| {
            CLAIM_PATTERNS
                .iter()
                .position(|(id, _, _)| *id == view.pattern())
                .unwrap_or(usize::MAX)
        };
        let mut sorted = claims.iter().collect::<Vec<_>>();
        sorted.sort_by_key(|view| {
            (
                pattern_rank(view),
                view.claim.text("received").unwrap_or_default(),
                view.claim.id.clone(),
            )
        });
        let claim_rows = sorted
            .iter()
            .map(|view| {
                let (done, all) = view.progress();
                TableRow {
                    id: view.claim.id.clone(),
                    cells: vec![
                        Cell::Link(view.claim.id.clone()),
                        Cell::text(pattern_name(&view.pattern())),
                        Cell::text(field(Some(&view.claim), "title")),
                        Cell::text(field(Some(&view.claim), "customer")),
                        Cell::text(field(Some(&view.claim), "received")),
                        Cell::text(bar(done, all)),
                        Cell::text(view.now()),
                        state_cell(view.state()),
                    ],
                }
            })
            .collect();
        let mut page = Page {
            id: "claims".to_owned(),
            title: "Customer Claims".to_owned(),
            description: "Claims of customers, each worked through ten steps from the first \
                          check of the information to the 8D report and the lessons learned."
                .to_owned(),
            actions: vec![
                action("8D", "page eightd"),
                action("Before the claim", "page claimtimeline"),
                action("New claim", "add-claim"),
                action("Step status", "set-claim-step"),
                action("Claim cause", "add-claim-cause"),
                action("Add member", "add-claim-member"),
                action("Issue notice", "issue-notice"),
                action("Record decision", "record-decision"),
                action("Close claim", "close-claim"),
                action(crate::registers_model::CORRECT_LABEL, "set-record claim"),
            ],
            kpis: vec![
                kpi("Claims", claims.len(), "received", Tone::Blue),
                kpi(
                    "Open",
                    with("new") + with("in progress"),
                    "not closed yet",
                    if with("new") + with("in progress") > 0 {
                        Tone::Orange
                    } else {
                        Tone::Green
                    },
                ),
                kpi("New", with("new"), "no step started", Tone::Blue),
                kpi(
                    "Closed",
                    with("closed"),
                    "with lessons learned",
                    Tone::Green,
                ),
            ],
            charts: accumulation(&claims).into_iter().collect(),
            tables: vec![table(
                "Claims",
                &[
                    "ID", "Pattern", "Claim", "Customer", "Received", "Progress", "Now", "State",
                ],
                claim_rows,
            )],
            detail: None,
            findings: Vec::new(),
        };
        if chosen.is_none() {
            self.claim_patterns_table(&mut page, &claims);
        }
        if claims.is_empty() {
            page.findings.push(Finding {
                title: "no claim yet: use New claim, or add-claim".to_owned(),
                items: Vec::new(),
            });
        }
        if let Some(view) = chosen {
            self.fill_claim(&mut page, view);
        }
        Ok(page)
    }

    /// How the claims divide over the patterns of the defect: how many, how many still open,
    /// what they are worth. A pattern that comes back three times or more is a finding: the
    /// FMEA and the control plan should have caught it.
    fn claim_patterns_table(&self, page: &mut Page, claims: &[ClaimView]) {
        let mut rows = Vec::new();
        let mut repeating = Vec::new();
        for (id, name, _) in CLAIM_PATTERNS {
            let of = claims
                .iter()
                .filter(|view| view.pattern() == id)
                .collect::<Vec<_>>();
            if of.is_empty() {
                continue;
            }
            let open = of.iter().filter(|view| view.state() != "closed").count();
            let value = of
                .iter()
                .filter_map(|view| view.claim.number("value"))
                .sum::<f64>();
            let share = of.len() * 100 / claims.len().max(1);
            if of.len() >= 3 {
                repeating.push(format!("{name}: {} claims, {open} open", of.len()));
            }
            rows.push(TableRow {
                id: id.to_owned(),
                cells: vec![
                    Cell::text(name),
                    Cell::text(of.len().to_string()),
                    Cell::text(open.to_string()),
                    Cell::text(format!("{value:.0}")),
                    Cell::text(format!(
                        "{:<10} {share} %",
                        "|".repeat((share / 10).clamp(1, 10))
                    )),
                ],
            });
        }
        if rows.is_empty() {
            return;
        }
        page.tables.push(table(
            "Claims by pattern",
            &["Pattern", "Claims", "Open", "Value", "Share"],
            rows,
        ));
        if !repeating.is_empty() {
            page.findings.push(Finding {
                title: "a pattern that comes back: check the FMEA and the control plan for it"
                    .to_owned(),
                items: repeating,
            });
        }
    }

    /// The tables, the detail and the findings about the claim picked.
    fn fill_claim(&self, page: &mut Page, view: &ClaimView) {
        let claim = &view.claim;
        let id = claim.id.as_str();
        let statuses = view.statuses();
        // The steps are what the page is for: the cards give way to them.
        page.kpis.clear();
        // What happened on the line, traced to this claim.
        page.actions.insert(
            1,
            action("Activity graph", &format!("page activity --select={id}")),
        );
        let step_rows = STEPS
            .iter()
            .zip(&statuses)
            .map(|(step, status)| {
                let row = view.step_row(step.id);
                let evidence = row
                    .map(|row| field(Some(row), "evidence"))
                    .unwrap_or_default();
                let note = row.map(|row| field(Some(row), "note")).unwrap_or_default();
                let proof = match (evidence.is_empty(), note.is_empty()) {
                    (false, false) => format!("{evidence} ({note})"),
                    (false, true) => evidence,
                    (true, false) => note,
                    (true, true) => "-".to_owned(),
                };
                TableRow {
                    id: row.map_or_else(|| step.id.to_owned(), |row| row.id.clone()),
                    cells: vec![
                        Cell::text(format!("{} {}", step.id, step.short)),
                        status_cell(status),
                        Cell::text(or_dash(
                            row.map(|row| field(Some(row), "responsible"))
                                .unwrap_or_default(),
                        )),
                        Cell::text(or_dash(
                            row.map(|row| field(Some(row), "due")).unwrap_or_default(),
                        )),
                        Cell::text(proof),
                    ],
                }
            })
            .collect();
        page.tables.push(table(
            &format!("Steps of {id}"),
            &["Step", "Status", "Responsible", "Due", "Evidence"],
            step_rows,
        ));
        let mut causes = view.causes.iter().collect::<Vec<_>>();
        causes.sort_by(|a, b| {
            let focus = |row: &Row| row.text("focus").as_deref() == Some("yes");
            focus(b)
                .cmp(&focus(a))
                .then_with(|| {
                    b.number("severity")
                        .partial_cmp(&a.number("severity"))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| crate::ids::in_order(&a.id, &b.id))
        });
        page.tables.push(table(
            &format!("Causes of {id}"),
            &[
                "ID",
                "Failure",
                "Cause",
                "5M+E",
                "Severity",
                "Focus",
                "Action",
                "Responsible",
                "Due",
            ],
            causes
                .iter()
                .map(|cause| TableRow {
                    id: cause.id.clone(),
                    cells: vec![
                        Cell::Link(cause.id.clone()),
                        Cell::text(field(Some(cause), "failure")),
                        Cell::text(field(Some(cause), "cause")),
                        Cell::text(field(Some(cause), "category")),
                        Cell::text(format!("{:.0}", cause.number("severity").unwrap_or(0.0))),
                        if cause.text("focus").as_deref() == Some("yes") {
                            Cell::Pill("focus".to_owned(), Tone::Red)
                        } else {
                            Cell::text("-")
                        },
                        Cell::text(field(Some(cause), "action")),
                        Cell::text(or_dash(field(Some(cause), "responsible"))),
                        Cell::text(or_dash(field(Some(cause), "due"))),
                    ],
                })
                .collect(),
        ));

        // The notices of poor quality and the decisions of the claims team, in their words.
        if !view.notices.is_empty() {
            page.tables.push(table(
                &format!("Notices of {id}"),
                &["ID", "Notice"],
                view.notices
                    .iter()
                    .map(|notice| TableRow {
                        id: notice.id.clone(),
                        cells: vec![
                            Cell::Link(notice.id.clone()),
                            Cell::text(notice_text(notice, claim)),
                        ],
                    })
                    .collect(),
            ));
        }
        if !view.decisions.is_empty() {
            let order = view.order_of(self);
            page.tables.push(table(
                &format!("Decisions of {id}"),
                &["ID", "Date", "Decision"],
                view.decisions
                    .iter()
                    .map(|decision| TableRow {
                        id: decision.id.clone(),
                        cells: vec![
                            Cell::Link(decision.id.clone()),
                            Cell::text(field(Some(decision), "date")),
                            Cell::text(decision_text(decision, claim, order.as_ref())),
                        ],
                    })
                    .collect(),
            ));
        }

        let value = claim.number("value");
        let mut fields = Vec::new();
        // What the customer reported, in one line: what, how many.
        let mut reported = Vec::new();
        let text = field(Some(claim), "description");
        if !text.is_empty() {
            reported.push(text);
        }
        if let Some(quantity) = claim.number("quantity") {
            reported.push(format!("{quantity:.0} pieces claimed"));
        }
        if !reported.is_empty() {
            fields.push((
                "What was reported".to_owned(),
                Cell::text(reported.join("; ")),
            ));
        }
        let worth = value.map_or_else(String::new, |value| format!(" (claim value {value:.0})"));
        fields.push((
            "Analysis".to_owned(),
            Cell::text(if needs_deep_analysis(value) {
                format!("5 Why and Ishikawa{worth}")
            } else {
                format!("5 Why{worth}")
            }),
        ));
        if !view.members.is_empty() {
            let team = view
                .members
                .iter()
                .map(|member| {
                    let role = field(Some(member), "role");
                    let department = field(Some(member), "department");
                    if department.is_empty() {
                        format!("{} ({role})", field(Some(member), "name"))
                    } else {
                        format!("{} ({role}, {department})", field(Some(member), "name"))
                    }
                })
                .collect::<Vec<_>>()
                .join("; ");
            fields.push(("Team".to_owned(), Cell::text(team)));
        }
        let lessons = field(Some(claim), "lessons");
        if !lessons.is_empty() {
            fields.push(("Lessons learned".to_owned(), Cell::text(lessons)));
        }
        page.detail = Some(DetailPanel {
            title: format!("{id} {}", field(Some(claim), "title")),
            fields,
        });

        let refs = ClaimView::status_refs(&statuses);
        if let Some(step) = next_step(&refs).filter(|_| view.state() != "closed") {
            let how = if step.id == END_STEP {
                "close the claim with the lessons learned: close-claim".to_owned()
            } else {
                format!("{}: {}", step.name, step.hint)
            };
            page.findings.push(Finding {
                title: format!("next: step {} {}", step.id, step.short),
                items: vec![how],
            });
        }
        let analysis_open = statuses
            .get(6)
            .is_some_and(|status| status != "done" && status != "skipped");
        if needs_deep_analysis(value) && analysis_open && view.state() != "closed" {
            page.findings.push(Finding {
                title: "a large claim: the root cause needs the Ishikawa as well as the 5 Why"
                    .to_owned(),
                items: vec![format!("the claim value is above {DEEP_ANALYSIS_ABOVE:.0}")],
            });
        }
        let started = statuses.iter().skip(6).any(|status| status != "open");
        if started && view.causes.is_empty() && view.state() != "closed" {
            page.findings.push(Finding {
                title: "the analysis has begun but no cause is recorded".to_owned(),
                items: vec!["use Claim cause to add the first one".to_owned()],
            });
        }
        let nobody = STEPS
            .iter()
            .zip(&statuses)
            .filter(|(step, status)| {
                status.as_str() == "in_progress"
                    && view
                        .step_row(step.id)
                        .is_none_or(|row| row.text("responsible").is_none())
            })
            .map(|(step, _)| format!("{} {}", step.id, step.short))
            .collect::<Vec<_>>();
        if !nobody.is_empty() {
            page.findings.push(Finding {
                title: "steps in progress that no one is responsible for".to_owned(),
                items: nobody,
            });
        }
    }
}
