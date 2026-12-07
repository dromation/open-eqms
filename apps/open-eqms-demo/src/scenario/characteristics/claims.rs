//! Customer claims (demo content, `claims_model`): adding a claim with its ten steps, moving
//! a step through its statuses, the team, the causes and the closing of the claim.

use super::fmea::is_calendar_date;
use super::workspace::{field as form_field, fixed, form, text_arg, text_opt};
use super::*;
use crate::claims_model::{
    can_close, can_set, claim_state, next_step, CAUSE_CATEGORIES, CLAIM_CAUSE_TYPE,
    CLAIM_MEMBER_TYPE, CLAIM_STEP_TYPE, CLAIM_TYPE, END_STEP, STEPS,
};
use crate::view_model::{ActionForm, FieldArg, FieldKind, PickOption};

/// The statuses a person sets by hand, with their pictures.
const STATUS_ICONS: [(&str, &str, &str); 4] = [
    ("in_progress", "Start", "progress"),
    ("done", "Done", "check"),
    ("skipped", "Skip", "cancel"),
    ("open", "Reopen", "clock"),
];

/// The classes of cause, with their pictures.
const CATEGORY_ICONS: [(&str, &str, &str); 6] = [
    ("man", "Man", "person"),
    ("machine", "Machine", "gear"),
    ("method", "Method", "sheet"),
    ("material", "Material", "cube"),
    ("measurement", "Measurement", "caliper"),
    ("environment", "Environment", "cloud"),
];

fn pick(options: Vec<(&'static str, &'static str, &'static str)>) -> FieldKind {
    FieldKind::Pick {
        options: options
            .into_iter()
            .map(|(value, label, icon)| PickOption { value, label, icon })
            .collect(),
        free: false,
    }
}

/// A claim with everything that belongs to it.
pub(super) struct ClaimView {
    pub(super) claim: Row,
    /// The ten steps, in the order of the workflow.
    pub(super) steps: Vec<Row>,
    pub(super) members: Vec<Row>,
    pub(super) causes: Vec<Row>,
}

impl ClaimView {
    /// The status of each step, in the order of the workflow.
    pub(super) fn statuses(&self) -> Vec<String> {
        STEPS
            .iter()
            .map(|step| {
                self.steps
                    .iter()
                    .find(|row| row.text("step").as_deref() == Some(step.id))
                    .and_then(|row| row.text("status"))
                    .unwrap_or_else(|| "open".to_owned())
            })
            .collect()
    }

    pub(super) fn step_row(&self, step: &str) -> Option<&Row> {
        self.steps
            .iter()
            .find(|row| row.text("step").as_deref() == Some(step))
    }

    pub(super) fn state(&self) -> &'static str {
        let statuses = self.statuses();
        claim_state(&statuses.iter().map(String::as_str).collect::<Vec<_>>())
    }
}

/// The rows of a type, by the claim they belong to.
fn by_claim(rows: Vec<Row>, field: &str) -> BTreeMap<String, Vec<Row>> {
    let mut grouped = BTreeMap::<String, Vec<Row>>::new();
    for row in rows {
        if let Some(owner) = row.text(field) {
            grouped.entry(owner).or_default().push(row);
        }
    }
    grouped
}

fn optional_date(options: &BTreeMap<String, String>, name: &str) -> Result<(), String> {
    match options.get(name) {
        Some(date) if !is_calendar_date(date) => {
            Err(format!("--{name} must be a date YYYY-MM-DD, got {date}"))
        }
        _ => Ok(()),
    }
}

