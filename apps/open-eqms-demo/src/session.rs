use std::io::{BufRead, Write};

use crate::cli::{self, CommandOutput};
use crate::journal::{Journal, TIME_ENTRY};
use crate::scenario::DemoApp;

pub const JOURNAL_FAILURE_EXIT_CODE: i32 = 3;

const PROMPT: &str = "open-eqms> ";

/// Rebuilds state by replaying every journaled command, discarding their output.
pub fn replay_journal(app: &mut DemoApp, journal: &Journal) -> Result<(), String> {
    for entry in journal.load()? {
        replay_entry(app, &entry);
    }
    Ok(())
}

/// One entry of a journal, as a replay runs it: a time entry says when the command after it
/// was done.
pub fn replay_entry(app: &mut DemoApp, entry: &[String]) {
    match entry {
        [mark, time] if mark == TIME_ENTRY => app.record_time(Some(time.clone())),
        _ => {
            cli::run_command(app, entry);
            app.record_time(None);
        }
    }
}

/// Reads the records again when another program has added to them; true when it did.
pub fn reload_if_grown(app: &mut DemoApp, journal: &Journal) -> Result<bool, String> {
    if !journal.grown() {
        return Ok(false);
    }
    let mut fresh = DemoApp::new();
    replay_journal(&mut fresh, journal)?;
    crate::kept::open(&mut fresh, journal);
    // Not a record: the person at this program ticked it.
    fresh.set_ai_lead(app.ai_lead());
    *app = fresh;
    Ok(true)
}

pub struct RecordedCommand {
    pub output: CommandOutput,
    /// Set when the command ran but could not be written to the journal.
    pub journal_error: Option<String>,
}

/// Runs one command and records it in the journal when it changed state.
pub fn run_recorded(app: &mut DemoApp, journal: &Journal, args: &[String]) -> RecordedCommand {
    // An import of a file stands for many commands, saved to the disk together.
    if (args[0].starts_with("import-") && args[0] != "import-object")
        || matches!(
            args[0].as_str(),
            "register-forms" | "link-part" | "software-use-found"
        )
    {
        let before = app.fact_marks();
        let (mut recorded, saved) = journal.gathered(|| run_one(app, journal, args));
        recorded.journal_error = recorded.journal_error.or(saved.err());
        if !journal.is_gathering() && app.fact_marks() != before {
            tell(
                &mut recorded.output,
                crate::kept::keep(app, journal, before),
            );
        }
        return recorded;
    }
    run_one(app, journal, args)
}

