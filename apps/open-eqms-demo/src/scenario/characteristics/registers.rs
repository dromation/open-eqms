//! The commands and forms of the FMEA registers (`registers_model`): one pair of commands,
//! `add-record <register> <name> [--field=value]` and `set-record-status <id> <status>`, serves
//! every register, and the forms are made from the table of the registers.

use super::break_even::BreakEven;
use super::workspace::{field, fixed, form, text_opt};
use super::*;
use crate::claims_model::{CAUSE_CATEGORIES, CLAIM_TYPE};
use crate::correctable_model::{correctable_of_slug, correctable_of_type, option_name};
use crate::operations_model::{
    stays_in_use, CUSTOMER_TYPE, DOWNTIME_TYPE, LOT_ISSUE_TYPE, LOT_TYPE, MAINTENANCE_TYPE,
    MEETING_ITEM_TYPE, PRODUCTION_ORDER_TYPE, SALES_ORDER_TYPE, WASTE_TYPE,
};
use crate::records_model::{CALIBRATION_TYPE, DELIVERY_TYPE, RECEIVING_TYPE, SAMPLE_CHECK_TYPE};
use crate::registers_model::{
    filled_by_program, register_of_slug, register_slugs, Register, RegisterField, RegisterKind,
    CORRECT_LABEL,
};
use crate::view_model::{ActionForm, FieldArg, FieldKind};

fn val(row: &Row, name: &str) -> String {
    row.text(name).unwrap_or_default()
}

/// What a field that names a record points at: a register, or a kind of daily work.
fn target_of(slug: &str) -> Result<&'static Register, String> {
    register_of_slug(slug)
        .or_else(|| correctable_of_slug(slug))
        .ok_or_else(|| "unknown register".to_owned())
}

/// The records of a register, in identity order.
fn records(app: &DemoApp, register: &Register) -> Result<Vec<Row>, String> {
    let mut all = rows(&app.query_quality(register.type_name, None, None)?);
    all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
    Ok(all)
}

