//! Kanban loops, the criticality of equipment and the decisions of reliability-centred
//! maintenance (PRS-000 Sections 43.3 and 43.4). Worked out from the records every time.

use super::super::*;
use super::method_sheets::{finding, text};
use super::operations::table;
use crate::method_sheets_model::{criticality, kanban_cards, rcm_task, Failure};
use crate::view_model::{Cell, Page, TableRow, Tone};

fn kanban_sheet(all: &[Row], page: &mut Page) {
    let (mut fewer, mut more) = (Vec::new(), Vec::new());
    let rows: Vec<TableRow> = all
        .iter()
        .filter_map(|row| {
            let (demand, days) = (row.number("demand")?, row.number("lead")?);
            let needed = kanban_cards(
                demand,
                days,
                row.number("container")?,
                row.number("safety").unwrap_or(0.0),
            )?;
            let used = row.number("cards");
            let name = text(row, "name");
            if let Some(used) = used {
                let said = format!("{} {name}: {used} cards, {needed} needed", row.id);
                if used < needed as f64 {
                    fewer.push(said);
                } else if used > needed as f64 {
                    more.push(said);
                }
            }
            Some(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(name),
                    Cell::text(needed.to_string()),
                    Cell::text(used.map_or_else(String::new, |used| used.to_string())),
                    Cell::text(format!("{:.0}", demand * days)),
                ],
            })
        })
        .collect();
    if rows.is_empty() {
        return;
    }
    page.tables.push(table(
        "Cards of each loop",
        &[
            "ID",
            "Item",
            "Cards needed",
            "Cards in use",
            "Pieces under way (Little)",
        ],
        rows,
    ));
    finding(page, "loops with fewer cards than needed", fewer);
    finding(page, "loops with more cards than needed", more);
    finding(
        page,
        "How the cards are counted",
        vec![
            "Cards = demand per day x replenishment days x (1 + safety) / pieces per container, rounded up.".to_owned(),
            "Pieces under way by Little's law = demand per day x replenishment days; it is also the limit a CONWIP line would start from.".to_owned(),
        ],
    );
}

fn said_yes(row: &Row, name: &str) -> bool {
    text(row, name) == "yes"
}

/// A level as said; what is not answered counts as high.
fn level(row: &Row, name: &str) -> String {
    let said = text(row, name);
    if said.is_empty() {
        "high".to_owned()
    } else {
        said
    }
}

fn rcm_sheet(all: &[Row], page: &mut Page) {
    let (mut redesign, mut no_task) = (Vec::new(), Vec::new());
    let rows: Vec<TableRow> = all
        .iter()
        .map(|row| {
            let consequence = text(row, "consequence");
            let proposed = rcm_task(Failure {
                hidden: said_yes(row, "hidden"),
                safety: consequence.is_empty() || consequence == "safety_environment",
                monitorable: said_yes(row, "monitorable"),
                age_related: said_yes(row, "age_related"),
                findable: said_yes(row, "findable"),
            });
            let chosen = text(row, "task");
            let name = format!(
                "{} {}: {}",
                row.id,
                text(row, "equipment"),
                text(row, "name")
            );
            if proposed == "redesign needed" {
                redesign.push(name);
            } else if proposed != "run to failure" && chosen.is_empty() {
                no_task.push(name);
            }
            TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(text(row, "equipment")),
                    Cell::text(text(row, "name")),
                    Cell::text(proposed),
                    Cell::text(chosen),
                    Cell::text(text(row, "interval")),
                ],
            }
        })
        .collect();
    if rows.is_empty() {
        return;
    }
    page.tables.push(table(
        "What the answers propose",
        &[
            "ID",
            "Equipment",
            "Failure mode",
            "Proposed",
            "Task chosen",
            "Interval",
        ],
        rows,
    ));
    finding(
        page,
        "failures that can hurt and have no task that prevents them",
        redesign,
    );
    finding(page, "proposed tasks with no task written", no_task);
    finding(
        page,
        "How the proposal is made",
        vec![
            "In this order: watch the condition; restore or replace by age; test for a hidden failure; redesign when it can hurt; otherwise run to failure.".to_owned(),
            "A simplified decision order, not a check against SAE JA1011; a person decides the task.".to_owned(),
        ],
    );
}

/// Adds what the records of a flow or maintenance register say; false for any other.
pub(super) fn add(slug: &str, all: &[Row], page: &mut Page) -> bool {
    match slug {
        "kanban-loop" => kanban_sheet(all, page),
        "rcm-item" => rcm_sheet(all, page),
        _ => return false,
    }
    true
}

impl DemoApp {
    /// The class of each piece of equipment, and the most critical ones with no failure
    /// analysed.
    pub(super) fn criticality_classes(
        &mut self,
        all: &[Row],
        page: &mut Page,
    ) -> Result<(), String> {
        if all.is_empty() {
            return Ok(());
        }
        let analysed: Vec<String> = rows(&self.query_quality("registry.rcm_item", None, None)?)
            .iter()
            .map(|row| text(row, "equipment").to_lowercase())
            .collect();
        let mut classed: Vec<(char, &Row)> = all
            .iter()
            .map(|row| {
                let class = criticality(
                    &level(row, "safety"),
                    &level(row, "quality"),
                    &level(row, "delivery"),
                    said_yes(row, "backup"),
                );
                (class, row)
            })
            .collect();
        classed.sort_by_key(|(class, _)| *class);
        let unanalysed = classed
            .iter()
            .filter(|(class, row)| {
                *class == 'A' && !analysed.contains(&text(row, "name").to_lowercase())
            })
            .map(|(_, row)| format!("{} {}", row.id, text(row, "name")))
            .collect();
        page.tables.push(table(
            "Class of each piece of equipment",
            &[
                "ID",
                "Equipment",
                "Class",
                "Safety",
                "Quality",
                "Delivery",
                "Backup",
            ],
            classed
                .iter()
                .map(|(class, row)| TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::Link(row.id.clone()),
                        Cell::text(text(row, "name")),
                        Cell::Pill(
                            class.to_string(),
                            match class {
                                'A' => Tone::Red,
                                'B' => Tone::Orange,
                                _ => Tone::Green,
                            },
                        ),
                        Cell::text(level(row, "safety")),
                        Cell::text(level(row, "quality")),
                        Cell::text(level(row, "delivery")),
                        Cell::text(if said_yes(row, "backup") { "yes" } else { "no" }),
                    ],
                })
                .collect(),
        ));
        finding(
            page,
            "class A equipment with no failure analysed on the RCM page",
            unanalysed,
        );
        finding(
            page,
            "How the class is given",
            vec![
                "The rule of this program: A when safety is high, or quality or delivery is high and nothing can take over; C when all three are low; B otherwise. What is not answered counts as high.".to_owned(),
            ],
        );
        Ok(())
    }
}