fn run_one(app: &mut DemoApp, journal: &Journal, args: &[String]) -> RecordedCommand {
    if args[0] == "import-project" {
        return import_project(app, journal, args);
    }
    // The lists of the workbooks, saved as CSV: the window and the browser send these.
    if matches!(
        args[0].as_str(),
        "import-customers"
            | "import-meetings"
            | "import-events"
            | "import-tolerances"
            | "import-emails"
            | "import-documents"
    ) {
        let kind = args[0].trim_start_matches("import-").to_owned();
        let mut line = vec!["import-project".to_owned(), kind];
        line.extend(args[1..].iter().cloned());
        return import_project(app, journal, &line);
    }
    if args[0] == "import-fmea" {
        return crate::foreign_import::import_fmea(app, journal, args);
    }
    if args[0] == "import-aqdef" {
        return crate::foreign_import::import_aqdef(app, journal, args);
    }
    if args[0] == "import-ppap" {
        return crate::foreign_import::import_ppap(app, journal, args);
    }
    if args[0] == "import-container" {
        return import_container(app, journal, args);
    }
    if args[0] == "register-forms" {
        return register_forms(app, journal);
    }
    if args[0] == "link-part" {
        return link_part(app, journal, args);
    }
    if args[0] == "verify-report" {
        return verify_report(journal, args);
    }
    if args[0] == "software-open" {
        return program_open(app, args);
    }
    if args[0] == "software-use-found" {
        return program_use_found(app, journal);
    }
    // A state-changing command must not run against state that another process has
    // already moved past: its identities would collide with the journal.
    if cli::is_mutating(&args[0]) {
        if let Err(message) = journal
            .ensure_current()
            .and_then(|()| journal.check_writable())
        {
            return RecordedCommand {
                output: CommandOutput {
                    exit_code: JOURNAL_FAILURE_EXIT_CODE,
                    stdout: String::new(),
                    stderr: String::new(),
                },
                journal_error: Some(message),
            };
        }
    }
    // Refused only for what is entered now: a journal written before this check replays.
    if cli::is_mutating(&args[0]) {
        if let Some(message) = impossible_date(args).or_else(|| impossible_time(args)) {
            return RecordedCommand {
                output: CommandOutput {
                    exit_code: 1,
                    stdout: String::new(),
                    stderr: format!("{message}\n"),
                },
                journal_error: None,
            };
        }
    }
    // A submission is approved only when the documents its level asks for are there. Refused
    // only for what is entered now, so that a journal written before this check replays.
    if args[0] == "set-ppap-result" {
        if let Some(message) = approval_without_documents(app, args) {
            return RecordedCommand {
                output: CommandOutput {
                    exit_code: 1,
                    stdout: String::new(),
                    stderr: format!("{message}\n"),
                },
                journal_error: None,
            };
        }
    }
    // A released document is revised, not corrected. Refused only for what is entered now.
    if args[0] == "set-record" {
        if let Some(id) = args.get(1).filter(|id| app.is_released_document(id)) {
            return RecordedCommand {
                output: CommandOutput {
                    exit_code: 1,
                    stdout: String::new(),
                    stderr: format!(
                        "{id} is released and is not corrected: set its status in_review (set-record-status {id} in_review), record the revision and its approval, then release it again\n"
                    ),
                },
                journal_error: None,
            };
        }
    }
    let before = app.fact_marks();
    let time = cli::is_mutating(&args[0]).then(crate::clock::machine_time);
    app.record_time(time.clone());
    let mut output = cli::run_command(app, args);
    app.record_time(None);
    let reached_app = output.exit_code != cli::USAGE_EXIT_CODE;
    let journal_error = match time {
        Some(time) if reached_app => journal.append_timed(&time, args).err(),
        _ => None,
    };
    // Only what is in the journal is kept; a gathering keeps once, when it is done.
    if journal_error.is_none() && !journal.is_gathering() && app.fact_marks() != before {
        tell(&mut output, crate::kept::keep(app, journal, before));
    }
    RecordedCommand {
        output,
        journal_error,
    }
}

fn tell(output: &mut CommandOutput, told: Vec<String>) {
    for line in told {
        output.stderr.push_str(&line);
        output.stderr.push('\n');
    }
}

/// An approval of a PPAP submission that still lacks documents the level asks for: told, with
/// the elements, so that the person gives them or sets the result interim.
fn approval_without_documents(app: &mut DemoApp, args: &[String]) -> Option<String> {
    let (submission, result) = (args.get(1)?, args.get(2)?);
    if result != "approved" {
        return None;
    }
    let lacking = app.ppap_lacking(submission);
    (!lacking.is_empty()).then(|| {
        format!(
            "{submission} cannot be approved: the level asks for documents that are neither given nor made from the records: {}. Set them (set-ppap-element <element-id> --file=..) or set the result interim.",
            lacking.join("; ")
        )
    })
}

/// A date option that names a day there is not, such as 30 February. The commands themselves
/// only look at the shape, and must go on doing so for the sake of old journals.
fn impossible_date(args: &[String]) -> Option<String> {
    const DATES: [&str; 15] = [
        "date",
        "due",
        "next",
        "plan",
        "done",
        "discussed",
        "delivery",
        "received",
        "planned",
        "review",
        "start",
        "end",
        "from",
        "to",
        "expires",
    ];
    args.iter().find_map(|arg| {
        let (name, value) = arg.strip_prefix("--")?.split_once('=')?;
        let shaped = value.len() == 10
            && value.bytes().enumerate().all(|(at, byte)| match at {
                4 | 7 => byte == b'-',
                _ => byte.is_ascii_digit(),
            });
        (DATES.contains(&name) && shaped && crate::calendar::parts(value).is_none())
            .then(|| format!("--{name}: there is no day {value}"))
    })
}

