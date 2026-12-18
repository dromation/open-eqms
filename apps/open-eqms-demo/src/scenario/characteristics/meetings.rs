//! The items of the meetings of the teams: the daily production meeting (what happened in the
//! shifts, who does what, whether the work order was made) and the weekly quality meeting
//! (the events, the measures, the people and the dates). One kind of record for both, as the
//! owner's workbooks keep them: a line of the log with a topic, a place, a person and a date.

use super::fmea::is_calendar_date;
use super::workspace::{field, fixed, form};
use super::*;
use crate::operations_model::{MEETINGS, MEETING_ITEM_TYPE, MEETING_KINDS, SHIFT_OUTCOMES};
use crate::view_model::{ActionForm, FieldArg, FieldKind};

const OPTIONS: [&str; 18] = [
    "cause",
    "meeting",
    "date",
    "discussed",
    "kind",
    "line",
    "product",
    "work-order",
    "customer",
    "shift",
    "status",
    "responsible",
    "department",
    "plan",
    "done",
    "comment",
    "downtime",
    "order",
];

fn date_option(options: &BTreeMap<String, String>, name: &str) -> Result<Option<String>, String> {
    match options.get(name) {
        None => Ok(None),
        Some(date) if is_calendar_date(date) => Ok(Some(date.clone())),
        Some(date) => Err(format!("--{name} must be a date YYYY-MM-DD, got {date}")),
    }
}

