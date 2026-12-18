//! Brings the files of the sister applications in: the container of Open FMEA
//! (`open_fmea.container`, one array per entity) and the backup of Open PPAP
//! (`open_ppap_backup_*.json`, parts and submissions). Each record becomes the commands a person
//! would type (`add-subject`, `add-failure-mode`, `add-ppap-submission`, `add-record`, ...), run
//! and journaled one by one, so that the audit trail stays the Runtime's and a replay needs no
//! file. What a record needs that is already there (found by its text) is not made again, so a
//! second import of the same file adds nothing; a record the desktop cannot take is told and the
//! rest goes on.

use std::collections::BTreeMap;

use crate::cli::{self, CommandOutput};
use crate::container_import::{parse, Json};
use crate::journal::Journal;
use crate::scenario::DemoApp;
use crate::session::{run_recorded, RecordedCommand};

struct Runner<'a> {
    app: &'a mut DemoApp,
    journal: &'a Journal,
    done: usize,
    refused: Vec<String>,
    notes: Vec<String>,
    journal_error: Option<String>,
}

impl Runner<'_> {
    fn run(&mut self, args: &[&str]) -> bool {
        if self.journal_error.is_some() {
            return false;
        }
        let args = args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        let recorded = run_recorded(self.app, self.journal, &args);
        if recorded.journal_error.is_some() {
            self.journal_error = recorded.journal_error;
            return false;
        }
        if recorded.output.exit_code == 0 {
            self.done += 1;
            true
        } else {
            let said = format!("{}{}", recorded.output.stdout, recorded.output.stderr);
            let head = args
                .iter()
                .take(3)
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" ");
            self.refused.push(format!("{head}: {}", said.trim()));
            false
        }
    }

    fn find(&self, type_name: &str, pairs: &[(&str, &str)]) -> Option<String> {
        self.app.find_by_texts(type_name, pairs)
    }

    /// The object, found or made by the command.
    fn ensure(&mut self, type_name: &str, pairs: &[(&str, &str)], args: &[&str]) -> Option<String> {
        if let Some(id) = self.find(type_name, pairs) {
            return Some(id);
        }
        self.run(args);
        self.find(type_name, pairs)
    }

    fn note(&mut self, text: String) {
        self.notes.push(text);
    }

    fn finish(self, what: &str, path: &str) -> RecordedCommand {
        let mut stdout = format!(
            "imported {what} from {path}: {} commands accepted, {} not taken\n",
            self.done,
            self.refused.len()
        );
        for note in &self.notes {
            stdout.push_str(&format!("  {note}\n"));
        }
        for line in &self.refused {
            stdout.push_str(&format!("  not taken: {line}\n"));
        }
        RecordedCommand {
            output: CommandOutput {
                exit_code: i32::from(self.done == 0 && !self.refused.is_empty()),
                stdout,
                stderr: String::new(),
            },
            journal_error: self.journal_error,
        }
    }
}

fn usage(message: String) -> RecordedCommand {
    RecordedCommand {
        output: CommandOutput {
            exit_code: cli::USAGE_EXIT_CODE,
            stdout: String::new(),
            stderr: format!("{message}\n"),
        },
        journal_error: None,
    }
}

fn load(path: &str) -> Result<Json, String> {
    let text =
        std::fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    parse(&text)
}

/// `Lower case with underscores`, the way the desktop writes a status.
fn key_of(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .replace([' ', '-', '/'], "_")
        .replace("__", "_")
}

/// The word of the list that the text names, else the default.
fn pick(text: &str, allowed: &[&str], default: &str) -> String {
    let key = key_of(text);
    allowed
        .iter()
        .find(|value| **value == key)
        .map_or_else(|| default.to_owned(), |value| (*value).to_owned())
}

/// `dd.mm.yyyy` or `yyyy-mm-dd` as `yyyy-mm-dd`.
fn iso_date(text: &str) -> Option<String> {
    let text = text.trim();
    let dotted = text.split('.').collect::<Vec<_>>();
    let iso = match dotted.as_slice() {
        [day, month, year] => format!("{year:0>4}-{month:0>2}-{day:0>2}"),
        _ => text.to_owned(),
    };
    let parts = iso.split('-').collect::<Vec<_>>();
    let ok = matches!(parts.as_slice(), [y, m, d]
        if y.len() == 4
            && m.len() == 2
            && d.len() == 2
            && [y, m, d].iter().all(|p| p.chars().all(|c| c.is_ascii_digit()))
            && m.parse::<u32>().is_ok_and(|m| (1..=12).contains(&m))
            && d.parse::<u32>().is_ok_and(|d| (1..=31).contains(&d)));
    ok.then_some(iso)
}

fn rating(row: &Json, key: &str) -> Option<String> {
    row.number(key)
        .filter(|value| (1.0..=10.0).contains(value) && value.fract() == 0.0)
        .map(|value| format!("{value:.0}"))
}

/// What the rows of the analyses taught the importer, to link what comes after.
#[derive(Default)]
struct Lines {
    /// Row id (DF-001) and the ids of the failure mode, the mode of Open FMEA and its causes
    /// to the failure mode and cause here.
    by_row: BTreeMap<String, (String, String)>,
    by_mode: BTreeMap<String, (String, String)>,
    by_cause: BTreeMap<String, (String, String)>,
    /// The same by the words of the failure and of the cause (lower case), and the names that the
    /// catalogue arrays of Open FMEA (`failureModes`, `causes`) give to their identities.
    by_failure_text: BTreeMap<String, (String, String)>,
    by_cause_text: BTreeMap<String, (String, String)>,
    /// The first line of each element or step (lower case), for what the file ties to a step.
    by_subject: BTreeMap<String, (String, String)>,
    mode_names: BTreeMap<String, String>,
    cause_names: BTreeMap<String, String>,
}