/// The moment a machine was registered that is not one. The command would make the machine
/// and only then refuse its history, so it is looked at before anything is done.
fn impossible_time(args: &[String]) -> Option<String> {
    if !matches!(args[0].as_str(), "add-equipment" | "register-asset") {
        return None;
    }
    let value = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--registered-at="))?
        .trim();
    let digits = |text: &str, shape: &str| {
        text.len() == shape.len()
            && text.bytes().zip(shape.bytes()).all(|(byte, want)| {
                if want == b'0' {
                    byte.is_ascii_digit()
                } else {
                    byte == want
                }
            })
    };
    let good = value.is_empty()
        || value.split_once('T').is_some_and(|(day, time)| {
            digits(day, "0000-00-00")
                && crate::calendar::parts(day).is_some()
                && time.strip_suffix('Z').is_some_and(|time| {
                    let (time, fraction) = time.split_once('.').unwrap_or((time, "0"));
                    digits(time, "00:00:00")
                        && !fraction.is_empty()
                        && fraction.bytes().all(|byte| byte.is_ascii_digit())
                })
        });
    (!good).then(|| format!("--registered-at: write it as 2026-12-31T08:00:00Z (UTC), not {value}"))
}

/// Brings a file in as the commands it stands for, each run and recorded like a typed one, so
/// that a replay of the journal needs no file. A line the command refuses is told, and the rest
/// goes on.
fn import_project(app: &mut DemoApp, journal: &Journal, args: &[String]) -> RecordedCommand {
    let fail = |message: String| RecordedCommand {
        output: CommandOutput {
            exit_code: cli::USAGE_EXIT_CODE,
            stdout: String::new(),
            stderr: format!(
                "{message}
"
            ),
        },
        journal_error: None,
    };
    let (Some(kind), Some(path)) = (args.get(1), args.get(2)) else {
        return fail(
            "import-project requires <scope|statement|requirements|orders|customers|meetings|events> <file>".to_owned(),
        );
    };
    let commands = match crate::project_import::commands_of(kind, path) {
        Ok(commands) => commands,
        Err(message) => return fail(message),
    };
    let (mut done, mut refused, mut journal_error) = (0, Vec::new(), None);
    for command in &commands {
        let mut recorded = run_recorded(app, journal, command);
        if recorded.journal_error.is_none() && recorded.output.exit_code != 0 {
            recorded = as_another_message(app, journal, command).unwrap_or(recorded);
        }
        if recorded.journal_error.is_some() {
            journal_error = recorded.journal_error;
            break;
        }
        if recorded.output.exit_code == 0 {
            done += 1;
        } else {
            let said = format!("{}{}", recorded.output.stdout, recorded.output.stderr);
            refused.push(format!("{}: {}", command[1], said.trim()));
        }
    }
    let mut stdout = format!(
        "imported {} from {path}: {done} of {} entries taken in
",
        crate::project_import::what(kind),
        commands.len()
    );
    for line in &refused {
        stdout.push_str(&format!(
            "  not taken: {line}
"
        ));
    }
    RecordedCommand {
        output: CommandOutput {
            exit_code: i32::from(done == 0 && !refused.is_empty()),
            stdout,
            stderr: String::new(),
        },
        journal_error,
    }
}

/// Two messages may have the same sender, subject and minute (notices of a system, say). The
/// name of an entry is entered once, so a second one, told apart by its Message-ID, is
/// entered with a number after its name.
fn as_another_message(
    app: &mut DemoApp,
    journal: &Journal,
    command: &[String],
) -> Option<RecordedCommand> {
    if command.get(1).map(String::as_str) != Some("communication") {
        return None;
    }
    let id = command
        .iter()
        .find_map(|arg| arg.strip_prefix("--msgid="))?;
    if app.knows_message(id) {
        return None;
    }
    (2..=50).find_map(|number| {
        let mut numbered = command.to_vec();
        numbered[2] = format!("{} ({number})", command[2]);
        let recorded = run_recorded(app, journal, &numbered);
        (recorded.output.exit_code == 0 || recorded.journal_error.is_some()).then_some(recorded)
    })
}

