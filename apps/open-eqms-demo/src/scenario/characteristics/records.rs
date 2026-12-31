//! Receiving inspection, checks of samples, calibration, deliveries and the management
//! review: the records that go from one department to the next.

use super::fmea::is_calendar_date;
use super::workspace::{field, form, text_arg, text_opt};
use super::*;
use crate::operations_model::SALES_ORDER_TYPE;
use crate::records_model::{
    CALIBRATION_RESULTS, CALIBRATION_TYPE, CHECK_KINDS, CHECK_RESULTS, DELIVERY_TYPE,
    RECEIVING_RESULTS, RECEIVING_TYPE, REVIEW_TYPE, SAMPLE_CHECK_TYPE,
};
use crate::view_model::{ActionForm, FieldArg, FieldKind};

fn date(options: &BTreeMap<String, String>, name: &str) -> Result<String, String> {
    let value = options
        .get(name)
        .ok_or_else(|| format!("--{name} is required"))?;
    if is_calendar_date(value) {
        Ok(value.clone())
    } else {
        Err(format!("--{name} must be a date YYYY-MM-DD, got {value}"))
    }
}

fn number(options: &BTreeMap<String, String>, name: &str) -> Result<Option<f64>, String> {
    options
        .get(name)
        .map(|value| {
            value
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
                .ok_or_else(|| format!("--{name} must be a number, got {value}"))
        })
        .transpose()
}

fn whole(options: &BTreeMap<String, String>, name: &str) -> Result<u64, String> {
    let value = options
        .get(name)
        .ok_or_else(|| format!("--{name} is required"))?;
    value
        .parse::<u64>()
        .ok()
        .filter(|number| *number > 0)
        .ok_or_else(|| format!("--{name} must be a whole number above 0, got {value}"))
}

fn copy_text(
    options: &BTreeMap<String, String>,
    properties: &mut BTreeMap<String, PropertyValue>,
    names: &[(&str, &str)],
) {
    for (option, property) in names {
        if let Some(value) = options.get(*option) {
            properties.insert((*property).to_owned(), text_value(value));
        }
    }
}

