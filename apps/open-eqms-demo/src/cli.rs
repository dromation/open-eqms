use open_eqms_runtime_contracts::ObjectId;

use crate::presentation;
use crate::scenario::{DemoApp, RecordCalibrationInput, RegisterAssetInput};

pub const PRE_ALPHA_BANNER: &str =
    "Open-EQMS demo: pre-alpha, local, single-process, non-production reference application.";

/// Commands that change Runtime state. Only these are recorded in the journal.
const MUTATING_COMMANDS: [&str; 45] = [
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
    "add-control",
    "set-control-gauge",
    "add-failure-mode",
    "add-failure-cause",
    "rate-failure-cause",
    "add-action",
    "set-action-status",
    "add-evidence",
    "validate-action",
    "add-msa-study",
    "set-kpi-target",
    "add-production-order",
    "report-production",
    "set-order-status",
    "add-maintenance",
    "set-maintenance-status",
    "add-activity",
    "trace-claim",
    "add-claim",
    "add-claim-member",
    "set-claim-step",
    "add-claim-cause",
    "close-claim",
    "open-8d",
    "set-8d-step",
    "add-8d-analysis",
    "set-8d-root-cause",
    "close-8d",
    "easy-item",
    "easy-risk",
    "easy-detection",
    "set-prevention",
    "correct-text",
    "issue-instruction",
    "record-training",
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
        "add-control" => match args.get(1) {
            Some(assignment) => CommandOutput::from_result(app.add_control(assignment, &args[2..])),
            None => CommandOutput::usage(
                "add-control requires <assignment-id> --method=.. --technique=.. --sample=<n> --frequency=.. --reaction=.. [--gauge=<asset-id>]",
            ),
        },
        "set-control-gauge" => match (args.get(1), args.get(2)) {
            (Some(control), Some(gauge)) if args.len() == 3 => {
                CommandOutput::from_result(app.set_control_gauge(control, gauge))
            }
            _ => CommandOutput::usage("set-control-gauge requires <control-id> <asset-id>"),
        },
        "add-failure-mode" => match (args.get(1), args.get(2)) {
            (Some(assignment), Some(mode)) => {
                CommandOutput::from_result(app.add_failure_mode(assignment, mode, &args[3..]))
            }
            _ => CommandOutput::usage(
                "add-failure-mode requires <assignment-id> <mode> --effect=.. --effect-level=.. --severity=<1-10>",
            ),
        },
        "add-failure-cause" => match (args.get(1), args.get(2)) {
            (Some(mode), Some(cause)) => {
                CommandOutput::from_result(app.add_failure_cause(mode, cause, &args[3..]))
            }
            _ => CommandOutput::usage(
                "add-failure-cause requires <failure-mode-id> <cause> --type=.. --occurrence=<1-10> --detection=<1-10> [--prevention=..] [--detection-control=<control-id>]",
            ),
        },
        "rate-failure-cause" => match args.get(1) {
            Some(cause) => CommandOutput::from_result(app.rate_failure_cause(cause, &args[2..])),
            None => CommandOutput::usage(
                "rate-failure-cause requires <cause-id> [--occurrence=..] [--detection=..] [--detection-control=..] [--status=..]",
            ),
        },
        "easy-item" => match (args.get(1), args.get(2)) {
            (Some(subject), Some(characteristic)) => {
                CommandOutput::from_result(app.easy_item(subject, characteristic, &args[3..]))
            }
            _ => CommandOutput::usage(
                "easy-item requires <part-or-process> <characteristic> [--requirement=..] [--significance=..] [--value-space=..] [--unit=..] [--kind=..] [--level=..]",
            ),
        },
        "easy-risk" => match (args.get(1), args.get(2), args.get(3)) {
            (Some(assignment), Some(mode), Some(cause)) => {
                CommandOutput::from_result(app.easy_risk(assignment, mode, cause, &args[4..]))
            }
            _ => CommandOutput::usage(
                "easy-risk requires <assignment-id> <mode> <cause> --effect=.. --severity=<1-10> --occurrence=<1-10> --detection=<1-10> [--prevention=..] [--effect-level=..] [--type=..]",
            ),
        },
        "easy-detection" => match args.get(1) {
            Some(cause) => CommandOutput::from_result(app.easy_detection(cause, &args[2..])),
            None => CommandOutput::usage(
                "easy-detection requires <cause-id> --technique=.. --method=.. --sample=<n> --frequency=.. --reaction=.. [--detection=<1-10>] [--gauge=<asset-id>]",
            ),
        },
        "set-prevention" => match (args.get(1), args.get(2)) {
            (Some(cause), Some(prevention)) => {
                CommandOutput::from_result(app.set_prevention(cause, prevention, &args[3..]))
            }
            _ => CommandOutput::usage(
                "set-prevention requires <cause-id> <prevention> [--occurrence=<1-10>]",
            ),
        },
        "correct-text" => match args.get(1) {
            Some(line) => CommandOutput::from_result(app.correct_text(line, &args[2..])),
            None => CommandOutput::usage(
                "correct-text requires <line-id> [--part=..] [--mode=..] [--effect=..] [--cause=..] [--prevention=..] [--technique=..] [--frequency=..] [--reaction=..]",
            ),
        },
        "issue-instruction" => match (args.get(1), args.get(2)) {
            (Some(subject), None) => CommandOutput::from_result(app.issue_instruction(subject)),
            _ => CommandOutput::usage("issue-instruction requires <part-id>"),
        },
        "record-training" => match (args.get(1), args.get(2)) {
            (Some(instruction), Some(person)) => {
                CommandOutput::from_result(app.record_training(instruction, person, &args[3..]))
            }
            _ => CommandOutput::usage(
                "record-training requires <instruction-id> <person> --date=YYYY-MM-DD [--trainer=..]",
            ),
        },
        "show-instruction" => match args.get(2) {
            None => CommandOutput::from_result(
                app.show_instruction(args.get(1).map(String::as_str)),
            ),
            Some(_) => CommandOutput::usage("show-instruction takes at most <part-id>"),
        },
        "show-worksheet" => match extract_option(&args[1..], "select") {
            Ok((select, rest)) if rest.is_empty() => CommandOutput::from_result(
                app.worksheet(select.as_deref())
                    .map(|worksheet| crate::view_model::render_worksheet_text(&worksheet)),
            ),
            Ok(_) => CommandOutput::usage("show-worksheet takes only --select=<id>"),
            Err(message) => CommandOutput::usage(message),
        },
        "add-action" => match (args.get(1), args.get(2)) {
            (Some(cause), Some(title)) => {
                CommandOutput::from_result(app.add_action(cause, title, &args[3..]))
            }
            _ => CommandOutput::usage(
                "add-action requires <cause-id> <title> --type=.. --responsible=.. --due=YYYY-MM-DD",
            ),
        },
        "set-action-status" => match (args.get(1), args.get(2)) {
            (Some(action), Some(status)) if args.len() == 3 => {
                CommandOutput::from_result(app.set_action_status(action, status))
            }
            _ => CommandOutput::usage("set-action-status requires <action-id> <status>"),
        },
        "add-evidence" => match (args.get(1), args.get(2)) {
            (Some(target), Some(title)) => {
                CommandOutput::from_result(app.add_evidence(target, title, &args[3..]))
            }
            _ => CommandOutput::usage(
                "add-evidence requires <action-or-control-id> <title> --kind=.. --result=pass|fail|inconclusive --date=YYYY-MM-DD [--reference=..]",
            ),
        },
        "add-production-order" => match args.get(1) {
            Some(title) => CommandOutput::from_result(app.add_production_order(title, &args[2..])),
            None => CommandOutput::usage(
                "add-production-order requires <title> --product=.. --quantity=N --due=YYYY-MM-DD [--machine=<asset-id>] [--customer=..]",
            ),
        },
        "report-production" => match (args.get(1), args.get(2)) {
            (Some(order), Some(done)) => CommandOutput::from_result(app.report_production(order, done)),
            _ => CommandOutput::usage("report-production requires <order-id> <number-done>"),
        },
        "set-order-status" => match (args.get(1), args.get(2)) {
            (Some(order), Some(status)) => {
                CommandOutput::from_result(app.set_order_status(order, status))
            }
            _ => CommandOutput::usage("set-order-status requires <order-id> <status>"),
        },
        "add-maintenance" => match args.get(1) {
            Some(title) => CommandOutput::from_result(app.add_maintenance(title, &args[2..])),
            None => CommandOutput::usage(
                "add-maintenance requires <title> --machine=<asset-id> --kind=preventive|corrective|inspection --planned=YYYY-MM-DD",
            ),
        },
        "set-maintenance-status" => match (args.get(1), args.get(2)) {
            (Some(id), Some(status)) => {
                CommandOutput::from_result(app.set_maintenance_status(id, status))
            }
            _ => CommandOutput::usage("set-maintenance-status requires <maintenance-id> <status>"),
        },
        "add-activity" => match args.get(1) {
            Some(what) => CommandOutput::from_result(app.add_activity(what, &args[2..])),
            None => CommandOutput::usage(
                "add-activity requires <what-happened> --kind=start_up|running|tool_change|cleaning|adjustment|material_change|stop|inspection --date=YYYY-MM-DD [--produced=N] [--scrap=N] [--order=<id>] [--machine=<asset-id>] [--claim=<id>] [--note=..]",
            ),
        },
        "trace-claim" => match args.get(1) {
            Some(claim) => CommandOutput::from_result(app.trace_claim(claim, &args[2..])),
            None => CommandOutput::usage(
                "trace-claim requires <claim-id> --from=YYYY-MM-DD --to=YYYY-MM-DD [--order=<id>] [--machine=<asset-id>]",
            ),
        },
        "add-claim" => match args.get(1) {
            Some(title) => CommandOutput::from_result(app.add_claim(title, &args[2..])),
            None => CommandOutput::usage(
                "add-claim requires <title> --customer=.. --received=YYYY-MM-DD [--reference=..] [--product=..] [--quantity=N] [--value=N] [--description=..]",
            ),
        },
        "add-claim-member" => match (args.get(1), args.get(2)) {
            (Some(claim), Some(name)) => {
                CommandOutput::from_result(app.add_claim_member(claim, name, &args[3..]))
            }
            _ => CommandOutput::usage(
                "add-claim-member requires <claim-id> <name> --role=.. [--department=..] [--contact=..]",
            ),
        },
        "set-claim-step" => match (args.get(1), args.get(2), args.get(3)) {
            (Some(claim), Some(step), Some(status)) => {
                CommandOutput::from_result(app.set_claim_step(claim, step, status, &args[4..]))
            }
            _ => CommandOutput::usage(
                "set-claim-step requires <claim-id> <step> <open|in_progress|done|skipped> [--responsible=..] [--due=YYYY-MM-DD] [--note=..] [--evidence=..]",
            ),
        },
        "add-claim-cause" => match (args.get(1), args.get(2)) {
            (Some(claim), Some(failure)) => {
                CommandOutput::from_result(app.add_claim_cause(claim, failure, &args[3..]))
            }
            _ => CommandOutput::usage(
                "add-claim-cause requires <claim-id> <failure> --cause=.. --category=man|machine|method|material|measurement|environment --severity=1-10 --action=.. [--focus=yes|no] [--responsible=..] [--due=YYYY-MM-DD] [--comment=..]",
            ),
        },
        "close-claim" => match (args.get(1), args.get(2)) {
            (Some(claim), Some(lessons)) => CommandOutput::from_result(app.close_claim(claim, lessons)),
            _ => CommandOutput::usage("close-claim requires <claim-id> <lessons-learned>"),
        },
        "set-kpi-target" => match (args.get(1), args.get(2)) {
            (Some(kpi), Some(target)) => {
                CommandOutput::from_result(app.set_kpi_target(kpi, target, &args[3..]))
            }
            _ => CommandOutput::usage("set-kpi-target requires <kpi-id> <target> [--warning=<number>]"),
        },
        "add-msa-study" => match args.get(1) {
            Some(title) => CommandOutput::from_result(app.add_msa_study(title, &args[2..])),
            None => CommandOutput::usage(
                "add-msa-study requires <title> --appraisers=N --parts=N --trials=N --values=<numbers> --date=YYYY-MM-DD [--control=<id>] [--tolerance=<number>]",
            ),
        },
        "validate-action" => match (args.get(1), args.get(2)) {
            (Some(action), Some(evidence)) => {
                CommandOutput::from_result(app.validate_action(action, evidence, &args[3..]))
            }
            _ => CommandOutput::usage(
                "validate-action requires <action-id> <evidence-id> --result=effective|not_effective --date=YYYY-MM-DD [--note=..]",
            ),
        },
        "open-8d" => match (args.get(1), args.get(2)) {
            (Some(mode), Some(title)) => {
                CommandOutput::from_result(app.open_eight_d(mode, title, &args[3..]))
            }
            _ => CommandOutput::usage("open-8d requires <failure-mode-id> <title> --owner=.. --team=.."),
        },
        "set-8d-step" => match (args.get(1), args.get(2), args.get(3)) {
            (Some(report), Some(step), Some(text)) if args.len() == 4 => {
                CommandOutput::from_result(app.set_eight_d_step(report, step, text))
            }
            _ => CommandOutput::usage("set-8d-step requires <8d-id> <D0..D8> <text>"),
        },
        "add-8d-analysis" => match (args.get(1), args.get(2), args.get(3)) {
            (Some(report), Some(kind), Some(text)) if args.len() == 4 => {
                CommandOutput::from_result(app.add_eight_d_analysis(report, kind, text))
            }
            _ => CommandOutput::usage(
                "add-8d-analysis requires <8d-id> <why|man|machine|method|material|measurement|environment> <text>",
            ),
        },
        "set-8d-root-cause" => match (args.get(1), args.get(2)) {
            (Some(report), Some(cause)) if args.len() == 3 => {
                CommandOutput::from_result(app.set_eight_d_root_cause(report, cause))
            }
            _ => CommandOutput::usage("set-8d-root-cause requires <8d-id> <failure-cause-id>"),
        },
        "close-8d" => match args.get(1) {
            Some(report) if args.len() == 2 => CommandOutput::from_result(app.close_eight_d(report)),
            _ => CommandOutput::usage("close-8d requires <8d-id>"),
        },
        "show-8d" => match args.len() {
            1 | 2 => CommandOutput::from_result(app.show_eight_d(args.get(1).map(String::as_str))),
            _ => CommandOutput::usage("show-8d [<8d-id>]"),
        },
        "workspace" => workspace_command(app, &args[1..]),
        "navigation" => match args.len() {
            1 => CommandOutput::from_result(Ok(crate::view_model::render_navigation(
                &crate::view_model::navigation(),
            ))),
            _ => CommandOutput::usage("navigation takes no arguments"),
        },
        "page" => match extract_option(&args[1..], "select").and_then(|(select, rest)| {
            extract_option(&rest, "as-of").map(|(at, rest)| (select, at, rest))
        }) {
            Ok((select, at, rest)) if rest.len() <= 1 => {
                CommandOutput::from_result(app.show_page(
                    rest.first().map(String::as_str).unwrap_or("home"),
                    select.as_deref(),
                    at.as_deref(),
                ))
            }
            Ok(_) => CommandOutput::usage(
                "page [<page-id>] [--select=<record-id>] [--as-of=<point>]",
            ),
            Err(message) => CommandOutput::usage(message),
        },
        "show-fmea" => match extract_option(&args[1..], "as-of") {
            Ok((at, rest)) if rest.len() <= 1 => CommandOutput::from_result(
                app.show_fmea_at(rest.first().map(String::as_str), at.as_deref()),
            ),
            Ok(_) => CommandOutput::usage("show-fmea [<subject-id>] [--as-of=<point>]"),
            Err(message) => CommandOutput::usage(message),
        },
        "show-control-plan" => match extract_option(&args[1..], "as-of") {
            Ok((at, rest)) if rest.len() <= 1 => CommandOutput::from_result(
                app.show_control_plan_at(rest.first().map(String::as_str), at.as_deref()),
            ),
            Ok(_) => CommandOutput::usage("show-control-plan [<subject-id>] [--as-of=<point>]"),
            Err(message) => CommandOutput::usage(message),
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
        "show-characteristics" => match extract_option(&args[1..], "as-of") {
            Ok((at, rest)) if rest.len() <= 1 => CommandOutput::from_result(
                app.show_characteristics_at(rest.first().map(String::as_str), at.as_deref()),
            ),
            Ok(_) => CommandOutput::usage("show-characteristics [<subject-id>] [--as-of=<point>]"),
            Err(message) => CommandOutput::usage(message),
        },
        "show-impact" => match extract_option(&args[1..], "as-of") {
            Ok((at, rest)) if (2..=3).contains(&rest.len()) => {
                CommandOutput::from_result(app.show_impact_at(
                    &rest[0],
                    &rest[1],
                    rest.get(2).map(String::as_str),
                    at.as_deref(),
                ))
            }
            Ok(_) => CommandOutput::usage(
                "show-impact requires <assignment-id> <upstream|downstream> [depth] [--as-of=<point>]",
            ),
            Err(message) => CommandOutput::usage(message),
        },
        "show-evaluation" => match extract_option(&args[1..], "as-of")
            .and_then(|(at, rest)| extract_option(&rest, "vs").map(|(vs, rest)| (at, vs, rest)))
        {
            Ok((at, vs, rest)) if rest.is_empty() => CommandOutput::from_result(
                app.show_evaluation(at.as_deref(), vs.as_deref()),
            ),
            Ok(_) => CommandOutput::usage("show-evaluation [--as-of=<point>] [--vs=<earlier point>]"),
            Err(message) => CommandOutput::usage(message),
        },
        "show-statistics" => match extract_option(&args[1..], "as-of") {
            Ok((at, rest)) if rest.is_empty() => {
                CommandOutput::from_result(app.show_statistics(at.as_deref()))
            }
            Ok(_) => CommandOutput::usage("show-statistics [--as-of=<point>]"),
            Err(message) => CommandOutput::usage(message),
        },
        "history" => CommandOutput::from_result(app.show_history(args.get(1).map(String::as_str))),
        "show-state" => match (args.get(1), args.get(2)) {
            (Some(object), Some(point)) => CommandOutput::from_result(app.show_state(object, point)),
            _ => CommandOutput::usage("show-state requires <object-id> <position|transaction-id>"),
        },
        "compare" => match (args.get(1), args.get(2)) {
            (Some(from), Some(to)) => CommandOutput::from_result(app.compare_points(from, to)),
            _ => CommandOutput::usage("compare requires <from> <to> (history positions or transaction ids)"),
        },
        "value-history" => match args.get(1) {
            Some(assignment) => CommandOutput::from_result(app.show_value_history(assignment)),
            None => CommandOutput::usage("value-history requires <assignment-id>"),
        },
        "export-history" => CommandOutput::from_result(app.export_history()),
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

/// Removes one `--name=value` option from `args` and returns its value and the rest.
/// `workspace [<object-id>] [--layer=<layer>] [--select=<object-id>] [--as-of=<point>]`.
fn workspace_command(app: &mut DemoApp, args: &[String]) -> CommandOutput {
    let parsed = extract_option(args, "layer").and_then(|(layer, rest)| {
        let (select, rest) = extract_option(&rest, "select")?;
        let (at, rest) = extract_option(&rest, "as-of")?;
        Ok((layer, select, at, rest))
    });
    match parsed {
        Ok((layer, select, at, rest)) if rest.len() <= 1 => {
            CommandOutput::from_result(app.show_workspace(
                rest.first().map(String::as_str),
                layer.as_deref(),
                select.as_deref(),
                at.as_deref(),
            ))
        }
        Ok(_) => CommandOutput::usage(WORKSPACE_USAGE),
        Err(message) => CommandOutput::usage(message),
    }
}

const WORKSPACE_USAGE: &str =
    "workspace [<object-id>] [--layer=<layer>] [--select=<object-id>] [--as-of=<point>]";

fn extract_option(args: &[String], name: &str) -> Result<(Option<String>, Vec<String>), String> {
    let prefix = format!("--{name}=");
    let mut value = None;
    let mut rest = Vec::new();
    for arg in args {
        match arg.strip_prefix(&prefix) {
            Some("") => {
                return Err(format!("option --{name} must not be empty"));
            }
            Some(_) if value.is_some() => return Err(format!("option --{name} given twice")),
            Some(found) => value = Some(found.to_owned()),
            None => rest.push(arg.clone()),
        }
    }
    Ok((value, rest))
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
        "  show-characteristics [<subject-id>] [--as-of=<point>]",
        "  export-characteristics                 Graphviz DOT text (the banner goes to stderr)",
        "  show-impact <assignment-id> <upstream|downstream> [depth] [--as-of=<point>]",
        "  add-control <assignment-id> --method=.. --technique=.. --sample=<n> --frequency=.. --reaction=.. [--gauge=<asset-id>]",
        "  set-control-gauge <control-id> <asset-id>   the measuring equipment a control uses",
        "  show-control-plan [<subject-id>] [--as-of=<point>]   controls per assignment, and the gaps",
        "  Process FMEA (model of the Open FMEA HTML version; RPN and AIAG-VDA Action Priority):",
        "  add-failure-mode <assignment-id> <mode> --effect=.. --effect-level=local|subsequent|system|end --severity=<1-10>",
        "  add-failure-cause <failure-mode-id> <cause> --type=design|external|human|material|process --occurrence=<1-10> --detection=<1-10> [--prevention=..] [--detection-control=<control-id>]",
        "  rate-failure-cause <cause-id> [--occurrence=..] [--detection=..] [--detection-control=..] [--status=open|in_progress|closed]",
        "  add-action <cause-id> <title> --type=design|process|detection|supplier --responsible=.. --due=YYYY-MM-DD",
        "  set-action-status <action-id> open|in_progress|completed|closed|cancelled",
        "  The easy way in (one step each):",
        "  show-worksheet [--select=<id>]        risks, prevention, detection and the next step",
        "  show-instruction [<part-id>]          work instructions, trainings, what is out of date",
        "  issue-instruction <part-id>           keep what is recorded now as the next revision",
        "  record-training <instruction-id> <person> --date=YYYY-MM-DD [--trainer=..]",
        "  easy-item <part-or-process> <characteristic> [--requirement=..] [--significance=..]",
        "  easy-risk <assignment-id> <mode> <cause> --effect=.. --severity= --occurrence= --detection= [--prevention=..]",
        "  easy-detection <cause-id> --technique=.. --method=.. --sample=<n> --frequency=.. --reaction=.. [--detection=<1-10>]",
        "  set-prevention <cause-id> <prevention> [--occurrence=<1-10>]",
        "  correct-text <line-id> [--part=..] [--mode=..] [--cause=..] ...   fix wording; the old text stays in the history",
        "  add-evidence <action-or-control-id> <title> --kind=test|measurement|capability_study|audit|inspection|trial_run|document --result=pass|fail|inconclusive --date=YYYY-MM-DD [--reference=..]",
        "  add-production-order <title> --product=.. --quantity=N --due=YYYY-MM-DD [--machine=<asset-id>] [--customer=..]   a production order, planned",
        "  report-production <order-id> <number-done>   how many are done; the first starts the order, the last completes it",
        "  set-order-status <order-id> <in_progress|completed|cancelled>",
        "  add-maintenance <title> --machine=<asset-id> --kind=preventive|corrective|inspection --planned=YYYY-MM-DD   maintenance of a machine, planned",
        "  set-maintenance-status <maintenance-id> <in_progress|completed|cancelled>",
        "  add-activity <what-happened> --kind=start_up|running|tool_change|cleaning|adjustment|material_change|stop|inspection --date=YYYY-MM-DD [--produced=N] [--scrap=N] [--order=<id>] [--machine=<asset-id>] [--claim=<id>] [--note=..]   one event on the line (see: page activity)",
        "  trace-claim <claim-id> --from=YYYY-MM-DD --to=YYYY-MM-DD [--order=<id>] [--machine=<asset-id>]   trace the activities of a period to a claim",
        "  add-claim <title> --customer=.. --received=YYYY-MM-DD [--reference=..] [--product=..] [--quantity=N] [--value=N] [--description=..]   a customer claim with its ten steps",
        "  set-claim-step <claim-id> <step> <open|in_progress|done|skipped> [--responsible=..] [--due=YYYY-MM-DD] [--note=..] [--evidence=..]   steps 1-1 to 3-3; skipping needs --note",
        "  add-claim-cause <claim-id> <failure> --cause=.. --category=man|machine|method|material|measurement|environment --severity=1-10 --action=.. [--focus=yes|no] ...   a row of the cause table",
        "  add-claim-member <claim-id> <name> --role=.. [--department=..] [--contact=..]   a person of the claim team",
        "  close-claim <claim-id> <lessons-learned>   when every other step is finished",
        "  set-kpi-target <kpi-id> <target> [--warning=<number>]   the target a KPI is judged against (see: page kpi)",
        "  add-msa-study <title> --appraisers=N --parts=N --trials=N --values=<numbers> --date=YYYY-MM-DD [--control=<id>] [--tolerance=<number>]   a Gage R&R study; values appraiser by appraiser, part by part, trial by trial",
        "  validate-action <action-id> <evidence-id> --result=effective|not_effective --date=YYYY-MM-DD [--note=..]   was a completed action effective",
        "  show-fmea [<subject-id>] [--as-of=<point>]   failure modes, causes, risk, actions and findings",
        "  GUI pages (View Models laid out like the Open FMEA HTML application, drawn as text):",
        "  workspace [<object-id>] [--layer=<layer>] [--select=<id>] [--as-of=<point>]   object workspace: thread, context, layers, inspect",
        "  navigation                            every page in the navigation; * marks pages that exist",
        "  page [<page-id>] [--select=<record-id>] [--as-of=<point>]   one page: KPIs, table, detail of the selected record",
        "  8D (closes only when every step is written, a root cause is analysed and the PFMEA line was updated):",
        "  open-8d <failure-mode-id> <title> --owner=.. --team=..",
        "  set-8d-step <8d-id> <D0..D8> <text>",
        "  add-8d-analysis <8d-id> <why|man|machine|method|material|measurement|environment> <text>",
        "  set-8d-root-cause <8d-id> <failure-cause-id>",
        "  close-8d <8d-id>",
        "  show-8d [<8d-id>]                     all 8D reports, or one with its analysis and what is missing",
        "  History (a point is a history position such as 7, or a recorded transaction such as txn-0004):",
        "  history [<object-id>]                 every recorded state change",
        "  show-state <object-id> <point>        one object as it was at that point",
        "  compare <from> <to>                   what changed between two points",
        "  value-history <assignment-id>         how an assignment's value developed",
        "  show-evaluation [--as-of=<point>] [--vs=<earlier point>]   evidence counts, now or then",
        "  show-statistics [--as-of=<point>]     count, min, max, mean of recorded values per assignment",
        "  export-history                        every state as tab-separated rows",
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