impl Lines {
    fn find(&self, reference: &str) -> Option<&(String, String)> {
        let reference = reference.trim();
        self.by_row
            .get(reference)
            .or_else(|| self.by_mode.get(reference))
            .or_else(|| self.by_cause.get(reference))
            .or_else(|| {
                let name = self.mode_names.get(reference)?.to_lowercase();
                self.by_failure_text.get(&name)
            })
            .or_else(|| {
                let name = self.cause_names.get(reference)?.to_lowercase();
                self.by_cause_text.get(&name)
            })
    }
}

/// One analysis (design, process, preventive maintenance, system): each row becomes a subject
/// with a characteristic (the function), a failure mode and a cause.
#[allow(clippy::too_many_arguments)]
fn import_rows(
    r: &mut Runner,
    root: &Json,
    array: &str,
    level: (&str, &str),
    subject_keys: &[&str],
    kind: &str,
    cause_type: &str,
    effect_level: &str,
    lines: &mut Lines,
) {
    let rows = root.get(array).map(Json::items).unwrap_or_default();
    if rows.is_empty() {
        return;
    }
    r.ensure(
        "quality.structure_level",
        &[("name", level.0)],
        &["define-level", level.0, level.1],
    );
    for row in rows {
        let id = row.string("id");
        let subject = subject_keys
            .iter()
            .map(|key| row.string(key))
            .find(|value| !value.is_empty())
            .unwrap_or_default();
        let failure = row.string("failure");
        let (Some(severity), Some(occurrence), Some(detection)) =
            (rating(row, "s"), rating(row, "o"), rating(row, "d"))
        else {
            r.note(format!(
                "{array} {id}: S, O and D must be whole numbers 1-10, left out"
            ));
            continue;
        };
        if subject.is_empty() || failure.is_empty() {
            r.note(format!(
                "{array} {id}: no element or no failure mode, left out"
            ));
            continue;
        }
        let function = Some(row.string("function"))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| "Function not stated".to_owned());
        let effect = Some(row.string("effect"))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| "Effect not stated".to_owned());
        let cause = Some(row.string("cause"))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| "Cause not stated".to_owned());
        let Some(subject_id) = r.ensure(
            "quality.subject",
            &[("name", &subject)],
            &["add-subject", &subject, level.0],
        ) else {
            continue;
        };
        let Some(characteristic) = r.ensure(
            "quality.characteristic",
            &[("name", &function)],
            &[
                "define-characteristic",
                &function,
                &format!("--kind={kind}"),
                "--value-space=categorical",
            ],
        ) else {
            continue;
        };
        let Some(assignment) = r.ensure(
            "quality.assignment",
            &[
                ("characteristic", &characteristic),
                ("subject", &subject_id),
            ],
            &["assign-characteristic", &characteristic, &subject_id],
        ) else {
            continue;
        };
        let Some(mode) = r.ensure(
            "quality.failure_mode",
            &[("assignment", &assignment), ("mode", &failure)],
            &[
                "add-failure-mode",
                &assignment,
                &failure,
                &format!("--effect={effect}"),
                &format!("--effect-level={effect_level}"),
                &format!("--severity={severity}"),
            ],
        ) else {
            continue;
        };
        let existed = r
            .find(
                "quality.failure_cause",
                &[("failure_mode", &mode), ("cause", &cause)],
            )
            .is_some();
        let Some(cause_id) = r.ensure(
            "quality.failure_cause",
            &[("failure_mode", &mode), ("cause", &cause)],
            &[
                "add-failure-cause",
                &mode,
                &cause,
                &format!("--type={cause_type}"),
                &format!("--occurrence={occurrence}"),
                &format!("--detection={detection}"),
            ],
        ) else {
            continue;
        };
        if !existed {
            let status = pick(
                &row.string("status"),
                &["open", "in_progress", "closed"],
                "open",
            );
            if status != "open" {
                r.run(&[
                    "rate-failure-cause",
                    &cause_id,
                    &format!("--status={status}"),
                ]);
            }
        }
        let pair = (mode, cause_id);
        lines
            .by_failure_text
            .entry(failure.to_lowercase())
            .or_insert_with(|| pair.clone());
        lines
            .by_cause_text
            .entry(cause.to_lowercase())
            .or_insert_with(|| pair.clone());
        for key in subject_keys_of(&subject) {
            lines.by_subject.entry(key).or_insert_with(|| pair.clone());
        }
        if !id.is_empty() {
            lines.by_row.insert(id, pair.clone());
        }
        let reference = row.string("failureModeId");
        if !reference.is_empty() {
            lines
                .by_mode
                .entry(reference)
                .or_insert_with(|| pair.clone());
        }
        if let Some(first) = row.strings("causeIds").first() {
            lines.by_cause.entry(first.clone()).or_insert(pair);
        }
    }
}

/// A record of a register: made when it is not there, with the status it had.
fn register(
    r: &mut Runner,
    slug: &str,
    primary: &str,
    fields: &[(&str, String)],
    status: Option<&str>,
) -> Option<String> {
    let register = crate::registers_model::register_of_slug(slug)?;
    if primary.trim().is_empty() {
        return None;
    }
    let existed = r
        .find(register.type_name, &[(register.primary, primary)])
        .is_some();
    let options = fields
        .iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(name, value)| format!("--{name}={}", value.trim()))
        .collect::<Vec<_>>();
    let mut args = vec!["add-record", slug, primary];
    args.extend(options.iter().map(String::as_str));
    let id = r.ensure(register.type_name, &[(register.primary, primary)], &args)?;
    if !existed {
        if let Some(status) = status {
            let status = pick(
                status,
                register.statuses,
                register.statuses.first().copied().unwrap_or(""),
            );
            if register.statuses.first() != Some(&status.as_str()) && !status.is_empty() {
                r.run(&["set-record-status", &id, &status]);
            }
        }
    }
    Some(id)
}

