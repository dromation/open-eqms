//! The easy view beyond the risk list: Operations, Production, Maintenance and KPIs as the
//! same kind of screen (a list, the selected line in plain words, one button per task). Each
//! is built from the page of that name, so nothing is counted twice: the list is the page's
//! first table, the buttons are the page's own task buttons, and each button asks for the
//! form the page button asks for.

use super::*;
use crate::operations_model::{MAINTENANCE_TYPE, PRODUCTION_ORDER_TYPE};
use crate::quality_model::{CHARACTERISTIC_TYPE, CONTROL_TYPE};
use crate::scenario::characteristics::workspace::field;
use crate::view_model::{
    ActionForm, Cell, DetailPanel, EasyButton, FieldArg, FieldKind, Worksheet, EASY_AREAS,
};

fn cell_text(cell: &Cell) -> &str {
    match cell {
        Cell::Text(text) | Cell::Link(text) | Cell::Pill(text, _) => text,
    }
}

/// The task buttons a page offers that make or change something, by label. A button that only
/// opens another page is not a task of the easy view.
const TASKS: [&str; 30] = [
    "New machine",
    "New gauge",
    "Measure",
    "Record value",
    "Wrong value",
    "New study",
    "Measure study",
    "Type 1 study",
    "Attribute study",
    "PDF report",
    "Batch report",
    "New order",
    "Report production",
    "Report scrap",
    "Report shift",
    "Report downtime",
    "Order status",
    "New maintenance",
    "Maintenance status",
    "Set target",
    "New claim",
    "Step status",
    "Claim cause",
    "Add member",
    "Close claim",
    "Issue notice",
    "Record decision",
    "New activity",
    "Trace to claim",
    crate::registers_model::CORRECT_LABEL,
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

    /// The same for the first value of all, when no list has a line to pick: which
    /// characteristic on which part or process is part of the question.
    fn first_value_form(&self) -> Result<ActionForm, String> {
        let view = self.load_quality_view()?;
        let places = view
            .assignments
            .iter()
            .filter(|assignment| assignment.text("ended_at").is_none())
            .map(|assignment| (assignment.id.clone(), view.assignment_label(&assignment.id)))
            .collect::<Vec<_>>();
        let Some((first, _)) = places.first() else {
            return Err("There is no characteristic on a part or process yet".to_owned());
        };
        let mut form = self.record_value_form(first)?;
        let what = field(
            "Of what",
            FieldArg::Positional,
            FieldKind::Choice(places),
            "",
            true,
        );
        form.args[0] = what;
        Ok(form)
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
        // (The home page has no line of its own to show more about.)
        let page = match &selected {
            Some(id) if area != "home" => self.page(area, Some(id))?,
            _ => first,
        };
        let mut table = page.tables.first().cloned().ok_or("the page has no list")?;
        // The command that opens the page is for the full view; here only the words are shown.
        if let Some(command) = table.columns.iter().position(|name| name == "Look at") {
            table.columns.remove(command);
            for row in &mut table.rows {
                if command < row.cells.len() {
                    row.cells.remove(command);
                }
            }
        }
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
                    form: if *label == "Measure" {
                        // The line asked for, also one with no values yet.
                        select
                            .and_then(|id| self.measure_form_of(id))
                            .or_else(|| selected.as_deref().and_then(|id| self.measure_form_of(id)))
                            .or_else(|| self.first_measure_form().ok())
                    } else if *label == "Record value" {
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
        // Correcting comes after the tasks, and only where the lines are records that can be
        // corrected (a machine is not one).
        if let Some(at) = buttons
            .iter()
            .position(|button| button.label == crate::registers_model::CORRECT_LABEL)
        {
            let correct = buttons.remove(at);
            if matches!(area, "claims" | "production") {
                buttons.push(correct);
            }
        }
        let mut hint = page.description;
        if area == "spc" && !buttons.iter().any(|button| button.label == "Record value") {
            let form = self.first_value_form().ok();
            if form.is_none() {
                hint = "Nothing to measure yet. In Risks, press New item: the part or process, \
                        and what must be right on it. Then its values are recorded here."
                    .to_owned();
            }
            if let Ok(measure) = self.first_measure_form() {
                // The line asked for, when it is one that can be measured.
                let measure = select
                    .and_then(|id| self.measure_form_of(id))
                    .unwrap_or(measure);
                buttons.push(EasyButton {
                    label: "Measure",
                    form: Some(measure),
                    suggested: false,
                });
            }
            buttons.push(EasyButton {
                label: "Record value",
                form,
                suggested: false,
            });
        }
        Ok(Worksheet {
            hint,
            table,
            selected,
            detail,
            buttons,
            charts: page.charts,
        })
    }
}