/// The file of that name among the documents the command makes, made again in a folder of its own.
fn made_again(app: &mut DemoApp, words: &str, file: &str) -> Result<Vec<u8>, String> {
    let name = std::path::Path::new(file)
        .file_name()
        .ok_or_else(|| format!("{file} has no name"))?
        .to_owned();
    let folder = std::env::temp_dir().join(format!("open-eqms-verify-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let mut command = words.split(" :: ").map(str::to_owned).collect::<Vec<_>>();
    command.push(format!("--folder={}", folder.display()));
    let output = cli::run_command(app, &command);
    let found = (output.exit_code == 0)
        .then(|| find_file(&folder, &name))
        .flatten()
        .map(std::fs::read);
    let _ = std::fs::remove_dir_all(&folder);
    match found {
        Some(Ok(bytes)) => Ok(bytes),
        Some(Err(error)) => Err(error.to_string()),
        None => Err(format!(
            "the command did not make a file named {}",
            name.to_string_lossy()
        )),
    }
}

fn find_file(folder: &std::path::Path, name: &std::ffi::OsStr) -> Option<std::path::PathBuf> {
    for entry in std::fs::read_dir(folder).ok()?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_file(&path, name) {
                return Some(found);
            }
        } else if path.file_name() == Some(name) {
            return Some(path);
        }
    }
    None
}

/// Finds a report again from the records of the moment it was made and says whether the file
/// is that report: the footer of a report names what was asked for and the position of the
/// records; the journal is replayed up to that position, the report made again and compared
/// with the file byte for byte.
fn said(exit_code: i32, text: String) -> RecordedCommand {
    let fine = exit_code == 0;
    RecordedCommand {
        output: CommandOutput {
            exit_code,
            stdout: if fine {
                format!("{text}\n")
            } else {
                String::new()
            },
            stderr: if fine {
                String::new()
            } else {
                format!("{text}\n")
            },
        },
        journal_error: None,
    }
}

/// Starts a program of the register `program` (by record or by name), with a file when one is
/// named, else with the default file of the record. Starting a program changes no record.
fn program_open(app: &mut DemoApp, args: &[String]) -> RecordedCommand {
    let Some(which) = args.get(1) else {
        return said(
            cli::USAGE_EXIT_CODE,
            "software-open requires <program-record-or-name> [<file>]".to_owned(),
        );
    };
    let programs = match app.program_records() {
        Ok(programs) => programs,
        Err(message) => return said(1, message),
    };
    let Some(program) = programs
        .iter()
        .find(|program| &program.id == which || program.name.eq_ignore_ascii_case(which))
    else {
        return said(
            1,
            format!(
                "{which} is not a software program of the register; the page Software lists them"
            ),
        );
    };
    let folder = app.program_folder(program.kind);
    // A file name alone is looked for in the subfolder of the kind of program first.
    let named = args.get(2).map(|file| {
        let beside = folder.as_ref().map(|folder| folder.join(file));
        match beside {
            Some(beside) if !std::path::Path::new(file).exists() && beside.is_file() => {
                beside.display().to_string()
            }
            _ => file.clone(),
        }
    });
    let file = named
        .as_deref()
        .or(Some(program.opens.as_str()).filter(|file| !file.is_empty()));
    match crate::programs::launch(
        &program.name,
        &program.path,
        file,
        folder.as_deref(),
        program.dock,
    ) {
        Ok(text) => said(0, text),
        Err(message) => said(1, message),
    }
}

/// Records the programs found on this computer that no record names yet.
fn program_use_found(app: &mut DemoApp, journal: &Journal) -> RecordedCommand {
    let new = match app.program_found_new() {
        Ok(new) => new,
        Err(message) => return said(1, message),
    };
    let mut done = 0;
    for one in &new {
        let line = vec![
            "add-record".to_owned(),
            "software".to_owned(),
            one.name.clone(),
            format!("--kind={}", one.kind),
            format!("--path={}", one.path),
        ];
        let recorded = run_recorded(app, journal, &line);
        if recorded.journal_error.is_some() {
            return recorded;
        }
        if recorded.output.exit_code == 0 {
            done += 1;
        }
    }
    said(0, format!("took in {done} programs found on this computer"))
}

/// What came of a line an AI sent: what the AI is told, what the person is shown, and
/// whether it worked.
pub struct AiRun {
    pub told: String,
    pub shown: String,
    pub ok: bool,
}