impl DemoApp {
    pub(in crate::scenario) fn add_receiving_inspection_inner(
        &mut self,
        material: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "supplier",
                "delivery-note",
                "date",
                "delivered",
                "checked",
                "result",
                "findings",
                "inspector",
                "plan",
                "defective",
            ],
        )?;
        let supplier = options.get("supplier").ok_or("--supplier is required")?;
        let date = date(&options, "date")?;
        let delivered = whole(&options, "delivered")?;
        // With a sampling plan the plan says how many pieces are checked and how many of them
        // may be defective.
        let plan = options.get("plan").map(|plan| plan.trim().to_owned());
        let plan = match plan.filter(|plan| !plan.is_empty()) {
            Some(id) => {
                let row = self
                    .fetch_quality("registry.sampling_plan", &id)
                    .map_err(|_| format!("{id} is not a sampling plan"))?;
                let takes = (row.number("sample").unwrap_or(0.0) as u64).min(delivered);
                let accept = row.number("accept").unwrap_or(0.0) as u64;
                Some((id, takes, accept))
            }
            None => None,
        };
        let checked = match &plan {
            Some((_, takes, _)) if !options.contains_key("checked") => *takes,
            _ => whole(&options, "checked")?,
        };
        if checked > delivered {
            return Err(format!(
                "{checked} checked is more than the {delivered} delivered"
            ));
        }
        let defective = match (&plan, options.contains_key("defective")) {
            (None, false) => None,
            // None defective is the common answer.
            _ => Some(
                options
                    .get("defective")
                    .and_then(|value| value.trim().parse::<u64>().ok())
                    .ok_or("--defective must be a whole number, 0 or more")?,
            ),
        };
        if let Some(defective) = defective.filter(|defective| *defective > checked) {
            return Err(format!(
                "{defective} defective is more than the {checked} checked"
            ));
        }
        let by_plan = match (&plan, defective) {
            (Some((id, takes, accept)), Some(defective)) => {
                if checked != *takes {
                    return Err(format!(
                        "plan {id} takes {takes} of these pieces, {checked} checked"
                    ));
                }
                Some(defective > *accept)
            }
            _ => None,
        };
        let result = match by_plan {
            Some(over) if !options.contains_key("result") => {
                RECEIVING_RESULTS[if over { 2 } else { 0 }].to_owned()
            }
            _ => required_choice(&options, "result", &RECEIVING_RESULTS)?,
        };
        if by_plan == Some(true) && result == "accepted" {
            return Err(
                "the plan does not accept this delivery: rejected, or accepted_with_deviation"
                    .to_owned(),
            );
        }
        if result != "accepted" && !options.contains_key("findings") {
            return Err(
                "--findings says what was wrong, when the delivery is not accepted".to_owned(),
            );
        }
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(material)),
            ("supplier".to_owned(), text_value(supplier)),
            ("date".to_owned(), text_value(&date)),
            (
                "delivered".to_owned(),
                PropertyValue::Number(delivered as f64),
            ),
            ("checked".to_owned(), PropertyValue::Number(checked as f64)),
            (
                "result".to_owned(),
                PropertyValue::EnumValue(result.clone()),
            ),
        ]);
        copy_text(
            &options,
            &mut properties,
            &[
                ("delivery-note", "delivery_note"),
                ("findings", "findings"),
                ("inspector", "inspector"),
            ],
        );
        if let Some((id, _, _)) = &plan {
            properties.insert("plan".to_owned(), text_value(id));
        }
        if let Some(defective) = defective {
            properties.insert(
                "defective".to_owned(),
                PropertyValue::Number(defective as f64),
            );
        }
        let id = self.create_quality_object(
            RECEIVING_TYPE,
            properties,
            BTreeSet::new(),
            format!("receiving inspection of {material}"),
        )?;
        Ok(format!(
            "created {RECEIVING_TYPE} {id}: {material} from {supplier}, {checked} of {delivered} checked, {}",
            result.replace('_', " ")
        ))
    }

    pub(in crate::scenario) fn add_sample_check_inner(
        &mut self,
        characteristic: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "kind",
                "subject",
                "sample",
                "date",
                "nominal",
                "lower",
                "upper",
                "measured",
                "unit",
                "result",
                "inspector",
                "note",
                "order",
            ],
        )?;
        let kind = required_choice(&options, "kind", &CHECK_KINDS)?;
        let subject = options
            .get("subject")
            .ok_or("--subject (the product or order) is required")?;
        let sample = options
            .get("sample")
            .ok_or("--sample (the number of the sample) is required")?;
        let date = date(&options, "date")?;
        let (nominal, lower, upper, measured) = (
            number(&options, "nominal")?,
            number(&options, "lower")?,
            number(&options, "upper")?,
            number(&options, "measured")?,
        );
        if let (Some(lower), Some(upper)) = (lower, upper) {
            if lower > upper {
                return Err(format!("--lower {lower} is above --upper {upper}"));
            }
        }
        // A measurement passes when it lies within the limits; a visual check is judged by the inspector.
        let result = if kind == "measurement" {
            let measured = measured.ok_or("a measurement needs --measured")?;
            if lower.is_none() && upper.is_none() {
                return Err(
                    "a measurement needs --lower and/or --upper, the limits it is judged by"
                        .to_owned(),
                );
            }
            let within = lower.is_none_or(|lower| measured >= lower)
                && upper.is_none_or(|upper| measured <= upper);
            let derived = if within { "pass" } else { "fail" };
            if let Some(said) = options.get("result") {
                if said != derived {
                    return Err(format!(
                        "the measurement {measured} is {derived} by its limits, not {said}"
                    ));
                }
            }
            derived.to_owned()
        } else {
            required_choice(&options, "result", &CHECK_RESULTS)?
        };
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(characteristic)),
            ("kind".to_owned(), PropertyValue::EnumValue(kind.clone())),
            ("subject".to_owned(), text_value(subject)),
            ("sample".to_owned(), text_value(sample)),
            ("date".to_owned(), text_value(&date)),
            (
                "result".to_owned(),
                PropertyValue::EnumValue(result.clone()),
            ),
        ]);
        for (name, value) in [
            ("nominal", nominal),
            ("lower", lower),
            ("upper", upper),
            ("measured", measured),
        ] {
            if let Some(value) = value {
                properties.insert(name.to_owned(), PropertyValue::Number(value));
            }
        }
        copy_text(
            &options,
            &mut properties,
            &[
                ("unit", "unit"),
                ("inspector", "inspector"),
                ("note", "note"),
            ],
        );
        if let Some(order) = options.get("order") {
            self.fetch_quality(crate::operations_model::PRODUCTION_ORDER_TYPE, order)
                .map_err(|_| format!("{order} is not a production order"))?;
            properties.insert("order".to_owned(), reference_value(order));
        }
        let id = self.create_quality_object(
            SAMPLE_CHECK_TYPE,
            properties,
            BTreeSet::new(),
            format!("{kind} check of {characteristic} on sample {sample}"),
        )?;
        Ok(format!(
            "created {SAMPLE_CHECK_TYPE} {id}: {characteristic}, sample {sample} of {subject}, {kind} {result}"
        ))
    }

    pub(in crate::scenario) fn add_calibration_inner(
        &mut self,
        equipment: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &["date", "next", "result", "standard", "by", "certificate"],
        )?;
        let done = date(&options, "date")?;
        let next = date(&options, "next")?;
        if next <= done {
            return Err(format!("--next {next} must be after --date {done}"));
        }
        let result = required_choice(&options, "result", &CALIBRATION_RESULTS)?;
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(equipment)),
            ("date".to_owned(), text_value(&done)),
            ("next_due".to_owned(), text_value(&next)),
            (
                "result".to_owned(),
                PropertyValue::EnumValue(result.clone()),
            ),
        ]);
        copy_text(
            &options,
            &mut properties,
            &[
                ("standard", "standard"),
                ("by", "performed_by"),
                ("certificate", "certificate"),
            ],
        );
        let id = self.create_quality_object(
            CALIBRATION_TYPE,
            properties,
            BTreeSet::new(),
            format!("calibration of {equipment}"),
        )?;
        Ok(format!(
            "created {CALIBRATION_TYPE} {id}: {equipment} calibrated {done}, {result}, next {next}"
        ))
    }

    pub(in crate::scenario) fn add_delivery_inner(
        &mut self,
        note_number: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["order", "date", "quantity", "carrier"])?;
        let order_id = options
            .get("order")
            .ok_or("--order (the order of the customer) is required")?;
        let order = self
            .fetch_quality(SALES_ORDER_TYPE, order_id)
            .map_err(|_| format!("{order_id} is not an order of a customer"))?;
        if order.text("status").as_deref() != Some("in_production")
            && order.text("status").as_deref() != Some("open")
        {
            return Err(format!(
                "{order_id} is {}; nothing is delivered on it",
                order.text("status").unwrap_or_default().replace('_', " ")
            ));
        }
        let date = date(&options, "date")?;
        let quantity = whole(&options, "quantity")?;
        let delivered_before = rows(&self.query_quality(DELIVERY_TYPE, None, None)?)
            .iter()
            .filter(|delivery| delivery.text("sales_order").as_deref() == Some(order_id.as_str()))
            .map(|delivery| delivery.number("quantity").unwrap_or(0.0))
            .sum::<f64>();
        let ordered = order.number("quantity").unwrap_or(0.0);
        if delivered_before + quantity as f64 > ordered {
            return Err(format!(
                "{} already delivered and {quantity} more is above the {} ordered",
                delivered_before, ordered
            ));
        }
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(note_number)),
            ("sales_order".to_owned(), reference_value(order_id)),
            ("date".to_owned(), text_value(&date)),
            (
                "quantity".to_owned(),
                PropertyValue::Number(quantity as f64),
            ),
        ]);
        copy_text(&options, &mut properties, &[("carrier", "carrier")]);
        let id = self.create_quality_object(
            DELIVERY_TYPE,
            properties,
            BTreeSet::new(),
            format!("delivery {note_number} on {order_id}"),
        )?;
        // The last pieces close the order.
        let complete = delivered_before + quantity as f64 >= ordered;
        if complete {
            let status = order.text("status").unwrap_or_default();
            let mut path = Vec::new();
            if status == "open" {
                path.push("in_production");
            }
            path.push("delivered");
            for step in path {
                self.set_sales_order_status_inner(order_id, step, &[])?;
            }
        }
        Ok(format!(
            "created {DELIVERY_TYPE} {id}: delivery note {note_number}, {quantity} on {order_id}{}",
            if complete {
                ", the order is delivered"
            } else {
                ""
            }
        ))
    }

    pub(in crate::scenario) fn add_management_review_inner(
        &mut self,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "date",
                "attendees",
                "inputs",
                "decisions",
                "actions",
                "next",
            ],
        )?;
        let held = date(&options, "date")?;
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(title)),
            ("date".to_owned(), text_value(&held)),
        ]);
        if options.contains_key("next") {
            properties.insert("next".to_owned(), text_value(&date(&options, "next")?));
        }
        copy_text(
            &options,
            &mut properties,
            &[
                ("attendees", "attendees"),
                ("inputs", "inputs"),
                ("decisions", "decisions"),
                ("actions", "actions"),
            ],
        );
        let id = self.create_quality_object(
            REVIEW_TYPE,
            properties,
            BTreeSet::new(),
            format!("management review {title}"),
        )?;
        Ok(format!("created {REVIEW_TYPE} {id}: {title}, held {held}"))
    }

    pub(super) fn record_forms(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        let choice = |values: &[&str]| {
            FieldKind::Choice(
                values
                    .iter()
                    .map(|v| ((*v).to_owned(), v.replace('_', " ")))
                    .collect(),
            )
        };
        let opt = |label: &str, name: &'static str, required: bool| text_opt(label, name, required);
        // The sampling plans a delivery can be checked by.
        let mut plans = vec![(String::new(), "(none)".to_owned())];
        if button == "Receiving inspection" {
            self.ensure_metadata_registered()?;
            let mut all = rows(&self.query_quality("registry.sampling_plan", None, None)?);
            all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
            plans.extend(all.iter().map(|row| {
                let name = row.text("name").unwrap_or_default();
                (row.id.clone(), format!("{} {name}", row.id))
            }));
        }
        let mut results = vec![(String::new(), "(by the plan)".to_owned())];
        results.extend(
            RECEIVING_RESULTS
                .iter()
                .map(|v| ((*v).to_owned(), v.replace('_', " "))),
        );
        Ok(Some(match button {
            "Receiving inspection" => form(
                "Receiving inspection",
                "add-receiving-inspection",
                vec![
                    text_arg("Material or product delivered"),
                    opt("Supplier", "supplier", true),
                    opt("Delivery note", "delivery-note", false),
                    opt("Date (YYYY-MM-DD)", "date", true),
                    opt("Pieces delivered", "delivered", true),
                    field(
                        "Sampling plan",
                        FieldArg::Option("plan"),
                        FieldKind::Choice(plans),
                        "",
                        false,
                    ),
                    opt("Pieces checked (or by the plan)", "checked", false),
                    opt("Defective pieces found", "defective", false),
                    field(
                        "Result",
                        FieldArg::Option("result"),
                        FieldKind::Choice(results),
                        "",
                        false,
                    ),
                    opt("Findings (if not accepted)", "findings", false),
                    opt("Inspector", "inspector", false),
                ],
            ),
            "Check a sample" => form(
                "Check of a sample",
                "add-sample-check",
                vec![
                    text_arg("Characteristic checked"),
                    field(
                        "Kind",
                        FieldArg::Option("kind"),
                        choice(&CHECK_KINDS),
                        "visual",
                        true,
                    ),
                    opt("Product or order", "subject", true),
                    opt("Sample number", "sample", true),
                    opt("Date (YYYY-MM-DD)", "date", true),
                    opt("Nominal", "nominal", false),
                    opt("Lower limit", "lower", false),
                    opt("Upper limit", "upper", false),
                    opt("Measured", "measured", false),
                    opt("Unit", "unit", false),
                    field(
                        "Visual result",
                        FieldArg::Option("result"),
                        choice(&CHECK_RESULTS),
                        "",
                        false,
                    ),
                    opt("Inspector", "inspector", false),
                ],
            ),
            "Calibration" => form(
                "Calibration of measuring equipment",
                "add-calibration",
                vec![
                    text_arg("Equipment"),
                    opt("Calibrated on (YYYY-MM-DD)", "date", true),
                    opt("Next due (YYYY-MM-DD)", "next", true),
                    field(
                        "Result",
                        FieldArg::Option("result"),
                        choice(&CALIBRATION_RESULTS),
                        "",
                        true,
                    ),
                    opt("Standard used", "standard", false),
                    opt("Performed by", "by", false),
                    opt("Certificate", "certificate", false),
                ],
            ),
            "New delivery" => {
                let preset = select
                    .filter(|id| self.fetch_quality(SALES_ORDER_TYPE, id).is_ok())
                    .unwrap_or_default();
                let order = field(
                    "Order of the customer (id)",
                    FieldArg::Option("order"),
                    FieldKind::Text,
                    preset,
                    true,
                );
                form(
                    "Delivery to the customer",
                    "add-delivery",
                    vec![
                        text_arg("Delivery note number"),
                        order,
                        opt("Date (YYYY-MM-DD)", "date", true),
                        opt("Pieces delivered", "quantity", true),
                        opt("Carrier", "carrier", false),
                    ],
                )
            }
            "Management review" => form(
                "Management review",
                "add-management-review",
                vec![
                    text_arg("Title"),
                    opt("Held on (YYYY-MM-DD)", "date", true),
                    opt("Attendees", "attendees", false),
                    opt("Inputs (results, claims, audits ...)", "inputs", false),
                    opt("Decisions", "decisions", false),
                    opt("Actions", "actions", false),
                    opt("Next review (YYYY-MM-DD)", "next", false),
                ],
            ),
            _ => return Ok(None),
        }))
    }
}