/// The level of the parts that measurement files name.
const PART_LEVEL: (&str, &str) = ("part", "5");

/// Measured values of a Q-DAS (AQDEF) file (ADR-0012): each becomes a `record-value` command
/// on the characteristic of its part, both made when they are not there. A unit that is not
/// the recorded one is never converted: the values are left out.
pub fn import_aqdef(app: &mut DemoApp, journal: &Journal, args: &[String]) -> RecordedCommand {
    let Some(path) = args.get(1) else {
        return usage("import-aqdef requires <measurements.dfq>".to_owned());
    };
    let read = std::fs::read(path)
        .map_err(|error| format!("cannot read {path}: {error}"))
        .and_then(|bytes| crate::aqdef::read(&crate::documents::plain_text(&bytes)));
    let file = match read {
        Ok(file) => file,
        Err(message) => return usage(message),
    };
    let name = std::path::Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().replace('"', "'"))
        .unwrap_or_default();
    let mut r = Runner {
        app,
        journal,
        done: 0,
        refused: Vec::new(),
        notes: file.notes.clone(),
        journal_error: None,
    };
    let (mut taken, mut there) = (0, 0);
    for feature in &file.features {
        import_feature(&mut r, &name, feature, &mut taken, &mut there);
    }
    r.note(format!(
        "{taken} values recorded, {there} were recorded before"
    ));
    r.finish("measurements", path)
}

/// A name that a command line can carry.
fn plain_name(text: &str) -> String {
    text.replace('"', "'").trim().to_owned()
}

fn import_feature(
    r: &mut Runner,
    file: &str,
    feature: &crate::aqdef::Feature,
    taken: &mut usize,
    there: &mut usize,
) {
    let name = plain_name(&feature.name);
    let unit = plain_name(&feature.unit);
    let part = plain_name(&format!("{} {}", feature.part_number, feature.part_name));
    let part = if part.is_empty() {
        format!("Part of {file}")
    } else {
        part
    };
    r.ensure(
        "quality.structure_level",
        &[("name", PART_LEVEL.0)],
        &["define-level", PART_LEVEL.0, PART_LEVEL.1],
    );
    let Some(subject) = r.ensure(
        "quality.subject",
        &[("name", &part)],
        &["add-subject", &part, PART_LEVEL.0],
    ) else {
        return;
    };
    let unit_option = format!("--unit={unit}");
    let mut define = vec![
        "define-characteristic",
        &name,
        "--kind=product",
        "--value-space=quantitative",
    ];
    if !unit.is_empty() {
        define.push(&unit_option);
    }
    let Some(characteristic) = r.ensure("quality.characteristic", &[("name", &name)], &define)
    else {
        return;
    };
    let (space, recorded_unit) = r.app.space_and_unit(&characteristic);
    if space != "quantitative" {
        r.note(format!(
            "{name}: {characteristic} is not a measured quantity, values left out"
        ));
        return;
    }
    if !unit.is_empty() && !recorded_unit.is_empty() && !unit.eq_ignore_ascii_case(&recorded_unit) {
        r.note(format!(
            "{name}: the file is in {unit}, {characteristic} in {recorded_unit}; values left out, nothing is converted"
        ));
        return;
    }
    let requirement = plain_name(&feature.requirement);
    let requirement_option = format!("--requirement={requirement}");
    let mut assign = vec!["assign-characteristic", &characteristic, &subject];
    if !requirement.is_empty() {
        assign.push(&requirement_option);
    }
    let Some(assignment) = r.ensure(
        "quality.assignment",
        &[("characteristic", &characteristic), ("subject", &subject)],
        &assign,
    ) else {
        return;
    };
    let recorded_requirement = r.app.requirement_of(&assignment);
    if !requirement.is_empty() && recorded_requirement != requirement {
        r.note(format!(
            "{name}: the file asks {requirement}, {assignment} keeps \"{recorded_requirement}\""
        ));
    }

    // A value with its time is the same value in whichever file it comes; one without a time
    // is told by the file and its place in it.
    let before = r.app.values_with_reference(&assignment);
    let mut same = BTreeMap::<(&str, &str), usize>::new();
    for (at, reading) in feature.readings.iter().enumerate() {
        let reference = if reading.measured_at.is_empty() {
            format!("AQDEF {file} #{}", at + 1)
        } else {
            let nth = same
                .entry((&reading.measured_at, &reading.value))
                .or_default();
            *nth += 1;
            format!("AQDEF {} #{nth}", plain_name(&reading.measured_at))
        };
        if before.contains(&(reading.value.clone(), reference.clone())) {
            *there += 1;
            continue;
        }
        let reference = format!("--reference={reference}");
        let date = reading.date.as_ref().map(|date| format!("--date={date}"));
        let mut line = vec![
            "record-value",
            &assignment,
            &reading.value,
            "--basis=measured",
            &reference,
        ];
        if let Some(date) = &date {
            line.push(date);
        }
        let sample = plain_name(&reading.sample)
            .chars()
            .take(crate::quality_model::LONGEST_SAMPLE)
            .collect::<String>();
        let sample = (!sample.is_empty()).then(|| format!("--sample={sample}"));
        if let Some(sample) = &sample {
            line.push(sample);
        }
        // What refuses one value refuses the others of this characteristic too.
        if !r.run(&line) {
            return;
        }
        *taken += 1;
    }
}