/// Runs a line an AI sent. What it reads leaves the program, so it reads what `inside` is
/// sent (ADR-0016): a command that only reads does not have the other records. One that
/// changes something runs on everything, so that what is recorded is right, and the lines of
/// its answer that name a hidden record are not passed on.
pub fn run_line_for_ai(app: &mut DemoApp, journal: &Journal, line: &str) -> AiRun {
    let refused = |why: String| AiRun {
        told: why.clone(),
        shown: why,
        ok: false,
    };
    let as_it_is = |(text, ok): (String, bool)| AiRun {
        told: text.clone(),
        shown: text,
        ok,
    };
    if let Some(why) = ai_refusal(app, line) {
        return refused(why);
    }
    // Without knowing what to hide nothing is run.
    let hidden = match app.hidden_from_ai() {
        Ok(hidden) => hidden,
        Err(error) => return refused(error),
    };
    let args = cli::split_command_line(line).unwrap_or_default();
    let Some(verb) = args.first().map(String::as_str) else {
        return as_it_is(run_line(app, journal, line));
    };
    if hidden.is_empty() {
        return as_it_is(run_line(app, journal, line));
    }
    if let Some(record) = hidden.iter().find(|record| {
        args.iter()
            .any(|arg| words(arg).any(|word| word == record.id))
    }) {
        return refused(format!("{} is not shown to an AI", record.id));
    }
    if verb == "export-database" || args.iter().any(|arg| arg == "--for=owner") {
        return refused(
            "this would hold records an AI is not shown: the person makes it, or make it --for=inside, partner or outside"
                .to_owned(),
        );
    }
    // What makes a file says itself for whom, and filters for that one.
    if cli::is_sent_out(&args) {
        return as_it_is(run_line(app, journal, line));
    }
    let changes = cli::is_mutating(verb)
        || verb.starts_with("import-")
        || matches!(verb, "register-forms" | "link-part" | "software-use-found");
    if changes {
        let (shown, ok) = run_line(app, journal, line);
        return AiRun {
            told: without_hidden(&shown, &hidden),
            shown,
            ok,
        };
    }
    match app.sending_to(crate::scenario::AI_CLEARANCE, |app| {
        Ok(run_line(app, journal, line))
    }) {
        Ok(said) => as_it_is(said),
        Err(error) => refused(error),
    }
}

/// The words of a text as identities are written.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
}

/// The text without the lines that name a hidden record; the line that was sent stays.
fn without_hidden(text: &str, hidden: &[crate::scenario::Hidden]) -> String {
    let mut told = Vec::new();
    let mut left = 0;
    for (at, line) in text.lines().enumerate() {
        let lower = line.to_lowercase();
        let names = hidden.iter().any(|record| {
            words(line).any(|word| word == record.id)
                || record
                    .called
                    .iter()
                    .any(|called| lower.contains(&called.to_lowercase()))
        });
        if names && !(at == 0 && line.starts_with("> ")) {
            left += 1;
        } else {
            told.push(line);
        }
    }
    let mut told = told.join("\n");
    told.push('\n');
    if left > 0 {
        told.push_str(&format!(
            "(lines left out because they name a record an AI is not shown: {left})\n"
        ));
    }
    told
}

/// Why an AI connected to the program may not run this line, if it may not. The person chooses
/// which programs are started from here; the AI starts one of those and cannot name another.
pub fn ai_refusal(app: &DemoApp, line: &str) -> Option<String> {
    let args = cli::split_command_line(line).ok()?;
    let first = args.first()?.as_str();
    let names_a_program = match first {
        "software-use-found" | "import-object" | "import-container" => true,
        "add-record" => args.get(1).is_some_and(|register| register == "software"),
        "set-record" | "set-record-status" => args.get(1).is_some_and(|id| {
            app.program_records()
                .is_ok_and(|all| all.iter().any(|program| &program.id == id))
        }),
        _ => false,
    };
    if first == "add-record"
        && args
            .get(1)
            .is_some_and(|register| register == "classification")
    {
        return Some(
            "what may be sent to whom is decided by a person: an AI cannot classify a record"
                .to_owned(),
        );
    }
    if let Some(why) = ai_knowledge_refusal(app, &args) {
        return Some(why);
    }
    names_a_program.then(|| {
        "the software programs are chosen by the person on the page Software; an AI can start one of them (software-open) but cannot add or change one"
            .to_owned()
    })
}

