//! Activities of production (demo content, `activity_model`): recording what happened on the
//! line, and tracing the activities of a period to a claim.

use super::fmea::is_calendar_date;
use super::workspace::{field as form_field, form, text_arg, text_opt};
use super::*;
use crate::activity_model::{ACTIVITY_TYPE, KINDS};
use crate::operations_model::PRODUCTION_ORDER_TYPE;
use crate::view_model::{ActionForm, FieldArg, FieldKind, PickOption};

/// The kinds of activity, with their pictures.
const KIND_ICONS: [(&str, &str, &str); 8] = [
    ("start_up", "Start-up", "power"),
    ("running", "Running", "gear"),
    ("tool_change", "Tool change", "wrench"),
    ("cleaning", "Cleaning", "drop"),
    ("adjustment", "Adjustment", "torque"),
    ("material_change", "Material", "cube"),
    ("stop", "Stop", "no-power"),
    ("inspection", "Inspection", "eye"),
];

fn number(options: &BTreeMap<String, String>, name: &str) -> Result<Option<f64>, String> {
    match options.get(name) {
        None => Ok(None),
        Some(text) => text
            .parse::<f64>()
            .ok()
            .filter(|number| number.is_finite() && *number >= 0.0)
            .map(Some)
            .ok_or_else(|| format!("--{name} must be a number of 0 or more, got {text}")),
    }
}

fn date(options: &BTreeMap<String, String>, name: &str) -> Result<String, String> {
    let value = options
        .get(name)
        .cloned()
        .ok_or_else(|| format!("--{name} is required"))?;
    if !is_calendar_date(&value) {
        return Err(format!("--{name} must be a date YYYY-MM-DD, got {value}"));
    }
    Ok(value)
}

impl DemoApp {
    /// Every activity, in the order they happened.
    pub(super) fn read_activities(&self) -> Result<Vec<Row>, String> {
        let mut activities = rows(&self.query_quality(ACTIVITY_TYPE, None, None)?);
        activities.sort_by_key(|row| (row.text("date").unwrap_or_default(), row.id.clone()));
        Ok(activities)
    }

    /// The orders, as a list to choose from.
    fn order_choices(&self) -> Result<Vec<(String, String)>, String> {
        Ok(
            rows(&self.query_quality(PRODUCTION_ORDER_TYPE, None, None)?)
                .into_iter()
                .map(|order| {
                    let label = format!("{} {}", order.id, order.text("title").unwrap_or_default());
                    (order.id, label.trim().to_owned())
                })
                .collect(),
        )
    }