/// The container of Open FMEA.
pub fn import_fmea(app: &mut DemoApp, journal: &Journal, args: &[String]) -> RecordedCommand {
    let Some(path) = args.get(1) else {
        return usage("import-fmea requires <open_fmea.container>".to_owned());
    };
    let root = match load(path) {
        Ok(root) => root,
        Err(message) => return usage(message),
    };
    if root.get("dfmea").is_none()
        && root.get("pfmea").is_none()
        && root.get("failureModes").is_none()
    {
        return usage(format!(
            "{path} is not an Open FMEA container (no dfmea, pfmea or failureModes)"
        ));
    }
    let mut r = Runner {
        app,
        journal,
        done: 0,
        refused: Vec::new(),
        notes: Vec::new(),
        journal_error: None,
    };
    let items = |key: &str| root.get(key).map(Json::items).unwrap_or_default();

    // Projects and the people.
    for project in items("projects") {
        register(
            &mut r,
            "fmea-project",
            &project.string("name"),
            &[
                ("types", project.strings("types").join(", ")),
                ("owner", project.string("owner")),
                ("start", project.string("start")),
                ("revision", project.string("revision")),
            ],
            Some(&project.string("status")),
        );
    }
    for person in items("team").iter().chain(items("users")) {
        register(
            &mut r,
            "team-member",
            &person.string("name"),
            &[
                (
                    "role",
                    Some(person.string("role"))
                        .filter(|role| !role.is_empty())
                        .unwrap_or_else(|| "member".to_owned()),
                ),
                ("area", person.string("department")),
            ],
            None,
        );
    }

    // The analyses.
    let mut lines = Lines::default();
    import_rows(
        &mut r,
        &root,
        "dfmea",
        ("Design element", "1"),
        &["element"],
        "product",
        "design",
        "end",
        &mut lines,
    );
    import_rows(
        &mut r,
        &root,
        "pfmea",
        ("Process step", "2"),
        &["step", "operation"],
        "process",
        "process",
        "local",
        &mut lines,
    );
    import_rows(
        &mut r,
        &root,
        "pmfmea",
        ("Equipment", "3"),
        &["asset", "equipment", "element", "item", "step"],
        "process",
        "process",
        "local",
        &mut lines,
    );
    import_rows(
        &mut r,
        &root,
        "systemfmea",
        ("System element", "4"),
        &["system", "element", "item", "step"],
        "system",
        "design",
        "system",
        &mut lines,
    );

    for (array, names) in [
        ("failureModes", &mut lines.mode_names),
        ("causes", &mut lines.cause_names),
    ] {
        for item in items(array) {
            names.insert(item.string("id"), item.string("name"));
        }
    }

    // The characteristics of Open FMEA.
    for item in items("characteristics") {
        let name = item.string("name");
        if name.is_empty() {
            continue;
        }
        let unit = item.string("unit");
        let kind = pick(
            &item.string("type"),
            &crate::quality_model::KINDS,
            "product",
        );
        let significance = pick(
            &item.string("classification"),
            &crate::quality_model::SIGNIFICANCES,
            "none",
        );
        let mut args = vec![
            "define-characteristic".to_owned(),
            name.clone(),
            format!("--kind={kind}"),
            format!(
                "--value-space={}",
                if unit.is_empty() {
                    "categorical"
                } else {
                    "quantitative"
                }
            ),
            format!("--significance={significance}"),
        ];
        if !unit.is_empty() {
            args.push(format!("--unit={unit}"));
        }
        let args = args.iter().map(String::as_str).collect::<Vec<_>>();
        r.ensure("quality.characteristic", &[("name", &name)], &args);
    }

    // Actions of the lines.
    let mut action_ids = BTreeMap::new();
    for action in items("actions") {
        let title = action.string("title");
        let linked = action.string("linked");
        let Some((_, cause)) = lines.find(&linked).cloned() else {
            r.note(format!(
                "action {} ({title}): no line of an analysis carries {linked}, left out",
                action.string("id")
            ));
            continue;
        };
        let Some(due) = iso_date(&action.string("due")) else {
            r.note(format!(
                "action {}: the due date {} is not a date, left out",
                action.string("id"),
                action.string("due")
            ));
            continue;
        };
        let kind = action.string("type").to_lowercase();
        let kind = ["design", "detection", "supplier"]
            .into_iter()
            .find(|word| kind.contains(word))
            .unwrap_or("process");
        let responsible = Some(action.string("responsible"))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| "unassigned".to_owned());
        let existed = r
            .find("quality.action", &[("cause", &cause), ("title", &title)])
            .is_some();
        let Some(id) = r.ensure(
            "quality.action",
            &[("cause", &cause), ("title", &title)],
            &[
                "add-action",
                &cause,
                &title,
                &format!("--type={kind}"),
                &format!("--responsible={responsible}"),
                &format!("--due={due}"),
            ],
        ) else {
            continue;
        };
        action_ids.insert(action.string("id"), id.clone());
        if !existed {
            let status = pick(
                &action.string("status"),
                &["open", "in_progress", "completed", "closed", "cancelled"],
                "open",
            );
            if status != "open" {
                r.run(&["set-action-status", &id, &status]);
            }
        }
    }

    // Validations: the stages are 0 not started, 1 completed, 2 in execution, 3 overdue.
    for test in items("validations") {
        let name = test.string("name");
        if name.is_empty() {
            continue;
        }
        let linked = test
            .string("linked")
            .split(',')
            .filter_map(|reference| lines.find(reference).map(|(mode, _)| mode.clone()))
            .collect::<Vec<_>>();
        let mut args = vec!["add-validation-test".to_owned(), name.clone()];
        if !linked.is_empty() {
            args.push(format!("--linked={}", linked.join(",")));
        }
        let args_ref = args.iter().map(String::as_str).collect::<Vec<_>>();
        let existed = r.find("validation.test", &[("name", &name)]).is_some();
        let Some(id) = r.ensure("validation.test", &[("name", &name)], &args_ref) else {
            continue;
        };
        if existed {
            continue;
        }
        for (index, stage) in crate::validation_model::STAGES.iter().enumerate() {
            let state = test
                .get("stages")
                .and_then(|list| list.items().get(index))
                .and_then(value_number)
                .unwrap_or(0.0);
            let state = match state as i64 {
                1 => "completed",
                2 => "in_execution",
                3 => "overdue",
                _ => continue,
            };
            r.run(&["set-validation-stage", &id, stage.0, state]);
        }
    }

    // Functions, design elements and the other registers.
    for function in items("functions") {
        let name = function.string("name");
        if !name.is_empty() {
            r.ensure(
                "quality.function",
                &[("name", &name)],
                &["add-function", &name],
            );
        }
    }
    let mut elements = BTreeMap::new();
    for element in items("designElements") {
        if let Some(id) = register(
            &mut r,
            "design-element",
            &element.string("name"),
            &[("source", element.string("source"))],
            Some(&element.string("status")),
        ) {
            elements.insert(element.string("id"), id);
        }
    }
    for interface in items("interfaces") {
        let (from, to) = (interface.string("fromId"), interface.string("toId"));
        let (Some(from), Some(to)) = (elements.get(&from), elements.get(&to)) else {
            r.note(format!(
                "interface {}: its elements are not among the design elements, left out",
                interface.string("id")
            ));
            continue;
        };
        let kind = pick(
            &interface.string("type"),
            &["physical", "energy", "information", "material"],
            "physical",
        );
        let name = Some(interface.string("name"))
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| format!("{from} to {to}"));
        let existed = r
            .find(
                "quality.interface",
                &[("name", &name), ("from", from), ("to", to)],
            )
            .is_some();
        if !existed {
            r.run(&[
                "add-record",
                "interface",
                &name,
                &format!("--from={from}"),
                &format!("--to={to}"),
                &format!("--kind={kind}"),
            ]);
        }
    }
    for diagram in items("parameterDiagrams") {
        let title = root
            .get("dfmea")
            .map(Json::items)
            .unwrap_or_default()
            .iter()
            .find(|row| row.string("id") == diagram.string("dfmeaId"))
            .map(|row| row.string("element"))
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| diagram.string("dfmeaId"));
        let values = diagram.get("values");
        let value = |label: &str| values.map(|v| v.string(label)).unwrap_or_default();
        register(
            &mut r,
            "p-diagram",
            &title,
            &[
                ("input_signals", value("Input Signals")),
                ("control_factors", value("Control Factors")),
                ("noise_factors", value("Noise Factors")),
                ("ideal_function", value("Ideal Function")),
                ("error_states", value("Error States")),
                ("output", value("Output / Response")),
            ],
            None,
        );
    }
    let mut characteristics = BTreeMap::new();
    for item in items("softwareCharacteristics") {
        let category = pick(
            &item.string("category"),
            &[
                "usability",
                "reliability",
                "performance",
                "security",
                "compatibility",
                "safety",
            ],
            "other",
        );
        if let Some(id) = register(
            &mut r,
            "software-characteristic",
            &item.string("name"),
            &[
                ("category", category),
                (
                    "requirement",
                    Some(item.string("requirement"))
                        .filter(|t| !t.is_empty())
                        .unwrap_or_else(|| item.string("name")),
                ),
                ("target", item.string("target")),
                ("verification", item.string("verification")),
                (
                    "criticality",
                    pick(
                        &item.string("criticality"),
                        &["low", "medium", "high"],
                        "medium",
                    ),
                ),
            ],
            Some(&item.string("status")),
        ) {
            characteristics.insert(item.string("id"), id);
        }
    }
    for gap in items("requirementGaps") {
        let status = key_of(&gap.string("status"));
        let status = if status.starts_with("converted") {
            "converted"
        } else if status.starts_with("closed") {
            "closed"
        } else {
            "open"
        };
        let mut fields = vec![
            ("area", gap.string("area")),
            ("gap_type", gap.string("gapType")),
            ("potential_failure_mode", gap.string("potentialFailureMode")),
            ("source", gap.string("source")),
        ];
        if let Some(severity) = rating(gap, "severity") {
            fields.push(("severity", severity));
        }
        if let Some(id) = characteristics.get(&gap.string("linkedCharacteristic")) {
            fields.push(("linked_characteristic", id.clone()));
        }
        register(
            &mut r,
            "requirement-gap",
            &gap.string("text"),
            &fields,
            Some(status),
        );
    }
    for case in items("learningCases") {
        register(
            &mut r,
            "learning-case",
            &case.string("title"),
            &[
                ("domain", case.string("domain")),
                ("failure_mode", case.string("failureMode")),
                ("cause", case.string("cause")),
                ("detection", case.string("detection")),
                ("methods", case.strings("methods").join(", ")),
                ("action", case.string("action")),
                ("result", case.string("result")),
                ("lessons", case.strings("lessons").join("; ")),
            ],
            None,
        );
    }
    for review in items("reviewSchedules") {
        let name = Some(review.string("name"))
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| review.string("title"));
        let Some(due) = iso_date(&review.string("due")) else {
            r.note(format!(
                "review {name}: the due date is not a date, left out"
            ));
            continue;
        };
        register(
            &mut r,
            "review",
            &name,
            &[
                (
                    "kind",
                    pick(
                        &review.string("type"),
                        &[
                            "fmea_review",
                            "design_review",
                            "validation_review",
                            "management_review",
                            "customer_review",
                        ],
                        "fmea_review",
                    ),
                ),
                ("due", due),
                ("owner", review.string("owner")),
                ("subject", review.string("subject")),
            ],
            Some(&review.string("status")),
        );
    }

    // Poka-yoke against the failure modes of the lines.
    for item in items("pokaYoke") {
        let name = item.string("name");
        let reference = [item.string("linkedFailure"), item.string("linkedCause")]
            .into_iter()
            .find_map(|reference| lines.find(&reference).cloned());
        let Some((mode, cause)) = reference else {
            r.note(format!(
                "poka-yoke {name}: no line of an analysis carries {}, left out",
                item.string("linkedFailure")
            ));
            continue;
        };
        let kind = item.string("type").to_lowercase();
        let kind = match (kind.contains("prevention"), kind.contains("detection")) {
            (true, true) => "prevention_and_detection",
            (false, true) => "detection",
            _ => "prevention",
        };
        let existed = r
            .find(
                "quality.poka-yoke",
                &[("failure_mode", &mode), ("name", &name)],
            )
            .is_some();
        if existed {
            continue;
        }
        let mut args = vec![
            "add-poka-yoke".to_owned(),
            mode.clone(),
            name.clone(),
            format!("--kind={kind}"),
            format!(
                "--mechanism={}",
                or_text(&item.string("mechanism"), "not stated")
            ),
            format!(
                "--reaction={}",
                or_text(&item.string("reaction"), "not stated")
            ),
        ];
        if item.get("linkedCause").is_some()
            && lines.by_cause.contains_key(&item.string("linkedCause"))
        {
            args.push(format!("--cause={cause}"));
        }
        if let Some(target) = item
            .number("effectivenessTarget")
            .filter(|t| (0.0..=100.0).contains(t))
        {
            args.push(format!("--target={target:.0}"));
        }
        let args_ref = args.iter().map(String::as_str).collect::<Vec<_>>();
        if r.run(&args_ref) {
            if let Some(id) = r.find(
                "quality.poka-yoke",
                &[("failure_mode", &mode), ("name", &name)],
            ) {
                let status = pick(
                    &item.string("status"),
                    &["proposed", "planned", "implemented", "verified"],
                    "proposed",
                );
                if status != "proposed" {
                    r.run(&["set-poka-yoke-status", &id, &status]);
                }
            }
        }
    }

    import_controls(&mut r, &root, &lines);
    import_evidence(&mut r, &root, &action_ids);
    import_eight_d(&mut r, &root, &lines);

    // What Open FMEA holds that the desktop has no place for yet.
    let left = [
        "changes",
        "transactions",
        "riskHistory",
        "controlPlans",
        "maintenance",
        "assets",
        "operations",
        "systemTree",
    ]
    .into_iter()
    .filter_map(|key| {
        let count = items(key).len();
        (count > 0).then(|| format!("{key} ({count})"))
    })
    .collect::<Vec<_>>();
    if !left.is_empty() {
        r.note(format!(
            "left out, no place for them yet: {}",
            left.join(", ")
        ));
    }
    r.finish("the Open FMEA container", path)
}