/// What an AI may write of what an organization knows: a lesson, a know-how record, a possible
/// cause or a step entry of a problem, each marked as its suggestion. A person approves, changes,
/// closes, records reuse and accepts evidence (PRS-000 Section 16 and Appendix B: what an AI says
/// stays visibly apart from what a person approved).
fn ai_knowledge_refusal(app: &DemoApp, args: &[String]) -> Option<String> {
    let first = args.first()?.as_str();
    let register = args.get(1).map(String::as_str);
    let suggestion = args.iter().any(|arg| arg == "--source=ai-suggestion");
    let refused = match (first, register) {
        ("add-record", Some("lesson" | "know-how" | "problem-hypothesis" | "problem-entry")) => {
            !suggestion
        }
        ("add-record", Some("know-how-reuse" | "problem-evidence"))
        | ("accept-evidence" | "link-fmea", _) => true,
        ("set-record" | "set-record-status", Some(id)) => {
            let named = |ids: Result<Vec<String>, String>| {
                ids.is_ok_and(|all| all.iter().any(|one| one == id))
            };
            named(app.lesson_ids()) || named(app.know_how_ids()) || named(app.problem_ids())
        }
        _ => false,
    };
    refused.then(|| {
        "an AI may add a lesson, know-how, possible cause or step entry only as a suggestion (--source=ai-suggestion); a person approves, changes, closes, records reuse and accepts evidence"
            .to_owned()
    })
}

fn verify_report(journal: &Journal, args: &[String]) -> RecordedCommand {
    let said = |exit_code: i32, text: String| RecordedCommand {
        output: CommandOutput {
            exit_code,
            stdout: if exit_code == 0 {
                text.clone()
            } else {
                String::new()
            },
            stderr: if exit_code == 0 {
                String::new()
            } else {
                format!("{text}\n")
            },
        },
        journal_error: None,
    };
    let Some(file) = args.get(1) else {
        return said(
            cli::USAGE_EXIT_CODE,
            "verify-report requires <report.pdf>".to_owned(),
        );
    };
    let bytes = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(error) => return said(1, format!("cannot read {file}: {error}")),
    };
    let text = match crate::documents::extract_bytes("pdf", &bytes) {
        Ok(document) => document.text(),
        Err(error) => return said(1, format!("{file} cannot be read as a PDF: {error}")),
    };
    let Some((source, position, check)) = crate::pdf::read_trace(&text) else {
        return said(
            1,
            format!("{file} carries no trace: it was not made by Open-EQMS, or before reports were traced"),
        );
    };
    let commands = match journal.load() {
        Ok(commands) => commands,
        Err(error) => return said(1, error),
    };
    // Where the records stood after each command of the journal.
    let mut walk = DemoApp::new();
    let mut stood = Vec::with_capacity(commands.len());
    for command in &commands {
        replay_entry(&mut walk, command);
        stood.push(walk.history_last_position());
    }
    let now = walk.history_last_position();
    let upto = if position == 0 {
        Some(0)
    } else {
        stood
            .iter()
            .rposition(|at| *at == position)
            .map(|index| index + 1)
    };
    let Some(upto) = upto else {
        return said(
            1,
            format!(
                "the records of position {position} are not in this journal (it ends at position {now}); the file was made from other records"
            ),
        );
    };
    let mut then = DemoApp::new();
    for command in &commands[..upto] {
        replay_entry(&mut then, command);
    }
    let again = if let Some(words) = source.strip_prefix("make :: ") {
        match made_again(&mut then, words, file) {
            Ok(again) => again,
            Err(error) => return said(1, format!("{source} cannot be made again: {error}")),
        }
    } else {
        match then.report_of_source(&source) {
            Ok(again) => again,
            Err(error) => {
                return said(
                    1,
                    format!("the report {source} cannot be made again: {error}"),
                )
            }
        }
    };
    let mut out = format!(
        "{file}\n  asked for: {source}\n  records at position {position} (after {upto} of {} commands of the journal; now at {now})\n  check in the file: {check}\n",
        commands.len()
    );
    if again == bytes {
        out.push_str("  made again from those records: identical, byte for byte\n");
        if now != position {
            out.push_str(&format!(
                "  the records have changed since: {} commands are newer, so the report made now may differ\n",
                commands.len() - upto
            ));
        }
        said(0, out)
    } else {
        out.push_str("  made again from those records: DIFFERENT; the file was changed or was made by another version\n");
        said(1, out)
    }
}

