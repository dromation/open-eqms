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

pub struct RecordedCommand {
    pub output: CommandOutput,
    /// Set when the command ran but could not be written to the journal.
    pub journal_error: Option<String>,
}

/// Runs one command and records it in the journal when it changed state.
pub fn run_recorded(app: &mut DemoApp, journal: &Journal, args: &[String]) -> RecordedCommand {
    // A state-changing command must not run against state that another process has
    // already moved past: its identities would collide with the journal.
    if cli::is_mutating(&args[0]) {
        if let Err(message) = journal.ensure_current() {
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