/// The keys under which a step is known: its words, and its number ("10 - Cutting" is also #10).
fn subject_keys_of(name: &str) -> Vec<String> {
    let name = name.trim().to_lowercase();
    let mut keys = vec![name.clone()];
    if let Some(number) = name.split_whitespace().next() {
        if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) {
            keys.push(format!("#{number}"));
        }
    }
    keys
}

/// How a control is kept, from the words of the file.
fn control_method(words: &str) -> &'static str {
    let words = words.to_lowercase();
    let has = |list: &[&str]| list.iter().any(|word| words.contains(word));
    if has(&["spc", "chart"]) {
        "spc_chart"
    } else if has(&["first"]) {
        "first_piece"
    } else if has(&["poka", "error", "mistake"]) {
        "error_proofing"
    } else if has(&["audit"]) {
        "audit"
    } else if has(&["check"]) {
        "check_sheet"
    } else if has(&["inspect", "test", "measure", "caliper", "scan", "each"]) {
        "full_inspection"
    } else {
        "other"
    }
}

/// The cause that the first of the comma-separated references of a control names.
fn cause_of(lines: &Lines, linked: &str) -> Option<String> {
    linked
        .split(',')
        .find_map(|reference| lines.find(reference).map(|(_, cause)| cause.clone()))
}

