//! The easy way in: one list of "what can go wrong and what is done about it", one button
//! per task and one short form per button.
//!
//! The full model stays as it is (assignment, failure mode, cause, control, action). This
//! module only adds shorter ways to fill it in:
//!
//! - `easy-item` creates what is missing of level, part, characteristic and assignment.
//! - `easy-risk` records a failure mode and its first cause together.
//! - `easy-detection` records a Control Plan control and links it to the cause it detects.
//! - `set-prevention` writes or changes what prevents an existing cause.
//! - `correct-text` corrects the wording of one line. The earlier wording stays in the
//!   history and the audit trail, and a correction is not taken as an update of the PFMEA
//!   line (`eight_d`). A characteristic's name is not offered: assignments pin the version
//!   of the definition (SPEC-008 5.1).
//!
//! Each command checks all of its input before it writes anything, and is one line of the
//! journal and of the history. `worksheet` is the View Model of the list: every record is
//! read through the Query Engine, and "next step" is a fixed rule, not a score.
//!
//! The user records items and risks; the analysis behind them keeps itself in step. Naming
//! where a risk comes from links the two characteristics in the characteristics diagram,
//! the type of a cause puts its line into the DFMEA or the PFMEA, and when all lines of a
//! part are dealt with the next step is its work instruction and the training on it
//! (`instructions`).

use super::instructions::{Document, Paper};
use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::asset_model::ASSET_OBJECT_TYPE_NAME;
use crate::fmea_model::{
    action_priority, parse_rating, rpn, ACTION_TYPE, CAUSE_TYPES, EFFECT_LEVELS,
    FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE,
};
use crate::quality_model::{CONTROL_METHODS, CONTROL_TYPE};
use crate::view_model::{
    ActionForm, Cell, DetailPanel, EasyButton, FieldArg, FieldKind, FormArg, PickOption, Table,
    TableRow, Tone, Worksheet,
};

/// The buttons of the easy view, in the order they are shown.
const BUTTONS: [&str; 12] = [
    "New item",
    "New risk",
    "Add cause",
    "Prevention",
    "Detection",
    "Existing check",
    "Control",
    "New action",
    "Action status",
    "Instruction",
    "Training",
    "Correct text",
];

/// The command that corrects wording, as the history names it.
pub(super) const CORRECTION: &str = "correct-text";

/// What a line still lacks.
#[derive(Clone, Copy, PartialEq)]
enum Next {
    Risk,
    Cause,
    Prevention,
    Detection,
    Action,
    /// The part's work instruction was never issued.
    Instruction,
    /// The records changed since the instruction was issued.
    Update,
    /// Someone has to be trained on the instruction in force.
    Training,
    Complete,
}

impl Next {
    fn text(self) -> &'static str {
        match self {
            Next::Risk => "add a risk",
            Next::Cause => "add a cause",
            Next::Prevention => "add prevention",
            Next::Detection => "add detection",
            Next::Action => "add an action",
            Next::Instruction => "issue instruction",
            Next::Update => "update instruction",
            Next::Training => "record training",
            Next::Complete => "complete",
        }
    }

    fn button(self) -> Option<&'static str> {
        match self {
            Next::Risk => Some("New risk"),
            Next::Cause => Some("Add cause"),
            Next::Prevention => Some("Prevention"),
            Next::Detection => Some("Detection"),
            Next::Action => Some("New action"),
            Next::Instruction | Next::Update => Some("Instruction"),
            Next::Training => Some("Training"),
            Next::Complete => None,
        }
    }
}

/// One line of the list: an assignment, one of its failure modes or one of their causes.
struct Line {
    assignment: Row,
    /// The part or process the assignment is on.
    subject: Option<Row>,
    place: String,
    mode: Option<Row>,
    cause: Option<Row>,
    /// The Control Plan controls of the assignment.
    controls: Vec<Row>,
    actions: Vec<Row>,
    /// What the part still needs on paper, once all of its lines are dealt with.
    paperwork: Option<Next>,
}

impl Line {
    /// The identity of the line: its most detailed record.
    fn id(&self) -> &str {
        match (&self.cause, &self.mode) {
            (Some(cause), _) => &cause.id,
            (None, Some(mode)) => &mode.id,
            (None, None) => &self.assignment.id,
        }
    }

    fn is(&self, id: &str) -> bool {
        self.assignment.id == id
            || self.mode.as_ref().is_some_and(|mode| mode.id == id)
            || self.cause.as_ref().is_some_and(|cause| cause.id == id)
    }

    /// The record of this type behind the line.
    fn record(&self, type_name: &str) -> Option<&Row> {
        match type_name {
            SUBJECT_TYPE => self.subject.as_ref(),
            FAILURE_MODE_TYPE => self.mode.as_ref(),
            FAILURE_CAUSE_TYPE => self.cause.as_ref(),
            CONTROL_TYPE => self.detection_control(),
            _ => None,
        }
    }

    /// Severity, occurrence and detection of a cause line.
    fn ratings(&self) -> Option<(u8, u8, u8)> {
        let number = |row: &Row, name: &str| row.number(name).unwrap_or(0.0) as u8;
        let (mode, cause) = (self.mode.as_ref()?, self.cause.as_ref()?);
        Some((
            number(mode, "severity"),
            number(cause, "occurrence"),
            number(cause, "detection"),
        ))
    }

    fn priority(&self) -> Option<char> {
        let (severity, occurrence, detection) = self.ratings()?;
        action_priority(severity, occurrence, detection)
    }

    /// The control the cause names as its detection.
    fn detection_control(&self) -> Option<&Row> {
        let named = self.cause.as_ref()?.text("detection_control")?;
        self.controls.iter().find(|control| control.id == named)
    }

    fn next(&self) -> Next {
        match self.open_step() {
            Next::Complete => self.paperwork.unwrap_or(Next::Complete),
            step => step,
        }
    }

    /// What the line itself still lacks.
    fn open_step(&self) -> Next {
        let Some(cause) = &self.cause else {
            return if self.mode.is_some() {
                Next::Cause
            } else {
                Next::Risk
            };
        };
        if cause.text("status").as_deref() == Some("closed") {
            return Next::Complete;
        }
        let live = self
            .actions
            .iter()
            .any(|action| action.text("status").as_deref() != Some("cancelled"));
        if cause.text("prevention").is_none() {
            Next::Prevention
        } else if cause.text("detection_control").is_none() {
            Next::Detection
        } else if self.priority() == Some('H') && !live {
            Next::Action
        } else {
            Next::Complete
        }
    }
}

