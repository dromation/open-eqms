//! The page `dashboard`: the figures of the command center with charts of what is open, and the
//! buttons that record the most usual things. Everything is counted from the other pages, so it
//! cannot say anything they do not; nothing is stored.

use super::super::*;
use super::operations::action;
use crate::view_model::{Cell, Chart, ChartSeries, Page, Tone};

/// Where a record counts as finished.
const FINISHED: [&str; 5] = ["closed", "done", "completed", "cancelled", "validated"];

fn bars(title: &str, labels: Vec<&str>, series: Vec<(&str, Vec<f64>, Tone)>) -> Chart {
    Chart {
        title: title.to_owned(),
        points: Vec::new(),
        lines: Vec::new(),
        flagged: Vec::new(),
        bars: series
            .into_iter()
            .map(|(label, values, tone)| ChartSeries {
                label: label.to_owned(),
                values,
                tone,
            })
            .collect(),
        labels: labels.into_iter().map(str::to_owned).collect(),
        forecast: Vec::new(),
        graph: None,
        across: Vec::new(),
    }
}

/// What the column of one of the `names` says, row by row, in the first table that has it.
fn said_in(page: &Page, names: &[&str]) -> Vec<String> {
    let Some((table, at)) = page.tables.iter().find_map(|table| {
        let at = table
            .columns
            .iter()
            .position(|name| names.contains(&name.as_str()))?;
        Some((table, at))
    }) else {
        return Vec::new();
    };
    table
        .rows
        .iter()
        .filter_map(|row| row.cells.get(at))
        .map(|cell| {
            Cell::plain(cell)
                .trim_matches(['[', ']'])
                .to_lowercase()
                .replace('_', " ")
        })
        .collect()
}

impl DemoApp {
    pub(super) fn page_dashboard(&mut self) -> Result<Page, String> {
        let home = self.page("home", None)?;

        let areas = [
            ("Claims", "claims"),
            ("8D reports", "eightd"),
            ("Actions", "actions"),
            ("Nonconformities", "nonconformities"),
            ("CAPA", "capa"),
            ("Audits", "audits"),
            ("Projects", "projects"),
        ];
        let (mut open, mut finished) = (Vec::new(), Vec::new());
        for (_, id) in areas {
            // A claim calls it its state, the other records their status.
            let statuses = said_in(&self.page(id, None)?, &["Status", "State"]);
            let done = statuses
                .iter()
                .filter(|status| FINISHED.contains(&status.as_str()))
                .count();
            open.push((statuses.len() - done) as f64);
            finished.push(done as f64);
        }

        let levels = said_in(&self.page("riskmatrix", None)?, &["Level"]);
        let of_level = |level: &str| levels.iter().filter(|said| *said == level).count() as f64;

        let indicators = said_in(&self.page("kpi", None)?, &["Status"]);
        let of_state = |state: &str| indicators.iter().filter(|said| *said == state).count() as f64;

        let charts = vec![
            bars(
                "Records open and finished",
                areas.iter().map(|(title, _)| *title).collect(),
                vec![
                    ("Open", open, Tone::Orange),
                    ("Finished", finished, Tone::Green),
                ],
            ),
            bars(
                "FMEA lines by risk level",
                vec!["Very high", "High", "Medium", "Low"],
                vec![(
                    "Lines",
                    ["very high", "high", "medium", "low"]
                        .into_iter()
                        .map(of_level)
                        .collect(),
                    Tone::Red,
                )],
            ),
            bars(
                "Indicators by state",
                vec!["On target", "Watch", "Off target"],
                vec![(
                    "Indicators",
                    ["on target", "watch", "off target"]
                        .into_iter()
                        .map(of_state)
                        .collect(),
                    Tone::Blue,
                )],
            ),
        ];

        Ok(Page {
            id: "dashboard".to_owned(),
            title: "Dashboard".to_owned(),
            description: "What is open, how high the risks are and how the indicators stand, with the usual things to record.".to_owned(),
            actions: vec![
                action("New claim", "add-claim"),
                action("New nonconformity", "add-record nonconformity"),
                action("New CAPA", "add-record capa"),
                action("New audit", "add-record audit"),
                action("New project", "add-record project"),
                action("Command center", "page home"),
                action("KPIs", "page kpi"),
                action("Due and overdue", "page duedates"),
                action("Risk matrix", "page riskmatrix"),
            ],
            kpis: home.kpis,
            charts,
            tables: home.tables.into_iter().take(1).collect(),
            detail: None,
            findings: Vec::new(),
        })
    }
}
