//! Production orders and maintenance (demo content, `operations_model`): adding them,
//! reporting how much of an order is done, and moving either through its statuses.

use super::fmea::is_calendar_date;
use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::asset_model::ASSET_OBJECT_TYPE_NAME;
use crate::operations_model::{
    next_statuses, MAINTENANCE_KINDS, MAINTENANCE_TYPE, PRODUCTION_ORDER_TYPE, STATUSES,
};
use crate::view_model::{ActionForm, FieldArg, FieldKind, PickOption};

fn required_date(options: &BTreeMap<String, String>, name: &str) -> Result<String, String> {
    let date = options
        .get(name)
        .cloned()
        .ok_or_else(|| format!("--{name} is required"))?;
    if !is_calendar_date(&date) {
        return Err(format!("--{name} must be a date YYYY-MM-DD, got {date}"));
    }
    Ok(date)
}

fn whole_number(text: &str, what: &str) -> Result<u64, String> {
    text.parse::<u64>()
        .map_err(|_| format!("{what} must be a whole number, got {text}"))
}

/// The icons of the statuses and of the kinds of maintenance.
const STATUS_ICONS: [(&str, &str, &str); 4] = [
    ("planned", "Planned", "clock"),
    ("in_progress", "Start", "progress"),
    ("completed", "Completed", "check"),
    ("cancelled", "Cancel", "cancel"),
];
const KIND_ICONS: [(&str, &str, &str); 3] = [
    ("preventive", "Preventive", "wrench"),
    ("corrective", "Corrective", "crack"),
    ("inspection", "Inspection", "eye"),
];

