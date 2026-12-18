//! The customers with their codes and the orders they placed (the order documents): what is
//! asked for, by when, and which production order makes it.

use super::fmea::is_calendar_date;
use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::operations_model::{
    next_sales_statuses, CUSTOMER_TYPE, PRODUCTION_ORDER_TYPE, SALES_ORDER_TYPE,
};
use crate::view_model::{ActionForm, FieldArg, FieldKind};

impl DemoApp {
    /// The identity of a customer named by its identity or by its code.
    pub(in crate::scenario::characteristics) fn customer_by(
        &self,
        text: &str,
    ) -> Result<Row, String> {
        let all = rows(&self.query_quality(CUSTOMER_TYPE, None, None)?);
        all.into_iter()
            .find(|customer| customer.id == text || customer.text("code").as_deref() == Some(text))
            .ok_or_else(|| format!("{text} is not a customer id or code; add the customer first"))
    }

    pub(in crate::scenario) fn add_customer_inner(
        &mut self,
        name: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["code", "country", "contact", "note"])?;
        let code = options
            .get("code")
            .ok_or("--code (the customer's code) is required")?;
        let taken = rows(&self.query_quality(CUSTOMER_TYPE, None, None)?)
            .iter()
            .any(|customer| customer.text("code").as_deref() == Some(code.as_str()));
        if taken {
            return Err(format!("the code {code} belongs to a customer already"));
        }
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(name)),
            ("code".to_owned(), text_value(code)),
        ]);
        for name in ["country", "contact", "note"] {
            if let Some(value) = options.get(name) {
                properties.insert(name.to_owned(), text_value(value));
            }
        }
        let id = self.create_quality_object(
            CUSTOMER_TYPE,
            properties,
            BTreeSet::new(),
            format!("customer {name}"),
        )?;
        Ok(format!("created {CUSTOMER_TYPE} {id}: {name}, code {code}"))
    }

    /// A prospect becomes a customer: its name, country and contact are taken over, and the
    /// prospect is marked as converted.
    pub(in crate::scenario) fn convert_prospect_inner(
        &mut self,
        id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let register =
            crate::registers_model::register_of_slug("prospect").ok_or("unknown register")?;
        let prospect = self
            .fetch_quality(register.type_name, id)
            .map_err(|_| format!("{id} is not a prospect"))?;
        if prospect.text("status").as_deref() == Some("converted") {
            return Err(format!("{id} is a customer already"));
        }
        let options = options(args, &["code"])?;
        let code = options
            .get("code")
            .ok_or("--code (the customer's code) is required")?;
        let mut given = vec![
            format!("--code={code}"),
            format!("--note=From prospect {id}"),
        ];
        for name in ["country", "contact"] {
            if let Some(value) = prospect.text(name).filter(|value| !value.is_empty()) {
                given.push(format!("--{name}={value}"));
            }
        }
        let name = prospect.text("name").unwrap_or_default();
        let made = self.add_customer_inner(&name, &given)?;
        self.set_record_status_inner(id, "converted")?;
        Ok(format!("{made}; {id} is converted"))
    }

    pub(in crate::scenario) fn add_sales_order_inner(
        &mut self,
        number: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "customer",
                "date",
                "product",
                "product-code",
                "quantity",
                "delivery",
                "order",
            ],
        )?;
        let customer =
            self.customer_by(options.get("customer").ok_or("--customer is required")?)?;
        let product = options.get("product").ok_or("--product is required")?;
        let quantity = options
            .get("quantity")
            .ok_or("--quantity is required")?
            .parse::<u64>()
            .map_err(|_| "--quantity must be a whole number".to_owned())?;
        if quantity == 0 {
            return Err("--quantity must be above 0".to_owned());
        }
        let mut dates = BTreeMap::new();
        for name in ["date", "delivery"] {
            let value = options
                .get(name)
                .ok_or_else(|| format!("--{name} is required"))?;
            if !is_calendar_date(value) {
                return Err(format!("--{name} must be a date YYYY-MM-DD, got {value}"));
            }
            dates.insert(name, value.clone());
        }
        let duplicate = rows(&self.query_quality(SALES_ORDER_TYPE, None, None)?)
            .iter()
            .any(|order| {
                order.text("title").as_deref() == Some(number)
                    && order.text("customer").as_deref() == Some(customer.id.as_str())
            });
        if duplicate {
            return Err(format!(
                "the order {number} of this customer is recorded already"
            ));
        }
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(number)),
            ("customer".to_owned(), reference_value(&customer.id)),
            ("date".to_owned(), text_value(&dates["date"])),
            ("delivery".to_owned(), text_value(&dates["delivery"])),
            ("product".to_owned(), text_value(product)),
            (
                "quantity".to_owned(),
                PropertyValue::Number(quantity as f64),
            ),
            (
                "status".to_owned(),
                PropertyValue::EnumValue("open".to_owned()),
            ),
        ]);
        if let Some(code) = options.get("product-code") {
            properties.insert("product_code".to_owned(), text_value(code));
        }
        if let Some(order) = options.get("order") {
            self.fetch_quality(PRODUCTION_ORDER_TYPE, order)
                .map_err(|_| format!("{order} is not a production order"))?;
            properties.insert("order".to_owned(), reference_value(order));
        }
        let id = self.create_quality_object(
            SALES_ORDER_TYPE,
            properties,
            BTreeSet::new(),
            format!("order {number} of {}", customer.id),
        )?;
        Ok(format!(
            "created {SALES_ORDER_TYPE} {id}: order {number} of {} ({quantity} x {product}, delivery {}, open)",
            customer.text("title").unwrap_or_default(),
            dates["delivery"]
        ))
    }

    pub(in crate::scenario) fn set_sales_order_status_inner(
        &mut self,
        id: &str,
        status: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let record = self.fetch_quality(SALES_ORDER_TYPE, id)?;
        let options = options(args, &["order"])?;
        let old = record.text("status").unwrap_or_default();
        if !next_sales_statuses(&old).contains(&status) {
            return Err(format!(
                "{id} is {}; it can become {}",
                old.replace('_', " "),
                match next_sales_statuses(&old) {
                    [] => "nothing else".to_owned(),
                    next => next.join(" or ").replace('_', " "),
                }
            ));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue(status.to_owned())),
        );
        if let Some(order) = options.get("order") {
            self.fetch_quality(PRODUCTION_ORDER_TYPE, order)
                .map_err(|_| format!("{order} is not a production order"))?;
            changes.property_changes.insert(
                "order".to_owned(),
                PropertyChange::Set(reference_value(order)),
            );
        }
        self.update_quality_object(
            &ObjectId::new(id),
            changes,
            "operations.sales-order.status",
            old.clone(),
            status.to_owned(),
        )?;
        Ok(format!("{id}: {old} -> {status}"))
    }

    pub(super) fn customer_forms(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        Ok(Some(match button {
            "New customer" => form(
                "New customer",
                "add-customer",
                vec![
                    text_arg("Customer"),
                    text_opt("Customer code", "code", true),
                    text_opt("Country", "country", false),
                    text_opt("Contact", "contact", false),
                    text_opt("Note", "note", false),
                ],
            ),
            "Make a customer" => {
                let register = crate::registers_model::register_of_slug("prospect")
                    .ok_or("unknown register")?;
                let mut open = rows(&self.query_quality(register.type_name, None, None)?)
                    .into_iter()
                    .filter(|row| {
                        !matches!(
                            row.text("status").as_deref(),
                            Some("converted" | "not_interested")
                        )
                    })
                    .collect::<Vec<_>>();
                open.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
                if open.is_empty() {
                    return Err(
                        "There is no prospect to convert: add one with New prospect".to_owned()
                    );
                }
                let preset = select
                    .filter(|id| open.iter().any(|row| row.id == *id))
                    .unwrap_or_default();
                let options = open
                    .iter()
                    .map(|row| {
                        (
                            row.id.clone(),
                            format!("{} {}", row.id, row.text("name").unwrap_or_default()),
                        )
                    })
                    .collect::<Vec<_>>();
                form(
                    "Make a customer of a prospect",
                    "convert-prospect",
                    vec![
                        field(
                            "Prospect",
                            FieldArg::Positional,
                            FieldKind::Choice(options),
                            preset,
                            true,
                        ),
                        text_opt("Customer code", "code", true),
                    ],
                )
            }
            "New sales order" => {
                let customers = rows(&self.query_quality(CUSTOMER_TYPE, None, None)?)
                    .into_iter()
                    .map(|customer| {
                        let label = format!(
                            "{} {}",
                            customer.text("code").unwrap_or_default(),
                            customer.text("title").unwrap_or_default()
                        );
                        (customer.id, label)
                    })
                    .collect::<Vec<_>>();
                if customers.is_empty() {
                    return Err("There is no customer yet: add one first".to_owned());
                }
                let preset = select
                    .filter(|id| customers.iter().any(|(customer, _)| customer == id))
                    .unwrap_or_default();
                form(
                    "New order of a customer",
                    "add-sales-order",
                    vec![
                        text_arg("Order number (the customer's)"),
                        field(
                            "Customer",
                            FieldArg::Option("customer"),
                            FieldKind::Choice(customers),
                            preset,
                            true,
                        ),
                        text_opt("Order date (YYYY-MM-DD)", "date", true),
                        text_opt("Product", "product", true),
                        text_opt("Product code", "product-code", false),
                        text_opt("Quantity", "quantity", true),
                        text_opt("Delivery (YYYY-MM-DD)", "delivery", true),
                    ],
                )
            }
            "Sales order status" => {
                let id = select.ok_or("There is no order of a customer yet, or none is picked")?;
                let record = self
                    .fetch_quality(SALES_ORDER_TYPE, id)
                    .map_err(|_| format!("{id} is not an order of a customer: pick another row"))?;
                let old = record.text("status").unwrap_or_default();
                let next = next_sales_statuses(&old);
                if next.is_empty() {
                    return Err(format!("{id} is {}; it stays so", old.replace('_', " ")));
                }
                form(
                    &format!("Status of the order {id}"),
                    "set-sales-order-status",
                    vec![
                        fixed(id),
                        field(
                            "New status",
                            FieldArg::Positional,
                            FieldKind::Choice(
                                next.iter()
                                    .map(|status| ((*status).to_owned(), status.replace('_', " ")))
                                    .collect(),
                            ),
                            "",
                            true,
                        ),
                        text_opt("Production order that makes it", "order", false),
                    ],
                )
            }
            _ => return Ok(None),
        }))
    }
}
