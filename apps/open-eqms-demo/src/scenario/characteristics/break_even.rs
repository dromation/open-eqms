//! The arithmetic of break-even (PRS-000 Section 49.2), counted the same way on the costing
//! page and at a stage gate.

use super::*;
use crate::view_model::Tone;

/// What one cost model says about the pieces that have to be sold (PRS-000 Section 49.2): the
/// price less what a piece costs, against the fixed costs and tooling. A figure that is not
/// entered is named, never taken as known.
pub(super) struct BreakEven {
    pub variable: Option<f64>,
    pub margin: Option<f64>,
    pub needed: Option<f64>,
    pub volume: Option<f64>,
    pub at_volume: Option<f64>,
    pub state: (&'static str, Tone),
    pub basis: String,
}

impl BreakEven {
    pub fn of(row: &Row) -> Self {
        const PARTS: [(&str, &str); 4] = [
            ("material", "material"),
            ("labour", "work"),
            ("machine", "machine"),
            ("overhead", "overheads"),
        ];
        let given: Vec<f64> = PARTS
            .iter()
            .filter_map(|(name, _)| row.number(name))
            .collect();
        let missing: Vec<&str> = PARTS
            .iter()
            .filter(|(name, _)| row.number(name).is_none())
            .map(|(_, label)| *label)
            .collect();
        let variable = (!given.is_empty()).then(|| given.iter().sum::<f64>());
        let price = row.number("price");
        let margin = price
            .zip(variable)
            .map(|(price, variable)| price - variable);
        let fixed = row.number("fixed");
        let volume = row.number("volume");
        // The smallest whole number of pieces that brings the fixed costs back.
        let needed = margin
            .filter(|margin| *margin > 0.0)
            .zip(fixed)
            .map(|(margin, fixed)| (fixed / margin - 1e-9).ceil().max(0.0));
        let at_volume = margin
            .zip(volume)
            .map(|(margin, volume)| margin * volume - fixed.unwrap_or(0.0))
            .filter(|_| fixed.is_some());
        let state = match (price, variable, margin, fixed, volume, needed) {
            (None, ..) => ("no price", Tone::Blue),
            (_, None, ..) => ("no costs", Tone::Blue),
            (_, _, Some(margin), ..) if margin <= 0.0 => ("never", Tone::Red),
            (_, _, _, None, ..) => ("no fixed costs said", Tone::Blue),
            (_, _, _, _, Some(volume), Some(needed)) if volume >= needed => {
                ("pays off", Tone::Green)
            }
            (_, _, _, _, Some(_), _) => ("short of it", Tone::Orange),
            _ => ("no volume said", Tone::Blue),
        };
        let mut basis = Vec::new();
        if variable.is_some() && !missing.is_empty() {
            basis.push(format!("counted without {}", missing.join(", ")));
        }
        let said_basis = row.text("basis").unwrap_or_default();
        if !said_basis.is_empty() {
            basis.push(said_basis);
        }
        let date = row.text("date").unwrap_or_default();
        if !date.is_empty() {
            basis.push(format!("as of {date}"));
        }
        Self {
            variable,
            margin,
            needed,
            volume,
            at_volume,
            state,
            basis: basis.join("; "),
        }
    }

    /// The figures in one line, as a stage gate keeps them.
    pub fn line(&self) -> String {
        let money = |value: Option<f64>| {
            value.map_or("not known".to_owned(), |value| format!("{value:.2}"))
        };
        let pieces = |value: Option<f64>| {
            value.map_or("not known".to_owned(), |value| format!("{value:.0}"))
        };
        let mut line = format!(
            "cost per piece {}, margin {}, break-even pieces {}, planned {}: {}",
            money(self.variable),
            money(self.margin),
            pieces(self.needed),
            pieces(self.volume),
            self.state.0
        );
        if !self.basis.is_empty() {
            line.push_str(&format!(" ({})", self.basis));
        }
        line
    }
}
