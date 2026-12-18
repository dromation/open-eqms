//! Layouts for the table of any page: other ways to show the same records than the plain table.
//! A layout takes a table and gives KPIs and tables again (the cards of the records, a sheet
//! to sign for each record, the board of a status, a summary, a cross table, a checklist, a
//! compact list), so every window and every report that shows a page shows them alike, and a
//! PDF of the page is a PDF of the layout. Nothing is stored here; a saved view is a record
//! of the register `view` (which layout, which page, which columns).

use crate::view_model::{Cell, Kpi, Table, TableRow, Tone};
use std::collections::BTreeMap;

/// The records shown by cards or sheets at most, so that a long register stays a page to read.
const MOST_RECORDS: usize = 30;

pub struct Layout {
    pub id: &'static str,
    pub title: &'static str,
    pub kind: &'static str,
    pub use_for: &'static str,
    pub needs: &'static str,
}

pub const LAYOUTS: [Layout; 8] = [
    Layout {
        id: "summary",
        title: "Summary",
        kind: "Overview",
        use_for: "How many records there are and how they divide by status, type or level, for a review or a meeting.",
        needs: "columns with a few different values",
    },
    Layout {
        id: "cards",
        title: "Cards",
        kind: "Records",
        use_for: "One small card for each record with its filled fields, instead of a wide table.",
        needs: "any table",
    },
    Layout {
        id: "sheet",
        title: "Record sheet",
        kind: "Document",
        use_for: "A full sheet for each record, all fields, with a line to sign and date: for a review, an audit, a release.",
        needs: "any table",
    },
    Layout {
        id: "board",
        title: "Board",
        kind: "Overview",
        use_for: "The records in a table for each value of a status or type, as on a board of work.",
        needs: "a column with a few different values",
    },
    Layout {
        id: "matrix",
        title: "Cross table",
        kind: "Overview",
        use_for: "How many records fall in each pair of two columns, for example status by owner.",
        needs: "two columns with a few different values",
    },
    Layout {
        id: "checklist",
        title: "Checklist",
        kind: "Document",
        use_for: "A line for each record to tick OK or not OK with a comment: for a review or an inspection round.",
        needs: "any table",
    },
    Layout {
        id: "list",
        title: "Compact list",
        kind: "Records",
        use_for: "One line for each record, the fields side by side: for a quick read or a paste into a mail.",
        needs: "any table",
    },
    Layout {
        id: "classic",
        title: "Table",
        kind: "Records",
        use_for: "The table of the page as it is, with the filter of the view.",
        needs: "any table",
    },
];

/// The identities of the layouts, as a register field takes them.
pub const LAYOUT_IDS: [&str; LAYOUTS.len()] = layout_ids();

const fn layout_ids() -> [&'static str; LAYOUTS.len()] {
    let mut ids = [""; LAYOUTS.len()];
    let mut at = 0;
    while at < LAYOUTS.len() {
        ids[at] = LAYOUTS[at].id;
        at += 1;
    }
    ids
}

pub fn layout_of(id: &str) -> Option<&'static Layout> {
    LAYOUTS.iter().find(|layout| layout.id == id)
}

/// The columns and the filter of a view; empty is chosen by the layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub group: String,
    pub second: String,
    pub filter_column: String,
    pub filter_value: String,
}

/// What a layout makes of a table.
#[derive(Debug)]
pub struct Laid {
    pub kpis: Vec<Kpi>,
    pub tables: Vec<Table>,
    /// What is not in it, and why.
    pub notes: Vec<String>,
    /// What was taken for the layout, to tell the person.
    pub used: Vec<(String, String)>,
}

fn text(cell: &Cell) -> String {
    match cell {
        Cell::Text(text) => text.clone(),
        Cell::Link(id) => id.clone(),
        Cell::Pill(text, _) => text.clone(),
    }
}

fn cell_at(row: &TableRow, column: usize) -> String {
    row.cells.get(column).map(text).unwrap_or_default()
}

/// The columns with two to twelve different values that are not an identity: the ones to
/// divide records by. A column named like a status comes first.
fn categories(table: &Table, rows: &[&TableRow]) -> Vec<usize> {
    let mut found = (0..table.columns.len())
        .filter(|&column| {
            let mut values: Vec<String> = rows.iter().map(|row| cell_at(row, column)).collect();
            values.sort();
            values.dedup();
            let identity = rows
                .iter()
                .all(|row| matches!(row.cells.get(column), Some(Cell::Link(_))));
            !identity && (2..=12).contains(&values.len()) && values.len() < rows.len().max(3)
        })
        .collect::<Vec<_>>();
    let rank = |column: &usize| {
        let name = table.columns[*column].to_lowercase();
        [
            "status", "state", "level", "phase", "type", "kind", "result",
        ]
        .iter()
        .position(|word| name.contains(word))
        .unwrap_or(99)
    };
    found.sort_by_key(rank);
    found
}