fn number_option(options: &BTreeMap<String, String>, name: &str) -> Result<Option<f64>, String> {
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

impl DemoApp {
    /// Every claim, the oldest first, with its steps, team and causes.
    pub(super) fn read_claims(&self) -> Result<Vec<ClaimView>, String> {
        let mut claims = rows(&self.query_quality(CLAIM_TYPE, None, None)?);
        claims.sort_by_key(|claim| (claim.text("received").unwrap_or_default(), claim.id.clone()));
        let mut steps = by_claim(
            rows(&self.query_quality(CLAIM_STEP_TYPE, None, None)?),
            "claim",
        );
        let mut members = by_claim(
            rows(&self.query_quality(CLAIM_MEMBER_TYPE, None, None)?),
            "claim",
        );
        let mut causes = by_claim(
            rows(&self.query_quality(CLAIM_CAUSE_TYPE, None, None)?),
            "claim",
        );
        Ok(claims
            .into_iter()
            .map(|claim| ClaimView {
                steps: steps.remove(&claim.id).unwrap_or_default(),
                members: members.remove(&claim.id).unwrap_or_default(),
                causes: causes.remove(&claim.id).unwrap_or_default(),
                claim,
            })
            .collect())
    }

    /// The claim a row belongs to: the id of a claim, or of one of its steps, members or
    /// causes.
    pub(super) fn claim_of(&self, id: &str) -> Result<ClaimView, String> {
        let claims = self.read_claims()?;
        claims
            .into_iter()
            .find(|view| {
                view.claim.id == id
                    || [&view.steps, &view.members, &view.causes]
                        .into_iter()
                        .any(|rows| rows.iter().any(|row| row.id == id))
            })
            .ok_or_else(|| format!("{id} is not a claim, or a part of one: pick another row"))
    }

    /// The form of a button of the Claims page, or `None` when the button is not one of its.
    /// `select` is the row the page has selected: a claim or a part of one.
    pub fn claims_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        self.ensure_metadata_registered()?;
        if button == "New claim" {
            return Ok(Some(form(
                "New claim",
                "add-claim",
                vec![
                    text_arg("Claim"),
                    text_opt("Customer", "customer", true),
                    text_opt("Received (YYYY-MM-DD)", "received", true),
                    text_opt("Customer's reference", "reference", false),
                    text_opt("Product", "product", false),
                    text_opt("Quantity claimed", "quantity", false),
                    text_opt("Claim value", "value", false),
                    text_opt("What was reported", "description", false),
                ],
            )));
        }
        if !matches!(
            button,
            "Step status" | "Claim cause" | "Add member" | "Close claim"
        ) {
            return Ok(None);
        }
        let id = select.ok_or("There is no claim yet, or none is picked")?;
        let view = self.claim_of(id)?;
        if view.state() == "closed" {
            return Err(format!(
                "{} is closed; nothing changes any more",
                view.claim.id
            ));
        }
        let claim = view.claim.id.as_str();
        Ok(Some(match button {
            "Step status" => {
                let statuses = view.statuses();
                let next = next_step(&statuses.iter().map(String::as_str).collect::<Vec<_>>())
                    .filter(|step| step.id != END_STEP)
                    .map_or("", |step| step.id);
                form(
                    &format!("Step of {claim}"),
                    "set-claim-step",
                    vec![
                        fixed(claim),
                        form_field(
                            "Step",
                            FieldArg::Positional,
                            pick(
                                STEPS
                                    .iter()
                                    .filter(|step| step.id != END_STEP)
                                    .map(|step| (step.id, step.short, step.icon))
                                    .collect(),
                            ),
                            next,
                            true,
                        ),
                        form_field(
                            "Status",
                            FieldArg::Positional,
                            pick(STATUS_ICONS.to_vec()),
                            "done",
                            true,
                        ),
                        text_opt("Responsible", "responsible", false),
                        text_opt("Due (YYYY-MM-DD)", "due", false),
                        text_opt("Note", "note", false),
                        text_opt("Evidence (the record that shows it)", "evidence", false),
                    ],
                )
            }
            "Claim cause" => form(
                &format!("Cause for {claim}"),
                "add-claim-cause",
                vec![
                    fixed(claim),
                    text_arg("Failure"),
                    text_opt("Cause", "cause", true),
                    form_field(
                        "Class (5M+E)",
                        FieldArg::Option("category"),
                        pick(CATEGORY_ICONS.to_vec()),
                        "method",
                        true,
                    ),
                    text_opt("Severity (1-10)", "severity", true),
                    text_opt("Action against it", "action", true),
                    form_field(
                        "Work on it first",
                        FieldArg::Option("focus"),
                        FieldKind::Choice(vec![
                            ("no".to_owned(), "No".to_owned()),
                            ("yes".to_owned(), "Yes".to_owned()),
                        ]),
                        "no",
                        false,
                    ),
                    text_opt("Responsible", "responsible", false),
                    text_opt("Due (YYYY-MM-DD)", "due", false),
                    text_opt("Comment", "comment", false),
                ],
            ),
            "Add member" => form(
                &format!("Team of {claim}"),
                "add-claim-member",
                vec![
                    fixed(claim),
                    text_arg("Name"),
                    text_opt("Role", "role", true),
                    text_opt("Department", "department", false),
                    text_opt("Contact", "contact", false),
                ],
            ),
            _ => form(
                &format!("Close {claim}"),
                "close-claim",
                vec![fixed(claim), text_arg("Lessons learned")],
            ),
        }))
    }

    fn open_claim(&self, claim_id: &str) -> Result<ClaimView, String> {
        let claims = self.read_claims()?;
        claims
            .into_iter()
            .find(|view| view.claim.id == claim_id)
            .ok_or_else(|| format!("{claim_id} is not a claim"))
    }

    pub(in crate::scenario) fn add_claim_inner(
        &mut self,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "customer",
                "received",
                "reference",
                "product",
                "quantity",
                "value",
                "description",
            ],
        )?;
        let customer = options.get("customer").ok_or("--customer is required")?;
        let received = options.get("received").ok_or("--received is required")?;
        if !is_calendar_date(received) {
            return Err(format!(
                "--received must be a date YYYY-MM-DD, got {received}"
            ));
        }
        let quantity = number_option(&options, "quantity")?;
        let value = number_option(&options, "value")?;
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(title)),
            ("customer".to_owned(), text_value(customer)),
            ("received".to_owned(), text_value(received)),
        ]);
        for name in ["reference", "product", "description"] {
            if let Some(text) = options.get(name) {
                properties.insert(name.to_owned(), text_value(text));
            }
        }
        if let Some(quantity) = quantity {
            properties.insert("quantity".to_owned(), PropertyValue::Number(quantity));
        }
        if let Some(value) = value {
            properties.insert("value".to_owned(), PropertyValue::Number(value));
        }
        let id = self.create_quality_object(
            CLAIM_TYPE,
            properties,
            BTreeSet::new(),
            format!("claim {title} of {customer}"),
        )?;
        for step in STEPS {
            self.create_quality_object(
                CLAIM_STEP_TYPE,
                BTreeMap::from([
                    ("claim".to_owned(), reference_value(id.as_str())),
                    ("step".to_owned(), text_value(step.id)),
                    (
                        "status".to_owned(),
                        PropertyValue::EnumValue("open".to_owned()),
                    ),
                ]),
                BTreeSet::new(),
                format!("step {} of claim {id}", step.id),
            )?;
        }
        Ok(format!(
            "created {CLAIM_TYPE} {id}: {title} from {customer}, received {received}; {} steps, none started",
            STEPS.len()
        ))
    }

    pub(in crate::scenario) fn add_claim_member_inner(
        &mut self,
        claim_id: &str,
        name: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["role", "department", "contact"])?;
        let role = options.get("role").ok_or("--role is required")?;
        let view = self.open_claim(claim_id)?;
        if view.state() == "closed" {
            return Err(format!("{claim_id} is closed; nothing changes any more"));
        }
        if view
            .members
            .iter()
            .any(|member| member.text("name").as_deref() == Some(name))
        {
            return Err(format!("{name} is already in the team of {claim_id}"));
        }
        let mut properties = BTreeMap::from([
            ("claim".to_owned(), reference_value(claim_id)),
            ("name".to_owned(), text_value(name)),
            ("role".to_owned(), text_value(role)),
        ]);
        for key in ["department", "contact"] {
            if let Some(text) = options.get(key) {
                properties.insert(key.to_owned(), text_value(text));
            }
        }
        let id = self.create_quality_object(
            CLAIM_MEMBER_TYPE,
            properties,
            BTreeSet::new(),
            format!("{name} joins claim {claim_id} as {role}"),
        )?;
        Ok(format!(
            "created {CLAIM_MEMBER_TYPE} {id}: {name}, {role}, in the team of {claim_id}"
        ))
    }

    pub(in crate::scenario) fn set_claim_step_inner(
        &mut self,
        claim_id: &str,
        step: &str,
        status: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["responsible", "due", "note", "evidence"])?;
        optional_date(&options, "due")?;
        let view = self.open_claim(claim_id)?;
        let row = view
            .step_row(step)
            .ok_or_else(|| format!("{step} is not a step of {claim_id}"))?;
        let statuses = view.statuses();
        let note = options
            .get("note")
            .cloned()
            .or_else(|| row.text("note"))
            .unwrap_or_default();
        can_set(
            step,
            status,
            &statuses.iter().map(String::as_str).collect::<Vec<_>>(),
            view.causes.len(),
            &note,
        )?;
        let old = row.text("status").unwrap_or_else(|| "open".to_owned());
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue(status.to_owned())),
        );
        for key in ["responsible", "due", "note", "evidence"] {
            if let Some(text) = options.get(key) {
                changes
                    .property_changes
                    .insert(key.to_owned(), PropertyChange::Set(text_value(text)));
            }
        }
        let step_id = row.id.clone();
        self.update_quality_object(
            &ObjectId::new(&step_id),
            changes,
            "claims.step",
            format!("status={old}"),
            format!("status={status}"),
        )?;
        let (done, all) = {
            let after = self.open_claim(claim_id)?.statuses();
            crate::claims_model::progress(&after.iter().map(String::as_str).collect::<Vec<_>>())
        };
        Ok(format!(
            "{claim_id} step {step}: {old} -> {status} ({done} of {all} steps finished)"
        ))
    }

    pub(in crate::scenario) fn add_claim_cause_inner(
        &mut self,
        claim_id: &str,
        failure: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "cause",
                "category",
                "severity",
                "focus",
                "action",
                "responsible",
                "due",
                "comment",
            ],
        )?;
        let cause = options.get("cause").ok_or("--cause is required")?;
        let category = required_choice(&options, "category", &CAUSE_CATEGORIES)?;
        let severity = options
            .get("severity")
            .ok_or("--severity is required (1 to 10)")?;
        let severity = severity
            .parse::<u8>()
            .ok()
            .filter(|severity| (1..=10).contains(severity))
            .ok_or_else(|| format!("--severity must be a whole number 1 to 10, got {severity}"))?;
        let focus = choose(&options, "focus", &["yes", "no"], Some("no"))?.unwrap_or_default();
        let action = options.get("action").ok_or("--action is required")?;
        optional_date(&options, "due")?;
        let view = self.open_claim(claim_id)?;
        if view.state() == "closed" {
            return Err(format!("{claim_id} is closed; nothing changes any more"));
        }
        let mut properties = BTreeMap::from([
            ("claim".to_owned(), reference_value(claim_id)),
            ("failure".to_owned(), text_value(failure)),
            ("cause".to_owned(), text_value(cause)),
            (
                "category".to_owned(),
                PropertyValue::EnumValue(category.clone()),
            ),
            (
                "severity".to_owned(),
                PropertyValue::Number(f64::from(severity)),
            ),
            ("focus".to_owned(), PropertyValue::EnumValue(focus.clone())),
            ("action".to_owned(), text_value(action)),
        ]);
        for key in ["responsible", "due", "comment"] {
            if let Some(text) = options.get(key) {
                properties.insert(key.to_owned(), text_value(text));
            }
        }
        let id = self.create_quality_object(
            CLAIM_CAUSE_TYPE,
            properties,
            BTreeSet::new(),
            format!("cause of {failure} in claim {claim_id}"),
        )?;
        Ok(format!(
            "created {CLAIM_CAUSE_TYPE} {id}: {failure} <- {cause} ({category}, severity {severity}, focus {focus}) in {claim_id}"
        ))
    }

    pub(in crate::scenario) fn close_claim_inner(
        &mut self,
        claim_id: &str,
        lessons: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let view = self.open_claim(claim_id)?;
        let statuses = view.statuses();
        can_close(
            &statuses.iter().map(String::as_str).collect::<Vec<_>>(),
            lessons,
        )?;
        let last = view
            .step_row(END_STEP)
            .ok_or_else(|| format!("{claim_id} has no closing step"))?;
        let last_id = last.id.clone();
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue("done".to_owned())),
        );
        self.update_quality_object(
            &ObjectId::new(&last_id),
            changes,
            "claims.close",
            "status=open".to_owned(),
            "status=done".to_owned(),
        )?;
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "lessons".to_owned(),
            PropertyChange::Set(text_value(lessons)),
        );
        self.update_quality_object(
            &ObjectId::new(claim_id),
            changes,
            "claims.lessons",
            "lessons=".to_owned(),
            format!("lessons={lessons}"),
        )?;
        Ok(format!("{claim_id} is closed; lessons learned recorded"))
    }
}
