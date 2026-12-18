//! The notices and the decisions of a claim (demo content, `claims_model`): the notice of poor
//! quality that tells the people of the line what was claimed, and the decision of the claims
//! team (justified or not, the credit note, the corrective actions, 8D demanded or not). Both
//! are made from what the claim and the production order it is linked to already hold; nothing
//! is typed twice. Their text is worked out when a page is shown, never stored.

use super::claims::ClaimView;
use super::fmea::is_calendar_date;
use super::*;
use crate::claims_model::{
    pattern_name, CLAIM_DECISION_TYPE, CLAIM_NOTICE_TYPE, NOTICE_KINDS, PATTERN_IDS,
};
use crate::operations_model::PRODUCTION_ORDER_TYPE;

fn dated(options: &BTreeMap<String, String>) -> Result<String, String> {
    let date = options.get("date").ok_or("--date is required")?;
    if !is_calendar_date(date) {
        return Err(format!("--date must be a date YYYY-MM-DD, got {date}"));
    }
    Ok(date.clone())
}

impl ClaimView {
    /// What the production order the claim is linked to says: its title, product and what was
    /// made, when the claim has one.
    pub(super) fn order_of(&self, app: &DemoApp) -> Option<Row> {
        let id = self.claim.text("order")?;
        app.fetch_quality(PRODUCTION_ORDER_TYPE, &id).ok()
    }
}

impl DemoApp {
    pub(in crate::scenario) fn issue_notice_inner(
        &mut self,
        claim_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["kind", "date", "content", "informed", "by"])?;
        let date = dated(&options)?;
        let kind = options.get("kind").map_or("claim", String::as_str);
        if !NOTICE_KINDS.contains(&kind) {
            return Err(format!(
                "--kind {kind} is not a kind of notice; kinds: {}",
                NOTICE_KINDS.join(", ")
            ));
        }
        let view = self.claim_of(claim_id)?;
        if view.claim.id != claim_id {
            return Err(format!("{claim_id} is not a claim"));
        }
        // The number counts the notices of the year: 1-2026, 2-2026, ...
        let year = &date[..4];
        let issued = rows(&self.query_quality(CLAIM_NOTICE_TYPE, None, None)?)
            .iter()
            .filter(|notice| notice.text("date").is_some_and(|d| d.starts_with(year)))
            .count();
        let number = format!("{}-{year}", issued + 1);
        let content = options.get("content").cloned().unwrap_or_else(|| {
            let what = view.claim.text("description").unwrap_or_default();
            if what.is_empty() {
                view.claim.text("title").unwrap_or_default()
            } else {
                what
            }
        });
        let mut properties = BTreeMap::from([
            ("claim".to_owned(), reference_value(claim_id)),
            ("number".to_owned(), text_value(&number)),
            ("kind".to_owned(), PropertyValue::EnumValue(kind.to_owned())),
            ("date".to_owned(), text_value(&date)),
            ("content".to_owned(), text_value(&content)),
        ]);
        for (option, name) in [("informed", "informed"), ("by", "prepared_by")] {
            if let Some(text) = options.get(option) {
                properties.insert(name.to_owned(), text_value(text));
            }
        }
        // What was made comes from the production order, what was claimed from the claim.
        if let Some(order) = view.order_of(self) {
            if let Some(made) = order.number("done") {
                properties.insert("produced".to_owned(), PropertyValue::Number(made));
            }
        }
        if let Some(claimed) = view.claim.number("quantity") {
            properties.insert("claimed".to_owned(), PropertyValue::Number(claimed));
        }
        let id = self.create_quality_object(
            CLAIM_NOTICE_TYPE,
            properties,
            BTreeSet::new(),
            format!("notice {number} of claim {claim_id}"),
        )?;
        Ok(format!(
            "created {CLAIM_NOTICE_TYPE} {id}: notice of poor quality {number} ({kind}) for {claim_id}"
        ))
    }

    pub(in crate::scenario) fn record_decision_inner(
        &mut self,
        claim_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "date",
                "justified",
                "credit",
                "actions",
                "eight-d",
                "defect",
            ],
        )?;
        let date = dated(&options)?;
        let justified = options.get("justified").ok_or("--justified is required")?;
        if !matches!(justified.as_str(), "yes" | "no") {
            return Err(format!("--justified must be yes or no, got {justified}"));
        }
        let view = self.claim_of(claim_id)?;
        if view.claim.id != claim_id {
            return Err(format!("{claim_id} is not a claim"));
        }
        let defect = match options.get("defect") {
            Some(named) if PATTERN_IDS.contains(&named.as_str()) => named.clone(),
            Some(named) => {
                return Err(format!(
                    "--defect {named} is not a pattern; patterns: {}",
                    PATTERN_IDS.join(", ")
                ))
            }
            None => view.pattern(),
        };
        let eight_d = options
            .get("eight-d")
            .map_or("not_required", String::as_str);
        if !matches!(eight_d, "required" | "not_required") {
            return Err(format!(
                "--eight-d must be required or not_required, got {eight_d}"
            ));
        }
        let credit = match options.get("credit") {
            None => None,
            Some(text) => Some(
                text.parse::<f64>()
                    .ok()
                    .filter(|number| number.is_finite() && *number >= 0.0)
                    .ok_or_else(|| format!("--credit must be a number of 0 or more, got {text}"))?,
            ),
        };
        if justified == "yes" && credit.is_none() {
            return Err("a justified claim needs --credit (0 when there is none)".to_owned());
        }
        let mut properties = BTreeMap::from([
            ("claim".to_owned(), reference_value(claim_id)),
            ("date".to_owned(), text_value(&date)),
            (
                "justified".to_owned(),
                PropertyValue::EnumValue(justified.clone()),
            ),
            ("defect".to_owned(), PropertyValue::EnumValue(defect)),
            (
                "eight_d".to_owned(),
                PropertyValue::EnumValue(eight_d.to_owned()),
            ),
        ]);
        if let Some(credit) = credit {
            properties.insert("credit".to_owned(), PropertyValue::Number(credit));
        }
        if let Some(actions) = options.get("actions") {
            properties.insert("actions".to_owned(), text_value(actions));
        }
        let id = self.create_quality_object(
            CLAIM_DECISION_TYPE,
            properties,
            BTreeSet::new(),
            format!("decision on claim {claim_id}: justified {justified}"),
        )?;
        Ok(format!(
            "created {CLAIM_DECISION_TYPE} {id}: decision on {claim_id}, justified {justified}"
        ))
    }
}

