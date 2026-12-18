//! Setting the target of a KPI (demo content, `kpi_model`). A target is added, never
//! changed: the newest of a KPI counts and the earlier ones stay in the history.

use super::workspace::{field, fixed, form, text_opt};
use super::*;
use crate::kpi_model::{definition_of, fits, KPI_TARGET_TYPE};
use crate::view_model::{ActionForm, FieldArg, FieldKind};

fn number(text: &str, what: &str) -> Result<f64, String> {
    text.parse::<f64>()
        .ok()
        .filter(|value| value.is_finite() && *value >= 0.0)
        .ok_or_else(|| format!("{what} must be a number, 0 or more, got {text}"))
}

impl DemoApp {
    /// The target and warning line in force for a KPI: the newest set one, else the
    /// catalogue's. The second value names the record that set it.
    pub(super) fn kpi_target(
        &self,
        kpi: &str,
        targets: &[Row],
    ) -> Option<(f64, f64, Option<String>)> {
        let definition = definition_of(kpi)?;
        let newest = targets
            .iter()
            .filter(|row| row.text("kpi").as_deref() == Some(kpi))
            .max_by(|left, right| crate::ids::in_order(&left.id, &right.id));
        Some(match newest {
            Some(row) => (
                row.number("target").unwrap_or(definition.target),
                row.number("warning").unwrap_or(definition.warning),
                Some(row.id.clone()),
            ),
            None => (definition.target, definition.warning, None),
        })
    }

    pub(in crate::scenario) fn set_kpi_target_inner(
        &mut self,
        kpi: &str,
        target: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["warning"])?;
        let definition = definition_of(kpi).ok_or_else(|| {
            format!(
                "{kpi} is not a KPI; known: {}",
                crate::kpi_model::CATALOGUE
                    .iter()
                    .map(|definition| definition.id)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
        let targets = rows(&self.query_quality(KPI_TARGET_TYPE, None, None)?);
        let (_, current_warning, _) = self.kpi_target(kpi, &targets).expect("a known KPI");
        let target = number(target, "the target")?;
        let warning = match options.get("warning") {
            Some(text) => number(text, "--warning")?,
            None => current_warning,
        };
        if definition.unit == "%" && (target > 100.0 || warning > 100.0) {
            return Err(format!(
                "{kpi} is a share: target and warning are at most 100"
            ));
        }
        if !fits(definition.direction, target, warning) {
            return Err(format!(
                "for {kpi} the warning line must be {} the target; give --warning as well",
                match definition.direction {
                    crate::kpi_model::Direction::HigherIsBetter => "at or below",
                    crate::kpi_model::Direction::LowerIsBetter => "at or above",
                }
            ));
        }
        let id = self.create_quality_object(
            KPI_TARGET_TYPE,
            BTreeMap::from([
                ("kpi".to_owned(), text_value(kpi)),
                ("target".to_owned(), PropertyValue::Number(target)),
                ("warning".to_owned(), PropertyValue::Number(warning)),
            ]),
            BTreeSet::new(),
            format!("target of {kpi}"),
        )?;
        Ok(format!(
            "created {KPI_TARGET_TYPE} {id}: {kpi} target {target}, warning at {warning}"
        ))
    }

    /// The form of "Set target" for the KPI picked on the page.
    pub fn kpi_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        if button != "Set target" {
            return Ok(None);
        }
        let id = select.ok_or("Pick a KPI first")?;
        let definition =
            definition_of(id).ok_or_else(|| format!("{id} is not a KPI: pick another row"))?;
        let targets = rows(&self.query_quality(KPI_TARGET_TYPE, None, None)?);
        let (target, warning, _) = self.kpi_target(id, &targets).expect("a known KPI");
        let side = match definition.direction {
            crate::kpi_model::Direction::HigherIsBetter => "at or below the target",
            crate::kpi_model::Direction::LowerIsBetter => "at or above the target",
        };
        Ok(Some(form(
            &format!("Target of: {}", definition.name),
            "set-kpi-target",
            vec![
                fixed(id),
                field(
                    "Target",
                    FieldArg::Positional,
                    FieldKind::Text,
                    &target.to_string(),
                    true,
                ),
                {
                    let mut warning_field =
                        text_opt(&format!("Warning line ({side})"), "warning", false);
                    if let crate::view_model::FormArg::Field(warning_input) = &mut warning_field {
                        warning_input.default = warning.to_string();
                    }
                    warning_field
                },
            ],
        )))
    }
}