fn pick(options: &[(&'static str, &'static str, &'static str)]) -> FieldKind {
    FieldKind::Pick {
        options: options
            .iter()
            .map(|(value, label, icon)| PickOption { value, label, icon })
            .collect(),
        free: false,
    }
}

impl DemoApp {
    /// The machines of the register, as a list to choose from.
    pub(super) fn machine_choices(&self) -> Result<Vec<(String, String)>, String> {
        Ok(rows(&self.query_assets_where(None)?)
            .into_iter()
            .filter(|asset| asset.text("asset_class").as_deref() == Some("machine"))
            .map(|asset| {
                let label = format!(
                    "{} {}",
                    asset.id,
                    asset.text("identity_label").unwrap_or_default()
                );
                (asset.id, label.trim().to_owned())
            })
            .collect())
    }

    /// The form of a button of the Operations, Production and Maintenance pages, or `None`
    /// when the button is not one of theirs. `select` is the row the page has selected.
    pub fn operations_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        self.ensure_metadata_registered()?;
        let machines = self.machine_choices()?;
        let machine_field = |default: &str, required: bool| {
            field(
                "Machine",
                FieldArg::Option("machine"),
                FieldKind::Choice(machines.clone()),
                default,
                required,
            )
        };
        let preset = select
            .filter(|id| machines.iter().any(|(machine, _)| machine == id))
            .unwrap_or_default();
        let status_form = |app: &Self,
                           type_name: &str,
                           label: &str,
                           verb: &str,
                           what: &str|
         -> Result<ActionForm, String> {
            let id = select.ok_or_else(|| format!("There is no {what} yet, or none is picked"))?;
            let record = app
                .fetch_quality(type_name, id)
                .map_err(|_| format!("{id} is not a {what}: pick another row"))?;
            let old = record.text("status").unwrap_or_default();
            let next = next_statuses(&old);
            if next.is_empty() {
                return Err(format!("{id} is {}; it stays so", old.replace('_', " ")));
            }
            let options = STATUS_ICONS
                .iter()
                .filter(|(value, _, _)| next.contains(value))
                .copied()
                .collect::<Vec<_>>();
            Ok(form(
                label,
                verb,
                vec![
                    fixed(id),
                    field("New status", FieldArg::Positional, pick(&options), "", true),
                ],
            ))
        };
        Ok(Some(match button {
            "New order" => form(
                "New production order",
                "add-production-order",
                vec![
                    text_arg("Order"),
                    text_opt("Product", "product", true),
                    text_opt("Quantity", "quantity", true),
                    text_opt("Due (YYYY-MM-DD)", "due", true),
                    machine_field(preset, false),
                    text_opt("Customer", "customer", false),
                ],
            ),
            "Report production" => {
                let id = select.ok_or("There is no order yet, or none is picked")?;
                let order = self
                    .fetch_quality(PRODUCTION_ORDER_TYPE, id)
                    .map_err(|_| format!("{id} is not a production order: pick another row"))?;
                let done = order.number("done").unwrap_or(0.0);
                let quantity = order.number("quantity").unwrap_or(0.0);
                form(
                    &format!("Report production of {id}"),
                    "report-production",
                    vec![
                        fixed(id),
                        field(
                            &format!("How many are done (of {quantity:.0})"),
                            FieldArg::Positional,
                            FieldKind::Text,
                            &format!("{done:.0}"),
                            true,
                        ),
                    ],
                )
            }
            "Order status" => status_form(
                self,
                PRODUCTION_ORDER_TYPE,
                "Status of the order",
                "set-order-status",
                "production order",
            )?,
            "New maintenance" => form(
                "New maintenance",
                "add-maintenance",
                vec![
                    text_arg("Task"),
                    machine_field(preset, true),
                    field(
                        "Kind",
                        FieldArg::Option("kind"),
                        pick(&KIND_ICONS),
                        "preventive",
                        true,
                    ),
                    text_opt("Planned for (YYYY-MM-DD)", "planned", true),
                ],
            ),
            "Maintenance status" => status_form(
                self,
                MAINTENANCE_TYPE,
                "Status of the maintenance",
                "set-maintenance-status",
                "maintenance record",
            )?,
            _ => return Ok(None),
        }))
    }

    /// A machine is a registered asset of the class machine.
    pub(super) fn check_machine(&self, id: &str) -> Result<Row, String> {
        let asset = self
            .fetch_object(ASSET_OBJECT_TYPE_NAME, id)
            .map_err(|_| format!("{id} is not registered equipment"))?;
        let class = asset.text("asset_class").unwrap_or_default();
        if class != "machine" {
            return Err(format!(
                "{id} is {}, not a machine",
                class.replace('_', " ")
            ));
        }
        Ok(asset)
    }

    pub(in crate::scenario) fn add_production_order_inner(
        &mut self,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["product", "quantity", "due", "machine", "customer"])?;
        let product = options.get("product").ok_or("--product is required")?;
        let quantity = whole_number(
            options.get("quantity").ok_or("--quantity is required")?,
            "--quantity",
        )?;
        if quantity == 0 {
            return Err("--quantity must be above 0".to_owned());
        }
        let due = required_date(&options, "due")?;
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(title)),
            ("product".to_owned(), text_value(product)),
            (
                "quantity".to_owned(),
                PropertyValue::Number(quantity as f64),
            ),
            ("done".to_owned(), PropertyValue::Number(0.0)),
            ("due".to_owned(), text_value(&due)),
            (
                "status".to_owned(),
                PropertyValue::EnumValue("planned".to_owned()),
            ),
        ]);
        if let Some(machine) = options.get("machine") {
            self.check_machine(machine)?;
            properties.insert("machine".to_owned(), reference_value(machine));
        }
        if let Some(customer) = options.get("customer") {
            properties.insert("customer".to_owned(), text_value(customer));
        }
        let id = self.create_quality_object(
            PRODUCTION_ORDER_TYPE,
            properties,
            BTreeSet::new(),
            format!("production order {title}"),
        )?;
        Ok(format!(
            "created {PRODUCTION_ORDER_TYPE} {id}: {title} ({quantity} x {product}, due {due}, planned)"
        ))
    }

    /// Sets how many of an order are done. The first piece starts a planned order, and the
    /// last one completes it.
    pub(in crate::scenario) fn report_production_inner(
        &mut self,
        order_id: &str,
        done: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let order = self.fetch_quality(PRODUCTION_ORDER_TYPE, order_id)?;
        let status = order.text("status").unwrap_or_default();
        if !matches!(status.as_str(), "planned" | "in_progress") {
            return Err(format!(
                "{order_id} is {status}; nothing can be reported on it"
            ));
        }
        let done = whole_number(done, "the number done")?;
        let quantity = order.number("quantity").unwrap_or(0.0) as u64;
        if done > quantity {
            return Err(format!("{done} is more than the {quantity} ordered"));
        }
        let before = order.number("done").unwrap_or(0.0) as u64;
        if done == before {
            return Err(format!("{order_id} already has {done} done"));
        }
        let new_status = if done == quantity {
            "completed"
        } else if done > 0 {
            "in_progress"
        } else {
            "planned"
        };
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "done".to_owned(),
            PropertyChange::Set(PropertyValue::Number(done as f64)),
        );
        if new_status != status {
            changes.property_changes.insert(
                "status".to_owned(),
                PropertyChange::Set(PropertyValue::EnumValue(new_status.to_owned())),
            );
        }
        self.update_quality_object(
            &ObjectId::new(order_id),
            changes,
            "operations.order.done",
            format!("done={before}"),
            format!("done={done}"),
        )?;
        Ok(format!(
            "{order_id}: {done} of {quantity} done ({new_status})"
        ))
    }

    /// Moves an order or a piece of maintenance to the next status it may have.
    fn set_operations_status(
        &mut self,
        type_name: &str,
        id: &str,
        status: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        if !STATUSES.contains(&status) {
            return Err(format!(
                "status {status} is not allowed; allowed: {}",
                STATUSES.join(", ")
            ));
        }
        let record = self.fetch_quality(type_name, id)?;
        let old = record.text("status").unwrap_or_default();
        if !next_statuses(&old).contains(&status) {
            let next = next_statuses(&old);
            return Err(if next.is_empty() {
                format!("{id} is {old}; it stays so")
            } else {
                format!(
                    "{id} is {old}; it can become {}, not {status}",
                    next.join(" or ")
                )
            });
        }
        if type_name == PRODUCTION_ORDER_TYPE && status == "completed" {
            let (done, quantity) = (
                record.number("done").unwrap_or(0.0),
                record.number("quantity").unwrap_or(0.0),
            );
            if done < quantity {
                return Err(format!(
                    "{id} has {done} of {quantity} done: report the production first"
                ));
            }
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue(status.to_owned())),
        );
        self.update_quality_object(
            &ObjectId::new(id),
            changes,
            "operations.status",
            format!("status={old}"),
            format!("status={status}"),
        )?;
        Ok(format!("{id}: {old} -> {status}"))
    }

    pub(in crate::scenario) fn set_order_status_inner(
        &mut self,
        order_id: &str,
        status: &str,
    ) -> Result<String, String> {
        self.set_operations_status(PRODUCTION_ORDER_TYPE, order_id, status)
    }

    pub(in crate::scenario) fn add_maintenance_inner(
        &mut self,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["machine", "kind", "planned"])?;
        let machine = options.get("machine").ok_or("--machine is required")?;
        self.check_machine(machine)?;
        let kind = required_choice(&options, "kind", &MAINTENANCE_KINDS)?;
        let planned = required_date(&options, "planned")?;
        let id = self.create_quality_object(
            MAINTENANCE_TYPE,
            BTreeMap::from([
                ("title".to_owned(), text_value(title)),
                ("machine".to_owned(), reference_value(machine)),
                ("kind".to_owned(), PropertyValue::EnumValue(kind.clone())),
                ("planned".to_owned(), text_value(&planned)),
                (
                    "status".to_owned(),
                    PropertyValue::EnumValue("planned".to_owned()),
                ),
            ]),
            BTreeSet::new(),
            format!("maintenance {title} on {machine}"),
        )?;
        Ok(format!(
            "created {MAINTENANCE_TYPE} {id}: {title} on {machine} ({kind}, planned {planned})"
        ))
    }

    pub(in crate::scenario) fn set_maintenance_status_inner(
        &mut self,
        id: &str,
        status: &str,
    ) -> Result<String, String> {
        self.set_operations_status(MAINTENANCE_TYPE, id, status)
    }
}