/// Prevention and detection controls of the causes, and the controls of the process steps.
fn import_controls(r: &mut Runner, root: &Json, lines: &Lines) {
    let items = |key: &str| root.get(key).map(Json::items).unwrap_or_default();
    // One prevention text and one detection control for a cause: the first detection control is
    // the control, the others are told.
    let mut prevention: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for control in items("preventionControls") {
        let name = control.string("name");
        let Some(cause) = cause_of(lines, &control.string("linked")) else {
            r.note(format!(
                "prevention control {} ({name}): linked to {}, no line of an analysis carries it, left out",
                control.string("id"),
                control.string("linked")
            ));
            continue;
        };
        prevention.entry(cause).or_default().push(name);
    }
    for (cause, names) in prevention {
        let text = names.join("; ");
        if r.find("quality.failure_cause", &[("prevention", &text)])
            .is_none()
        {
            r.run(&["set-prevention", &cause, &text]);
        }
    }
    let mut detected = Vec::new();
    for control in items("detectionControls") {
        let name = control.string("name");
        let Some(cause) = cause_of(lines, &control.string("linked")) else {
            r.note(format!(
                "detection control {} ({name}): linked to {}, no line of an analysis carries it, left out",
                control.string("id"),
                control.string("linked")
            ));
            continue;
        };
        if detected.contains(&cause) {
            r.note(format!(
                "detection control {name}: the cause {cause} has one already, left out"
            ));
            continue;
        }
        detected.push(cause.clone());
        if r.app
            .quality_field("quality.failure_cause", &cause, "detection_control")
            .is_some()
        {
            continue;
        }
        let method = control_method(&format!(
            "{} {}",
            control.string("method"),
            control.string("type")
        ));
        r.run(&[
            "easy-detection",
            &cause,
            &format!("--technique={name}"),
            &format!("--method={method}"),
            "--sample=1",
            "--frequency=not stated",
            "--reaction=not stated",
        ]);
    }
    for control in items("processControls") {
        let name = control.string("name");
        let found = subject_keys_of(&control.string("step"))
            .into_iter()
            .find_map(|key| lines.by_subject.get(&key));
        let Some((mode, _)) = found else {
            r.note(format!(
                "process control {} ({name}): no line of an analysis for the step {}, left out",
                control.string("id"),
                control.string("step")
            ));
            continue;
        };
        let Some(assignment) = r
            .app
            .quality_field("quality.failure_mode", mode, "assignment")
        else {
            continue;
        };
        let how = or_text(&control.string("method"), &control.string("type"));
        let technique = format!("{name} ({how})");
        if r.find(
            "quality.control",
            &[("assignment", &assignment), ("technique", &technique)],
        )
        .is_some()
        {
            continue;
        }
        let method = control_method(&format!(
            "{} {} {name}",
            control.string("method"),
            control.string("type")
        ));
        r.run(&[
            "add-control",
            &assignment,
            &format!("--technique={technique}"),
            &format!("--method={method}"),
            "--sample=1",
            &format!(
                "--frequency={}",
                or_text(&control.string("frequency"), "not stated")
            ),
            "--reaction=not stated",
        ]);
    }
}