impl DemoApp {
    pub fn registers_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        if button == CORRECT_LABEL {
            return self.correction_form(select).map(Some);
        }
        let Some(register) = crate::registers_model::all_registers()
            .find(|register| register.new_label == button || register.status_label == button)
        else {
            return Ok(None);
        };
        if register.status_label == button {
            let all = records(self, register)?;
            let id = select
                .filter(|id| all.iter().any(|row| row.id == *id))
                .or_else(|| all.first().map(|row| row.id.as_str()))
                .ok_or_else(|| format!("There is no {} yet", register.singular))?
                .to_owned();
            let statuses = register
                .statuses
                .iter()
                .map(|status| ((*status).to_owned(), (*status).to_owned()))
                .collect::<Vec<_>>();
            if statuses.is_empty() {
                return Err(format!("A {} has no status", register.singular));
            }
            return Ok(Some(form(
                &format!("Status of {} {id}", register.singular),
                "set-record-status",
                vec![
                    fixed(&id),
                    field(
                        "Status",
                        FieldArg::Positional,
                        FieldKind::Choice(statuses),
                        "",
                        true,
                    ),
                ],
            )));
        }
        let mut args = vec![
            fixed(register.slug),
            field(
                register.primary_label,
                FieldArg::Positional,
                FieldKind::Text,
                "",
                true,
            ),
        ];
        for item in register
            .fields
            .iter()
            .filter(|item| !filled_by_program(register.slug, item.name))
        {
            args.push(match item.kind {
                RegisterKind::Text => text_opt(item.label, item.name, item.required),
                RegisterKind::Number(..) => text_opt(item.label, item.name, item.required),
                RegisterKind::Choice(values) => field(
                    item.label,
                    FieldArg::Option(item.name),
                    FieldKind::Choice(
                        values
                            .iter()
                            .map(|value| ((*value).to_owned(), (*value).to_owned()))
                            .collect(),
                    ),
                    if item.name == "result" { "" } else { values[0] },
                    true,
                ),
                RegisterKind::Record(slug) => {
                    let target = register_of_slug(slug).ok_or("unknown register")?;
                    let options = records(self, target)?
                        .iter()
                        .map(|row| {
                            (
                                row.id.clone(),
                                format!("{} {}", row.id, val(row, target.primary)),
                            )
                        })
                        .collect::<Vec<_>>();
                    if options.is_empty() {
                        if item.required {
                            return Err(format!(
                                "There is no {} yet: add one first",
                                target.singular
                            ));
                        }
                        continue;
                    }
                    let mut options = options;
                    if !item.required {
                        options.insert(0, (String::new(), "(none)".to_owned()));
                    }
                    field(
                        item.label,
                        FieldArg::Option(item.name),
                        FieldKind::Choice(options),
                        "",
                        item.required,
                    )
                }
            });
        }
        Ok(Some(form(register.new_label, "add-record", args)))
    }

    /// The form that corrects the picked record, filled with what it says.
    fn correction_form(&mut self, select: Option<&str>) -> Result<ActionForm, String> {
        let id = select.ok_or("Pick the record to correct first")?.to_owned();
        let register = self.register_of_record(&id)?;
        let row = self.fetch_quality(register.type_name, &id)?;
        self.still_open(register.type_name, &id, &row)?;
        let mut args = vec![fixed(&id)];
        // The name of the record: it was said without an option when it was made.
        if register.type_name != CUSTOMER_TYPE && !register.primary.is_empty() {
            args.push(field(
                register.primary_label,
                FieldArg::Option("new-name"),
                FieldKind::Text,
                &val(&row, register.primary),
                false,
            ));
        }
        for item in register
            .fields
            .iter()
            .filter(|item| !filled_by_program(register.slug, item.name))
        {
            let said = row
                .number(item.name)
                .map_or_else(|| val(&row, item.name), |number| number.to_string());
            let kind = match item.kind {
                RegisterKind::Text | RegisterKind::Number(..) => FieldKind::Text,
                RegisterKind::Choice(values) => FieldKind::Choice(
                    values
                        .iter()
                        .map(|value| ((*value).to_owned(), (*value).to_owned()))
                        .collect(),
                ),
                RegisterKind::Record(slug) => {
                    let target = target_of(slug)?;
                    let mut options = records(self, target)?
                        .iter()
                        .map(|row| {
                            (
                                row.id.clone(),
                                format!("{} {}", row.id, val(row, target.primary)),
                            )
                        })
                        .collect::<Vec<_>>();
                    // What need not be there can be left out, also when it was never said.
                    if !item.required {
                        options.insert(0, (String::new(), "(none)".to_owned()));
                    }
                    FieldKind::Choice(options)
                }
            };
            args.push(field(
                item.label,
                FieldArg::Option(option_name(register.slug, item.name)),
                kind,
                &said,
                false,
            ));
        }
        Ok(form(
            &format!("Correct {} {id}", register.singular),
            "set-record",
            args,
        ))
    }

    pub(in crate::scenario) fn add_record_inner(
        &mut self,
        slug: &str,
        name: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let register = register_of_slug(slug)
            .ok_or_else(|| format!("{slug} is not a register; use one of {}", register_slugs()))?;
        let name = name.trim();
        if name.is_empty() {
            return Err(format!(
                "the {} must not be empty",
                register.primary_label.to_lowercase()
            ));
        }
        let allowed = register
            .fields
            .iter()
            .filter(|item| !filled_by_program(register.slug, item.name))
            .map(|item| item.name)
            .collect::<Vec<_>>();
        let given = options(args, &allowed)?;
        if register.unique
            && !self
                .named(register.type_name, register.primary, name)?
                .is_empty()
        {
            return Err(format!("{name} is already a {}", register.singular));
        }
        let mut properties = BTreeMap::from([(register.primary.to_owned(), text_value(name))]);
        for item in register.fields {
            let value = given
                .get(item.name)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty());
            match (item.kind, value) {
                (_, Some(value)) => {
                    let value = self.field_value(item, &value)?;
                    properties.insert(item.name.to_owned(), value);
                }
                // A verdict is never taken because nobody gave one; any other choice starts
                // with its first value.
                (RegisterKind::Choice(_), None)
                    if item.name == "result"
                        || register.type_name == super::MARK_TYPE && item.required =>
                {
                    return Err(format!("--{} is required", item.name));
                }
                (RegisterKind::Choice(values), None) => {
                    properties.insert(
                        item.name.to_owned(),
                        PropertyValue::EnumValue(values[0].to_owned()),
                    );
                }
                (_, None) if item.required => {
                    return Err(format!("--{} is required", item.name));
                }
                (_, None) => {}
            }
        }
        if let Some(status) = register.statuses.first() {
            properties.insert(
                "status".to_owned(),
                PropertyValue::EnumValue((*status).to_owned()),
            );
        }
        if register.slug == crate::tolerance::SLUG {
            self.check_tolerance_range(name, &properties, None)?;
        }
        if register.type_name == super::MARK_TYPE {
            self.check_classified(name)?;
        }
        if register.slug == "sampling-plan" {
            check_plan(&properties)?;
        }
        if register.slug == "guide-step" {
            check_guide_step(&properties)?;
        }
        if register.slug == "uncertainty-component" {
            self.check_component(&properties)?;
        }
        // The gate keeps what the cost model said on the day of the decision: a later change of
        // the model does not rewrite what was decided on.
        if register.slug == "gate-review" {
            if let Some(model) = given.get("costmodel").map(|model| model.trim()) {
                if !model.is_empty() {
                    let row = self.fetch_quality("registry.cost_model", model)?;
                    properties.insert(
                        "at_gate".to_owned(),
                        text_value(&BreakEven::of(&row).line()),
                    );
                }
            }
        }
        let id = self.create_quality_object(
            register.type_name,
            properties,
            BTreeSet::new(),
            format!("{} {name}", register.singular),
        )?;
        Ok(format!("created {} {id}: {name}", register.type_name))
    }

    /// The value of one field as it is stored, or why it cannot be.
    fn field_value(&mut self, item: &RegisterField, value: &str) -> Result<PropertyValue, String> {
        match item.kind {
            RegisterKind::Choice(values) => values
                .contains(&value)
                .then(|| PropertyValue::EnumValue(value.to_owned()))
                .ok_or_else(|| {
                    format!(
                        "--{} must be one of {}, got {value}",
                        item.name,
                        values.join(", ")
                    )
                }),
            RegisterKind::Text => {
                let dated = matches!(item.name, "due" | "date" | "next")
                    || item.label.contains("YYYY-MM-DD");
                if dated && !is_date(value) {
                    return Err(format!("--{} must be a date as YYYY-MM-DD", item.name));
                }
                Ok(text_value(value))
            }
            // A decimal comma is a decimal point.
            RegisterKind::Number(low, high) => value
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|number| (low..=high).contains(number))
                .map(PropertyValue::Number)
                .ok_or_else(|| format!("--{} must be a number from {low} to {high}", item.name)),
            RegisterKind::Record(target) => {
                let target = target_of(target)?;
                self.fetch_quality(target.type_name, value)
                    .map_err(|_| format!("{value} is not a {}", target.singular))?;
                Ok(reference_value(value))
            }
        }
    }

    /// The register the record with this identity is in.
    fn register_of_record(&self, id: &str) -> Result<&'static Register, String> {
        self.quality_objects
            .get(&ObjectId::new(id))
            .and_then(|object| {
                crate::registers_model::register_of_type(&object.type_name)
                    .or_else(|| correctable_of_type(&object.type_name))
            })
            .ok_or_else(|| {
                format!(
                    "{id} is not what is corrected here: click the line to correct in its list first"
                )
            })
    }

    /// Writes over what was entered wrongly, or has changed. What was there before stays in
    /// the history. `--field=-` takes away a value that need not be there.
    pub(in crate::scenario) fn set_record_inner(
        &mut self,
        id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let register = self.register_of_record(id)?;
        let allowed = register
            .fields
            .iter()
            .filter(|item| !filled_by_program(register.slug, item.name))
            .map(|item| option_name(register.slug, item.name))
            .chain((!register.primary.is_empty()).then_some("new-name"))
            .collect::<Vec<_>>();
        if register.type_name == super::MARK_TYPE {
            return Err(
                "a classification is not corrected: enter a new one, the latest holds".to_owned(),
            );
        }
        let mut given = options(args, &allowed)?;
        let row = self.fetch_quality(register.type_name, id)?;
        self.still_open(register.type_name, id, &row)?;
        self.check_correction(register.type_name, id, &row, &mut given)?;
        if register.slug == "gate-review" && given.contains_key("costmodel") {
            return Err(
                "a gate review keeps the figures of its day: record a new gate review".to_owned(),
            );
        }
        let mut changes = ObjectChanges::default();
        let (mut before, mut after) = (Vec::new(), Vec::new());
        let mut properties = BTreeMap::new();
        let mut name = val(&row, register.primary);
        if let Some(new) = given.get("new-name").map(|new| new.trim()) {
            if new.is_empty() || new == "-" {
                return Err(format!(
                    "the {} cannot be taken away",
                    register.primary_label.to_lowercase()
                ));
            }
            if new != name {
                // Only another record can have the name; upper and lower case may change.
                if register.unique
                    && self
                        .named(register.type_name, register.primary, new)?
                        .iter()
                        .any(|other| other.id != id)
                {
                    return Err(format!("{new} is already a {}", register.singular));
                }
                before.push(format!("{}={name}", register.primary));
                after.push(format!("{}={new}", register.primary));
                changes.property_changes.insert(
                    register.primary.to_owned(),
                    PropertyChange::Set(text_value(new)),
                );
                name = new.to_owned();
            }
        }
        for item in register.fields {
            let old = match item.kind {
                RegisterKind::Number(..) => row
                    .number(item.name)
                    .map_or_else(String::new, |number| number.to_string()),
                _ => val(&row, item.name),
            };
            let new = given
                .get(option_name(register.slug, item.name))
                .map(|value| value.trim());
            let change = match new {
                None => None,
                Some("-") if item.required => {
                    return Err(format!("--{} cannot be taken away", item.name));
                }
                Some("-") if old.is_empty() => None,
                Some("-") => Some((PropertyChange::Remove, None, String::new())),
                Some(new) => {
                    let value = self.field_value(item, new)?;
                    let shown = match &value {
                        PropertyValue::Number(number) => number.to_string(),
                        _ => new.to_owned(),
                    };
                    (shown != old).then(|| (PropertyChange::Set(value.clone()), Some(value), shown))
                }
            };
            // What the record will say, for the rules that look at more than one field.
            match &change {
                Some((_, value, _)) => {
                    if let Some(value) = value {
                        properties.insert(item.name.to_owned(), value.clone());
                    }
                }
                None => {
                    if let Some(number) = row.number(item.name) {
                        properties.insert(item.name.to_owned(), PropertyValue::Number(number));
                    } else if let Some(text) = row.text(item.name) {
                        properties.insert(item.name.to_owned(), text_value(&text));
                    }
                }
            }
            if let Some((change, _, shown)) = change {
                before.push(format!("{}={old}", item.name));
                after.push(format!("{}={shown}", item.name));
                changes
                    .property_changes
                    .insert(item.name.to_owned(), change);
            }
        }
        if before.is_empty() {
            return Err(format!("nothing to change: {id} says that already"));
        }
        if register.slug == crate::tolerance::SLUG {
            self.check_tolerance_range(&name, &properties, Some(id))?;
        }
        if register.slug == "sampling-plan" {
            check_plan(&properties)?;
        }
        if register.slug == "guide-step" {
            check_guide_step(&properties)?;
        }
        if register.slug == "uncertainty-component" {
            self.check_component(&properties)?;
        }
        // What is left of a lot moves with what was received.
        if register.type_name == LOT_TYPE {
            if let Some(PropertyValue::Number(quantity)) = properties.get("quantity") {
                let issued =
                    row.number("quantity").unwrap_or(0.0) - row.number("remaining").unwrap_or(0.0);
                changes.property_changes.insert(
                    "remaining".to_owned(),
                    PropertyChange::Set(PropertyValue::Number(quantity - issued)),
                );
            }
        }
        self.update_quality_object(
            &ObjectId::new(id),
            changes,
            "quality.corrected",
            before.join(";"),
            after.join(";"),
        )?;
        if register.type_name == LOT_ISSUE_TYPE {
            if let Some(PropertyValue::Number(quantity)) = properties.get("quantity") {
                self.move_the_stock(&val(&row, "lot"), row.number("quantity"), *quantity)?;
            }
        }
        let closed = if register.type_name == DELIVERY_TYPE {
            self.close_the_order_of(&val(&row, "sales_order"))?
        } else {
            ""
        };
        Ok(format!("{id}: {}{closed}", after.join(", ")))
    }

    /// An issue that took `before` pieces now takes `after`: the difference goes back to the
    /// lot, or comes out of it.
    fn move_the_stock(
        &mut self,
        lot_id: &str,
        before: Option<f64>,
        after: f64,
    ) -> Result<(), String> {
        let before = before.unwrap_or(after);
        if before == after {
            return Ok(());
        }
        let remaining = self
            .fetch_quality(LOT_TYPE, lot_id)?
            .number("remaining")
            .unwrap_or(0.0);
        let left = remaining + before - after;
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "remaining".to_owned(),
            PropertyChange::Set(PropertyValue::Number(left)),
        );
        self.update_quality_object(
            &ObjectId::new(lot_id),
            changes,
            "logistics.lot.issue",
            format!("remaining={remaining}"),
            format!("remaining={left}"),
        )
    }

    /// The last pieces close an order, also when the number of them was corrected.
    fn close_the_order_of(&mut self, order_id: &str) -> Result<&'static str, String> {
        let order = self.fetch_quality(SALES_ORDER_TYPE, order_id)?;
        let status = val(&order, "status");
        if !matches!(status.as_str(), "open" | "in_production")
            || self.delivered_on(order_id, None)? < order.number("quantity").unwrap_or(0.0)
        {
            return Ok("");
        }
        if status == "open" {
            self.set_sales_order_status_inner(order_id, "in_production", &[])?;
        }
        self.set_sales_order_status_inner(order_id, "delivered", &[])?;
        Ok(", the order is delivered")
    }

    /// The pieces delivered on an order, without the delivery `except`.
    fn delivered_on(&mut self, order_id: &str, except: Option<&str>) -> Result<f64, String> {
        Ok(rows(&self.query_quality(DELIVERY_TYPE, None, None)?)
            .iter()
            .filter(|delivery| val(delivery, "sales_order") == order_id)
            .filter(|delivery| Some(delivery.id.as_str()) != except)
            .map(|delivery| delivery.number("quantity").unwrap_or(0.0))
            .sum::<f64>())
    }

    /// Whether the record may still be written over.
    fn still_open(&mut self, type_name: &str, id: &str, row: &Row) -> Result<(), String> {
        let status = val(row, "status");
        let ended = match type_name {
            CLAIM_TYPE => (self.claim_of(id)?.state() == "closed").then_some("closed"),
            PRODUCTION_ORDER_TYPE | SALES_ORDER_TYPE | MAINTENANCE_TYPE => {
                ["completed", "cancelled", "delivered"]
                    .into_iter()
                    .find(|ended| *ended == status)
            }
            _ => None,
        };
        match ended {
            Some(ended) => Err(format!("{id} is {ended}; nothing changes any more")),
            None => Ok(()),
        }
    }

    /// The rules a record of daily work was made under hold for its correction too.
    fn check_correction(
        &mut self,
        type_name: &str,
        id: &str,
        row: &Row,
        given: &mut BTreeMap<String, String>,
    ) -> Result<(), String> {
        let Some(register) = correctable_of_type(type_name) else {
            return Ok(());
        };
        for item in register.fields {
            let option = option_name(register.slug, item.name);
            if let Some(value) = given.get(option) {
                if item.label.contains("YYYY-MM-DD")
                    && value != "-"
                    && crate::calendar::parts(value).is_none()
                {
                    return Err(format!("--{option} must be a date YYYY-MM-DD, got {value}"));
                }
            }
        }
        if type_name == MEETING_ITEM_TYPE {
            if let Some(cause) = given.get("cause").filter(|cause| *cause != "-") {
                if !CAUSE_CATEGORIES.contains(&cause.as_str()) {
                    return Err(format!(
                        "--cause {cause} is not one of {}",
                        CAUSE_CATEGORIES.join(", ")
                    ));
                }
            }
            if let Some(minutes) = given.get("downtime").filter(|minutes| *minutes != "-") {
                minutes
                    .parse::<u64>()
                    .map_err(|_| format!("--downtime must be whole minutes, got {minutes}"))?;
            }
        }
        for counted in ["quantity", "delivered", "checked", "minutes"] {
            let whole_pieces = !matches!(type_name, CLAIM_TYPE);
            if let Some(value) = given.get(counted).filter(|value| *value != "-") {
                if whole_pieces && value.parse::<u64>().is_err() {
                    return Err(format!("--{counted} must be a whole number, got {value}"));
                }
            }
        }
        let whole = given
            .get("quantity")
            .and_then(|value| value.parse::<u64>().ok());
        match type_name {
            WASTE_TYPE => {
                let disposition = will_say(given, row, "disposition", "disposition");
                if stays_in_use(&disposition)
                    && !will_say(given, row, "contractor", "contractor").is_empty()
                {
                    return Err(format!(
                        "{disposition} stays in the plant: take the contractor away with --contractor=-"
                    ));
                }
                Ok(())
            }
            DOWNTIME_TYPE => {
                let minutes = given
                    .get("minutes")
                    .and_then(|value| value.parse::<u64>().ok());
                if minutes.is_some_and(|minutes| minutes > 7 * 24 * 60) {
                    return Err("--minutes must be at most a week (10080)".to_owned());
                }
                Ok(())
            }
            RECEIVING_TYPE => {
                let count = |name: &str| {
                    given
                        .get(name)
                        .and_then(|value| value.parse::<f64>().ok())
                        .or_else(|| row.number(name))
                        .unwrap_or(0.0)
                };
                let (delivered, checked) = (count("delivered"), count("checked"));
                if checked > delivered {
                    return Err(format!(
                        "{checked} checked is more than the {delivered} delivered"
                    ));
                }
                let result = will_say(given, row, "result", "result");
                if result != "accepted" && will_say(given, row, "findings", "findings").is_empty() {
                    return Err(
                        "--findings says what was wrong, when the delivery is not accepted"
                            .to_owned(),
                    );
                }
                Ok(())
            }
            SAMPLE_CHECK_TYPE => check_sample(row, given),
            CALIBRATION_TYPE => {
                let done = will_say(given, row, "date", "date");
                let next = will_say(given, row, "next", "next_due");
                if next <= done {
                    return Err(format!("--next {next} must be after --date {done}"));
                }
                Ok(())
            }
            LOT_TYPE => {
                let issued =
                    row.number("quantity").unwrap_or(0.0) - row.number("remaining").unwrap_or(0.0);
                if let Some(quantity) = whole {
                    if (quantity as f64) < issued {
                        return Err(format!(
                            "--quantity cannot be below the {issued} already issued"
                        ));
                    }
                }
                let received = will_say(given, row, "date", "received");
                let expires = will_say(given, row, "expires", "expires");
                if !expires.is_empty() && expires < received {
                    return Err(format!(
                        "the lot expired on {expires}, before it was received"
                    ));
                }
                let material = given
                    .get("new-name")
                    .map_or_else(|| val(row, "title"), |name| name.trim().to_owned());
                let lot = will_say(given, row, "lot", "lot");
                let taken = rows(&self.query_quality(LOT_TYPE, None, None)?)
                    .iter()
                    .any(|other| {
                        other.id != id
                            && val(other, "title") == material
                            && val(other, "lot") == lot
                    });
                if taken {
                    return Err(format!("the lot {lot} of {material} is received already"));
                }
                Ok(())
            }
            LOT_ISSUE_TYPE => {
                let lot_id = val(row, "lot");
                let lot = self.fetch_quality(LOT_TYPE, &lot_id)?;
                let there =
                    lot.number("remaining").unwrap_or(0.0) + row.number("quantity").unwrap_or(0.0);
                if let Some(quantity) = whole {
                    if quantity as f64 > there {
                        return Err(format!(
                            "{lot_id} had {there} to take this issue from, not {quantity}"
                        ));
                    }
                }
                let date = will_say(given, row, "date", "date");
                let expires = val(&lot, "expires");
                let expired = !expires.is_empty() && expires < date;
                let had = !val(row, "deviation").is_empty();
                let reason = will_say(given, row, "reason", "deviation");
                if had && reason.is_empty() {
                    return Err("the reason of a deviation stays; write it anew instead".to_owned());
                }
                if expired && reason.is_empty() {
                    return Err(format!(
                        "{lot_id} expired on {expires}; give --reason=.. for an issue after that"
                    ));
                }
                if !had && !expired && !reason.is_empty() {
                    return Err("this issue is no deviation, so it takes no --reason".to_owned());
                }
                Ok(())
            }
            DELIVERY_TYPE => {
                let Some(quantity) = whole else {
                    return Ok(());
                };
                let order_id = val(row, "sales_order");
                let order = self.fetch_quality(SALES_ORDER_TYPE, &order_id)?;
                if Some(quantity as f64) != row.number("quantity")
                    && val(&order, "status") == "delivered"
                {
                    return Err(format!(
                        "{order_id} is delivered; the pieces of its deliveries stay"
                    ));
                }
                let others = self.delivered_on(&order_id, Some(id))?;
                let ordered = order.number("quantity").unwrap_or(0.0);
                if others + quantity as f64 > ordered {
                    return Err(format!(
                        "{others} delivered besides and {quantity} is above the {ordered} ordered"
                    ));
                }
                Ok(())
            }
            CUSTOMER_TYPE if given.contains_key("new-name") => Err(
                "the name of a customer stays: claims and orders name the customer by it"
                    .to_owned(),
            ),
            CLAIM_TYPE => {
                // A customer of the list is named as when the claim was entered.
                if let Some(customer) = given.get_mut("customer") {
                    if let Ok(known) = self.customer_by(customer) {
                        *customer = format!("{} ({})", val(&known, "title"), val(&known, "code"));
                    }
                }
                Ok(())
            }
            PRODUCTION_ORDER_TYPE => {
                let done = row.number("done").unwrap_or(0.0);
                if let Some(quantity) = whole {
                    if (quantity as f64) <= done {
                        return Err(format!(
                            "--quantity must stay above the {done} already done"
                        ));
                    }
                }
                let date = |option: &str, name: &str| {
                    given.get(option).map_or_else(
                        || val(row, name),
                        |value| value.trim_matches('-').to_owned(),
                    )
                };
                let (start, end) = (date("start", "planned_start"), date("end", "planned_end"));
                if !start.is_empty() && !end.is_empty() && end < start {
                    return Err(format!("the end {end} is before the start {start}"));
                }
                Ok(())
            }
            SALES_ORDER_TYPE => {
                if let Some(quantity) = whole {
                    let delivered = self.delivered_on(id, None)?;
                    if (quantity as f64) <= delivered {
                        return Err(format!(
                            "--quantity must stay above the {delivered} already delivered"
                        ));
                    }
                }
                if let Some(number) = given.get("new-name") {
                    let taken = rows(&self.query_quality(SALES_ORDER_TYPE, None, None)?)
                        .iter()
                        .any(|other| {
                            other.id != id
                                && val(other, "title") == *number
                                && val(other, "customer") == val(row, "customer")
                        });
                    if taken {
                        return Err(format!(
                            "the order {number} of this customer is recorded already"
                        ));
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub(in crate::scenario) fn set_record_status_inner(
        &mut self,
        id: &str,
        status: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let type_name = self
            .quality_objects
            .get(&ObjectId::new(id))
            .map(|object| object.type_name.clone())
            .ok_or_else(|| format!("{id} is not a record of a register"))?;
        let register = crate::registers_model::register_of_type(&type_name)
            .filter(|register| !register.statuses.is_empty())
            .ok_or_else(|| format!("{id} is not a record of a register that has a status"))?;
        if !register.statuses.contains(&status) {
            return Err(format!(
                "the status must be one of {}, got {status}",
                register.statuses.join(", ")
            ));
        }
        let row = self.fetch_quality(register.type_name, id)?;
        let old = val(&row, "status");
        if old == status {
            return Err(format!("{id} is already {status}"));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue(status.to_owned())),
        );
        self.update_quality_object(
            &ObjectId::new(id),
            changes,
            "quality.status",
            format!("status={old}"),
            format!("status={status}"),
        )?;
        Ok(format!("{id}: {old} > {status}"))
    }
}

impl DemoApp {
    /// What is classified must be a record that is here.
    fn check_classified(&self, id: &str) -> Result<(), String> {
        let known = self
            .quality_objects
            .get(&ObjectId::new(id))
            .is_some_and(|object| object.type_name != super::MARK_TYPE);
        if known {
            Ok(())
        } else {
            Err(format!(
                "{id} is not a record here: give the id of the record to classify"
            ))
        }
    }
}

/// A step of a work instruction must be one the instruction has.
fn check_guide_step(properties: &BTreeMap<String, PropertyValue>) -> Result<(), String> {
    let id = match properties.get("guide") {
        Some(PropertyValue::Text { value, .. } | PropertyValue::EnumValue(value)) => value.trim(),
        _ => "",
    };
    let id = if id.is_empty() {
        crate::guides_model::GUIDE_IDS[0]
    } else {
        id
    };
    let guide = crate::guides_model::guide(id).ok_or("unknown work instruction")?;
    if let Some(PropertyValue::Number(step)) = properties.get("step") {
        if step.fract() != 0.0 || *step < 1.0 || *step > guide.steps.len() as f64 {
            return Err(format!(
                "--step must be a whole number from 1 to {}: {} has that many steps",
                guide.steps.len(),
                guide.title
            ));
        }
    }
    Ok(())
}

/// A sampling plan must be one that can be carried out and counted.
fn check_plan(properties: &BTreeMap<String, PropertyValue>) -> Result<(), String> {
    use crate::metrology_model::{MOST_LOT, MOST_SAMPLE};
    let number = |name: &str| match properties.get(name) {
        Some(PropertyValue::Number(value)) => Some(*value),
        _ => None,
    };
    for name in ["lot", "sample", "accept"] {
        if number(name).is_some_and(|value| value.fract() != 0.0) {
            return Err(format!("--{name} must be a whole number"));
        }
    }
    let sample = number("sample").unwrap_or(0.0);
    if !(1.0..=MOST_SAMPLE as f64).contains(&sample) {
        return Err(format!("--sample must be from 1 to {MOST_SAMPLE}"));
    }
    if number("accept").is_some_and(|accept| accept >= sample) {
        return Err("--accept must be less than the pieces taken".to_owned());
    }
    if number("lot").is_some_and(|lot| lot < sample || lot > MOST_LOT as f64) {
        return Err(format!(
            "--lot must be at least the pieces taken and at most {MOST_LOT}"
        ));
    }
    for name in ["aql", "ltpd"] {
        if number(name).is_some_and(|share| share > 100.0) {
            return Err(format!("--{name} is a percentage, at most 100"));
        }
    }
    Ok(())
}

/// What a field will say after the correction; empty when it is taken away or was never said.
fn will_say(given: &BTreeMap<String, String>, row: &Row, option: &str, name: &str) -> String {
    match given.get(option) {
        Some(value) if value == "-" => String::new(),
        Some(value) => value.trim().to_owned(),
        None => row
            .number(name)
            .map_or_else(|| val(row, name), |number| number.to_string()),
    }
}

/// A measurement is judged by its limits, so its result follows the corrected numbers.
fn check_sample(row: &Row, given: &mut BTreeMap<String, String>) -> Result<(), String> {
    let number = |name: &str| {
        will_say(given, row, name, name)
            .replace(',', ".")
            .parse::<f64>()
            .ok()
    };
    let (lower, upper, measured) = (number("lower"), number("upper"), number("measured"));
    if let (Some(lower), Some(upper)) = (lower, upper) {
        if lower > upper {
            return Err(format!("--lower {lower} is above --upper {upper}"));
        }
    }
    if will_say(given, row, "kind", "kind") != "measurement" {
        return Ok(());
    }
    let measured = measured.ok_or("a measurement needs --measured")?;
    if lower.is_none() && upper.is_none() {
        return Err(
            "a measurement needs --lower and/or --upper, the limits it is judged by".to_owned(),
        );
    }
    let within =
        lower.is_none_or(|lower| measured >= lower) && upper.is_none_or(|upper| measured <= upper);
    let derived = if within { "pass" } else { "fail" };
    // The form sends the old result along; only a result said anew can contradict.
    if let Some(said) = given.get("result") {
        if said != derived && *said != val(row, "result") {
            return Err(format!(
                "the measurement {measured} is {derived} by its limits, not {said}"
            ));
        }
    }
    given.insert("result".to_owned(), derived.to_owned());
    Ok(())
}

/// `YYYY-MM-DD` with a month of 1-12 and a day of 1-31.
pub(super) fn is_date(text: &str) -> bool {
    let parts = text.split('-').collect::<Vec<_>>();
    matches!(parts.as_slice(), [year, month, day]
        if year.len() == 4
            && month.len() == 2
            && day.len() == 2
            && year.chars().all(|c| c.is_ascii_digit())
            && month.parse::<u32>().is_ok_and(|m| (1..=12).contains(&m))
            && day.parse::<u32>().is_ok_and(|d| (1..=31).contains(&d)))
}

impl DemoApp {
    /// The ranges of all tolerance tables.
    fn tolerance_ranges(&mut self) -> Result<Vec<crate::tolerance::Range>, String> {
        self.tolerance_ranges_but(None)
    }

    /// The ranges of all tolerance tables but the one of the record `except`.
    fn tolerance_ranges_but(
        &mut self,
        except: Option<&str>,
    ) -> Result<Vec<crate::tolerance::Range>, String> {
        let register = register_of_slug(crate::tolerance::SLUG).ok_or("unknown register")?;
        Ok(records(self, register)?
            .iter()
            .filter(|row| Some(row.id.as_str()) != except)
            .map(|row| {
                let plus = row.number("plus").unwrap_or_default();
                crate::tolerance::Range {
                    table: val(row, "table").to_owned(),
                    over: row.number("over").unwrap_or_default(),
                    upto: row.number("upto").unwrap_or_default(),
                    plus,
                    minus: row.number("minus").unwrap_or(plus),
                }
            })
            .collect())
    }

    /// The names of the tolerance tables, each once.
    pub(super) fn tolerance_table_names(&mut self) -> Result<Vec<String>, String> {
        let mut names = self
            .tolerance_ranges()?
            .into_iter()
            .map(|range| range.table)
            .collect::<Vec<_>>();
        names.sort();
        names.dedup_by(|a, b| a.to_lowercase() == b.to_lowercase());
        Ok(names)
    }

    /// A component has its value typed or takes it from a study, not both.
    fn check_component(
        &mut self,
        properties: &BTreeMap<String, PropertyValue>,
    ) -> Result<(), String> {
        let text = |name: &str| match properties.get(name) {
            Some(PropertyValue::Text { value, .. } | PropertyValue::EnumValue(value)) => {
                value.trim()
            }
            _ => "",
        };
        let typed = properties.contains_key("value");
        match text("study") {
            "" if typed => Ok(()),
            "" => Err(
                "--value is required, or --study for repeatability or reproducibility".to_owned(),
            ),
            _ if typed => Err(
                "--value is not typed when a study gives it (take it away with --value=-)"
                    .to_owned(),
            ),
            study => self.spread_of_study(study, text("given")).map(|_| ()),
        }
    }

    /// A range of a table must be a range, and no size may have two answers.
    fn check_tolerance_range(
        &mut self,
        table: &str,
        properties: &BTreeMap<String, PropertyValue>,
        except: Option<&str>,
    ) -> Result<(), String> {
        let number = |name: &str| match properties.get(name) {
            Some(PropertyValue::Number(value)) => *value,
            _ => 0.0,
        };
        let (over, upto) = (number("over"), number("upto"));
        if upto <= over {
            return Err(format!("--upto ({upto}) must be above --over ({over})"));
        }
        let overlapping = self
            .tolerance_ranges_but(except)?
            .into_iter()
            .find(|range| {
                range.table.eq_ignore_ascii_case(table) && over < range.upto && upto > range.over
            });
        match overlapping {
            Some(range) => Err(format!(
                "{table} already has the range over {} up to {}",
                range.over, range.upto
            )),
            None => Ok(()),
        }
    }

    /// The requirement as it is to be stored, and what to say about its limits.
    pub(in crate::scenario) fn with_tolerance(
        &mut self,
        requirement: &str,
        table: Option<&str>,
    ) -> Result<(String, String), String> {
        let ranges = self.tolerance_ranges()?;
        let requirement = match table {
            Some(table) => crate::tolerance::with_table(requirement, table, &ranges)?,
            None => requirement.to_owned(),
        };
        let stored = crate::tolerance::resolve(&requirement, &ranges)?;
        let said = crate::tolerance::limits_in_words(&stored);
        Ok((stored, said))
    }
}
