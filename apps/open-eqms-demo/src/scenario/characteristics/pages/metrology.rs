//! Pages `uncertainty` and `acceptancesampling` (PRS-000 Section 44.4). Both are worked out
//! from their records every time (`metrology_model`) and store nothing.

use std::collections::BTreeMap;

use super::super::*;
use super::field;
use super::operations::table;
use crate::metrology_model::{
    acceptance, combined, outgoing_limit, smallest_plan, standard_uncertainty, Stated,
};
use crate::msa_model::{gage_rr, MSA_STUDY_TYPE, TYPE1_STUDY_TYPE};
use crate::view_model::{Cell, Chart, ChartLine, ChartSeries, Finding, Page, TableRow, Tone};

/// Three significant figures: uncertainties are far smaller than the values measured.
fn three_figures(value: f64) -> String {
    if value == 0.0 || !value.is_finite() {
        return "0".to_owned();
    }
    let digits = (2.0 - value.abs().log10().floor()).clamp(0.0, 12.0) as usize;
    let text = format!("{value:.digits$}");
    if digits == 0 {
        text
    } else {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

fn finding(page: &mut Page, title: &str, items: Vec<String>) {
    if !items.is_empty() {
        page.findings.push(Finding {
            title: title.to_owned(),
            items,
        });
    }
}

/// How a component says its value; what is not entered is taken as said here, and named.
fn stated(row: &Row) -> (Stated, Option<&'static str>) {
    match field(Some(row), "given").as_str() {
        "certificate" => match row.number("k").filter(|k| *k > 0.0) {
            Some(k) => (Stated::Certificate(k), None),
            None => (Stated::Certificate(2.0), Some("k taken as 2")),
        },
        "rectangular" => (Stated::Rectangular, None),
        "triangular" => (Stated::Triangular, None),
        "u_shaped" => (Stated::UShaped, None),
        "resolution" => (Stated::Resolution, None),
        // The spread between operators is a standard deviation as it stands.
        "reproducibility" => (Stated::Standard, None),
        "repeatability" => match row.number("readings").filter(|n| *n >= 1.0) {
            Some(readings) => (Stated::Repeatability(readings.floor()), None),
            None => (Stated::Repeatability(1.0), Some("one reading")),
        },
        _ => (Stated::Standard, None),
    }
}

/// A plan as whole numbers: lot (when said), sample and most accepted.
fn plan(row: &Row) -> Option<(Option<u64>, u64, u64)> {
    let lot = row.number("lot").map(|lot| lot as u64);
    let sample = row.number("sample")? as u64;
    // Nothing said: no piece may be defective.
    let accept = row.number("accept").unwrap_or(0.0) as u64;
    Some((lot, sample, accept))
}

impl DemoApp {
    /// The standard deviation that a study of the gauge gives for a component, and which study
    /// it is.
    pub(in crate::scenario) fn spread_of_study(
        &mut self,
        id: &str,
        given: &str,
    ) -> Result<(f64, String), String> {
        if !matches!(given, "repeatability" | "reproducibility") {
            return Err(format!(
                "a study gives repeatability or reproducibility, not {given}"
            ));
        }
        if let Ok(row) = self.fetch_quality(MSA_STUDY_TYPE, id) {
            let found = gage_rr(&super::msa::study_of(&row)?);
            let spread = if given == "repeatability" {
                found.equipment
            } else {
                found.appraiser
            };
            let date = row.text("date").unwrap_or_default();
            return Ok((spread, format!("Gage R&R {id} of {date}")));
        }
        let row = self
            .fetch_quality(TYPE1_STUDY_TYPE, id)
            .map_err(|_| format!("{id} is not a Gage R&R or type 1 study"))?;
        if given == "reproducibility" {
            return Err(
                "a type 1 study has one operator: it says nothing of reproducibility".to_owned(),
            );
        }
        let spread = super::type1::study_of(&row)?.capability().std_dev;
        let date = row.text("date").unwrap_or_default();
        Ok((spread, format!("type 1 study {id} of {date}")))
    }

    pub(super) fn page_uncertainty(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("uncertainty", select)?;
        let mut all = rows(&self.query_quality("registry.uncertainty_component", None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let mut budgets = BTreeMap::<String, Vec<&Row>>::new();
        for row in &all {
            budgets
                .entry(field(Some(row), "budget").trim().to_owned())
                .or_default()
                .push(row);
        }
        let picked = select
            .and_then(|id| all.iter().find(|row| row.id == id))
            .or_else(|| all.first())
            .map(|row| field(Some(row), "budget").trim().to_owned());

        // What the studies say is read anew, so a budget follows its study.
        let mut studied = BTreeMap::new();
        let mut unread = Vec::new();
        for row in &all {
            let study = field(Some(row), "study");
            if study.trim().is_empty() {
                continue;
            }
            match self.spread_of_study(study.trim(), &field(Some(row), "given")) {
                Ok(found) => {
                    studied.insert(row.id.clone(), found);
                }
                Err(error) => unread.push(format!("{}: {error}", row.id)),
            }
        }

        let mut parts = Vec::new();
        let mut results = Vec::new();
        let (mut no_repeat, mut units_differ, mut nothing_left) =
            (Vec::new(), Vec::new(), Vec::new());
        page.charts.clear();
        for (budget, components) in &budgets {
            let worked: Vec<_> = components
                .iter()
                .map(|row| {
                    let (how, assumed) = stated(row);
                    let value = studied
                        .get(&row.id)
                        .map(|(spread, _)| *spread)
                        .or_else(|| row.number("value"))
                        .unwrap_or(0.0);
                    let u = standard_uncertainty(value, how);
                    let by = row.number("sensitivity").unwrap_or(1.0);
                    (*row, value, u, u * by, assumed)
                })
                .collect();
            let contributions: Vec<f64> = worked.iter().map(|w| w.3).collect();
            let total = combined(&contributions);
            let share = |contribution: f64| {
                if total > 0.0 {
                    contribution * contribution / (total * total) * 100.0
                } else {
                    0.0
                }
            };
            for (row, value, u, contribution, assumed) in &worked {
                let mut given = field(Some(row), "given").replace('_', " ");
                if let Some(assumed) = assumed {
                    given = format!("{given}, {assumed}");
                }
                if let Some((_, source)) = studied.get(&row.id) {
                    given = format!("{given}, {source}");
                }
                parts.push(TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::Link(row.id.clone()),
                        Cell::text(budget.clone()),
                        Cell::text(field(Some(row), "name")),
                        Cell::text(given),
                        Cell::text(three_figures(*value)),
                        Cell::text(three_figures(*u)),
                        Cell::text(three_figures(*contribution)),
                        Cell::text(format!("{:.1} %", share(*contribution))),
                    ],
                });
            }
            let mut units: Vec<String> = components
                .iter()
                .map(|row| field(Some(row), "unit").trim().to_owned())
                .filter(|unit| !unit.is_empty())
                .collect();
            units.sort();
            units.dedup();
            if units.len() > 1 {
                units_differ.push(format!("{budget}: {}", units.join(", ")));
            }
            if !components
                .iter()
                .any(|row| field(Some(row), "given") == "repeatability")
            {
                no_repeat.push(budget.clone());
            }
            // The tolerance last said on any component of the budget.
            let tolerance = components
                .iter()
                .rev()
                .find_map(|row| row.number("tolerance"))
                .filter(|width| *width > 0.0);
            let expanded = 2.0 * total;
            let left = tolerance.map(|width| width - 2.0 * expanded);
            if let (Some(width), Some(left)) = (tolerance, left) {
                if left <= 0.0 {
                    nothing_left.push(format!(
                        "{budget}: U = {} at each side of a tolerance of {}",
                        three_figures(expanded),
                        three_figures(width)
                    ));
                }
            }
            let id = components[0].id.clone();
            results.push(TableRow {
                id: id.clone(),
                cells: vec![
                    Cell::Link(id),
                    Cell::text(budget.clone()),
                    Cell::text(components.len().to_string()),
                    Cell::text(three_figures(total)),
                    Cell::text(three_figures(expanded)),
                    Cell::text(units.join(", ")),
                    Cell::text(tolerance.map(three_figures).unwrap_or_default()),
                    Cell::text(tolerance.map_or(String::new(), |width| {
                        format!("{:.0} %", 2.0 * expanded / width * 100.0)
                    })),
                    Cell::text(left.map(three_figures).unwrap_or_default()),
                ],
            });
            if Some(budget) == picked.as_ref() {
                page.charts.push(Chart {
                    title: format!("Share of each component: {budget}, %"),
                    points: Vec::new(),
                    lines: Vec::new(),
                    flagged: Vec::new(),
                    bars: vec![ChartSeries {
                        label: "Share".to_owned(),
                        values: worked.iter().map(|w| share(w.3)).collect(),
                        tone: Tone::Blue,
                    }],
                    labels: worked.iter().map(|w| field(Some(w.0), "name")).collect(),
                    forecast: Vec::new(),
                    graph: None,
                    across: Vec::new(),
                });
            }
        }
        if !results.is_empty() {
            page.tables.push(table(
                "Uncertainty of each measurement",
                &[
                    "ID",
                    "Measurement",
                    "Components",
                    "Combined u",
                    "Expanded U (k = 2)",
                    "Unit",
                    "Tolerance",
                    "2U of tolerance",
                    "Left to accept in",
                ],
                results,
            ));
            page.tables.push(table(
                "The budget",
                &[
                    "ID",
                    "Measurement",
                    "Component",
                    "Given as",
                    "Value",
                    "Standard u",
                    "Contribution",
                    "Share",
                ],
                parts,
            ));
        }
        finding(&mut page, "A study cannot be read", unread);
        finding(&mut page, "Nothing of the tolerance is left", nothing_left);
        finding(&mut page, "No repeatability in the budget", no_repeat);
        finding(&mut page, "Units differ within a budget", units_differ);
        if !all.is_empty() {
            finding(
                &mut page,
                "How the uncertainty is counted",
                vec![
                    "Each value is made a standard uncertainty by how it is given: a certificate by its k, limits by the root of 3 (rectangular), 6 (triangular) or 2 (U-shaped), a resolution step by the root of 12, repeatability by the root of the readings averaged.".to_owned(),
                    "The combined uncertainty is the root of the sum of squares of the contributions (each times its sensitivity), taken as independent; U is twice it.".to_owned(),
                    "Left to accept in is the tolerance less U at each side, the default rule of ISO 14253-1 for showing conformance.".to_owned(),
                ],
            );
        }
        Ok(page)
    }

    pub(super) fn page_acceptance_sampling(
        &mut self,
        select: Option<&str>,
    ) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("acceptancesampling", select)?;
        let mut all = rows(&self.query_quality("registry.sampling_plan", None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let percent = |share: f64| format!("{:.1} %", share * 100.0);
        let mut shown = Vec::new();
        let (mut rejects, mut lets) = (Vec::new(), Vec::new());
        for row in &all {
            let Some((lot, sample, accept)) = plan(row) else {
                continue;
            };
            let named = format!("{} {}", row.id, field(Some(row), "name"));
            let level = |name: &str| row.number(name).map(|value| value / 100.0);
            let (good, poor) = (level("aql"), level("ltpd"));
            let at_good = good.map(|p| acceptance(lot, sample, accept, p));
            let at_poor = poor.map(|p| acceptance(lot, sample, accept, p));
            if let Some(chance) = at_good.filter(|chance| *chance < 0.95) {
                rejects.push(format!(
                    "{named}: good lots pass {} of the time",
                    percent(chance)
                ));
            }
            if let Some(chance) = at_poor.filter(|chance| *chance > 0.10) {
                lets.push(format!(
                    "{named}: poor lots pass {} of the time",
                    percent(chance)
                ));
            }
            let smallest = good
                .zip(poor)
                .and_then(|(good, poor)| smallest_plan(good, poor))
                .map(|(sample, accept)| format!("take {sample}, accept {accept}"))
                .unwrap_or_default();
            shown.push(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(field(Some(row), "name")),
                    Cell::text(format!("take {sample}, accept {accept}")),
                    Cell::text(at_good.map(percent).unwrap_or_default()),
                    Cell::text(at_poor.map(percent).unwrap_or_default()),
                    Cell::text(percent(outgoing_limit(lot, sample, accept))),
                    Cell::text(smallest),
                ],
            });
        }
        page.charts.clear();
        let picked = select
            .and_then(|id| all.iter().find(|row| row.id == id))
            .or_else(|| all.first());
        if let Some((row, (lot, sample, accept))) = picked.and_then(|row| Some((row, plan(row)?))) {
            // Far enough to the right to show the poor level, or where little passes.
            let most = row
                .number("ltpd")
                .map_or(0.0, |poor| poor * 2.0)
                .clamp(10.0, 100.0);
            let shares: Vec<f64> = (0..=20).map(|step| most * f64::from(step) / 20.0).collect();
            let line = |label: &str, value: f64, tone: Tone| ChartLine {
                label: label.to_owned(),
                value,
                tone,
            };
            page.charts.push(Chart {
                title: format!(
                    "Chance to accept, %, by defective share: {}",
                    field(Some(row), "name")
                ),
                points: shares
                    .iter()
                    .map(|share| acceptance(lot, sample, accept, share / 100.0) * 100.0)
                    .collect(),
                lines: vec![
                    line("good", 95.0, Tone::Green),
                    line("poor", 10.0, Tone::Orange),
                ],
                flagged: Vec::new(),
                bars: Vec::new(),
                labels: shares.iter().map(|share| format!("{share:.1}")).collect(),
                forecast: Vec::new(),
                graph: None,
                across: Vec::new(),
            });
        }
        if !shown.is_empty() {
            page.tables.push(table(
                "What each plan lets through",
                &[
                    "ID",
                    "Inspected",
                    "Plan",
                    "Good accepted",
                    "Poor accepted",
                    "Worst average outgoing",
                    "Smallest plan for both levels",
                ],
                shown,
            ));
            finding(&mut page, "Good lots are rejected too often", rejects);
            finding(&mut page, "Poor lots get through too often", lets);
            finding(
                &mut page,
                "How the chances are counted",
                vec![
                    "With a lot size the sample is taken from that lot (hypergeometric), without one from a running process (binomial). Good should pass at least 95 times in 100 and poor at most 10.".to_owned(),
                    "Worst average outgoing assumes that rejected lots are sorted and their defectives replaced.".to_owned(),
                    "These are counted from the formulas; they are not the plans or switching rules of ISO 2859 or ANSI/ASQ Z1.4.".to_owned(),
                ],
            );
        }
        Ok(page)
    }
}
