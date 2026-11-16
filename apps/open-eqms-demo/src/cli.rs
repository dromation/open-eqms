use open_eqms_runtime_contracts::ObjectId;

use crate::presentation;
use crate::scenario::{DemoApp, RecordCalibrationInput, RegisterAssetInput};

pub const PRE_ALPHA_BANNER: &str =
    "Open-EQMS demo: pre-alpha, local, single-process, non-production reference application.";

/// Commands that change Runtime state. Only these are recorded in the journal.
const MUTATING_COMMANDS: [&str; 10] = [
    "register-asset",
    "record-calibration",
    "transition-asset",
    "define-level",
    "add-subject",
    "define-characteristic",
    "assign-characteristic",
    "record-value",
    "add-dependency",
    "end-assignment",
];

/// Exit code for a command line that was rejected before it reached the app.
pub const USAGE_EXIT_CODE: i32 = 2;

pub struct CommandOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl CommandOutput {
    fn ok(report: impl AsRef<str>) -> Self {
        Self {
            exit_code: 0,
            stdout: format!("{}\n", report.as_ref()),
            stderr: String::new(),
        }
    }

    fn failed(exit_code: i32, message: impl AsRef<str>) -> Self {
        Self {
            exit_code,
            stdout: String::new(),
            stderr: format!("{}\n", message.as_ref()),
        }
    }

    fn from_result(result: Result<String, String>) -> Self {
        match result {
            Ok(report) => Self::ok(report),
            Err(message) => Self::failed(1, message),
        }
    }

    fn usage(message: impl AsRef<str>) -> Self {
        Self::failed(USAGE_EXIT_CODE, message)
    }
}

pub fn is_mutating(command: &str) -> bool {
    MUTATING_COMMANDS.contains(&command)
}

pub fn is_help_request(args: &[String]) -> bool {
    args.is_empty() || args[0] == "--help" || args[0] == "help"
}

/// Runs one command against the app and returns what it would print.
pub fn run_command(app: &mut DemoApp, args: &[String]) -> CommandOutput {
    let Some(command) = args.first() else {
        return CommandOutput::usage(help_text());
    };

    match command.as_str() {
        "register-asset" => {
            let mut input = RegisterAssetInput::demo();
            if let Err(message) = input.apply_overrides(&args[1..]) {
                return CommandOutput::usage(message);
            }
            let outcome = app.register_asset(input);
            outcome_output(outcome.to_cli_report(), outcome.is_complete())
        }
        "record-calibration" => {
            let mut input = RecordCalibrationInput::accepted(ObjectId::new("asset-0001"));
            if let Err(message) = input.apply_overrides(&args[1..]) {
                return CommandOutput::usage(message);
            }
            let outcome = app.record_calibration(input);
            outcome_output(outcome.to_cli_report(), outcome.is_complete())
        }
        "show-asset" => with_asset_id(args, |asset_id| app.show_asset(&asset_id)),
        "show-timeline" => with_asset_id(args, |asset_id| app.show_timeline(&asset_id)),
        "query-events" => with_asset_id(args, |asset_id| app.query_asset_events(&asset_id)),
        "query-transactions" => {
            with_asset_id(args, |asset_id| app.query_asset_transactions(&asset_id))
        }
        "query-assets" => CommandOutput::from_result(app.query_assets()),
        "transition-asset" => {
            let Some(node) = args.get(2) else {
                return CommandOutput::usage("transition-asset requires <asset-id> <node>");
            };
            with_asset_id(args, |asset_id| {
                app.transition_asset(&asset_id, node)
                    .map(|outcome| presentation::render_transition(&outcome))
            })
        }
        "define-level" => match (args.get(1), args.get(2)) {
            (Some(name), Some(rank)) => CommandOutput::from_result(app.define_level(name, rank)),
            _ => CommandOutput::usage("define-level requires <name> <rank>"),
        },
        "add-subject" => match (args.get(1), args.get(2)) {
            (Some(name), Some(level)) => {
                CommandOutput::from_result(app.add_subject(name, level, &args[3..]))
            }
            _ => CommandOutput::usage("add-subject requires <name> <level> [--parent=<subject-id>]"),
        },
        "define-characteristic" => match args.get(1) {
            Some(name) => CommandOutput::from_result(app.define_characteristic(name, &args[2..])),
            None => CommandOutput::usage(
                "define-characteristic requires <name> --kind=<kind> --value-space=<space> [--domain=..] [--significance=..] [--unit=..]",
            ),
        },
        "assign-characteristic" => match (args.get(1), args.get(2)) {
            (Some(characteristic), Some(subject)) => CommandOutput::from_result(
                app.assign_characteristic(characteristic, subject, &args[3..]),
            ),
            _ => CommandOutput::usage(
                "assign-characteristic requires <characteristic-id> <subject-id> [--role=..] [--requirement=..]",
            ),
        },
        "record-value" => match (args.get(1), args.get(2)) {
            (Some(assignment), Some(value)) => {
                CommandOutput::from_result(app.record_value(assignment, value, &args[3..]))
            }
            _ => CommandOutput::usage(
                "record-value requires <assignment-id> <value> --basis=<basis> --reference=<..> [--assessor=..] [--rationale=..]",
            ),
        },
        "add-dependency" => match (args.get(1), args.get(2), args.get(3)) {
            (Some(cause), Some(effect), Some(kind)) => CommandOutput::from_result(
                app.add_dependency(cause, effect, kind, &args[4..]),
            ),
            _ => CommandOutput::usage(
                "add-dependency requires <cause-assignment-id> <effect-assignment-id> <kind> [--evidence=..] [--direction=..] [--note=..]",
            ),
        },
        "end-assignment" => match args.get(1) {
            Some(assignment) => {
                CommandOutput::from_result(app.end_assignment(assignment, &args[2..]))
            }
            None => CommandOutput::usage("end-assignment requires <assignment-id> --reason=<text>"),
        },
        "export-characteristics" => CommandOutput::from_result(app.export_characteristics()),
        "show-chain" => match (args.get(1), args.get(2)) {
            (Some(transaction), Some(direction)) => CommandOutput::from_result(
                app.show_transaction_chain(transaction, direction, args.get(3).map(String::as_str)),
            ),
            _ => CommandOutput::usage("show-chain requires <transaction-id> <back|forward> [depth]"),
        },
        "show-characteristics" => {
            CommandOutput::from_result(app.show_characteristics(args.get(1).map(String::as_str)))
        }
        "show-impact" => match (args.get(1), args.get(2)) {
            (Some(assignment), Some(direction)) => CommandOutput::from_result(app.show_impact(
                assignment,
                direction,
                args.get(3).map(String::as_str),
            )),
            _ => CommandOutput::usage(
                "show-impact requires <assignment-id> <upstream|downstream> [depth]",
            ),
        },
        "run-demo" => CommandOutput::ok(app.run_demo()),
        other => CommandOutput::usage(format!("unknown command: {other}\n{}", help_text())),
    }
}

