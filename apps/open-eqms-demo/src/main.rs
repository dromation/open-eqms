pub mod asset_model;
pub mod authorization;
pub mod clock;
pub mod crypto;
pub mod event_query_adapter;
pub mod ids;
pub mod outcome;
pub mod presentation;
pub mod query_adapter;
pub mod scenario;
pub mod storage;
pub mod transaction_query_adapter;

#[cfg(test)]
mod tests;

const PRE_ALPHA_BANNER: &str =
    "Open-EQMS demo: pre-alpha, local, single-process, non-production reference application.";

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() || args[0] == "--help" || args[0] == "help" {
        print_help();
        return;
    }

    println!("{PRE_ALPHA_BANNER}");

    let mut app = scenario::DemoApp::new();
    let exit_code = match args[0].as_str() {
        "register-asset" => {
            let mut input = scenario::RegisterAssetInput::demo();
            if let Err(message) = input.apply_overrides(&args[1..]) {
                eprintln!("{message}");
                2
            } else {
                let outcome = app.register_asset(input);
                println!("{}", outcome.to_cli_report());
                i32::from(!outcome.is_complete())
            }
        }
        "record-calibration" => {
            let mut input =
                scenario::RecordCalibrationInput::accepted(ObjectIdArg::default_asset());
            if let Err(message) = input.apply_overrides(&args[1..]) {
                eprintln!("{message}");
                2
            } else {
                let outcome = app.record_calibration(input);
                println!("{}", outcome.to_cli_report());
                i32::from(!outcome.is_complete())
            }
        }
        "show-asset" => match ObjectIdArg::required(args.get(1), "show-asset") {
            Ok(asset_id) => match app.show_asset(&asset_id) {
                Ok(report) => {
                    println!("{report}");
                    0
                }
                Err(message) => {
                    eprintln!("{message}");
                    1
                }
            },
            Err(message) => {
                eprintln!("{message}");
                2
            }
        },
        "show-timeline" => match ObjectIdArg::required(args.get(1), "show-timeline") {
            Ok(asset_id) => match app.show_timeline(&asset_id) {
                Ok(report) => {
                    println!("{report}");
                    0
                }
                Err(message) => {
                    eprintln!("{message}");
                    1
                }
            },
            Err(message) => {
                eprintln!("{message}");
                2
            }
        },
        "run-demo" => {
            println!("{}", app.run_demo());
            0
        }
        "transition-asset" => match (
            ObjectIdArg::required(args.get(1), "transition-asset"),
            args.get(2),
        ) {
            (Ok(asset_id), Some(node)) => match app.transition_asset(&asset_id, node) {
                Ok(outcome) => {
                    println!("{}", presentation::render_transition(&outcome));
                    0
                }
                Err(message) => {
                    eprintln!("{message}");
                    1
                }
            },
            (Ok(_), None) => {
                eprintln!("transition-asset requires <asset-id> <node>");
                2
            }
            (Err(message), _) => {
                eprintln!("{message}");
                2
            }
        },
        "query-transactions" => match ObjectIdArg::required(args.get(1), "query-transactions") {
            Ok(asset_id) => match app.query_asset_transactions(&asset_id) {
                Ok(report) => {
                    println!("{report}");
                    0
                }
                Err(message) => {
                    eprintln!("{message}");
                    1
                }
            },
            Err(message) => {
                eprintln!("{message}");
                2
            }
        },
        "query-events" => match ObjectIdArg::required(args.get(1), "query-events") {
            Ok(asset_id) => match app.query_asset_events(&asset_id) {
                Ok(report) => {
                    println!("{report}");
                    0
                }
                Err(message) => {
                    eprintln!("{message}");
                    1
                }
            },
            Err(message) => {
                eprintln!("{message}");
                2
            }
        },
        "query-assets" => match app.query_assets() {
            Ok(report) => {
                println!("{report}");
                0
            }
            Err(message) => {
                eprintln!("{message}");
                1
            }
        },
        command => {
            eprintln!("unknown command: {command}");
            print_help();
            2
        }
    };

    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}

struct ObjectIdArg;

impl ObjectIdArg {
    fn default_asset() -> open_eqms_runtime_contracts::ObjectId {
        open_eqms_runtime_contracts::ObjectId::new("asset-0001")
    }

    fn required(
        value: Option<&String>,
        command: &str,
    ) -> Result<open_eqms_runtime_contracts::ObjectId, String> {
        let Some(value) = value else {
            return Err(format!("{command} requires <asset-id>"));
        };
        if value.is_empty() {
            return Err(format!("{command} requires a non-empty <asset-id>"));
        }
        Ok(open_eqms_runtime_contracts::ObjectId::new(value))
    }
}

fn print_help() {
    println!("{PRE_ALPHA_BANNER}");
    println!("Commands:");
    println!("  register-asset [--field=value]");
    println!("  record-calibration [--field=value]");
    println!("  show-asset <asset-id>");
    println!("  show-timeline <asset-id>");
    println!("  query-assets");
    println!("  query-events <asset-id>");
    println!("  query-transactions <asset-id>");
    println!("  transition-asset <asset-id> <node>");
    println!("  run-demo");
    println!(
        "show-timeline still uses direct Event/Transaction range APIs with application-layer filtering."
    );
    println!(
        "query-assets is the first command backed by a real Query Engine + Security authorized read over Object Runtime data."
    );
}