    /// The form of a button of the Activity page, or `None` when the button is not one of its.
    pub fn activity_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        self.ensure_metadata_registered()?;
        Ok(Some(match button {
            "New activity" => {
                let machines = self.machine_choices()?;
                let orders = self.order_choices()?;
                let preset = |choices: &[(String, String)]| {
                    select
                        .filter(|id| choices.iter().any(|(choice, _)| choice == id))
                        .unwrap_or_default()
                        .to_owned()
                };
                form(
                    "New activity",
                    "add-activity",
                    vec![
                        text_arg("What happened"),
                        form_field(
                            "Kind",
                            FieldArg::Option("kind"),
                            FieldKind::Pick {
                                options: KIND_ICONS
                                    .iter()
                                    .map(|(value, label, icon)| PickOption { value, label, icon })
                                    .collect(),
                                free: false,
                            },
                            "running",
                            true,
                        ),
                        text_opt("Date (YYYY-MM-DD)", "date", true),
                        text_opt("Made", "produced", false),
                        text_opt("Scrap", "scrap", false),
                        form_field(
                            "Machine",
                            FieldArg::Option("machine"),
                            FieldKind::Choice(machines.clone()),
                            &preset(&machines),
                            false,
                        ),
                        form_field(
                            "Order",
                            FieldArg::Option("order"),
                            FieldKind::Choice(orders.clone()),
                            &preset(&orders),
                            false,
                        ),
                    ],
                )
            }
            "Trace to claim" => {
                let claims = self
                    .read_claims()?
                    .into_iter()
                    .filter(|view| view.state() != "closed")
                    .map(|view| {
                        let label = format!(
                            "{} {}",
                            view.claim.id,
                            view.claim.text("title").unwrap_or_default()
                        );
                        (view.claim.id, label.trim().to_owned())
                    })
                    .collect::<Vec<_>>();
                if claims.is_empty() {
                    return Err("There is no open claim to trace the activities to".to_owned());
                }
                let preset = select
                    .filter(|id| claims.iter().any(|(claim, _)| claim == id))
                    .unwrap_or_default();
                form(
                    "Trace the activities of a period to a claim",
                    "trace-claim",
                    vec![
                        form_field(
                            "Claim",
                            FieldArg::Positional,
                            FieldKind::Choice(claims),
                            preset,
                            true,
                        ),
                        text_opt("From (YYYY-MM-DD)", "from", true),
                        text_opt("To (YYYY-MM-DD)", "to", true),
                    ],
                )
            }
            _ => return Ok(None),
        }))
    }

    pub(in crate::scenario) fn add_activity_inner(
        &mut self,
        what: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "kind", "date", "order", "machine", "claim", "produced", "scrap", "note",
            ],
        )?;
        let kind = required_choice(&options, "kind", &KINDS)?;
        let when = date(&options, "date")?;
        let produced = number(&options, "produced")?;
        let scrap = number(&options, "scrap")?;
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(what)),
            ("kind".to_owned(), PropertyValue::EnumValue(kind.clone())),
            ("date".to_owned(), text_value(&when)),
        ]);
        if let Some(order) = options.get("order") {
            self.fetch_quality(PRODUCTION_ORDER_TYPE, order)
                .map_err(|_| format!("{order} is not a production order"))?;
            properties.insert("order".to_owned(), reference_value(order));
        }
        if let Some(machine) = options.get("machine") {
            self.check_machine(machine)?;
            properties.insert("machine".to_owned(), reference_value(machine));
        }
        if let Some(claim) = options.get("claim") {
            let view = self.claim_of(claim)?;
            if view.claim.id != *claim {
                return Err(format!("{claim} is not a claim"));
            }
            properties.insert("claim".to_owned(), reference_value(claim));
        }
        if let Some(produced) = produced {
            properties.insert("produced".to_owned(), PropertyValue::Number(produced));
        }
        if let Some(scrap) = scrap {
            properties.insert("scrap".to_owned(), PropertyValue::Number(scrap));
        }
        if let Some(note) = options.get("note") {
            properties.insert("note".to_owned(), text_value(note));
        }
        let id = self.create_quality_object(
            ACTIVITY_TYPE,
            properties,
            BTreeSet::new(),
            format!("activity {what} on {when}"),
        )?;
        Ok(format!(
            "created {ACTIVITY_TYPE} {id}: {what} ({}, {when}, made {}, scrap {})",
            kind.replace('_', " "),
            produced.unwrap_or(0.0),
            scrap.unwrap_or(0.0)
        ))
    }

    /// Traces the activities of a period (and of an order or a machine, when given) to a
    /// claim. An activity already traced to another claim stays with it.
    pub(in crate::scenario) fn trace_claim_inner(
        &mut self,
        claim_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["from", "to", "order", "machine"])?;
        let from = date(&options, "from")?;
        let to = date(&options, "to")?;
        if from > to {
            return Err(format!("--from {from} is after --to {to}"));
        }
        let view = self
            .read_claims()?
            .into_iter()
            .find(|view| view.claim.id == claim_id)
            .ok_or_else(|| format!("{claim_id} is not a claim"))?;
        if view.state() == "closed" {
            return Err(format!("{claim_id} is closed; nothing changes any more"));
        }
        let wanted = |row: &Row| {
            let when = row.text("date").unwrap_or_default();
            when >= from
                && when <= to
                && options
                    .get("order")
                    .is_none_or(|order| row.text("order").as_deref() == Some(order.as_str()))
                && options
                    .get("machine")
                    .is_none_or(|machine| row.text("machine").as_deref() == Some(machine.as_str()))
        };
        let in_period = self
            .read_activities()?
            .into_iter()
            .filter(|row| wanted(row))
            .collect::<Vec<_>>();
        if in_period.is_empty() {
            return Err(format!("no activity from {from} to {to}"));
        }
        let (mut traced, mut elsewhere) = (0, 0);
        for row in in_period {
            match row.text("claim") {
                Some(other) if other == claim_id => {}
                Some(_) => elsewhere += 1,
                None => {
                    let mut changes = ObjectChanges::default();
                    changes.property_changes.insert(
                        "claim".to_owned(),
                        PropertyChange::Set(reference_value(claim_id)),
                    );
                    self.update_quality_object(
                        &ObjectId::new(&row.id),
                        changes,
                        "operations.activity.trace",
                        "claim=".to_owned(),
                        format!("claim={claim_id}"),
                    )?;
                    traced += 1;
                }
            }
        }
        Ok(format!(
            "{claim_id}: {traced} activities traced ({elsewhere} left with another claim)"
        ))
    }
}