fn outcome_output(report: String, complete: bool) -> CommandOutput {
    CommandOutput {
        exit_code: i32::from(!complete),
        stdout: format!("{report}\n"),
        stderr: String::new(),
    }
}

fn with_asset_id(
    args: &[String],
    run: impl FnOnce(ObjectId) -> Result<String, String>,
) -> CommandOutput {
    let command = &args[0];
    match args.get(1) {
        None => CommandOutput::usage(format!("{command} requires <asset-id>")),
        Some(value) if value.is_empty() => {
            CommandOutput::usage(format!("{command} requires a non-empty <asset-id>"))
        }
        Some(value) => CommandOutput::from_result(run(ObjectId::new(value))),
    }
}

/// Splits one shell line into arguments. Whitespace separates arguments; double
/// quotes group words (and allow an empty argument). There are no escapes.
pub fn split_command_line(line: &str) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_argument = false;
    let mut in_quotes = false;

    for character in line.chars() {
        match character {
            '"' => {
                in_quotes = !in_quotes;
                in_argument = true;
            }
            character if character.is_whitespace() && !in_quotes => {
                if in_argument {
                    args.push(std::mem::take(&mut current));
                    in_argument = false;
                }
            }
            character => {
                current.push(character);
                in_argument = true;
            }
        }
    }
    if in_quotes {
        return Err("unterminated double quote".to_owned());
    }
    if in_argument {
        args.push(current);
    }
    Ok(args)
}

pub fn help_text() -> String {
    [
        PRE_ALPHA_BANNER,
        "Commands:",
        "  register-asset [--field=value]",
        "  record-calibration [--field=value]",
        "  transition-asset <asset-id> <node>",
        "  show-asset <asset-id>",
        "  show-timeline <asset-id>",
        "  show-chain <transaction-id> <back|forward> [depth]   Transactions linked by prior reference",
        "  query-assets",
        "  query-events <asset-id>",
        "  query-transactions <asset-id>",
        "  Characteristics (SPEC-008 demo content; dependencies point from cause to effect):",
        "  define-level <name> <rank>",
        "  add-subject <name> <level> [--parent=<subject-id>]",
        "  define-characteristic <name> --kind=.. --value-space=.. [--domain=..] [--significance=..] [--unit=..]",
        "  assign-characteristic <characteristic-id> <subject-id> [--role=..] [--requirement=..]",
        "  record-value <assignment-id> <value> --basis=.. --reference=.. [--assessor=.. --rationale=..]",
        "  add-dependency <cause-id> <effect-id> <kind> [--evidence=..] [--direction=..] [--note=..]",
        "  end-assignment <assignment-id> --reason=<text>",
        "  show-characteristics [<subject-id>]",
        "  export-characteristics                 Graphviz DOT text (the banner goes to stderr)",
        "  show-impact <assignment-id> <upstream|downstream> [depth]",
        "  run-demo",
        "  shell                              read commands from standard input in one process",
        "State is kept between commands in a journal file of the commands that changed it",
        "(register-asset, record-calibration, transition-asset). It is replayed at start-up.",
        "The journal is OPEN_EQMS_DEMO_JOURNAL, or open-eqms-demo.journal in the current directory.",
        "Delete the file to start again. run-demo always starts empty and never reads the journal.",
        "Every read command goes through the Query Engine with per-record Security authorization.",
    ]
    .join("\n")
}
