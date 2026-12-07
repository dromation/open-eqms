//! The other ways of looking at the lines of a DFMEA or PFMEA, as the Open FMEA HTML
//! application offers them: structure tree, ranking by risk and action tracker. They show
//! the records the table shows; nothing is stored for a view.

use super::super::*;
use crate::view_model::{Cell, PageAction, Table, TableRow, Tone};

/// One line of the analysis with everything a view shows of it.
pub(super) struct FmeaLine {
    pub id: String,
    pub subject_id: String,
    pub place: String,
    pub assignment_id: String,
    pub characteristic: String,
    pub requirement: String,
    pub mode_id: String,
    pub mode: String,
    pub effect: String,
    pub cause: String,
    pub prevention: String,
    pub detection_control: String,
    pub severity: u8,
    pub occurrence: u8,
    pub detection: u8,
    pub rpn: u32,
    pub priority: String,
    pub actions: Vec<Row>,
}

impl FmeaLine {
    /// Whether the record is what the line hangs on.
    pub(super) fn holds(&self, id: &str) -> bool {
        self.subject_id == id || self.assignment_id == id || self.mode_id == id
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FmeaView {
    Table,
    Structure,
    Ranking,
    Actions,
}

impl FmeaView {
    pub const ALL: [FmeaView; 4] = [
        FmeaView::Table,
        FmeaView::Structure,
        FmeaView::Ranking,
        FmeaView::Actions,
    ];

    pub fn title(self) -> &'static str {
        match self {
            FmeaView::Table => "Table",
            FmeaView::Structure => "Structure tree",
            FmeaView::Ranking => "Risk ranking",
            FmeaView::Actions => "Action tracker",
        }
    }

    /// `dfmea`, `dfmea-structure`, `pfmea-ranking` and so on.
    pub fn page_id(self, design: bool) -> String {
        let analysis = if design { "dfmea" } else { "pfmea" };
        match self {
            FmeaView::Table => analysis.to_owned(),
            FmeaView::Structure => format!("{analysis}-structure"),
            FmeaView::Ranking => format!("{analysis}-ranking"),
            FmeaView::Actions => format!("{analysis}-actions"),
        }
    }

    /// Which analysis (`true` for the DFMEA) and view a page id names, if it names one.
    pub fn of(page: &str) -> Option<(bool, FmeaView)> {
        [true, false].into_iter().find_map(|design| {
            Self::ALL
                .into_iter()
                .find(|view| view.page_id(design) == page)
                .map(|view| (design, view))
        })
    }
}

/// The views first, then what can be done with the selected line.
pub(super) fn page_actions(design: bool, view: FmeaView) -> Vec<PageAction> {
    let action = |label: &str, command: String| PageAction {
        label: label.to_owned(),
        command,
    };
    let mut actions = FmeaView::ALL
        .into_iter()
        .filter(|other| *other != view)
        .map(|other| action(other.title(), format!("page {}", other.page_id(design))))
        .collect::<Vec<_>>();
    for (label, command) in [
        ("New risk", "add-failure-mode"),
        ("Add cause", "add-failure-cause"),
        ("Prevention", "set-prevention"),
        ("Detection", "easy-detection"),
        ("New action", "add-action"),
        ("Full analysis", "show-fmea"),
    ] {
        actions.push(action(label, command.to_owned()));
    }
    actions
}

fn table(title: String, columns: &[&str], rows: Vec<TableRow>) -> Table {
    Table {
        title,
        columns: columns.iter().map(|&column| column.to_owned()).collect(),
        rows,
    }
}

fn priority_cell(priority: &str) -> Cell {
    Cell::Pill(priority.to_owned(), Tone::for_priority(priority))
}

/// Part or process, characteristic, failure mode, cause, and what is done about it.
pub(super) fn structure_tree(name: &str, lines: &[FmeaLine]) -> Table {
    let mut sorted = lines.iter().collect::<Vec<_>>();
    sorted.sort_by_key(|line| {
        (
            line.subject_id.clone(),
            line.assignment_id.clone(),
            line.mode_id.clone(),
            line.id.clone(),
        )
    });
    let row = |id: &str, depth: usize, text: String, state: Cell| TableRow {
        id: id.to_owned(),
        cells: vec![Cell::text(format!("{}{text}", "    ".repeat(depth))), state],
    };
    let mut rows = Vec::new();
    let mut above: Option<&FmeaLine> = None;
    for line in sorted {
        let new_subject = above.is_none_or(|last| last.subject_id != line.subject_id);
        let new_item = new_subject || above.is_some_and(|l| l.assignment_id != line.assignment_id);
        let new_mode = new_item || above.is_some_and(|l| l.mode_id != line.mode_id);
        if new_subject {
            rows.push(row(&line.subject_id, 0, line.place.clone(), Cell::text("")));
        }
        if new_item {
            rows.push(row(
                &line.assignment_id,
                1,
                line.characteristic.clone(),
                Cell::text(line.requirement.clone()),
            ));
        }
        if new_mode {
            rows.push(row(
                &line.mode_id,
                2,
                format!("Failure: {} -> {}", line.mode, line.effect),
                Cell::text(format!("S {}", line.severity)),
            ));
        }
        rows.push(row(
            &line.id,
            3,
            format!("Cause: {}", line.cause),
            Cell::Pill(
                format!(
                    "O {}, D {}, RPN {}, AP {}",
                    line.occurrence, line.detection, line.rpn, line.priority
                ),
                Tone::for_priority(&line.priority),
            ),
        ));
        for (label, text) in [
            ("Prevention", &line.prevention),
            ("Detection", &line.detection_control),
        ] {
            let (text, state) = if text.is_empty() {
                (
                    "none".to_owned(),
                    Cell::Pill("missing".to_owned(), Tone::Orange),
                )
            } else {
                (text.clone(), Cell::text(""))
            };
            rows.push(row(&line.id, 4, format!("{label}: {text}"), state));
        }
        for action in &line.actions {
            rows.push(row(
                &line.id,
                4,
                format!("Action: {}", action.text("title").unwrap_or_default()),
                Cell::pill(action.text("status").unwrap_or_default()),
            ));
        }
        above = Some(line);
    }
    table(
        format!("{name} structure"),
        &["Structure", "Rating or state"],
        rows,
    )
}

/// The lines in the order they deserve attention: Action Priority, then RPN.
pub(super) fn risk_ranking(name: &str, lines: &[FmeaLine]) -> Table {
    let weight = |priority: &str| match priority {
        "H" => 3,
        "M" => 2,
        "L" => 1,
        _ => 0,
    };
    let mut sorted = lines.iter().collect::<Vec<_>>();
    sorted.sort_by_key(|line| std::cmp::Reverse((weight(&line.priority), line.rpn)));
    let rows = sorted
        .into_iter()
        .enumerate()
        .map(|(place, line)| TableRow {
            id: line.id.clone(),
            cells: vec![
                Cell::text((place + 1).to_string()),
                priority_cell(&line.priority),
                Cell::text(line.rpn.to_string()),
                // One mark per 20 RPN points, so the longest line stands out at a glance.
                Cell::Pill(
                    "|".repeat((line.rpn as usize / 20).clamp(1, 50)),
                    Tone::for_priority(&line.priority),
                ),
                Cell::text(format!("{} / {}", line.place, line.characteristic)),
                Cell::text(line.mode.clone()),
                Cell::text(line.cause.clone()),
                Cell::text(format!(
                    "{} / {} / {}",
                    line.severity, line.occurrence, line.detection
                )),
            ],
        })
        .collect();
    table(
        format!("{name} lines by risk"),
        &[
            "#",
            "AP",
            "RPN",
            "Size",
            "Item",
            "What can go wrong",
            "Cause",
            "S / O / D",
        ],
        rows,
    )
}

/// Every action on a line of the analysis, the earliest due date first.
pub(super) fn action_tracker(name: &str, lines: &[FmeaLine]) -> Table {
    let mut actions = lines
        .iter()
        .flat_map(|line| line.actions.iter().map(move |action| (line, action)))
        .collect::<Vec<_>>();
    actions.sort_by_key(|(_, action)| (action.text("due").unwrap_or_default(), action.id.clone()));
    let rows = actions
        .into_iter()
        .map(|(line, action)| {
            let text = |property: &str| action.text(property).unwrap_or_default();
            TableRow {
                // The row stands for the line the action is on.
                id: line.id.clone(),
                cells: vec![
                    Cell::Link(action.id.clone()),
                    Cell::text(text("title")),
                    Cell::text(format!("{} / {}", line.place, line.characteristic)),
                    Cell::text(line.mode.clone()),
                    Cell::text(text("responsible")),
                    Cell::text(text("due")),
                    Cell::pill(text("status")),
                    priority_cell(&line.priority),
                ],
            }
        })
        .collect();
    table(
        format!("{name} actions"),
        &[
            "ID",
            "Action",
            "Item",
            "What can go wrong",
            "Who",
            "Due",
            "Status",
            "AP of the line",
        ],
        rows,
    )
}