/// What `correct-text` can correct: (option, record type, property).
const CORRECTABLE: [(&str, &str, &str); 8] = [
    ("part", SUBJECT_TYPE, "name"),
    ("mode", FAILURE_MODE_TYPE, "mode"),
    ("effect", FAILURE_MODE_TYPE, "effect"),
    ("cause", FAILURE_CAUSE_TYPE, "cause"),
    ("prevention", FAILURE_CAUSE_TYPE, "prevention"),
    ("technique", CONTROL_TYPE, "technique"),
    ("frequency", CONTROL_TYPE, "frequency"),
    ("reaction", CONTROL_TYPE, "reaction"),
];

/// The label of each correctable field in the form.
fn correction_label(option: &str) -> &'static str {
    match option {
        "part" => "Part or process",
        "mode" => "What can go wrong",
        "effect" => "Effect",
        "cause" => "Why (cause)",
        "prevention" => "Prevention",
        "technique" => "How it is detected",
        "frequency" => "How often",
        _ => "If the check fails",
    }
}

fn text_of(row: Option<&Row>, name: &str) -> String {
    row.and_then(|row| row.text(name)).unwrap_or_default()
}

fn or_dash(text: String) -> String {
    if text.is_empty() {
        "-".to_owned()
    } else {
        text
    }
}

fn non_empty(what: &str, text: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        Err(format!("{what} must not be empty"))
    } else {
        Ok(text.to_owned())
    }
}

/// `--name=value` arguments for another command, from the options that are present.
fn pass_on(options: &BTreeMap<String, String>, names: &[&str]) -> Vec<String> {
    names
        .iter()
        .filter_map(|name| Some(format!("--{name}={}", options.get(*name)?)))
        .collect()
}

fn required<'a>(options: &'a BTreeMap<String, String>, name: &str) -> Result<&'a str, String> {
    options
        .get(name)
        .map(String::as_str)
        .ok_or_else(|| format!("--{name} is required"))
}

