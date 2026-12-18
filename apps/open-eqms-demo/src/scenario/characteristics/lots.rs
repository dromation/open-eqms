//! Stock by lot, issued first in, first out: the oldest lot of a material goes first, and an
//! issue from a newer lot while an older one is still in stock needs a reason, which stays
//! on the record as a deviation. A lot may have a last day of use: after it the lot no longer
//! comes before the others, and issuing from it needs a reason too.

use super::fmea::is_calendar_date;
use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::operations_model::{LOT_ISSUE_TYPE, LOT_TYPE, PRODUCTION_ORDER_TYPE};
use crate::view_model::{ActionForm, FieldArg, FieldKind};

fn date_of(options: &BTreeMap<String, String>) -> Result<String, String> {
    let date = options.get("date").ok_or("--date is required")?;
    if is_calendar_date(date) {
        Ok(date.clone())
    } else {
        Err(format!("--date must be a date YYYY-MM-DD, got {date}"))
    }
}

fn pieces(text: &str, what: &str) -> Result<u64, String> {
    text.parse::<u64>()
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(|| format!("{what} must be a whole number above 0, got {text}"))
}

impl DemoApp {
    pub(in crate::scenario) fn receive_lot_inner(
        &mut self,
        material: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &["lot", "date", "quantity", "location", "supplier", "expires"],
        )?;
        let lot = options
            .get("lot")
            .ok_or("--lot (the lot number) is required")?;
        let date = date_of(&options)?;
        let quantity = pieces(
            options.get("quantity").ok_or("--quantity is required")?,
            "--quantity",
        )?;
        if let Some(expires) = options.get("expires") {
            if !is_calendar_date(expires) {
                return Err(format!(
                    "--expires must be a date YYYY-MM-DD, got {expires}"
                ));
            }
            if *expires < date {
                return Err(format!(
                    "the lot expired on {expires}, before it was received"
                ));
            }
        }
        let known = rows(&self.query_quality(LOT_TYPE, None, None)?)
            .iter()
            .any(|other| {
                other.text("title").as_deref() == Some(material)
                    && other.text("lot").as_deref() == Some(lot.as_str())
            });
        if known {
            return Err(format!("the lot {lot} of {material} is received already"));
        }
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(material)),
            ("lot".to_owned(), text_value(lot)),
            ("received".to_owned(), text_value(&date)),
            (
                "quantity".to_owned(),
                PropertyValue::Number(quantity as f64),
            ),
            (
                "remaining".to_owned(),
                PropertyValue::Number(quantity as f64),
            ),
        ]);
        for name in ["location", "supplier", "expires"] {
            if let Some(value) = options.get(name) {
                properties.insert(name.to_owned(), text_value(value));
            }
        }
        let id = self.create_quality_object(
            LOT_TYPE,
            properties,
            BTreeSet::new(),
            format!("lot {lot} of {material}"),
        )?;
        Ok(format!(
            "created {LOT_TYPE} {id}: lot {lot} of {material}, {quantity} received {date}"
        ))
    }

    pub(in crate::scenario) fn issue_lot_inner(
        &mut self,
        lot_id: &str,
        quantity: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let lot = self.fetch_quality(LOT_TYPE, lot_id)?;
        let options = options(args, &["date", "order", "reason"])?;
        let date = date_of(&options)?;
        let quantity = pieces(quantity, "the quantity")?;
        let remaining = lot.number("remaining").unwrap_or(0.0) as u64;
        if quantity > remaining {
            return Err(format!("{lot_id} has {remaining} left, not {quantity}"));
        }
        let material = lot.text("title").unwrap_or_default();
        let key = (lot.text("received").unwrap_or_default(), lot.id.clone());
        let older = rows(&self.query_quality(LOT_TYPE, None, None)?)
            .into_iter()
            .filter(|other| {
                other.text("title").as_deref() == Some(material.as_str())
                    && other.number("remaining").unwrap_or(0.0) > 0.0
                    // What may no longer be used does not have to go first.
                    && other.text("expires").is_none_or(|expires| expires >= date)
                    && (other.text("received").unwrap_or_default(), other.id.clone()) < key
            })
            .map(|other| other.id)
            .collect::<Vec<_>>();
        let reason = options.get("reason");
        let expired = lot.text("expires").filter(|expires| *expires < date);
        if let (Some(expires), None) = (&expired, reason) {
            return Err(format!(
                "{lot_id} expired on {expires}; do not use it, or give --reason=.."
            ));
        }
        if !older.is_empty() && reason.is_none() {
            return Err(format!(
                "first in, first out: {} of {material} is older and still in stock; issue that first, or give --reason=..",
                older.join(", ")
            ));
        }
        let mut properties = BTreeMap::from([
            ("lot".to_owned(), reference_value(lot_id)),
            (
                "quantity".to_owned(),
                PropertyValue::Number(quantity as f64),
            ),
            ("date".to_owned(), text_value(&date)),
        ]);
        if let Some(order) = options.get("order") {
            self.fetch_quality(PRODUCTION_ORDER_TYPE, order)
                .map_err(|_| format!("{order} is not a production order"))?;
            properties.insert("order".to_owned(), reference_value(order));
        }
        if !older.is_empty() || expired.is_some() {
            let said = reason.map_or("", String::as_str);
            properties.insert(
                "deviation".to_owned(),
                match &expired {
                    Some(expires) => text_value(&format!("expired {expires}: {said}")),
                    None => text_value(said),
                },
            );
        }
        let id = self.create_quality_object(
            LOT_ISSUE_TYPE,
            properties,
            BTreeSet::new(),
            format!("issue of {quantity} from {lot_id}"),
        )?;
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "remaining".to_owned(),
            PropertyChange::Set(PropertyValue::Number((remaining - quantity) as f64)),
        );
        self.update_quality_object(
            &ObjectId::new(lot_id),
            changes,
            "logistics.lot.issue",
            format!("remaining={remaining}"),
            format!("remaining={}", remaining - quantity),
        )?;
        Ok(format!(
            "created {LOT_ISSUE_TYPE} {id}: {quantity} issued from {lot_id} ({material}), {} left{}",
            remaining - quantity,
            match (&expired, older.is_empty()) {
                (Some(_), _) => ", a deviation: the lot had expired",
                (None, false) => ", a deviation from first in, first out",
                (None, true) => "",
            }
        ))
    }

    pub(super) fn lot_forms(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        Ok(Some(match button {
            "Receive lot" => form(
                "Receive a lot",
                "receive-lot",
                vec![
                    text_arg("Material or product"),
                    text_opt("Lot number", "lot", true),
                    text_opt("Received on (YYYY-MM-DD)", "date", true),
                    text_opt("Quantity", "quantity", true),
                    text_opt("Location", "location", false),
                    text_opt("Supplier", "supplier", false),
                    text_opt("Expires on (YYYY-MM-DD)", "expires", false),
                ],
            ),
            "Issue lot" => {
                let id = select.ok_or("There is no lot yet, or none is picked")?;
                let lot = self
                    .fetch_quality(LOT_TYPE, id)
                    .map_err(|_| format!("{id} is not a lot: pick another row"))?;
                form(
                    &format!(
                        "Issue from {id} ({})",
                        lot.text("title").unwrap_or_default()
                    ),
                    "issue-lot",
                    vec![
                        fixed(id),
                        field(
                            &format!(
                                "Quantity (of {:.0} left)",
                                lot.number("remaining").unwrap_or(0.0)
                            ),
                            FieldArg::Positional,
                            FieldKind::Text,
                            "",
                            true,
                        ),
                        text_opt("Date (YYYY-MM-DD)", "date", true),
                        text_opt("For production order", "order", false),
                        text_opt("Reason, if an older lot is left", "reason", false),
                    ],
                )
            }
            _ => return Ok(None),
        }))
    }
}
