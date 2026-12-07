//! Key performance indicators: what is measured, which way is better, and the target a
//! value is judged against. The Baseline separates the two jobs: statistics calculate,
//! KPIs evaluate a statistic against a configured target. This module is the second job as
//! plain rules; the values themselves are counted from named records by the page that shows
//! them, so every figure can be traced to the records behind it (PRS-000, traceable scores).
//!
//! Demo-level, like `spc_model`: the KPI Engine of the Baseline has no SPEC yet.

use crate::evidence_model::{definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

/// A target set by the user for one KPI; the newest of a KPI wins, the older ones stay in
/// the history.
pub const KPI_TARGET_TYPE: &str = "kpi.target";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    HigherIsBetter,
    LowerIsBetter,
}

/// One KPI of the catalogue, with the target it starts with.
#[derive(Clone, Copy, Debug)]
pub struct Definition {
    pub id: &'static str,
    pub area: &'static str,
    pub name: &'static str,
    /// `%` for a share, `` for a count.
    pub unit: &'static str,
    pub direction: Direction,
    pub target: f64,
    /// Where watching turns into off target: below it (higher is better) or above it.
    pub warning: f64,
    pub how: &'static str,
}

use Direction::{HigherIsBetter, LowerIsBetter};

pub const CATALOGUE: [Definition; 13] = [
    Definition {
        id: "risk-ap-high",
        area: "Quality",
        name: "Risks of priority High",
        unit: "",
        direction: LowerIsBetter,
        target: 0.0,
        warning: 2.0,
        how: "FMEA lines whose Action Priority is H",
    },
    Definition {
        id: "actions-done",
        area: "Quality",
        name: "Actions done",
        unit: "%",
        direction: HigherIsBetter,
        target: 90.0,
        warning: 70.0,
        how: "actions completed or closed, of all actions that are not cancelled",
    },
    Definition {
        id: "actions-validated",
        area: "Quality",
        name: "Done actions proved effective",
        unit: "%",
        direction: HigherIsBetter,
        target: 90.0,
        warning: 60.0,
        how: "done actions whose newest validation says effective, of all done actions",
    },
    Definition {
        id: "control-gaps",
        area: "Quality",
        name: "Special characteristics without a control",
        unit: "",
        direction: LowerIsBetter,
        target: 0.0,
        warning: 1.0,
        how: "active legal, safety, special or critical characteristics with no control in the Control Plan",
    },
    Definition {
        id: "gauges-in-service",
        area: "Quality",
        name: "Gauges in service",
        unit: "%",
        direction: HigherIsBetter,
        target: 100.0,
        warning: 90.0,
        how: "controls whose named gauge is in service, of the controls that name a gauge",
    },
    Definition {
        id: "cpk-capable",
        area: "Quality",
        name: "Characteristics with Cpk of 1.33 or more",
        unit: "%",
        direction: HigherIsBetter,
        target: 80.0,
        warning: 50.0,
        how: "charted characteristics with limits whose Cpk is at least 1.33, of those with a Cpk",
    },
    Definition {
        id: "ppk-falling",
        area: "Quality",
        name: "Characteristics whose Ppk is falling",
        unit: "",
        direction: LowerIsBetter,
        target: 0.0,
        warning: 1.0,
        how: "charted characteristics whose running Ppk (of 10 values at a time) is falling toward not capable",
    },
    Definition {
        id: "msa-acceptable",
        area: "Quality",
        name: "Measurement systems not rejected",
        unit: "%",
        direction: HigherIsBetter,
        target: 100.0,
        warning: 80.0,
        how: "Gage R&R studies at 30% or less, of all studies",
    },
    Definition {
        id: "machines-available",
        area: "Operations",
        name: "Machines available",
        unit: "%",
        direction: HigherIsBetter,
        target: 90.0,
        warning: 75.0,
        how: "machines neither in maintenance nor out of service, of all machines",
    },
    Definition {
        id: "corrective-open",
        area: "Operations",
        name: "Corrective maintenance open",
        unit: "",
        direction: LowerIsBetter,
        target: 0.0,
        warning: 1.0,
        how: "corrective maintenance that is planned or in progress",
    },
    Definition {
        id: "orders-blocked",
        area: "Operations",
        name: "Orders on a stopped machine",
        unit: "",
        direction: LowerIsBetter,
        target: 0.0,
        warning: 1.0,
        how: "open orders planned on a machine that is in maintenance or out of service",
    },
    Definition {
        id: "first-pass-yield",
        area: "Operations",
        name: "First-pass yield",
        unit: "%",
        direction: HigherIsBetter,
        target: 95.0,
        warning: 90.0,
        how: "what the recorded activities made without scrap, of all they made",
    },
    Definition {
        id: "scrap-stands-out",
        area: "Operations",
        name: "Activities whose scrap stands out",
        unit: "",
        direction: LowerIsBetter,
        target: 0.0,
        warning: 1.0,
        how: "recorded activities whose share of scrap is more than twice the share of all (see the Activity Graph)",
    },
];