fn column_named(table: &Table, name: &str) -> Result<Option<usize>, String> {
    if name.is_empty() {
        return Ok(None);
    }
    table
        .columns
        .iter()
        .position(|column| column.eq_ignore_ascii_case(name))
        .map(Some)
        .ok_or_else(|| {
            format!(
                "there is no column {name}; the columns are: {}",
                table.columns.join(", ")
            )
        })
}

fn card_table(title: String, columns: &[&str], lines: Vec<Vec<String>>, id: &str) -> Table {
    Table {
        title,
        columns: columns.iter().map(|&column| column.to_owned()).collect(),
        rows: lines
            .into_iter()
            .map(|cells| TableRow {
                id: id.to_owned(),
                cells: cells.into_iter().map(Cell::Text).collect(),
            })
            .collect(),
    }
}

fn kpi(label: &str, value: String, foot: &str) -> Kpi {
    Kpi {
        label: label.to_owned(),
        value,
        foot: foot.to_owned(),
        tone: Tone::Blue,
    }
}

/// The table in the layout. `title` names the page the table is from.
pub fn lay_out(
    layout: &Layout,
    title: &str,
    data: &Table,
    choice: &Choice,
) -> Result<Laid, String> {
    // The filter of the view.
    let filter = column_named(data, &choice.filter_column)?;
    let rows: Vec<&TableRow> = data
        .rows
        .iter()
        .filter(|row| match filter {
            Some(column) => cell_at(row, column)
                .to_lowercase()
                .contains(&choice.filter_value.to_lowercase()),
            None => true,
        })
        .collect();
    if rows.is_empty() {
        return Err(if filter.is_some() {
            "no record has that value in that column".to_owned()
        } else {
            "the table has no records yet".to_owned()
        });
    }
    let mut used = vec![("Records".to_owned(), rows.len().to_string())];
    if let Some(column) = filter {
        used.push((
            "Filter".to_owned(),
            format!("{} contains {}", data.columns[column], choice.filter_value),
        ));
    }
    let mut laid = Laid {
        kpis: Vec::new(),
        tables: Vec::new(),
        notes: Vec::new(),
        used: Vec::new(),
    };
    let cut = rows.len().saturating_sub(MOST_RECORDS);
    let shown = &rows[..rows.len().min(MOST_RECORDS)];
    let cut_note = |laid: &mut Laid| {
        if cut > 0 {
            laid.notes.push(format!(
                "{cut} more records are not shown: the first {MOST_RECORDS} are"
            ));
        }
    };
    let categories = categories(data, &rows);
    let group = match column_named(data, &choice.group)? {
        Some(column) => Some(column),
        None => categories.first().copied(),
    };
    match layout.id {
        "classic" => laid.tables.push(Table {
            title: format!("{title}: {}", data.title),
            columns: data.columns.clone(),
            rows: rows.iter().map(|&row| row.clone()).collect(),
        }),
        "list" => laid.tables.push(Table {
            title: format!("{title}: {} lines", rows.len()),
            columns: vec!["Line".to_owned()],
            rows: rows
                .iter()
                .map(|row| TableRow {
                    id: row.id.clone(),
                    cells: vec![Cell::Text(
                        (0..data.columns.len())
                            .map(|column| cell_at(row, column))
                            .filter(|value| !value.is_empty())
                            .collect::<Vec<_>>()
                            .join(" · "),
                    )],
                })
                .collect(),
        }),
        "cards" | "sheet" => {
            let sheet = layout.id == "sheet";
            for row in shown {
                let name = cell_at(row, 0);
                let mut lines = Vec::new();
                for (column, label) in data.columns.iter().enumerate().skip(1) {
                    let value = cell_at(row, column);
                    if sheet || !value.is_empty() {
                        lines.push(vec![
                            label.clone(),
                            if value.is_empty() {
                                "-".to_owned()
                            } else {
                                value
                            },
                        ]);
                    }
                }
                if sheet {
                    lines.push(vec![
                        "Reviewed by".to_owned(),
                        "________________".to_owned(),
                    ]);
                    lines.push(vec!["Date".to_owned(), "________________".to_owned()]);
                    lines.push(vec![
                        "Decision".to_owned(),
                        "[ ] OK   [ ] not OK   [ ] open".to_owned(),
                    ]);
                }
                laid.tables.push(card_table(
                    format!("{} {name}", if sheet { "Record" } else { "Card" }),
                    &["Field", "Value"],
                    lines,
                    &row.id,
                ));
            }
            cut_note(&mut laid);
        }
        "checklist" => {
            laid.tables.push(card_table(
                format!("Checklist of {title}"),
                &["#", "Item", "OK", "Not OK", "Comment"],
                shown
                    .iter()
                    .enumerate()
                    .map(|(at, row)| {
                        let item = [cell_at(row, 0), cell_at(row, 1)]
                            .into_iter()
                            .filter(|part| !part.is_empty())
                            .collect::<Vec<_>>()
                            .join(" - ");
                        vec![
                            (at + 1).to_string(),
                            item,
                            "[ ]".to_owned(),
                            "[ ]".to_owned(),
                            String::new(),
                        ]
                    })
                    .collect(),
                &shown[0].id,
            ));
            cut_note(&mut laid);
        }
        "summary" => {
            laid.kpis.push(kpi(
                "Records",
                rows.len().to_string(),
                &format!("of {title}"),
            ));
            if categories.is_empty() {
                laid.notes.push(
                    "no column has a few different values to divide the records by".to_owned(),
                );
            }
            for &column in categories.iter().take(3) {
                let mut counts: BTreeMap<String, usize> = BTreeMap::new();
                for row in &rows {
                    *counts.entry(cell_at(row, column)).or_default() += 1;
                }
                let mut counted: Vec<_> = counts.into_iter().collect();
                counted.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                if let Some((value, number)) = counted.first() {
                    laid.kpis.push(kpi(
                        &format!("Most by {}", data.columns[column]),
                        number.to_string(),
                        &if value.is_empty() {
                            "(empty)".to_owned()
                        } else {
                            value.clone()
                        },
                    ));
                }
                laid.tables.push(card_table(
                    format!("By {}", data.columns[column]),
                    &[&data.columns[column], "Records", "Share"],
                    counted
                        .into_iter()
                        .map(|(value, number)| {
                            vec![
                                if value.is_empty() {
                                    "(empty)".to_owned()
                                } else {
                                    value
                                },
                                number.to_string(),
                                format!("{} %", number * 100 / rows.len()),
                            ]
                        })
                        .collect(),
                    &rows[0].id,
                ));
            }
        }
        "board" => {
            let column = group.ok_or("no column has a few different values to make a board of")?;
            used.push(("Board by".to_owned(), data.columns[column].clone()));
            let mut lanes: BTreeMap<String, Vec<&TableRow>> = BTreeMap::new();
            for row in &rows {
                lanes.entry(cell_at(row, column)).or_default().push(row);
            }
            let shown_columns: Vec<usize> = (0..data.columns.len())
                .filter(|&other| other != column)
                .take(4)
                .collect();
            for (value, lane) in lanes {
                laid.tables.push(Table {
                    title: format!(
                        "{}: {} ({})",
                        data.columns[column],
                        if value.is_empty() { "(empty)" } else { &value },
                        lane.len()
                    ),
                    columns: shown_columns
                        .iter()
                        .map(|&other| data.columns[other].clone())
                        .collect(),
                    rows: lane
                        .iter()
                        .map(|row| TableRow {
                            id: row.id.clone(),
                            cells: shown_columns
                                .iter()
                                .filter_map(|&other| row.cells.get(other).cloned())
                                .collect(),
                        })
                        .collect(),
                });
            }
        }
        "matrix" => {
            let across = column_named(data, &choice.second)?.or_else(|| {
                categories
                    .iter()
                    .copied()
                    .find(|&other| Some(other) != group)
            });
            let (Some(down), Some(across)) = (group, across) else {
                return Err(
                    "two columns with a few different values are needed for a cross table"
                        .to_owned(),
                );
            };
            used.push((
                "Cross table".to_owned(),
                format!("{} by {}", data.columns[down], data.columns[across]),
            ));
            let mut heads: Vec<String> = rows.iter().map(|row| cell_at(row, across)).collect();
            heads.sort();
            heads.dedup();
            let mut lines: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            for row in &rows {
                let at = heads
                    .iter()
                    .position(|head| *head == cell_at(row, across))
                    .unwrap_or(0);
                lines
                    .entry(cell_at(row, down))
                    .or_insert_with(|| vec![0; heads.len()])[at] += 1;
            }
            let mut columns = vec![format!(
                "{} \\ {}",
                data.columns[down], data.columns[across]
            )];
            columns.extend(heads.iter().map(|head| {
                if head.is_empty() {
                    "(empty)".to_owned()
                } else {
                    head.clone()
                }
            }));
            columns.push("Total".to_owned());
            let names: Vec<&str> = columns.iter().map(String::as_str).collect();
            laid.tables.push(card_table(
                format!(
                    "{title}: {} by {}",
                    data.columns[down], data.columns[across]
                ),
                &names,
                lines
                    .into_iter()
                    .map(|(value, counts)| {
                        let total: usize = counts.iter().sum();
                        let mut line = vec![if value.is_empty() {
                            "(empty)".to_owned()
                        } else {
                            value
                        }];
                        line.extend(counts.iter().map(usize::to_string));
                        line.push(total.to_string());
                        line
                    })
                    .collect(),
                &rows[0].id,
            ));
        }
        other => return Err(format!("there is no layout {other}")),
    }
    laid.used = used;
    Ok(laid)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> Table {
        let row = |id: &str, name: &str, status: &str, owner: &str| TableRow {
            id: id.to_owned(),
            cells: vec![
                Cell::Link(id.to_owned()),
                Cell::text(name),
                Cell::text(status),
                Cell::text(owner),
            ],
        };
        Table {
            title: "Actions".to_owned(),
            columns: ["Id", "Action", "Status", "Owner"]
                .map(str::to_owned)
                .to_vec(),
            rows: vec![
                row("q-1", "Check the seal", "open", "A"),
                row("q-2", "Replace the gauge", "done", "B"),
                row("q-3", "Train the shift", "open", "B"),
                row("q-4", "Update the plan", "open", "A"),
            ],
        }
    }

    fn laid(id: &str, choice: &Choice) -> Result<Laid, String> {
        lay_out(layout_of(id).unwrap(), "Actions", &data(), choice)
    }

    #[test]
    fn every_layout_shows_the_records() {
        for layout in &LAYOUTS {
            let made = laid(layout.id, &Choice::default()).unwrap();
            assert!(!made.tables.is_empty(), "{}", layout.id);
        }
        assert_eq!(LAYOUT_IDS.len(), 8);
    }

    #[test]
    fn a_summary_counts_by_the_status_first() {
        let made = laid("summary", &Choice::default()).unwrap();
        assert_eq!(made.kpis[0].value, "4");
        assert_eq!(made.tables[0].title, "By Status");
        assert_eq!(made.tables[0].rows[0].cells[0], Cell::text("open"));
        assert_eq!(made.tables[0].rows[0].cells[1], Cell::text("3"));
        assert_eq!(made.tables[0].rows[0].cells[2], Cell::text("75 %"));
    }

    #[test]
    fn a_board_has_a_table_for_each_status_and_a_cross_table_counts_pairs() {
        let board = laid("board", &Choice::default()).unwrap();
        let titles: Vec<_> = board.tables.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, ["Status: done (1)", "Status: open (3)"]);
        let matrix = laid("matrix", &Choice::default()).unwrap();
        let table = &matrix.tables[0];
        assert_eq!(table.columns, ["Status \\ Owner", "A", "B", "Total"]);
        assert_eq!(table.rows[1].cells[1], Cell::text("2"));
        assert_eq!(table.rows[1].cells[3], Cell::text("3"));
    }

    #[test]
    fn a_sheet_leaves_the_lines_to_sign_and_a_filter_narrows_the_records() {
        let choice = Choice {
            filter_column: "owner".to_owned(),
            filter_value: "b".to_owned(),
            ..Choice::default()
        };
        let sheet = laid("sheet", &choice).unwrap();
        assert_eq!(sheet.tables.len(), 2);
        let lines: Vec<String> = sheet.tables[0]
            .rows
            .iter()
            .map(|r| text(&r.cells[0]))
            .collect();
        assert!(
            lines.contains(&"Reviewed by".to_owned()) && lines.contains(&"Decision".to_owned())
        );
        assert_eq!(laid("list", &choice).unwrap().tables[0].rows.len(), 2);
        let nothing = Choice {
            filter_column: "owner".to_owned(),
            filter_value: "zzz".to_owned(),
            ..Choice::default()
        };
        assert!(laid("cards", &nothing).is_err());
        let wrong = Choice {
            group: "nope".to_owned(),
            ..Choice::default()
        };
        assert!(laid("board", &wrong)
            .unwrap_err()
            .contains("there is no column nope"));
    }

    #[test]
    fn long_registers_are_cut_and_said() {
        let mut long = data();
        for at in 5..60 {
            long.rows.push(TableRow {
                id: format!("q-{at}"),
                cells: vec![
                    Cell::Link(format!("q-{at}")),
                    Cell::text("x"),
                    Cell::text("open"),
                    Cell::text("A"),
                ],
            });
        }
        let made = lay_out(layout_of("cards").unwrap(), "A", &long, &Choice::default()).unwrap();
        assert_eq!(made.tables.len(), 30);
        assert!(made.notes[0].contains("29 more"), "{:?}", made.notes);
    }
}
