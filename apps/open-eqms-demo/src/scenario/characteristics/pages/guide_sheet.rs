//! Page `guides`: the work instructions of each business function and how far each program
//! has come through one (PRS-000 Sections 50.8 and 50.9). A step is done only when its latest
//! attempt passed and names its evidence; earlier attempts stay as the record of the loop.

use super::super::*;
use super::method_sheets::{finding, grouped, text};
use super::operations::table;
use crate::guides_model::{guide, GUIDES};
use crate::view_model::{Cell, Page, TableRow, Tone};

fn progress(all: &[Row], page: &mut Page) {
    let mut steps = Vec::new();
    let mut programs = Vec::new();
    let (mut unproven, mut ahead) = (Vec::new(), Vec::new());
    let runs = grouped(all, |row| {
        (text(row, "name").to_lowercase(), text(row, "guide"))
    });
    for ((_, id), records) in runs {
        let Some(guide) = guide(&id) else {
            continue;
        };
        let program = text(records[0], "name");
        let (mut done, mut repeated) = (0, 0);
        let mut open_before: Option<usize> = None;
        for (at, step) in guide.steps.iter().enumerate() {
            let number = at + 1;
            let attempts: Vec<&&Row> = records
                .iter()
                .filter(|row| row.number("step") == Some(number as f64))
                .collect();
            repeated += attempts.len().saturating_sub(1);
            let latest = attempts.last();
            let evidence = latest.map_or_else(String::new, |row| text(row, "evidence"));
            let verdict = latest.map(|row| text(row, "verdict"));
            let (state, tone) = match verdict.as_deref() {
                None => ("not started", Tone::Blue),
                Some("passed") if evidence.is_empty() => ("no evidence", Tone::Orange),
                Some("passed") => ("done", Tone::Green),
                Some("failed") => ("failed", Tone::Red),
                Some(_) => ("open", Tone::Orange),
            };
            let called = format!("{program}, {}: step {number} {}", guide.title, step.title);
            if state == "done" {
                done += 1;
                if let Some(earlier) = open_before {
                    ahead.push(format!("{called}, while step {earlier} is not done"));
                }
            } else {
                open_before.get_or_insert(number);
                if state == "no evidence" {
                    unproven.push(called);
                }
            }
            steps.push(TableRow {
                id: latest.map_or_else(String::new, |row| row.id.clone()),
                cells: vec![
                    Cell::text(program.clone()),
                    Cell::text(guide.title),
                    Cell::text(number.to_string()),
                    Cell::text(step.title),
                    Cell::text(attempts.len().to_string()),
                    Cell::Pill(state.to_owned(), tone),
                    Cell::text(evidence),
                ],
            });
        }
        let complete = done == guide.steps.len();
        programs.push(TableRow {
            id: records[0].id.clone(),
            cells: vec![
                Cell::Link(records[0].id.clone()),
                Cell::text(program),
                Cell::text(guide.title),
                Cell::text(format!("{done} of {}", guide.steps.len())),
                Cell::text(repeated.to_string()),
                Cell::Pill(
                    if complete { "complete" } else { "not complete" }.to_owned(),
                    if complete { Tone::Green } else { Tone::Orange },
                ),
            ],
        });
    }
    if programs.is_empty() {
        return;
    }
    page.tables.push(table(
        "How far each program has come",
        &[
            "ID",
            "Program",
            "Work instruction",
            "Steps done",
            "Repeated attempts",
            "State",
        ],
        programs,
    ));
    page.tables.push(table(
        "Step by step",
        &[
            "Program",
            "Work instruction",
            "Step",
            "What is done",
            "Attempts",
            "State",
            "Evidence",
        ],
        steps,
    ));
    finding(page, "steps passed with no evidence named", unproven);
    finding(page, "steps done ahead of an earlier one", ahead);
}

fn catalogue(page: &mut Page) {
    let rows = GUIDES
        .iter()
        .flat_map(|guide| {
            guide
                .steps
                .iter()
                .enumerate()
                .map(move |(at, step)| TableRow {
                    id: String::new(),
                    cells: vec![
                        Cell::text(guide.title),
                        Cell::text((at + 1).to_string()),
                        Cell::text(step.title),
                        Cell::text(step.evidence),
                        Cell::text(step.done_when),
                    ],
                })
        })
        .collect();
    page.tables.push(table(
        "The work instructions",
        &[
            "Work instruction",
            "Step",
            "What is done",
            "Evidence expected",
            "Done when",
        ],
        rows,
    ));
}

/// Adds the progress of each program and the instructions themselves; false for any other
/// register.
pub(super) fn add(slug: &str, all: &[Row], page: &mut Page) -> bool {
    if slug != "guide-step" {
        return false;
    }
    progress(all, page);
    catalogue(page);
    true
}
