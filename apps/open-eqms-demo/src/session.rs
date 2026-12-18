use std::io::{BufRead, Write};

use crate::cli::{self, CommandOutput};
use crate::journal::Journal;
use crate::scenario::DemoApp;

pub const JOURNAL_FAILURE_EXIT_CODE: i32 = 3;

const PROMPT: &str = "open-eqms> ";

/// Rebuilds state by replaying every journaled command, discarding their output.
pub fn replay_journal(app: &mut DemoApp, journal: &Journal) -> Result<(), String> {
    for command in journal.load()? {
        cli::run_command(app, &command);
    }
    Ok(())
}

/// Reads the records again when another program has added to them; true when it did.
pub fn reload_if_grown(app: &mut DemoApp, journal: &Journal) -> Result<bool, String> {
    if !journal.grown() {
        return Ok(false);
    }
    let mut fresh = DemoApp::new();
    replay_journal(&mut fresh, journal)?;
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
        || matches!(args[0].as_str(), "register-forms" | "link-part")
    {
        let (mut recorded, saved) = journal.gathered(|| run_one(app, journal, args));
        recorded.journal_error = recorded.journal_error.or(saved.err());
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
    let output = cli::run_command(app, args);
    let reached_app = output.exit_code != cli::USAGE_EXIT_CODE;
    let journal_error = if cli::is_mutating(&args[0]) && reached_app {
        journal.append(args).err()
    } else {
        None
    };
    RecordedCommand {
        output,
        journal_error,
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
        cli::run_command(&mut walk, command);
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
        cli::run_command(&mut then, command);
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