/// The text of a notice, the lines the people of the line read.
pub(super) fn notice_text(notice: &Row, claim: &Row) -> String {
    let mut parts = vec![format!(
        "Notice of poor quality {} ({}): {} - {}",
        notice.text("number").unwrap_or_default(),
        notice.text("kind").unwrap_or_default(),
        claim.text("customer").unwrap_or_default(),
        notice.text("content").unwrap_or_default()
    )];
    if let Some(made) = notice.number("produced") {
        parts.push(format!("made {made:.0}"));
    }
    if let Some(claimed) = notice.number("claimed") {
        parts.push(format!("claimed {claimed:.0}"));
    }
    if let Some(informed) = notice.text("informed").filter(|text| !text.is_empty()) {
        parts.push(format!("informed: {informed}"));
    }
    parts.join("; ")
}

/// How the minutes name a claim: the number the customer gave it, else its identity here.
pub(super) fn claim_label(claim: &Row) -> String {
    let reference = claim.text("reference").unwrap_or_default();
    format!(
        "{} {}",
        if reference.is_empty() {
            claim.id.as_str()
        } else {
            reference.as_str()
        },
        claim.text("customer").unwrap_or_default()
    )
}

/// The text of a decision of the claims team, as the minutes of the meeting say it.
pub(super) fn decision_text(decision: &Row, claim: &Row, order: Option<&Row>) -> String {
    let defect = pattern_name(&decision.text("defect").unwrap_or_default());
    let who = claim_label(claim);
    let part = order
        .and_then(|order| order.text("product"))
        .or_else(|| claim.text("product"))
        .unwrap_or_default();
    let mut text = if decision.text("justified").as_deref() == Some("yes") {
        let credit = decision.number("credit").unwrap_or(0.0);
        let quantity = claim.number("quantity").map_or(String::new(), |quantity| {
            format!(", quantity {quantity:.0}")
        });
        format!(
            "Quality claim {who} is justified due to: {defect}. We propose a credit note of {credit:.2} (part {part}{quantity})."
        )
    } else {
        format!("Quality claim {who} is not justified ({defect}); no credit note.")
    };
    if let Some(actions) = decision.text("actions").filter(|text| !text.is_empty()) {
        text.push_str(&format!(" Corrective actions: {actions}."));
    }
    text.push_str(if decision.text("eight_d").as_deref() == Some("required") {
        " 8D attached."
    } else {
        " 8D not demanded."
    });
    text
}
