use open_eqms_demo::{cli, journal, kept, scenario, session};
use std::io::{IsTerminal, Write};

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if cli::is_help_request(&args) {
        println!("{}", cli::help_text());
        return;
    }

    eprintln!("{}", cli::PRE_ALPHA_BANNER);

    let journal = journal::Journal::from_env();
    let mut app = scenario::DemoApp::new();

    // run-demo is a self-contained scenario: it must start empty and must not
    // leave anything behind.
    if args[0] != "run-demo" {
        if let Err(message) = session::replay_journal(&mut app, &journal) {
            eprintln!("{message}");
            std::process::exit(session::JOURNAL_FAILURE_EXIT_CODE);
        }
        for told in kept::open(&mut app, &journal) {
            eprintln!("{told}");
        }
    }

    if args[0] == "shell" {
        let stdin = std::io::stdin();
        let interactive = stdin.is_terminal();
        let code = session::run_shell(
            &mut app,
            &journal,
            stdin.lock(),
            std::io::stdout(),
            std::io::stderr(),
            interactive,
        );
        std::process::exit(code);
    }

    let recorded = session::run_recorded(&mut app, &journal, &args);
    print!("{}", recorded.output.stdout);
    eprint!("{}", recorded.output.stderr);
    let _ = std::io::stdout().flush();

    if let Some(message) = recorded.journal_error {
        eprintln!("{message}");
        std::process::exit(session::JOURNAL_FAILURE_EXIT_CODE);
    }
    if recorded.output.exit_code != 0 {
        std::process::exit(recorded.output.exit_code);
    }
}