/// Links records to a part as `add-record part-link` commands, each run and recorded.
fn link_part(app: &mut DemoApp, journal: &Journal, args: &[String]) -> RecordedCommand {
    let fail = |message: String| RecordedCommand {
        output: CommandOutput {
            exit_code: cli::USAGE_EXIT_CODE,
            stdout: String::new(),
            stderr: format!("{message}\n"),
        },
        journal_error: None,
    };
    let Some(part) = args.get(1) else {
        return fail(
            "link-part requires <part-id-or-number> [<record-id> ...] [--page=<page-id>]"
                .to_owned(),
        );
    };
    let page = args[2..].iter().find_map(|arg| arg.strip_prefix("--page="));
    let records = args[2..]
        .iter()
        .filter(|arg| !arg.starts_with("--"))
        .cloned()
        .collect::<Vec<_>>();
    if records.is_empty() && page.is_none() {
        return fail("link-part needs a record id or --page=<page-id>".to_owned());
    }
    let commands = match app.link_commands(part, &records, page) {
        Ok(commands) => commands,
        Err(message) => return fail(message),
    };
    let (mut done, mut refused, mut journal_error) = (0, Vec::new(), None);
    for command in &commands {
        let recorded = run_recorded(app, journal, command);
        if recorded.journal_error.is_some() {
            journal_error = recorded.journal_error;
            break;
        }
        if recorded.output.exit_code == 0 {
            done += 1;
        } else {
            let said = format!("{}{}", recorded.output.stdout, recorded.output.stderr);
            refused.push(format!("{}: {}", command[2], said.trim()));
        }
    }
    let mut stdout = format!("linked {done} of {} records to {part}\n", commands.len());
    for line in &refused {
        stdout.push_str(&format!("  not taken: {line}\n"));
    }
    RecordedCommand {
        output: CommandOutput {
            exit_code: i32::from(done == 0 && !refused.is_empty()),
            stdout,
            stderr: String::new(),
        },
        journal_error,
    }
}

/// Records a controlled document for each official form that has none, as `add-record`
/// commands, each run and recorded like a typed one.
fn register_forms(app: &mut DemoApp, journal: &Journal) -> RecordedCommand {
    let commands = match app.form_commands() {
        Ok(commands) => commands,
        Err(message) => {
            return RecordedCommand {
                output: CommandOutput {
                    exit_code: cli::USAGE_EXIT_CODE,
                    stdout: String::new(),
                    stderr: format!("{message}\n"),
                },
                journal_error: None,
            }
        }
    };
    let (mut done, mut refused, mut journal_error) = (0, Vec::new(), None);
    for command in &commands {
        let recorded = run_recorded(app, journal, command);
        if recorded.journal_error.is_some() {
            journal_error = recorded.journal_error;
            break;
        }
        if recorded.output.exit_code == 0 {
            done += 1;
        } else {
            let said = format!("{}{}", recorded.output.stdout, recorded.output.stderr);
            refused.push(format!("{}: {}", command[2], said.trim()));
        }
    }
    let mut stdout = format!(
        "registered {done} of {} forms that had no controlled document\n",
        commands.len()
    );
    for line in &refused {
        stdout.push_str(&format!("  not taken: {line}\n"));
    }
    RecordedCommand {
        output: CommandOutput {
            exit_code: i32::from(done == 0 && !refused.is_empty()),
            stdout,
            stderr: String::new(),
        },
        journal_error,
    }
}