/// `dd Mon yyyy`, `dd.mm.yyyy` or `yyyy-mm-dd` as `yyyy-mm-dd`.
fn any_date(text: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    if let [day, month, year] = text.split_whitespace().collect::<Vec<_>>().as_slice() {
        let month = MONTHS
            .iter()
            .position(|name| month.to_lowercase().starts_with(name))?;
        return iso_date(&format!("{day:0>2}.{:02}.{year}", month + 1));
    }
    iso_date(text)
}

/// Evidence that is tied to an action of the file (the other ties point to nothing here).
fn import_evidence(r: &mut Runner, root: &Json, actions: &BTreeMap<String, String>) {
    for item in root.get("evidence").map(Json::items).unwrap_or_default() {
        let title = item.string("name");
        let link = item.string("link");
        let Some(action) = link
            .split(['/', ','])
            .find_map(|token| actions.get(token.trim()))
        else {
            r.note(format!(
                "evidence {} ({title}): linked to {link}, no action of the file, left out",
                item.string("id")
            ));
            continue;
        };
        let Some(date) = any_date(&item.string("date")) else {
            r.note(format!(
                "evidence {}: the date {} is not a date, left out",
                item.string("id"),
                item.string("date")
            ));
            continue;
        };
        if r.find("quality.evidence", &[("action", action), ("title", &title)])
            .is_some()
        {
            continue;
        }
        let words = format!("{} {}", item.string("type"), item.string("method")).to_lowercase();
        let kind = [
            ("audit", "audit"),
            ("inspect", "inspection"),
            ("measure", "measurement"),
            ("capab", "capability_study"),
            ("trial", "trial_run"),
            ("document", "document"),
        ]
        .into_iter()
        .find(|(word, _)| words.contains(word))
        .map_or("test", |(_, kind)| kind);
        // Open FMEA records how far the test is, not whether it passed.
        r.run(&[
            "add-evidence",
            action,
            &title,
            &format!("--kind={kind}"),
            "--result=inconclusive",
            &format!("--date={date}"),
            &format!(
                "--reference={}",
                or_text(&item.string("method"), &item.string("id"))
            ),
        ]);
    }
}

/// 8D reports and the root cause analyses that belong to them.
fn import_eight_d(r: &mut Runner, root: &Json, lines: &Lines) {
    let items = |key: &str| root.get(key).map(Json::items).unwrap_or_default();
    let mut reports: BTreeMap<String, String> = BTreeMap::new();
    for report in items("eightD") {
        let title = report.string("title");
        let Some((mode, _)) = lines.find(&report.string("linkedFailure")).cloned() else {
            r.note(format!(
                "8D {} ({title}): linked to {}, no line of an analysis carries it, left out",
                report.string("id"),
                report.string("linkedFailure")
            ));
            continue;
        };
        let pairs = [("failure_mode", mode.as_str()), ("title", title.as_str())];
        let existed = r.find("quality.eight_d", &pairs).is_some();
        let Some(id) = r.ensure(
            "quality.eight_d",
            &pairs,
            &[
                "open-8d",
                &mode,
                &title,
                &format!("--owner={}", or_text(&report.string("owner"), "unassigned")),
                &format!("--team={}", or_text(&report.string("team"), "not stated")),
            ],
        ) else {
            continue;
        };
        reports.insert(report.string("linkedFailure"), id.clone());
        if existed {
            continue;
        }
        for step in ["D0", "D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8"] {
            let text = report
                .get("steps")
                .map(|steps| steps.string(step))
                .unwrap_or_default();
            if !text.is_empty() {
                r.run(&["set-8d-step", &id, step, &text]);
            }
        }
        if report.string("status").to_lowercase().starts_with("clos") {
            r.run(&["close-8d", &id]);
        }
    }
    for analysis in items("rootCauseAnalyses") {
        let Some(report) = reports.get(&analysis.string("linkedFailure")) else {
            r.note(format!(
                "root cause analysis {}: no 8D report of the file for {}, left out",
                analysis.string("id"),
                analysis.string("linkedFailure")
            ));
            continue;
        };
        let mut entries: Vec<(String, String)> = analysis
            .strings("whyChain")
            .into_iter()
            .map(|text| ("why".to_owned(), text))
            .collect();
        if let Some(Json::Object(categories)) = analysis.get("categories") {
            for (name, list) in categories {
                for text in list.items() {
                    if let Json::Text(text) = text {
                        entries.push((name.to_lowercase(), text.clone()));
                    }
                }
            }
        }
        for (kind, text) in entries {
            let pairs = [
                ("eight_d", report.as_str()),
                ("kind", kind.as_str()),
                ("text", text.as_str()),
            ];
            if r.find("quality.analysis_entry", &pairs).is_none() {
                r.run(&["add-8d-analysis", report, &kind, &text]);
            }
        }
    }
}

