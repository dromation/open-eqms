//! Production orders and maintenance (demo content, `operations_model`): adding them,
//! reporting how much of an order is done, and moving either through its statuses.

use super::fmea::is_calendar_date;
use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::asset_model::ASSET_OBJECT_TYPE_NAME;
use crate::operations_model::{
    next_statuses, stays_in_use, DISPOSITIONS, DOWNTIME_REASONS, DOWNTIME_TYPE, MAINTENANCE_KINDS,
    MAINTENANCE_TYPE, PRODUCTION_ORDER_TYPE, SCRAP_REASONS, SCRAP_TYPE, SHIFT_OUTCOMES, SHIFT_TYPE,
    STATUSES, WASTE_TYPE,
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

/// The reasons of a list as choices: the value and the words.
fn reason_choices(reasons: &[&str]) -> Vec<(String, String)> {
    reasons
        .iter()
        .map(|reason| ((*reason).to_owned(), reason.replace('_', " ")))
        .collect()
}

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
    /// Records a machine or another piece of equipment from what is known about it. What is
    /// not said is written as `-`: nothing about it is made up.
    pub fn add_equipment(&mut self, name: &str, args: &[String]) -> Result<String, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("the name must not be empty".to_owned());
        }
        let options = options(
            args,
            &[
                "class",
                "location",
                "maker",
                "model",
                "serial",
                "organization",
                "responsible",
                "registered-at",
                "calibration-every",
                "calibration-due",
            ],
        )?;
        let said = |key: &str, otherwise: &str| {
            options
                .get(key)
                .map(|value| value.trim())
                .filter(|value| !value.is_empty())
                .unwrap_or(otherwise)
                .to_owned()
        };
        // Reading the assets needs them to exist: there is nothing to compare the first with.
        let taken = self.query_assets_where(None).is_ok_and(|result| {
            rows(&result).iter().any(|asset| {
                asset
                    .text("identity_label")
                    .is_some_and(|known| known.eq_ignore_ascii_case(name))
            })
        });
        if taken {
            return Err(format!("{name} is already registered"));
        }
        let mut input = RegisterAssetInput::demo();
        input.identity_label = name.to_owned();
        input.asset_class = said("class", "machine");
        input.organization = said("organization", "-");
        input.location = said("location", "-");
        input.manufacturer = said("maker", "-");
        input.model = said("model", "-");
        input.serial_number = said("serial", "-");
        input.responsible_reference = said("responsible", "-");
        input.registered_at = said("registered-at", &input.registered_at);
        // Calibration is required when the interval and the next day are both said.
        (
            input.calibration_required,
            input.calibration_interval_days,
            input.next_calibration_due,
        ) = match (
            options.get("calibration-every").filter(|v| !v.is_empty()),
            options.get("calibration-due").filter(|v| !v.is_empty()),
        ) {
            (None, None) => (false, None, None),
            (Some(every), Some(due)) => {
                let days = every.trim().parse::<f64>().ok().filter(|days| *days > 0.0);
                let days = days.ok_or("--calibration-every is a number of days")?;
                if !is_calendar_date(due) {
                    return Err(format!("--calibration-due must be YYYY-MM-DD, got {due}"));
                }
                (true, Some(days), Some(format!("{due}T00:00:00Z")))
            }
            _ => {
                return Err(
                    "give both --calibration-every and --calibration-due, or neither".to_owned(),
                )
            }
        };
        let class = input.asset_class.clone();
        let outcome = self.register_asset(input);
        if !outcome.is_complete() {
            return Err(outcome.to_cli_report());
        }
        Ok(format!("registered {}: {name}", class.replace('_', " ")))
    }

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
        // A picked stop, order or maintenance stands for the machine it is on.
        let of_record = select.and_then(|id| {
            [DOWNTIME_TYPE, PRODUCTION_ORDER_TYPE, MAINTENANCE_TYPE]
                .into_iter()
                .find_map(|type_name| self.fetch_quality(type_name, id).ok())
                .and_then(|record| record.text("machine"))
        });
        let preset = of_record
            .as_deref()
            .or(select)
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
        if let Some(form) = self.meeting_forms(select, button)? {
            return Ok(Some(form));
        }
        if let Some(form) = self.customer_forms(select, button)? {
            return Ok(Some(form));
        }
        if let Some(form) = self.department_document_forms(button)? {
            return Ok(Some(form));
        }
        if let Some(form) = self.record_forms(select, button)? {
            return Ok(Some(form));
        }
        if let Some(form) = self.lot_forms(select, button)? {
            return Ok(Some(form));
        }
        if let Some(form) = self.strategy_forms(select, button)? {
            return Ok(Some(form));
        }
        // Nothing can be said about a machine before there is one.
        if machines.is_empty() && matches!(button, "New maintenance" | "Report downtime") {
            return Err("There is no machine yet: add one with New machine".to_owned());
        }
        Ok(Some(match button {
            "New machine" => form(
                "New machine",
                "add-equipment",
                vec![
                    text_arg("Name"),
                    text_opt("Location", "location", true),
                    text_opt("Maker", "maker", false),
                    text_opt("Model", "model", false),
                    text_opt("Serial number", "serial", false),
                ],
            ),
            "New gauge" => form(
                "New gauge",
                "add-equipment",
                vec![
                    text_arg("Name"),
                    fixed("--class=measuring_equipment"),
                    text_opt("Maker", "maker", false),
                    text_opt("Model", "model", false),
                    text_opt("Serial number", "serial", false),
                    text_opt("Location", "location", false),
                    text_opt("Calibrate every (days)", "calibration-every", false),
                    text_opt("Next calibration (YYYY-MM-DD)", "calibration-due", false),
                ],
            ),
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
                    text_opt("Work order", "work-order", false),
                    text_opt("Mix", "mix", false),
                    text_opt("Line", "line", false),
                    text_opt("Planned start (YYYY-MM-DD)", "start", false),
                    text_opt("Planned end (YYYY-MM-DD)", "end", false),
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
            "Report shift" => {
                let id = select.ok_or("There is no order yet, or none is picked")?;
                self.fetch_quality(PRODUCTION_ORDER_TYPE, id)
                    .map_err(|_| format!("{id} is not a production order: pick another row"))?;
                form(
                    &format!("Shift on {id}"),
                    "report-shift",
                    vec![
                        fixed(id),
                        text_opt("Date (YYYY-MM-DD)", "date", true),
                        text_opt("Shift (1, 2, 3)", "shift", true),
                        field(
                            "How it went",
                            FieldArg::Option("outcome"),
                            FieldKind::Choice(reason_choices(&SHIFT_OUTCOMES)),
                            "",
                            true,
                        ),
                        text_opt("Pieces made in the shift", "quantity", false),
                        text_opt("Note", "note", false),
                    ],
                )
            }
            "Report scrap" => {
                let id = select.ok_or("There is no order yet, or none is picked")?;
                self.fetch_quality(PRODUCTION_ORDER_TYPE, id)
                    .map_err(|_| format!("{id} is not a production order: pick another row"))?;
                form(
                    &format!("Scrap on {id}"),
                    "report-scrap",
                    vec![
                        fixed(id),
                        field(
                            "Pieces scrapped",
                            FieldArg::Positional,
                            FieldKind::Text,
                            "",
                            true,
                        ),
                        field(
                            "Why",
                            FieldArg::Option("reason"),
                            FieldKind::Choice(reason_choices(&SCRAP_REASONS)),
                            "",
                            true,
                        ),
                        text_opt("Date (YYYY-MM-DD)", "date", false),
                        text_opt("Note", "note", false),
                    ],
                )
            }
            "Record waste" => {
                let id = select.ok_or("There is no scrap report yet, or none is picked")?;
                self.fetch_quality(SCRAP_TYPE, id)
                    .map_err(|_| format!("{id} is not a scrap report: pick another row"))?;
                form(
                    &format!("Waste of {id}"),
                    "record-waste",
                    vec![
                        fixed(id),
                        field(
                            "Mass in kg (measured)",
                            FieldArg::Positional,
                            FieldKind::Text,
                            "",
                            true,
                        ),
                        field(
                            "What became of it",
                            FieldArg::Option("disposition"),
                            FieldKind::Choice(reason_choices(&DISPOSITIONS)),
                            "",
                            true,
                        ),
                        text_opt("Waste stream (e.g. steel chips)", "stream", true),
                        text_opt("Taken away by", "contractor", false),
                    ],
                )
            }
            "Report downtime" => {
                let orders = rows(&self.query_quality(PRODUCTION_ORDER_TYPE, None, None)?)
                    .into_iter()
                    .filter(|order| {
                        matches!(
                            order.text("status").as_deref(),
                            Some("planned" | "in_progress")
                        )
                    })
                    .map(|order| {
                        let label =
                            format!("{} {}", order.id, order.text("title").unwrap_or_default());
                        (order.id, label)
                    })
                    .collect::<Vec<_>>();
                form(
                    "Machine downtime",
                    "report-downtime",
                    vec![
                        field(
                            "Machine",
                            FieldArg::Positional,
                            FieldKind::Choice(machines.clone()),
                            preset,
                            true,
                        ),
                        field(
                            "Minutes stopped",
                            FieldArg::Positional,
                            FieldKind::Text,
                            "",
                            true,
                        ),
                        field(
                            "Why",
                            FieldArg::Option("reason"),
                            FieldKind::Choice(reason_choices(&DOWNTIME_REASONS)),
                            "",
                            true,
                        ),
                        field(
                            "Order that was waiting",
                            FieldArg::Option("order"),
                            FieldKind::Choice(orders),
                            "",
                            false,
                        ),
                        text_opt("Date (YYYY-MM-DD)", "date", false),
                        text_opt("Note", "note", false),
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
        let options = options(
            args,
            &[
                "product",
                "quantity",
                "due",
                "machine",
                "customer",
                "work-order",
                "mix",
                "line",
                "start",
                "end",
            ],
        )?;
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
        for (option, property) in [
            ("work-order", "work_order"),
            ("mix", "mix"),
            ("line", "line"),
        ] {
            if let Some(value) = options.get(option) {
                properties.insert(property.to_owned(), text_value(value));
            }
        }
        for (option, property) in [("start", "planned_start"), ("end", "planned_end")] {
            if options.contains_key(option) {
                let date = required_date(&options, option)?;
                properties.insert(property.to_owned(), text_value(&date));
            }
        }
        if let (Some(start), Some(end)) = (options.get("start"), options.get("end")) {
            if end < start {
                return Err(format!("--end {end} is before --start {start}"));
            }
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

    /// Records how a shift went on an order of the production plan.
    pub(in crate::scenario) fn report_shift_inner(
        &mut self,
        order_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let order = self.fetch_quality(PRODUCTION_ORDER_TYPE, order_id)?;
        if order.text("status").as_deref() == Some("cancelled") {
            return Err(format!(
                "{order_id} is cancelled; nothing can be reported on it"
            ));
        }
        let options = options(args, &["date", "shift", "outcome", "quantity", "note"])?;
        let date = required_date(&options, "date")?;
        let shift = options
            .get("shift")
            .ok_or("--shift is required (1, 2, 3 or a name)")?;
        let outcome = required_choice(&options, "outcome", &SHIFT_OUTCOMES)?;
        let mut properties = BTreeMap::from([
            ("order".to_owned(), reference_value(order_id)),
            ("date".to_owned(), text_value(&date)),
            ("shift".to_owned(), text_value(shift)),
            (
                "outcome".to_owned(),
                PropertyValue::EnumValue(outcome.clone()),
            ),
        ]);
        if let Some(quantity) = options.get("quantity") {
            let pieces = whole_number(quantity, "--quantity")?;
            properties.insert("quantity".to_owned(), PropertyValue::Number(pieces as f64));
        }
        if let Some(note) = options.get("note") {
            properties.insert("note".to_owned(), text_value(note));
        }
        let id = self.create_quality_object(
            SHIFT_TYPE,
            properties,
            BTreeSet::new(),
            format!("shift {shift} of {date} on {order_id}"),
        )?;
        Ok(format!(
            "created {SHIFT_TYPE} {id}: shift {shift} on {date}, {order_id} {}",
            outcome.replace('_', " ")
        ))
    }

    /// Records pieces of an order that were scrapped, and why.
    pub(in crate::scenario) fn report_scrap_inner(
        &mut self,
        order_id: &str,
        quantity: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let order = self.fetch_quality(PRODUCTION_ORDER_TYPE, order_id)?;
        if order.text("status").as_deref() == Some("cancelled") {
            return Err(format!(
                "{order_id} is cancelled; nothing can be reported on it"
            ));
        }
        let pieces = whole_number(quantity, "the number of pieces")?;
        if pieces == 0 {
            return Err("the number of pieces must be above 0".to_owned());
        }
        let options = options(args, &["reason", "note", "date"])?;
        let reason = required_choice(&options, "reason", &SCRAP_REASONS)?;
        let mut properties = BTreeMap::from([
            ("order".to_owned(), reference_value(order_id)),
            ("quantity".to_owned(), PropertyValue::Number(pieces as f64)),
            (
                "reason".to_owned(),
                PropertyValue::EnumValue(reason.clone()),
            ),
        ]);
        if let Some(note) = options.get("note") {
            properties.insert("note".to_owned(), text_value(note));
        }
        if options.contains_key("date") {
            let date = required_date(&options, "date")?;
            if crate::calendar::parts(&date).is_none() {
                return Err(format!("--date must be a date YYYY-MM-DD, got {date}"));
            }
            properties.insert("date".to_owned(), text_value(&date));
        }
        let id = self.create_quality_object(
            SCRAP_TYPE,
            properties,
            BTreeSet::new(),
            format!("scrap of {pieces} on {order_id}"),
        )?;
        Ok(format!(
            "created {SCRAP_TYPE} {id}: {pieces} scrapped on {order_id} ({reason})"
        ))
    }

    /// Records the measured mass of a scrap report and what became of it. Pieces are never
    /// turned into mass: the mass is measured and given. Material that stays in the plant
    /// (reuse, rework) is not waste and has no contractor.
    pub(in crate::scenario) fn record_waste_inner(
        &mut self,
        scrap_id: &str,
        kg: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        self.fetch_quality(SCRAP_TYPE, scrap_id)
            .map_err(|_| format!("{scrap_id} is not a scrap report"))?;
        let mass = kg
            .parse::<f64>()
            .ok()
            .filter(|mass| mass.is_finite())
            .ok_or_else(|| format!("the mass must be a number of kg, got {kg}"))?;
        if mass <= 0.0 || mass > 1_000_000.0 {
            return Err("the mass must be above 0 and at most 1000000 kg".to_owned());
        }
        let options = options(args, &["disposition", "stream", "contractor"])?;
        let disposition = required_choice(&options, "disposition", &DISPOSITIONS)?;
        let stream = options.get("stream").ok_or("--stream is required")?;
        let mut properties = BTreeMap::from([
            ("scrap".to_owned(), reference_value(scrap_id)),
            ("mass_kg".to_owned(), PropertyValue::Number(mass)),
            (
                "disposition".to_owned(),
                PropertyValue::EnumValue(disposition.clone()),
            ),
            ("stream".to_owned(), text_value(stream)),
        ]);
        if let Some(contractor) = options.get("contractor") {
            if stays_in_use(&disposition) {
                return Err(format!(
                    "{disposition} stays in the plant: there is no contractor to take it away"
                ));
            }
            properties.insert("contractor".to_owned(), text_value(contractor));
        }
        let id = self.create_quality_object(
            WASTE_TYPE,
            properties,
            BTreeSet::new(),
            format!("waste of {mass} kg from {scrap_id}"),
        )?;
        Ok(format!(
            "created {WASTE_TYPE} {id}: {mass} kg from {scrap_id} ({disposition}, {stream})"
        ))
    }

    /// Records time a machine stood still, and why.
    pub(in crate::scenario) fn report_downtime_inner(
        &mut self,
        machine_id: &str,
        minutes: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        self.check_machine(machine_id)?;
        let minutes = whole_number(minutes, "the minutes")?;
        if minutes == 0 || minutes > 7 * 24 * 60 {
            return Err("the minutes must be above 0 and at most a week (10080)".to_owned());
        }
        let options = options(args, &["reason", "order", "date", "note"])?;
        let reason = required_choice(&options, "reason", &DOWNTIME_REASONS)?;
        let mut properties = BTreeMap::from([
            ("machine".to_owned(), reference_value(machine_id)),
            ("minutes".to_owned(), PropertyValue::Number(minutes as f64)),
            (
                "reason".to_owned(),
                PropertyValue::EnumValue(reason.clone()),
            ),
        ]);
        if let Some(order_id) = options.get("order") {
            let order = self.fetch_quality(PRODUCTION_ORDER_TYPE, order_id)?;
            if let Some(planned_on) = order.text("machine") {
                if planned_on != machine_id {
                    return Err(format!(
                        "{order_id} is planned on {planned_on}, not on {machine_id}"
                    ));
                }
            }
            properties.insert("order".to_owned(), reference_value(order_id));
        }
        if options.contains_key("date") {
            let date = required_date(&options, "date")?;
            // The next stop is counted from it, so it must be a day there is.
            if crate::calendar::parts(&date).is_none() {
                return Err(format!("--date must be a date YYYY-MM-DD, got {date}"));
            }
            properties.insert("date".to_owned(), text_value(&date));
        }
        if let Some(note) = options.get("note") {
            properties.insert("note".to_owned(), text_value(note));
        }
        let id = self.create_quality_object(
            DOWNTIME_TYPE,
            properties,
            BTreeSet::new(),
            format!("downtime of {minutes} minutes on {machine_id}"),
        )?;
        Ok(format!(
            "created {DOWNTIME_TYPE} {id}: {machine_id} stood {minutes} minutes ({})",
            reason.replace('_', " ")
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