/// (value, word under the icon, icon) of the fields that are picked by icon.
type Picks = [(&'static str, &'static str, &'static str)];

/// What can go wrong: common defects, as a start for the text.
const DEFECTS: [(&str, &str, &str); 24] = [
    ("Crack", "Crack", "crack"),
    ("Porosity", "Porosity", "porosity"),
    ("Out of dimension", "Dimension", "dimension"),
    ("Scratched surface", "Scratch", "scratch"),
    ("Deformed", "Deformed", "bent"),
    ("Part missing", "Missing", "missing"),
    ("Wrong part", "Wrong part", "wrong"),
    ("Leak", "Leak", "drop"),
    ("Loose", "Loose", "loose"),
    ("Contaminated", "Dirty", "specks"),
    ("Does not work", "No function", "no-power"),
    ("Too hot", "Too hot", "hot"),
    ("Burr or flash", "Burr", "burr"),
    ("Corrosion", "Rust", "rust"),
    ("Wrong colour", "Colour", "palette"),
    ("Wrong label or marking", "Label", "tag"),
    ("Dent", "Dent", "dent"),
    ("Incomplete, not filled", "Incomplete", "incomplete"),
    ("Misaligned", "Misaligned", "misaligned"),
    ("Noise or vibration", "Noise", "noise"),
    ("Electrical fault", "Short circuit", "spark"),
    ("Parts mixed up", "Mix-up", "swap"),
    ("Not recorded", "No record", "doc-x"),
    ("Out of time", "Too late", "clock"),
];

/// How something is detected, as a start for the text.
const DETECTIONS: [(&str, &str, &str); 20] = [
    ("Visual inspection", "Visual", "eye"),
    ("Go / no-go gauge", "Go / no-go", "gauge-pin"),
    ("Measurement with caliper", "Caliper", "caliper"),
    ("Coordinate measuring machine", "CMM", "cmm"),
    ("Camera inspection", "Camera", "camera"),
    ("Sensor in the process", "Sensor", "sensor"),
    ("Function test", "Function test", "power"),
    ("Leak test", "Leak test", "drop"),
    ("Laboratory test", "Laboratory", "flask"),
    ("Weighing", "Weighing", "weigh"),
    ("Torque check", "Torque", "torque"),
    ("Pressure test", "Pressure", "pressure"),
    ("Hardness test", "Hardness", "hardness"),
    ("Surface roughness", "Roughness", "surface"),
    ("X-ray or ultrasound", "X-ray", "xray"),
    ("Temperature check", "Temperature", "hot"),
    ("Barcode or scan", "Scan", "scan"),
    ("Colour check", "Colour", "palette"),
    ("Operator self-check", "Self-check", "self"),
    ("Counting", "Counting", "count"),
];

/// What must be right on an item, as a start for the name of the characteristic.
const PROPERTIES: [(&str, &str, &str); 20] = [
    ("Dimension", "Dimension", "dimension"),
    ("Hardness", "Hardness", "hardness"),
    ("Temperature", "Temperature", "hot"),
    ("Pressure", "Pressure", "pressure"),
    ("Torque", "Torque", "torque"),
    ("Surface", "Surface", "surface"),
    ("Tightness", "Tightness", "drop"),
    ("Electrical function", "Electrical", "bolt"),
    ("Cycle time", "Time", "clock"),
    ("Appearance", "Appearance", "eye"),
    ("Weight", "Weight", "weigh"),
    ("Function", "Function", "power"),
    ("Flatness", "Flatness", "level"),
    ("Diameter", "Diameter", "diameter"),
    ("Thickness", "Thickness", "thickness"),
    ("Strength", "Strength", "load"),
    ("Colour", "Colour", "palette"),
    ("Cleanliness", "Cleanliness", "specks"),
    ("Speed", "Speed", "speed"),
    ("Flow", "Flow", "flow"),
];

/// The control methods of the Control Plan, all of `CONTROL_METHODS`.
const METHOD_PICKS: [(&str, &str, &str); 7] = [
    ("spc_chart", "SPC chart", "chart"),
    ("check_sheet", "Check sheet", "sheet"),
    ("full_inspection", "100 % check", "every"),
    ("first_piece", "First piece", "first"),
    ("error_proofing", "Poka-yoke", "shield"),
    ("audit", "Audit", "magnifier"),
    ("other", "Other", "more"),
];

/// Where a cause lies, all of `CAUSE_TYPES`; a design cause is a DFMEA line.
const CAUSE_PICKS: [(&str, &str, &str); 5] = [
    ("process", "Process", "gear"),
    ("design", "Design (DFMEA)", "compass"),
    ("material", "Material", "cube"),
    ("human", "People", "person"),
    ("external", "Outside", "cloud"),
];

/// How a requirement is measured, all of `VALUE_SPACES`.
const MEASURED_PICKS: [(&str, &str, &str); 4] = [
    ("quantitative", "A number", "number"),
    ("boolean", "OK / not OK", "ok"),
    ("categorical", "A category", "tag"),
    ("ordinal", "A ranking", "rank"),
];

/// The special classes, the ones of `SIGNIFICANCES` that mean something; none is no pick.
const CLASS_PICKS: [(&str, &str, &str); 4] = [
    ("legal", "Legal", "weigh"),
    ("safety", "Safety", "safety"),
    ("special", "Special", "star"),
    ("critical", "Critical", "critical"),
];

/// What kind of action it is, all of `ACTION_TYPES`.
const ACTION_PICKS: [(&str, &str, &str); 4] = [
    ("design", "Design", "compass"),
    ("process", "Process", "gear"),
    ("detection", "Detection", "eye"),
    ("supplier", "Supplier", "truck"),
];

/// Where an action stands, all of `ACTION_STATUSES`.
const STATUS_PICKS: [(&str, &str, &str); 5] = [
    ("open", "Open", "open"),
    ("in_progress", "In progress", "progress"),
    ("completed", "Completed", "check"),
    ("closed", "Closed", "lock"),
    ("cancelled", "Cancelled", "cancel"),
];

fn picks(options: &Picks, free: bool) -> FieldKind {
    FieldKind::Pick {
        options: options
            .iter()
            .map(|&(value, label, icon)| PickOption { value, label, icon })
            .collect(),
        free,
    }
}

/// A 1-10 rating list with words at both ends.
fn scale(low: &str, high: &str) -> FieldKind {
    FieldKind::Choice(
        (1..=10)
            .map(|rating| {
                let label = match rating {
                    1 => format!("1 - {low}"),
                    10 => format!("10 - {high}"),
                    other => other.to_string(),
                };
                (rating.to_string(), label)
            })
            .collect(),
    )
}

fn severity_scale() -> FieldKind {
    scale("hardly noticed", "safety or legal")
}

fn occurrence_scale() -> FieldKind {
    scale("almost never", "very often")
}

fn detection_scale() -> FieldKind {
    scale("surely caught", "cannot be caught")
}

impl DemoApp {
    pub(in crate::scenario) fn easy_item_inner(
        &mut self,
        subject_name: &str,
        characteristic_name: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let subject_name = non_empty("the part or process", subject_name)?;
        let characteristic_name = non_empty("the characteristic", characteristic_name)?;
        let options = options(
            args,
            &[
                "requirement",
                "table",
                "significance",
                "value-space",
                "unit",
                "kind",
                "level",
            ],
        )?;
        choose(&options, "kind", &KINDS, None)?;
        choose(&options, "value-space", &VALUE_SPACES, None)?;
        choose(&options, "significance", &SIGNIFICANCES, None)?;

        let named = |type_name: &str, name: &str| {
            self.query_quality(type_name, None, Some(equals("name", text_value(name))))
                .map(|result| rows(&result))
        };
        let subjects = named(SUBJECT_TYPE, &subject_name)?;
        let characteristics = named(CHARACTERISTIC_TYPE, &characteristic_name)?;
        for (found, what, name) in [
            (&subjects, "parts or processes", &subject_name),
            (&characteristics, "characteristics", &characteristic_name),
        ] {
            if found.len() > 1 {
                return Err(format!(
                    "{} {what} are called {name}; use the full view to choose one",
                    found.len()
                ));
            }
        }
        // An existing definition is reused only when nothing given contradicts it.
        if let Some(known) = characteristics.first() {
            for (option, property) in [
                ("kind", "kind"),
                ("value-space", "value_space"),
                ("significance", "significance"),
                ("unit", "unit"),
            ] {
                let Some(given) = options.get(option) else {
                    continue;
                };
                let defined = known.text(property);
                if defined.as_deref() != Some(given.as_str()) {
                    return Err(format!(
                        "{} {characteristic_name} is already defined with {option} {}; leave it empty or use another name",
                        known.id,
                        defined.unwrap_or_else(|| "not set".to_owned())
                    ));
                }
            }
        }

        let mut done = Vec::new();
        if subjects.is_empty() {
            let mut levels = rows(&self.query_quality(LEVEL_TYPE, None, None)?);
            levels.sort_by(|a, b| {
                let rank = |row: &Row| row.number("rank").unwrap_or(0.0);
                rank(a).total_cmp(&rank(b))
            });
            let level = match (options.get("level"), levels.last()) {
                (Some(level), _) => level.clone(),
                // The most detailed level defined so far.
                (None, Some(level)) => level.text("name").unwrap_or_default(),
                (None, None) => {
                    done.push(self.define_level_inner("Part", "1")?);
                    "Part".to_owned()
                }
            };
            done.push(self.add_subject_inner(&subject_name, &level, &[])?);
        }
        if characteristics.is_empty() {
            let mut definition = pass_on(&options, &["significance", "unit"]);
            for (name, default) in [("kind", "product"), ("value-space", "quantitative")] {
                let value = options.get(name).map(String::as_str).unwrap_or(default);
                definition.push(format!("--{name}={value}"));
            }
            done.push(self.define_characteristic_inner(&characteristic_name, &definition)?);
        }
        let only = |app: &Self, type_name: &str, name: &str| {
            rows(&app.query_quality(type_name, None, Some(equals("name", text_value(name))))?)
                .into_iter()
                .next()
                .map(|row| row.id)
                .ok_or_else(|| format!("{name} was not found after it was created"))
        };
        let subject = only(self, SUBJECT_TYPE, &subject_name)?;
        let characteristic = only(self, CHARACTERISTIC_TYPE, &characteristic_name)?;
        done.push(self.assign_characteristic_inner(
            &characteristic,
            &subject,
            &pass_on(&options, &["requirement", "table"]),
        )?);
        Ok(done.join("\n"))
    }

    pub(in crate::scenario) fn easy_risk_inner(
        &mut self,
        assignment_id: &str,
        mode: &str,
        cause: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let mode = non_empty("what can go wrong", mode)?;
        let cause = non_empty("the cause", cause)?;
        let options = options(
            args,
            &[
                "effect",
                "effect-level",
                "severity",
                "type",
                "occurrence",
                "detection",
                "prevention",
                "from",
            ],
        )?;
        // Everything is checked here, so the cause cannot fail after the mode was written.
        required(&options, "effect")?;
        for name in ["severity", "occurrence", "detection"] {
            parse_rating(name, required(&options, name)?)?;
        }
        let effect_level = choose(&options, "effect-level", &EFFECT_LEVELS, Some("end"))?
            .unwrap_or_else(|| "end".to_owned());
        let cause_type = choose(&options, "type", &CAUSE_TYPES, Some("process"))?
            .unwrap_or_else(|| "process".to_owned());
        let from = options.get("from");
        if let Some(from) = from {
            if from == assignment_id {
                return Err("a characteristic cannot depend on itself".to_owned());
            }
            if let Some(ended) = self.fetch_quality(ASSIGNMENT_TYPE, from)?.text("ended_at") {
                return Err(format!(
                    "{from} ended at {ended}; name an active characteristic"
                ));
            }
        }

        let mut mode_args = pass_on(&options, &["effect", "severity"]);
        mode_args.push(format!("--effect-level={effect_level}"));
        let first = self.add_failure_mode_inner(assignment_id, &mode, &mode_args)?;
        let mode_id = self
            .query_equal(
                FAILURE_MODE_TYPE,
                &[
                    ("assignment", reference_value(assignment_id)),
                    ("mode", text_value(&mode)),
                ],
            )?
            .into_iter()
            .next()
            .map(|row| row.id)
            .ok_or_else(|| format!("{mode} was not found after it was created"))?;
        let mut cause_args = pass_on(&options, &["occurrence", "detection", "prevention"]);
        cause_args.push(format!("--type={cause_type}"));
        let second = self.add_failure_cause_inner(&mode_id, &cause, &cause_args)?;
        let mut done = format!("{first}\n{second}");
        if let Some(from) = from {
            // The characteristics diagram is filled in as risks are recorded.
            let known = rows(&self.query_quality(
                DEPENDENCY_TYPE,
                None,
                Some(Predicate::And(vec![
                    equals("from", reference_value(from)),
                    equals("to", reference_value(assignment_id)),
                    equals("kind", PropertyValue::EnumValue("influences".to_owned())),
                ])),
            )?);
            if known.is_empty() {
                done.push('\n');
                done.push_str(&self.add_dependency_inner(
                    from,
                    assignment_id,
                    "influences",
                    &[],
                )?);
            }
        }
        Ok(done)
    }

    pub(in crate::scenario) fn easy_detection_inner(
        &mut self,
        cause_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "technique",
                "method",
                "sample",
                "frequency",
                "reaction",
                "gauge",
                "detection",
            ],
        )?;
        if let Some(rating) = options.get("detection") {
            parse_rating("detection", rating)?;
        }
        let method = required_choice(&options, "method", &CONTROL_METHODS)?;
        let cause = self.fetch_quality(FAILURE_CAUSE_TYPE, cause_id)?;
        let mode = self.fetch_quality(
            FAILURE_MODE_TYPE,
            &cause.text("failure_mode").unwrap_or_default(),
        )?;
        let assignment = mode.text("assignment").unwrap_or_default();

        // Adding the control checks all of its input before writing, and linking a control
        // of the same assignment with a checked rating cannot fail after it.
        let created = self.add_control_inner(
            &assignment,
            &pass_on(
                &options,
                &[
                    "technique",
                    "method",
                    "sample",
                    "frequency",
                    "reaction",
                    "gauge",
                ],
            ),
        )?;
        let control = rows(&self.query_quality(
            CONTROL_TYPE,
            None,
            Some(Predicate::And(vec![
                equals("assignment", reference_value(&assignment)),
                equals("method", PropertyValue::EnumValue(method)),
            ])),
        )?)
        .into_iter()
        .next()
        .map(|row| row.id)
        .ok_or("the control was not found after it was created")?;
        let mut link = vec![format!("--detection-control={control}")];
        link.extend(pass_on(&options, &["detection"]));
        let linked = self.rate_failure_cause_inner(cause_id, &link)?;
        Ok(format!("{created}\n{linked}"))
    }

    /// Writes or changes what prevents a cause, and optionally how often it now occurs.
    pub(in crate::scenario) fn set_prevention_inner(
        &mut self,
        cause_id: &str,
        prevention: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let prevention = non_empty("the prevention", prevention)?;
        let options = options(args, &["occurrence"])?;
        let occurrence = options
            .get("occurrence")
            .map(|rating| parse_rating("occurrence", rating))
            .transpose()?;
        let cause = self.fetch_quality(FAILURE_CAUSE_TYPE, cause_id)?;
        let old = cause.text("prevention");
        let old_occurrence = cause.number("occurrence").unwrap_or(0.0) as u8;
        let occurrence = occurrence.filter(|rating| *rating != old_occurrence);
        if old.as_deref() == Some(prevention.as_str()) && occurrence.is_none() {
            return Err(format!(
                "{cause_id} already has this prevention; nothing changes"
            ));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "prevention".to_owned(),
            PropertyChange::Set(text_value(&prevention)),
        );
        let old = old.unwrap_or_else(|| "none".to_owned());
        let mut new_values = format!("prevention={prevention}");
        let mut report = format!("{cause_id}: prevention {old} -> {prevention}");
        if let Some(rating) = occurrence {
            changes.property_changes.insert(
                "occurrence".to_owned(),
                PropertyChange::Set(PropertyValue::Number(f64::from(rating))),
            );
            new_values.push_str(&format!(";occurrence={rating}"));
            report.push_str(&format!(", occurrence {old_occurrence} -> {rating}"));
        }
        self.update_quality_object(
            &ObjectId::new(cause_id),
            changes,
            "quality.failure_cause.prevention",
            format!("prevention={old};occurrence={old_occurrence}"),
            new_values,
        )?;
        Ok(report)
    }

    /// Corrects the wording of the records behind one line. Only what differs is written,
    /// and everything is checked before the first record is changed.
    pub(in crate::scenario) fn correct_text_inner(
        &mut self,
        line_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &CORRECTABLE.map(|(option, ..)| option))?;
        let lines = self.easy_lines()?;
        let line = lines
            .iter()
            .find(|line| line.id() == line_id)
            .ok_or_else(|| format!("{line_id} is not a line of the list"))?;

        // Per record: what it is called, and (property, old text, new text).
        let mut changes = BTreeMap::<String, (&str, Vec<(&str, String, String)>)>::new();
        for (option, kind, property) in CORRECTABLE {
            let Some(given) = options.get(option) else {
                continue;
            };
            let given = non_empty(option, given)?;
            let record = line
                .record(kind)
                .filter(|record| record.text(property).is_some())
                .ok_or_else(|| format!("{line_id} has no {option} to correct"))?;
            let old = record.text(property).unwrap_or_default();
            if old != given {
                changes
                    .entry(record.id.clone())
                    .or_insert((kind, Vec::new()))
                    .1
                    .push((property, old, given));
            }
        }
        if changes.is_empty() {
            return Err(format!(
                "{line_id} already reads like this; nothing changes"
            ));
        }

        // A corrected name must not make two records read as one.
        for (record_id, (kind, texts)) in &changes {
            for (property, _, new) in texts {
                let (type_name, within) = match (*kind, *property) {
                    (SUBJECT_TYPE, "name") => (SUBJECT_TYPE, None),
                    (FAILURE_MODE_TYPE, "mode") => (
                        FAILURE_MODE_TYPE,
                        Some(equals("assignment", reference_value(&line.assignment.id))),
                    ),
                    (FAILURE_CAUSE_TYPE, "cause") => (
                        FAILURE_CAUSE_TYPE,
                        line.mode
                            .as_ref()
                            .map(|mode| equals("failure_mode", reference_value(&mode.id))),
                    ),
                    _ => continue,
                };
                let same = equals(property, text_value(new));
                let predicate = match within {
                    Some(within) => Predicate::And(vec![within, same]),
                    None => same,
                };
                if let Some(other) = rows(&self.query_quality(type_name, None, Some(predicate))?)
                    .iter()
                    .find(|other| other.id != *record_id)
                {
                    return Err(format!("\"{new}\" is already used by {}", other.id));
                }
            }
        }

        let mut report = Vec::new();
        for (record_id, (kind, texts)) in changes {
            let mut object_changes = ObjectChanges::default();
            let (mut before, mut after) = (Vec::new(), Vec::new());
            for (property, old, new) in texts {
                object_changes
                    .property_changes
                    .insert(property.to_owned(), PropertyChange::Set(text_value(&new)));
                report.push(format!("{record_id}: {property} {old} -> {new}"));
                before.push(format!("{property}={old}"));
                after.push(format!("{property}={new}"));
            }
            self.update_quality_object(
                &ObjectId::new(&record_id),
                object_changes,
                &format!("{kind}.corrected"),
                before.join(";"),
                after.join(";"),
            )?;
        }
        Ok(report.join("\n"))
    }

    /// Every line of the list, ordered by part or process and then by creation.
    fn easy_lines(&self) -> Result<Vec<Line>, String> {
        let all = |type_name: &str, predicate: Option<Predicate>| {
            self.query_quality(type_name, None, predicate)
                .map(|result| rows(&result))
        };
        let by_id = |rows: Vec<Row>| {
            rows.into_iter()
                .map(|row| (row.id.clone(), row))
                .collect::<BTreeMap<_, _>>()
        };
        let group = |rows: Vec<Row>, name: &str| {
            let mut grouped = BTreeMap::<String, Vec<Row>>::new();
            for row in rows {
                if let Some(owner) = row.text(name) {
                    grouped.entry(owner).or_default().push(row);
                }
            }
            grouped
        };
        let active = Predicate::Not(Box::new(Predicate::Exists {
            field: "ended_at".to_owned(),
        }));
        let characteristics = by_id(all(CHARACTERISTIC_TYPE, None)?);
        let subjects = by_id(all(SUBJECT_TYPE, None)?);
        let mut assignments = all(ASSIGNMENT_TYPE, Some(active))?
            .into_iter()
            .map(|assignment| {
                let name = |rows: &BTreeMap<String, Row>, of: &str| {
                    text_of(rows.get(&text_of(Some(&assignment), of)), "name")
                };
                let subject = name(&subjects, "subject");
                let place = format!("{} @ {subject}", name(&characteristics, "characteristic"));
                let part = subjects
                    .get(&text_of(Some(&assignment), "subject"))
                    .cloned();
                (subject, assignment, place, part)
            })
            .collect::<Vec<_>>();
        assignments.sort_by(|a, b| (&a.0, &a.1.id).cmp(&(&b.0, &b.1.id)));
        let mut modes = group(all(FAILURE_MODE_TYPE, None)?, "assignment");
        let mut causes = group(all(FAILURE_CAUSE_TYPE, None)?, "failure_mode");
        let controls = group(all(CONTROL_TYPE, None)?, "assignment");
        let actions = group(all(ACTION_TYPE, None)?, "cause");

        let mut lines = Vec::new();
        for (_, assignment, place, part) in assignments {
            let controls = controls.get(&assignment.id).cloned().unwrap_or_default();
            let line = |mode: Option<Row>, cause: Option<Row>| Line {
                actions: cause
                    .as_ref()
                    .and_then(|cause| actions.get(&cause.id).cloned())
                    .unwrap_or_default(),
                assignment: assignment.clone(),
                subject: part.clone(),
                place: place.clone(),
                mode,
                cause,
                controls: controls.clone(),
                paperwork: None,
            };
            let Some(assignment_modes) = modes.remove(&assignment.id) else {
                lines.push(line(None, None));
                continue;
            };
            for mode in assignment_modes {
                match causes.remove(&mode.id) {
                    Some(mode_causes) => lines.extend(
                        mode_causes
                            .into_iter()
                            .map(|cause| line(Some(mode.clone()), Some(cause))),
                    ),
                    None => lines.push(line(Some(mode), None)),
                }
            }
        }
        Ok(lines)
    }

    /// The View Model of the easy view. `select` is a line, or any record of one (the first
    /// line of an assignment or failure mode); without a match the first line that still
    /// lacks something is selected.
    pub fn worksheet(&mut self, select: Option<&str>) -> Result<Worksheet, String> {
        self.ensure_metadata_registered()?;
        let mut lines = self.easy_lines()?;
        let papers = self.papers()?;
        for paper in &papers {
            let step = match paper.state() {
                Document::NotIssued => Some(Next::Instruction),
                Document::OutOfDate if paper.draft.is_some() => Some(Next::Update),
                Document::Current if paper.needs_training() => Some(Next::Training),
                _ => None,
            };
            let own = |line: &Line| {
                line.subject
                    .as_ref()
                    .is_some_and(|subject| subject.id == paper.subject.id)
            };
            // Paper comes after the analysis: not while a line of the part lacks something.
            if lines
                .iter()
                .any(|line| own(line) && line.open_step() != Next::Complete)
            {
                continue;
            }
            for line in lines.iter_mut().filter(|line| own(line)) {
                line.paperwork = step;
            }
        }
        let selected = select
            .and_then(|id| {
                lines
                    .iter()
                    .find(|line| line.id() == id)
                    .or_else(|| lines.iter().find(|line| line.is(id)))
            })
            .or_else(|| {
                // A part or process stands for its first line.
                let id = select?;
                lines
                    .iter()
                    .find(|line| line.subject.as_ref().is_some_and(|row| row.id == id))
            })
            .or_else(|| lines.iter().find(|line| line.next() != Next::Complete))
            .or_else(|| lines.first());

        let table_rows = lines
            .iter()
            .map(|line| {
                let next = line.next();
                TableRow {
                    id: line.id().to_owned(),
                    cells: vec![
                        Cell::text(line.place.clone()),
                        Cell::text(or_dash(text_of(line.mode.as_ref(), "mode"))),
                        Cell::text(or_dash(text_of(line.cause.as_ref(), "cause"))),
                        Cell::text(or_dash(text_of(line.cause.as_ref(), "prevention"))),
                        Cell::text(or_dash(text_of(line.detection_control(), "technique"))),
                        match line.priority() {
                            Some(priority) => {
                                let priority = priority.to_string();
                                let tone = Tone::for_priority(&priority);
                                Cell::Pill(priority, tone)
                            }
                            None => Cell::text("-"),
                        },
                        Cell::Pill(
                            next.text().to_owned(),
                            if next == Next::Complete {
                                Tone::Green
                            } else {
                                Tone::Orange
                            },
                        ),
                    ],
                }
            })
            .collect::<Vec<_>>();

        let paper = selected.and_then(|line| {
            let subject = &line.subject.as_ref()?.id;
            papers.iter().find(|paper| paper.subject.id == *subject)
        });
        let detail = selected
            .map(|line| self.line_detail(line, paper))
            .transpose()?;
        let buttons = self.line_buttons(selected, paper, &lines)?;
        let hint = match selected {
            None => "Start with \"New item\": the part or process, and what must be right on it.",
            Some(line) if line.next() == Next::Detection && !line.controls.is_empty() => {
                "This item already has a check: \"Existing check\" links it to the cause, \"Detection\" records a new one."
            }
            Some(_) => {
                "Pick a line, then press a button. The highlighted button is the next step for that line."
            }
        }
        .to_owned();
        Ok(Worksheet {
            hint,
            table: Table {
                title: "What can go wrong, and what is done about it".to_owned(),
                columns: [
                    "Item",
                    "What can go wrong",
                    "Why (cause)",
                    "Prevention",
                    "Detection",
                    "Priority",
                    "Next step",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            },
            selected: selected.map(|line| line.id().to_owned()),
            detail,
            buttons,
            charts: Vec::new(),
        })
    }

    /// The easy view's form behind one button, for a page that shows the same records.
    /// `select` is any record of a line (its part, item, failure mode, cause, control or
    /// action); `design` makes a new cause start as a design cause, for the DFMEA.
    pub fn easy_form(
        &mut self,
        select: Option<&str>,
        button: &str,
        design: bool,
    ) -> Result<ActionForm, String> {
        let form = self.easy_form_of(select, button, design)?;
        // A key is picked from the records, not typed.
        self.with_pickers(form)
    }

    fn easy_form_of(
        &mut self,
        select: Option<&str>,
        button: &str,
        design: bool,
    ) -> Result<ActionForm, String> {
        self.ensure_metadata_registered()?;
        // The risk, evidence and 8D buttons pick their records from lists.
        if let Some(form) = self.page_forms(select, button)? {
            return Ok(form);
        }
        if let Some(form) = self.kpi_form(select, button)? {
            return Ok(form);
        }
        // The pages of Operations ask for their own forms.
        if let Some(form) = self.operations_form(select, button)? {
            return Ok(form);
        }
        // The failure catalog asks for its own form.
        if let Some(form) = self.catalog_form(select, button)? {
            return Ok(form);
        }
        // The functions and the poka-yoke ask for their own forms.
        if let Some(form) = self.fmea_extra_form(select, button)? {
            return Ok(form);
        }
        // Whatever makes documents asks who they are for.
        if let Some(form) = self.sending_form(select, button)? {
            return Ok(form);
        }
        // The documents that leave the company ask what goes into them.
        if let Some(form) = self.outgoing_form(select, button)? {
            return Ok(form);
        }
        // The registers (design elements, interfaces, ...) ask for their own forms.
        if let Some(form) = self.registers_form(select, button)? {
            return Ok(form);
        }
        // The drawings and the BOMs ask for their own forms.
        if let Some(form) = self.design_form(select, button)? {
            return Ok(form);
        }
        // The PPAP page asks for its own forms.
        if let Some(form) = self.ppap_form(select, button)? {
            return Ok(form);
        }
        // The project pages ask for their own forms.
        if let Some(form) = self.project_form(select, button)? {
            return Ok(form);
        }
        // The validation trajectory asks for its own forms.
        if let Some(form) = self.validation_form(select, button)? {
            return Ok(form);
        }
        // The activity page asks for its own forms.
        if let Some(form) = self.activity_form(select, button)? {
            return Ok(form);
        }
        // The claims page asks for its own forms.
        if let Some(form) = self.claims_form(select, button)? {
            return Ok(form);
        }
        // A study belongs to no line of the risk list.
        if button == "New study" {
            return self.msa_form();
        }
        let line = match select {
            Some(id) if button != "New item" => Some(
                self.easy_lines()?
                    .iter()
                    .find(|line| {
                        line.is(id)
                            || line.subject.as_ref().is_some_and(|row| row.id == id)
                            || line.controls.iter().any(|row| row.id == id)
                            || line.actions.iter().any(|row| row.id == id)
                    })
                    .map(|line| line.id().to_owned())
                    .ok_or_else(|| {
                        format!("{id} is not on a line of the risk list: pick another row")
                    })?,
            ),
            _ => None,
        };
        let sheet = self.worksheet(line.as_deref())?;
        let mut form = sheet
            .buttons
            .into_iter()
            .find(|offered| offered.label == button)
            .and_then(|offered| offered.form)
            .ok_or_else(|| match &sheet.selected {
                Some(id) => format!("\"{button}\" does not apply to line {id}"),
                None => "There is nothing yet: start with \"New item\"".to_owned(),
            })?;
        if design {
            for arg in &mut form.args {
                if let FormArg::Field(field) = arg {
                    if field.arg == FieldArg::Option("type")
                        && matches!(field.kind, FieldKind::Pick { .. })
                    {
                        field.default = "design".to_owned();
                    }
                }
            }
        }
        Ok(form)
    }

    /// What the characteristics diagram links an assignment to: (label, text) pairs.
    pub(super) fn linked_characteristics(
        &self,
        assignment_id: &str,
    ) -> Result<Vec<(String, String)>, String> {
        let mut linked = Vec::new();
        for (label, here, there) in [
            ("Influenced by", "to", "from"),
            ("Influences", "from", "to"),
        ] {
            for dependency in rows(&self.query_quality(
                DEPENDENCY_TYPE,
                None,
                Some(equals(here, reference_value(assignment_id))),
            )?) {
                let other = self
                    .fetch_quality(ASSIGNMENT_TYPE, &dependency.text(there).unwrap_or_default())?;
                let name = |type_name: &str, property: &str| {
                    self.quality_text(type_name, &text_of(Some(&other), property), "name")
                        .unwrap_or_default()
                };
                linked.push((
                    label.to_owned(),
                    format!(
                        "{} @ {} ({}, {})",
                        name(CHARACTERISTIC_TYPE, "characteristic"),
                        name(SUBJECT_TYPE, "subject"),
                        text_of(Some(&dependency), "kind").replace('_', " "),
                        text_of(Some(&dependency), "evidence_status").replace('_', " ")
                    ),
                ));
            }
        }
        Ok(linked)
    }

    /// The selected line in plain words.
    fn line_detail(&self, line: &Line, paper: Option<&Paper>) -> Result<DetailPanel, String> {
        let mut fields = Vec::new();
        let mut add = |name: &str, value: String| {
            if !value.is_empty() {
                fields.push((name.to_owned(), Cell::text(value)));
            }
        };
        add("Item", line.place.clone());
        add("Required", text_of(Some(&line.assignment), "requirement"));
        let mode = line.mode.as_ref();
        add("What can go wrong", text_of(mode, "mode"));
        add("Effect", text_of(mode, "effect"));
        let cause = line.cause.as_ref();
        add("Why (cause)", text_of(cause, "cause"));
        add("Prevention", text_of(cause, "prevention"));
        match line.detection_control() {
            Some(control) => {
                let control = Some(control);
                add(
                    "Detection",
                    format!(
                        "{} ({}, sample {}, {})",
                        text_of(control, "technique"),
                        text_of(control, "method").replace('_', " "),
                        text_of(control, "sample_size"),
                        text_of(control, "frequency")
                    ),
                );
                add("If the check fails", text_of(control, "reaction"));
            }
            None => add(
                "Controls on this item",
                line.controls
                    .iter()
                    .map(|control| text_of(Some(control), "technique"))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        }
        if let Some((severity, occurrence, detection)) = line.ratings() {
            add(
                "Ratings",
                format!(
                    "severity {severity}, occurrence {occurrence}, detection {detection}; RPN {}; Action Priority {}",
                    rpn(severity, occurrence, detection),
                    line.priority().unwrap_or('?')
                ),
            );
        }
        if let Some(cause) = &line.cause {
            let design = cause.text("cause_type").as_deref() == Some("design");
            add(
                "Analysed in",
                if design { "DFMEA" } else { "PFMEA" }.to_owned(),
            );
        }
        for (label, text) in self.linked_characteristics(&line.assignment.id)? {
            add(&label, text);
        }
        if let Some(paper) = paper.filter(|paper| paper.state() != Document::Nothing) {
            add("Work instruction", paper.state_text());
            add("Trained", paper.trained_names().join(", "));
            add(
                "To train again",
                paper.retrain.iter().cloned().collect::<Vec<_>>().join(", "),
            );
        }
        for action in &line.actions {
            let action = Some(action);
            add(
                "Action",
                format!(
                    "{} - {}, due {}: {}",
                    text_of(action, "title"),
                    text_of(action, "responsible"),
                    text_of(action, "due"),
                    text_of(action, "status").replace('_', " ")
                ),
            );
        }
        Ok(DetailPanel {
            title: "Selected line".to_owned(),
            fields,
        })
    }

    /// Every button of the easy view, with its form when it applies to the selected line.
    fn line_buttons(
        &self,
        line: Option<&Line>,
        paper: Option<&Paper>,
        lines: &[Line],
    ) -> Result<Vec<EasyButton>, String> {
        let suggested = line.and_then(|line| line.next().button());
        let mut forms = BTreeMap::<&str, ActionForm>::new();
        let new_item = form(
            "New item to keep under control",
            "easy-item",
            vec![
                text_arg("Part or process"),
                field(
                    "What must be right",
                    FieldArg::Positional,
                    picks(&PROPERTIES, true),
                    "",
                    true,
                ),
                text_opt("Required value", "requirement", false),
                field(
                    "Special class",
                    FieldArg::Option("significance"),
                    picks(&CLASS_PICKS, false),
                    "",
                    false,
                ),
                field(
                    "Measured as",
                    FieldArg::Option("value-space"),
                    picks(&MEASURED_PICKS, false),
                    "",
                    false,
                ),
                text_opt("Unit", "unit", false),
            ],
        );
        forms.insert("New item", new_item);

        let Some(line) = line else {
            // Without an item there is nothing the other buttons could act on.
            if suggested.is_none() {
                return Ok(buttons(forms, Some("New item")));
            }
            return Ok(buttons(forms, suggested));
        };
        let assignment = line.assignment.id.as_str();
        let place = line.place.as_str();
        let gauges = || {
            self.object_choices(
                ASSET_OBJECT_TYPE_NAME,
                Some(equals(
                    "asset_class",
                    PropertyValue::EnumValue("measuring_equipment".to_owned()),
                )),
            )
        };
        let method = || {
            field(
                "Kind of check",
                FieldArg::Option("method"),
                picks(&METHOD_PICKS, false),
                "",
                true,
            )
        };
        let technique = |label: &str| {
            field(
                label,
                FieldArg::Option("technique"),
                picks(&DETECTIONS, true),
                "",
                true,
            )
        };
        let sample = || {
            field(
                "How many are checked",
                FieldArg::Option("sample"),
                FieldKind::Text,
                "1",
                true,
            )
        };
        let gauge = |kind: FieldKind| {
            field(
                "Measuring equipment",
                FieldArg::Option("gauge"),
                kind,
                "",
                false,
            )
        };

        let texts = CORRECTABLE
            .into_iter()
            .filter_map(|(option, kind, property)| {
                let current = line.record(kind)?.text(property)?;
                Some(field(
                    correction_label(option),
                    FieldArg::Option(option),
                    FieldKind::Text,
                    &current,
                    true,
                ))
            })
            .collect::<Vec<_>>();
        let mut correction = vec![fixed(line.id())];
        correction.extend(texts);
        forms.insert(
            "Correct text",
            form(
                "Correct wording (a part or check name changes on all its lines)",
                CORRECTION,
                correction,
            ),
        );
        if let Some(paper) = paper {
            let part = paper.name();
            let state = paper.state();
            let issue = state == Document::NotIssued
                || (state == Document::OutOfDate && paper.draft.is_some());
            if issue {
                let revision = paper.revision().unwrap_or(0) + 1;
                forms.insert(
                    "Instruction",
                    form(
                        &format!("Issue the work instruction of {part}, revision {revision}"),
                        "issue-instruction",
                        vec![fixed(&paper.subject.id)],
                    ),
                );
            }
            if let (Some(issued), Some(revision)) = (&paper.issued, paper.revision()) {
                forms.insert(
                    "Training",
                    form(
                        &format!("Training on {part}, instruction revision {revision}"),
                        "record-training",
                        vec![
                            fixed(&issued.id),
                            text_arg("Who was trained"),
                            text_opt("Date (YYYY-MM-DD)", "date", true),
                            text_opt("Trainer", "trainer", false),
                        ],
                    ),
                );
            }
        }
        let mut risk = vec![
            fixed(assignment),
            field(
                "What can go wrong",
                FieldArg::Positional,
                picks(&DEFECTS, true),
                "",
                true,
            ),
            text_arg("Why (cause)"),
            field(
                "Where the cause lies",
                FieldArg::Option("type"),
                picks(&CAUSE_PICKS, false),
                "process",
                true,
            ),
            text_opt("Effect (what happens then)", "effect", true),
            field(
                "How bad is the effect (1-10)",
                FieldArg::Option("severity"),
                severity_scale(),
                "",
                true,
            ),
            field(
                "How often it happens (1-10)",
                FieldArg::Option("occurrence"),
                occurrence_scale(),
                "",
                true,
            ),
            field(
                "Chance it is missed (1-10)",
                FieldArg::Option("detection"),
                detection_scale(),
                "",
                true,
            ),
            text_opt("Prevention already used", "prevention", false),
        ];
        let mut others = lines
            .iter()
            .filter(|other| other.assignment.id != line.assignment.id)
            .map(|other| (other.assignment.id.clone(), other.place.clone()))
            .collect::<Vec<_>>();
        others.dedup();
        if !others.is_empty() {
            risk.push(field(
                "Comes from (characteristic)",
                FieldArg::Option("from"),
                FieldKind::Choice(others),
                "",
                false,
            ));
        }
        forms.insert(
            "New risk",
            form(&format!("New risk for {place}"), "easy-risk", risk),
        );
        forms.insert(
            "Control",
            form(
                &format!("Control for {place}"),
                "add-control",
                vec![
                    fixed(assignment),
                    technique("What is checked, and how"),
                    method(),
                    sample(),
                    text_opt("How often", "frequency", true),
                    text_opt("If the check fails", "reaction", true),
                    gauge(gauges()?),
                ],
            ),
        );
        if let Some(mode) = &line.mode {
            let name = mode.text("mode").unwrap_or_default();
            forms.insert(
                "Add cause",
                form(
                    &format!("Another cause of: {name}"),
                    "add-failure-cause",
                    vec![
                        fixed(&mode.id),
                        text_arg("Why (cause)"),
                        field(
                            "Where the cause lies",
                            FieldArg::Option("type"),
                            picks(&CAUSE_PICKS, false),
                            "process",
                            true,
                        ),
                        field(
                            "How often it happens (1-10)",
                            FieldArg::Option("occurrence"),
                            occurrence_scale(),
                            "",
                            true,
                        ),
                        field(
                            "Chance it is missed (1-10)",
                            FieldArg::Option("detection"),
                            detection_scale(),
                            "",
                            true,
                        ),
                        text_opt("Prevention already used", "prevention", false),
                    ],
                ),
            );
        }
        let Some(cause) = &line.cause else {
            return Ok(buttons(forms, suggested));
        };
        let name = cause.text("cause").unwrap_or_default();
        let current = |rating: &str| (cause.number(rating).unwrap_or(0.0) as u8).to_string();
        forms.insert(
            "Prevention",
            form(
                &format!("Prevention of: {name}"),
                "set-prevention",
                vec![
                    fixed(&cause.id),
                    field(
                        "What prevents it",
                        FieldArg::Positional,
                        FieldKind::Text,
                        &cause.text("prevention").unwrap_or_default(),
                        true,
                    ),
                    field(
                        "How often now (1-10)",
                        FieldArg::Option("occurrence"),
                        occurrence_scale(),
                        &current("occurrence"),
                        true,
                    ),
                ],
            ),
        );
        let missed = || {
            field(
                "Chance it is missed (1-10)",
                FieldArg::Option("detection"),
                detection_scale(),
                &current("detection"),
                true,
            )
        };
        forms.insert(
            "Detection",
            form(
                &format!("Detection of: {name}"),
                "easy-detection",
                vec![
                    fixed(&cause.id),
                    technique("How it is detected"),
                    method(),
                    sample(),
                    text_opt("How often", "frequency", true),
                    text_opt("If the check fails", "reaction", true),
                    missed(),
                    gauge(gauges()?),
                ],
            ),
        );
        if !line.controls.is_empty() {
            let known = FieldKind::Choice(
                line.controls
                    .iter()
                    .map(|control| {
                        (
                            control.id.clone(),
                            format!(
                                "{} ({})",
                                text_of(Some(control), "technique"),
                                text_of(Some(control), "method").replace('_', " ")
                            ),
                        )
                    })
                    .collect(),
            );
            forms.insert(
                "Existing check",
                form(
                    &format!("Detect with an existing check: {name}"),
                    "rate-failure-cause",
                    vec![
                        fixed(&cause.id),
                        field(
                            "Check",
                            FieldArg::Option("detection-control"),
                            known,
                            &cause.text("detection_control").unwrap_or_default(),
                            true,
                        ),
                        missed(),
                    ],
                ),
            );
        }
        if cause.text("status").as_deref() != Some("closed") {
            forms.insert(
                "New action",
                form(
                    &format!("Action against: {name}"),
                    "add-action",
                    vec![
                        fixed(&cause.id),
                        text_arg("What will be done"),
                        field(
                            "Type of action",
                            FieldArg::Option("type"),
                            picks(&ACTION_PICKS, false),
                            "process",
                            true,
                        ),
                        text_opt("Who", "responsible", true),
                        text_opt("Due (YYYY-MM-DD)", "due", true),
                    ],
                ),
            );
        }
        if !line.actions.is_empty() {
            let known = FieldKind::Choice(
                line.actions
                    .iter()
                    .map(|action| {
                        (
                            action.id.clone(),
                            format!(
                                "{} ({})",
                                text_of(Some(action), "title"),
                                text_of(Some(action), "status").replace('_', " ")
                            ),
                        )
                    })
                    .collect(),
            );
            forms.insert(
                "Action status",
                form(
                    &format!("Action status for: {name}"),
                    "set-action-status",
                    vec![
                        field("Action", FieldArg::Positional, known, "", true),
                        field(
                            "New status",
                            FieldArg::Positional,
                            picks(&STATUS_PICKS, false),
                            "",
                            true,
                        ),
                    ],
                ),
            );
        }
        Ok(buttons(forms, suggested))
    }
}

fn buttons(mut forms: BTreeMap<&str, ActionForm>, suggested: Option<&str>) -> Vec<EasyButton> {
    BUTTONS
        .into_iter()
        .map(|label| {
            let form = forms.remove(label);
            // A check that already exists is as good a next step as a new one.
            let linking = label == "Existing check" && suggested == Some("Detection");
            EasyButton {
                label,
                suggested: suggested == Some(label) || (linking && form.is_some()),
                form,
            }
        })
        .collect()
}