impl DemoApp {
    /// Records an item of a meeting: `topic` is what was found or what is to be done.
    pub(in crate::scenario) fn log_meeting_item_inner(
        &mut self,
        topic: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &OPTIONS)?;
        let meeting = required_choice(&options, "meeting", &MEETINGS)?;
        let date = date_option(&options, "date")?.ok_or("--date is required")?;
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(topic)),
            (
                "meeting".to_owned(),
                PropertyValue::EnumValue(meeting.clone()),
            ),
            ("raised".to_owned(), text_value(&date)),
        ]);
        for name in ["discussed", "plan", "done"] {
            if let Some(value) = date_option(&options, name)? {
                let property = if name == "done" { "realised" } else { name };
                properties.insert(property.to_owned(), text_value(&value));
            }
        }
        if let Some(kind) = options.get("kind") {
            if !MEETING_KINDS.contains(&kind.as_str()) {
                return Err(format!(
                    "--kind {kind} is not one of {}",
                    MEETING_KINDS.join(", ")
                ));
            }
            properties.insert("kind".to_owned(), text_value(kind));
        }
        if let Some(status) = options.get("status") {
            if !SHIFT_OUTCOMES.contains(&status.as_str()) {
                return Err(format!(
                    "--status {status} is not one of {}",
                    SHIFT_OUTCOMES.join(", ")
                ));
            }
            properties.insert("status".to_owned(), text_value(status));
        }
        // The 5M+E of the cause, as the claims name them.
        if let Some(cause) = options.get("cause") {
            if !crate::claims_model::CAUSE_CATEGORIES.contains(&cause.as_str()) {
                return Err(format!(
                    "--cause {cause} is not one of {}",
                    crate::claims_model::CAUSE_CATEGORIES.join(", ")
                ));
            }
            properties.insert("cause".to_owned(), text_value(cause));
        }
        for (option, property) in [
            ("line", "line"),
            ("product", "product"),
            ("work-order", "work_order"),
            ("customer", "customer"),
            ("shift", "shift"),
            ("responsible", "responsible"),
            ("department", "department"),
            ("comment", "comment"),
        ] {
            if let Some(value) = options.get(option) {
                properties.insert(property.to_owned(), text_value(value));
            }
        }
        if let Some(minutes) = options.get("downtime") {
            let minutes = minutes
                .parse::<u64>()
                .map_err(|_| format!("--downtime must be whole minutes, got {minutes}"))?;
            properties.insert("downtime".to_owned(), PropertyValue::Number(minutes as f64));
        }
        if let Some(order) = options.get("order") {
            self.fetch_quality(crate::operations_model::PRODUCTION_ORDER_TYPE, order)
                .map_err(|_| format!("{order} is not a production order"))?;
            properties.insert("order".to_owned(), reference_value(order));
        }
        let id = self.create_quality_object(
            MEETING_ITEM_TYPE,
            properties,
            BTreeSet::new(),
            format!("{meeting} meeting item {topic}"),
        )?;
        Ok(format!(
            "created {MEETING_ITEM_TYPE} {id}: {topic} ({meeting} meeting, {date})"
        ))
    }

    /// Closes an item: the day it was done, and how the work order went if that is told.
    pub(in crate::scenario) fn close_meeting_item_inner(
        &mut self,
        item_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let item = self.fetch_quality(MEETING_ITEM_TYPE, item_id)?;
        let options = options(args, &["done", "status", "comment"])?;
        let done = date_option(&options, "done")?.ok_or("--done is required")?;
        if item.text("realised").is_some() {
            return Err(format!("{item_id} is already closed"));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "realised".to_owned(),
            PropertyChange::Set(text_value(&done)),
        );
        if let Some(status) = options.get("status") {
            if !SHIFT_OUTCOMES.contains(&status.as_str()) {
                return Err(format!(
                    "--status {status} is not one of {}",
                    SHIFT_OUTCOMES.join(", ")
                ));
            }
            changes
                .property_changes
                .insert("status".to_owned(), PropertyChange::Set(text_value(status)));
        }
        if let Some(comment) = options.get("comment") {
            changes.property_changes.insert(
                "comment".to_owned(),
                PropertyChange::Set(text_value(comment)),
            );
        }
        self.update_quality_object(
            &ObjectId::new(item_id),
            changes,
            "operations.meeting-item.close",
            "open".to_owned(),
            format!("done {done}"),
        )?;
        Ok(format!("{item_id} is done on {done}"))
    }

    pub(super) fn meeting_forms(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        let meetings = MEETINGS
            .iter()
            .map(|meeting| ((*meeting).to_owned(), meeting.replace('_', " ")))
            .collect::<Vec<_>>();
        let kinds = MEETING_KINDS
            .iter()
            .map(|kind| ((*kind).to_owned(), (*kind).to_owned()))
            .collect::<Vec<_>>();
        let statuses = SHIFT_OUTCOMES
            .iter()
            .map(|status| ((*status).to_owned(), status.replace('_', " ")))
            .collect::<Vec<_>>();
        let opt = |label: &str, name: &'static str, required: bool| {
            field(label, FieldArg::Option(name), FieldKind::Text, "", required)
        };
        Ok(Some(match button {
            "Meeting item" => form(
                "New meeting item",
                "log-meeting-item",
                vec![
                    field(
                        "What was found or is to be done",
                        FieldArg::Positional,
                        FieldKind::Text,
                        "",
                        true,
                    ),
                    field(
                        "Meeting",
                        FieldArg::Option("meeting"),
                        FieldKind::Choice(meetings),
                        "production",
                        true,
                    ),
                    opt("Date (YYYY-MM-DD)", "date", true),
                    field(
                        "Kind",
                        FieldArg::Option("kind"),
                        FieldKind::Choice(kinds),
                        "",
                        false,
                    ),
                    opt("Line", "line", false),
                    opt("Product / location", "product", false),
                    opt("Work order", "work-order", false),
                    opt("Customer", "customer", false),
                    opt("Shift", "shift", false),
                    field(
                        "Work order went",
                        FieldArg::Option("status"),
                        FieldKind::Choice(statuses),
                        "",
                        false,
                    ),
                    field(
                        "Cause (5M+E)",
                        FieldArg::Option("cause"),
                        FieldKind::Choice(
                            crate::claims_model::CAUSE_CATEGORIES
                                .iter()
                                .map(|c| ((*c).to_owned(), (*c).to_owned()))
                                .collect(),
                        ),
                        "",
                        false,
                    ),
                    opt("Responsible", "responsible", false),
                    opt("Department", "department", false),
                    opt("Plan (YYYY-MM-DD)", "plan", false),
                    opt("Downtime (minutes)", "downtime", false),
                ],
            ),
            "Close item" => {
                let id = select.ok_or("There is no meeting item yet, or none is picked")?;
                self.fetch_quality(MEETING_ITEM_TYPE, id)
                    .map_err(|_| format!("{id} is not a meeting item: pick another row"))?;
                form(
                    &format!("Close {id}"),
                    "close-meeting-item",
                    vec![
                        fixed(id),
                        opt("Done on (YYYY-MM-DD)", "done", true),
                        field(
                            "Work order went",
                            FieldArg::Option("status"),
                            FieldKind::Choice(statuses),
                            "",
                            false,
                        ),
                        opt("Comment of quality", "comment", false),
                    ],
                )
            }
            _ => return Ok(None),
        }))
    }
}