pub fn definition_of(id: &str) -> Option<&'static Definition> {
    CATALOGUE.iter().find(|definition| definition.id == id)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    OnTarget,
    Watch,
    OffTarget,
    NoData,
}

impl State {
    pub fn text(self) -> &'static str {
        match self {
            State::OnTarget => "on target",
            State::Watch => "watch",
            State::OffTarget => "off target",
            State::NoData => "no data",
        }
    }
}

/// A value against a target and a warning line.
pub fn evaluate(direction: Direction, target: f64, warning: f64, value: Option<f64>) -> State {
    let Some(value) = value else {
        return State::NoData;
    };
    match direction {
        HigherIsBetter if value >= target => State::OnTarget,
        HigherIsBetter if value >= warning => State::Watch,
        LowerIsBetter if value <= target => State::OnTarget,
        LowerIsBetter if value <= warning => State::Watch,
        _ => State::OffTarget,
    }
}

/// Whether a target and a warning line fit the direction: for a KPI where higher is better
/// the warning line is not above the target, for one where lower is better not below it.
pub fn fits(direction: Direction, target: f64, warning: f64) -> bool {
    match direction {
        HigherIsBetter => warning <= target,
        LowerIsBetter => warning >= target,
    }
}

pub fn kpi_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![definition(
        KPI_TARGET_TYPE,
        vec![
            text("kpi", true),
            prop("target", PropertyValueKind::Number, true),
            prop("warning", PropertyValueKind::Number, true),
        ],
    )]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_judged_against_its_target_and_warning_line() {
        let higher = |value| evaluate(HigherIsBetter, 90.0, 70.0, Some(value));
        assert_eq!(higher(95.0), State::OnTarget);
        assert_eq!(higher(90.0), State::OnTarget);
        assert_eq!(higher(80.0), State::Watch);
        assert_eq!(higher(70.0), State::Watch);
        assert_eq!(higher(69.9), State::OffTarget);
        let lower = |value| evaluate(LowerIsBetter, 0.0, 2.0, Some(value));
        assert_eq!(lower(0.0), State::OnTarget);
        assert_eq!(lower(2.0), State::Watch);
        assert_eq!(lower(3.0), State::OffTarget);
        assert_eq!(evaluate(LowerIsBetter, 0.0, 2.0, None), State::NoData);
    }

    #[test]
    fn the_catalogue_is_consistent() {
        let mut ids = CATALOGUE
            .iter()
            .map(|definition| definition.id)
            .collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CATALOGUE.len());
        for definition in &CATALOGUE {
            assert!(
                fits(definition.direction, definition.target, definition.warning),
                "{}",
                definition.id
            );
            assert!(definition.unit != "%" || definition.target <= 100.0);
            assert_eq!(
                definition_of(definition.id).map(|found| found.id),
                Some(definition.id)
            );
        }
        assert!(fits(HigherIsBetter, 90.0, 70.0) && !fits(HigherIsBetter, 70.0, 90.0));
        assert!(fits(LowerIsBetter, 0.0, 2.0) && !fits(LowerIsBetter, 2.0, 0.0));
        assert!(definition_of("nothing").is_none());
    }
}