/// Brings a shared container in as `import-object` commands, each run and recorded.
fn import_container(app: &mut DemoApp, journal: &Journal, args: &[String]) -> RecordedCommand {
    let fail = |message: String| RecordedCommand {
        output: CommandOutput {
            exit_code: cli::USAGE_EXIT_CODE,
            stdout: String::new(),
            stderr: format!("{message}\n"),
        },
        journal_error: None,
    };
    let Some(path) = args.get(1) else {
        return fail("import-container requires <file.json>".to_owned());
    };
    let commands = match crate::container_import::commands_of(path) {
        Ok(commands) => commands,
        Err(message) => return fail(message),
    };
    let (mut done, mut refused, mut journal_error) = (0, Vec::new(), None);
    for command in &commands {
        let recorded = run_recorded(app, journal, command);
        if recorded.journal_error.is_some() {
            journal_error = recorded.journal_error;
            break;
        }
        if recorded.output.exit_code == 0 {
            done += 1;
        } else {
            let said = format!("{}{}", recorded.output.stdout, recorded.output.stderr);
            refused.push(format!("{} {}: {}", command[1], command[2], said.trim()));
        }
    }
    let mut stdout = format!(
        "imported the container {path}: {done} of {} objects taken in\n",
        commands.len()
    );
    for line in &refused {
        stdout.push_str(&format!("  not taken: {line}\n"));
    }
    RecordedCommand {
        output: CommandOutput {
            exit_code: i32::from(done == 0 && !refused.is_empty()),
            stdout,
            stderr: String::new(),
        },
        journal_error,
    }
}

/// Runs a line typed or built by a renderer (the window, a browser) as the shell would, and
/// records it in the journal when it changed state. Returns the text to show (the line, then
/// its output) and whether it worked. All renderers go through this, so a command behaves the
/// same in each of them.
pub fn run_line(app: &mut DemoApp, journal: &Journal, line: &str) -> (String, bool) {
    let args = match cli::split_command_line(line) {
        Ok(args) if !args.is_empty() => args,
        Ok(_) => {
            return (
                "Type a command, or use the Actions in the context panel.".to_owned(),
                false,
            )
        }
        Err(message) => return (message, false),
    };
    if matches!(args[0].as_str(), "help" | "--help") {
        return (
            format!(
                "> {line}
{}",
                cli::help_text()
            ),
            true,
        );
    }
    if crate::actions::has_placeholder(line) && cli::is_mutating(&args[0]) {
        return (
            "Fill in every <...> placeholder before running the command.".to_owned(),
            false,
        );
    }
    if matches!(args[0].as_str(), "run-demo" | "shell") {
        return (format!("{} cannot run inside the window.", args[0]), false);
    }
    let recorded = run_recorded(app, journal, &args);
    let mut text = format!(
        "> {line}\n{}{}",
        recorded.output.stdout, recorded.output.stderr
    );
    if let Some(error) = &recorded.journal_error {
        text.push_str(error);
        text.push('\n');
    }
    let ok = recorded.output.exit_code == 0 && recorded.journal_error.is_none();
    (text, ok)
}

/// Reads commands from `input` until `exit`, `quit` or end of input.
/// Returns the process exit code: 0 normally, or the journal failure code.
pub fn run_shell<R: BufRead, W: Write, E: Write>(
    app: &mut DemoApp,
    journal: &Journal,
    input: R,
    mut out: W,
    mut err: E,
    interactive: bool,
) -> i32 {
    let mut lines = input.lines();
    loop {
        if interactive {
            let _ = write!(out, "{PROMPT}");
            let _ = out.flush();
        }
        let Some(Ok(line)) = lines.next() else {
            return 0;
        };

        let args = match cli::split_command_line(&line) {
            Ok(args) => args,
            Err(message) => {
                let _ = writeln!(err, "{message}");
                continue;
            }
        };
        let Some(command) = args.first().map(String::as_str) else {
            continue;
        };

        match command {
            "exit" | "quit" => return 0,
            "help" => {
                let _ = writeln!(out, "{}", cli::help_text());
                let _ = writeln!(out, "  exit | quit   leave the shell");
            }
            "shell" => {
                let _ = writeln!(err, "already in the shell");
            }
            "run-demo" => {
                let _ = writeln!(
                    err,
                    "run-demo starts from an empty state; run it outside the shell"
                );
            }
            _ => {
                let recorded = run_recorded(app, journal, &args);
                let _ = write!(out, "{}", recorded.output.stdout);
                let _ = write!(err, "{}", recorded.output.stderr);
                if let Some(message) = recorded.journal_error {
                    let _ = writeln!(err, "{message}");
                    return JOURNAL_FAILURE_EXIT_CODE;
                }
            }
        }
    }
}
