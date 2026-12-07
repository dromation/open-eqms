//! The easy view beyond the risk list: Operations, Production, Maintenance and KPIs as the
//! same kind of screen (a list, the selected line in plain words, one button per task). Each
//! is built from the page of that name, so nothing is counted twice: the list is the page's
//! first table, the buttons are the page's own task buttons, and each button asks for the
//! form the page button asks for.

use super::*;
use crate::operations_model::{MAINTENANCE_TYPE, PRODUCTION_ORDER_TYPE};
use crate::quality_model::{CHARACTERISTIC_TYPE, CONTROL_TYPE};
use crate::view_model::{ActionForm, Cell, DetailPanel, EasyButton, Worksheet, EASY_AREAS};

fn cell_text(cell: &Cell) -> &str {
    match cell {
        Cell::Text(text) | Cell::Link(text) | Cell::Pill(text, _) => text,
    }
}

/// The task buttons a page offers that make or change something, by label. A button that only
/// opens another page is not a task of the easy view.
const TASKS: [&str; 15] = [
    "Record value",
    "New study",
    "New order",
    "Report production",
    "Order status",
    "New maintenance",
    "Maintenance status",
    "Set target",
    "New claim",
    "Step status",
    "Claim cause",
    "Add member",
    "Close claim",
    "New activity",
    "Trace to claim",
];

impl DemoApp {
    /// How much there is in each menu entry that holds something, for the number beside it:
    /// (the entry's name, the count). An entry with nothing in it is left out.
    pub fn menu_counts(&mut self) -> Vec<(&'static str, usize)> {
        let count = |app: &Self, type_name: &str| {
            app.query_quality(type_name, None, None)
                .map_or(0, |result| result.items.len())
        };
        let machines = self.machine_choices().map_or(0, |machines| machines.len());
        let risks = self
            .worksheet(None)
            .map_or(0, |sheet| sheet.table.rows.len());
        [
            ("Operations", machines),
            ("Production", count(self, PRODUCTION_ORDER_TYPE)),
            ("Maintenance", count(self, MAINTENANCE_TYPE)),
            ("Quality", count(self, CONTROL_TYPE)),
            ("Engineering", count(self, CHARACTERISTIC_TYPE)),
            ("Risks", risks),
        ]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .collect()
    }

    /// The form that records a value for a characteristic of a subject (an assignment).
    fn record_value_form(&self, assignment: &str) -> Result<ActionForm, String> {
        let row = self.fetch_quality(ASSIGNMENT_TYPE, assignment)?;
        self.centre_forms(assignment, ASSIGNMENT_TYPE, &row)?
            .into_iter()
            .find(|form| form.verb == "record-value")
            .ok_or_else(|| "no form records a value here".to_owned())
    }

    /// The worksheet of an easy view area; `select` is the line wanted, which falls back to
    /// the first line when the list has no such line.
    pub fn easy_area_sheet(
        &mut self,
        area: &str,
        select: Option<&str>,
    ) -> Result<Worksheet, String> {
        if area == "risks" {
            return self.worksheet(select);
        }
        if !EASY_AREAS.iter().any(|(id, _)| *id == area) {
            return Err(format!("{area} is not an area of the easy view"));
        }
        let first = self.page(area, None)?;
        let ids = first
            .tables
            .first()
            .map(|table| {
                table
                    .rows
                    .iter()
                    .map(|row| row.id.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let selected = select
            .filter(|id| ids.iter().any(|row| row == id))
            .map(str::to_owned)
            .or_else(|| ids.first().cloned());
        // The page again for the line chosen, which can show more about it.
        let page = match &selected {
            Some(id) => self.page(area, Some(id))?,
            None => first,
        };
        let table = page.tables.first().cloned().ok_or("the page has no list")?;
        let detail = selected.as_ref().map(|id| {
            let mut fields = Vec::new();
            if let Some(row) = table.rows.iter().find(|row| &row.id == id) {
                for (column, cell) in table.columns.iter().zip(&row.cells) {
                    if !column.is_empty() {
                        fields.push((column.clone(), cell.clone()));
                    }
                }
            }
            if let Some(panel) = &page.detail {
                fields.extend(panel.fields.clone());
            }
            // The steps of a claim are what its screen is about: each is one line here.
            if area == "claims" {
                if let Some(steps) = page.tables.get(1) {
                    for row in &steps.rows {
                        if let [step, status, ..] = row.cells.as_slice() {
                            fields.push((format!("Step {}", cell_text(step)), status.clone()));
                        }
                    }
                }
            }
            for finding in &page.findings {
                fields.push((finding.title.clone(), Cell::text(finding.items.join("; "))));
            }
            DetailPanel {
                title: table.title.clone(),
                fields,
            }
        });
        let mut buttons = Vec::new();
        for action in &page.actions {
            if let Some(label) = TASKS.iter().find(|task| **task == action.label) {
                buttons.push(EasyButton {
                    label,
                    form: if *label == "Record value" {
                        selected
                            .as_deref()
                            .and_then(|id| self.record_value_form(id).ok())
                    } else {
                        self.easy_form(selected.as_deref(), label, false).ok()
                    },
                    suggested: false,
                });
            }
        }
        Ok(Worksheet {
            hint: page.description,
            table,
            selected,
            detail,
            buttons,
            charts: page.charts,
        })
    }
}