fn or_text(text: &str, default: &str) -> String {
    if text.is_empty() {
        default.to_owned()
    } else {
        text.to_owned()
    }
}

fn value_number(value: &Json) -> Option<f64> {
    match value {
        Json::Number(number) => Some(*number),
        _ => None,
    }
}

/// The backup of Open PPAP.
pub fn import_ppap(app: &mut DemoApp, journal: &Journal, args: &[String]) -> RecordedCommand {
    let Some(path) = args.get(1) else {
        return usage("import-ppap requires <open_ppap_backup.json>".to_owned());
    };
    let root = match load(path) {
        Ok(root) => root,
        Err(message) => return usage(message),
    };
    let state = root.get("state").unwrap_or(&root);
    if state.get("parts").is_none() || state.get("subs").is_none() {
        return usage(format!(
            "{path} is not an Open PPAP backup (no parts and submissions)"
        ));
    }
    let mut r = Runner {
        app,
        journal,
        done: 0,
        refused: Vec::new(),
        notes: Vec::new(),
        journal_error: None,
    };
    let mut parts = BTreeMap::new();
    for part in state.get("parts").map(Json::items).unwrap_or_default() {
        let number = part.string("part_number");
        let name = or_text(&part.string("part_name"), &number);
        let mut args = vec![
            "add-ppap-part".to_owned(),
            number.clone(),
            format!("--name={name}"),
        ];
        for (option, key) in [
            ("customer", "customer"),
            ("supplier", "supplier_name"),
            ("supplier-code", "supplier_code"),
        ] {
            let value = part.string(key);
            if !value.is_empty() {
                args.push(format!("--{option}={value}"));
            }
        }
        let args_ref = args.iter().map(String::as_str).collect::<Vec<_>>();
        let customer = part.string("customer");
        let mut pairs = vec![("part_number", number.as_str())];
        if !customer.is_empty() {
            pairs.push(("customer", customer.as_str()));
        }
        if let Some(id) = r.ensure("ppap.part", &pairs, &args_ref) {
            parts.insert(part.string("id"), id);
        }
    }
    for sub in state.get("subs").map(Json::items).unwrap_or_default() {
        let Some(part) = parts.get(&sub.string("partId")) else {
            r.note(format!(
                "submission {}: its part is not taken in, left out",
                sub.string("id")
            ));
            continue;
        };
        let level = sub
            .number("level")
            .map_or("3".to_owned(), |level| format!("{level:.0}"));
        let revision = or_text(&sub.string("revision"), "A");
        let reason = sub.string("reason");
        let reason = crate::ppap_model::REASONS
            .iter()
            .find(|known| known.eq_ignore_ascii_case(&reason))
            .copied()
            .unwrap_or("Other");
        let pairs = [
            ("part", part.as_str()),
            ("level", level.as_str()),
            ("revision", revision.as_str()),
        ];
        let existed = r.find("ppap.submission", &pairs).is_some();
        let Some(submission) = r.ensure(
            "ppap.submission",
            &pairs,
            &[
                "add-ppap-submission",
                part,
                &format!("--level={level}"),
                &format!("--revision={revision}"),
                &format!("--reason={reason}"),
            ],
        ) else {
            continue;
        };
        if existed {
            continue;
        }
        let result = sub.string("result").to_lowercase();
        let result = if result.starts_with("reject") {
            "rejected"
        } else if result.starts_with("interim") {
            "interim"
        } else {
            "approved"
        };
        if result != "approved" {
            r.run(&["set-ppap-result", &submission, result]);
        }
        let records = sub.get("records");
        for element in crate::ppap_model::ELEMENTS.iter() {
            let Some(record) = records.and_then(|records| records.get(element.key)) else {
                continue;
            };
            let Some(id) = r.find(
                "ppap.element",
                &[("submission", &submission), ("element", element.key)],
            ) else {
                continue;
            };
            let status = match record.string("status").as_str() {
                "n/a" | "not_applicable" => "not_applicable",
                other => crate::ppap_model::STATUSES
                    .iter()
                    .find(|known| **known == other)
                    .copied()
                    .unwrap_or("submit"),
            };
            let include = match record.get("include") {
                Some(Json::Bool(false)) => "no",
                _ => "yes",
            };
            let mut args = vec![
                "set-ppap-element".to_owned(),
                id,
                format!("--status={status}"),
                format!("--include={include}"),
            ];
            if let Some(file) = record
                .get("files")
                .map(Json::items)
                .and_then(|files| files.first())
            {
                let name = file.string("name");
                if !name.is_empty() {
                    args.push(format!("--file={name}"));
                }
            }
            let notes = record.string("notes");
            if !notes.is_empty() {
                args.push(format!("--notes={notes}"));
            }
            let args_ref = args.iter().map(String::as_str).collect::<Vec<_>>();
            r.run(&args_ref);
        }
    }
    r.note(
        "the files of the elements stay in Open PPAP (only their names are taken in)".to_owned(),
    );
    r.finish("the Open PPAP backup", path)
}
