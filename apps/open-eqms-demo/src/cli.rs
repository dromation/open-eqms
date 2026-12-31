use open_eqms_runtime_contracts::ObjectId;

use crate::presentation;
use crate::scenario::{DemoApp, RecordCalibrationInput, RegisterAssetInput};

pub const PRE_ALPHA_BANNER: &str =
    "Open-EQMS demo: pre-alpha, local, single-process, non-production reference application.";

/// Commands that change Runtime state. Only these are recorded in the journal.
const MUTATING_COMMANDS: [&str; 98] = [
    "accept-evidence",
    "link-fmea",
    "add-equipment",
    "add-record",
    "set-record-status",
    "set-record",
    "import-object",
    "register-asset",
    "record-calibration",
    "transition-asset",
    "define-level",
    "add-subject",
    "define-characteristic",
    "assign-characteristic",
    "record-value",
    "mark-value-wrong",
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
    "add-type1-study",
    "add-attribute-study",
    "set-kpi-target",
    "add-production-order",
    "report-production",
    "report-scrap",
    "report-shift",
    "add-analysis-item",
    "add-department-document",
    "load-department-documents",
    "receive-lot",
    "issue-lot",
    "add-receiving-inspection",
    "add-sample-check",
    "add-calibration",
    "add-delivery",
    "add-management-review",
    "add-customer",
    "convert-prospect",
    "add-sales-order",
    "set-sales-order-status",
    "log-meeting-item",
    "close-meeting-item",
    "report-downtime",
    "record-waste",
    "add-catalog-failure",
    "use-catalog-failure",
    "set-catalog-failure",
    "add-function",
    "set-function-status",
    "add-poka-yoke",
    "set-poka-yoke-status",
    "add-drawing",
    "set-drawing-status",
    "add-bom-item",
    "add-process-bom-item",
    "derive-process-bom",
    "add-ppap-part",
    "add-ppap-submission",
    "set-ppap-element",
    "set-ppap-result",
    "add-project-document",
    "add-requirement",
    "cover-requirement",
    "add-validation-test",
    "set-validation-stage",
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
    "issue-notice",
    "record-decision",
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

/// What a set of documents was asked for, as the trace in the foot of each says it: `make`, the
/// command and its words, separated by ` :: `, without the folder (where they are put does not
/// change what they say).
fn make_source(app: &DemoApp, args: &[String]) -> String {
    let mut words = vec!["make".to_owned()];
    words.extend(
        args.iter()
            .filter(|arg| !arg.starts_with("--folder="))
            .cloned(),
    );
    // Who it was made for: the file is made again for the same.
    if let Some(sent) = app.sent() {
        words.push(format!("--for={}", sent.to));
    }
    words.join(" :: ")
}

/// Whether the command makes something that can be sent out, and so has to say who it is for
/// (ADR-0016).
pub fn is_sent_out(args: &[String]) -> bool {
    match args.first().map(String::as_str) {
        Some(
            "export-container"
            | "export-html"
            | "make-documents"
            | "make-supplier-package"
            | "make-outgoing"
            | "make-medical-file"
            | "make-ppap",
        ) => true,
        // `report record` and `report batch` alone only list what there is a report of.
        Some("report") => {
            let words = args[1..]
                .iter()
                .filter(|arg| !arg.starts_with("--"))
                .map(String::as_str)
                .collect::<Vec<_>>();
            !matches!(words.as_slice(), [] | ["record"] | ["batch"])
        }
        _ => false,
    }
}

/// Runs a command that makes something to be sent, for the recipient its `--for` names.
fn send_out(app: &mut DemoApp, args: &[String]) -> CommandOutput {
    let (to, rest) = match extract_option(args, "for") {
        Ok(found) => found,
        Err(message) => return CommandOutput::usage(message),
    };
    let Some(to) = to else {
        return CommandOutput::usage(format!(
            "{} needs --for=<who it is for>: owner (everything), inside (without trade secrets, restricted intellectual property and personal data), partner (public, external and under a non-disclosure agreement) or outside (public and external)",
            args[0]
        ));
    };
    let mut failed = 1;
    let mut note = String::new();
    let made = app.sending_to(&to, |app| {
        note = app
            .sent()
            .map(crate::scenario::Sent::note)
            .unwrap_or_default();
        let output = run_command(app, &rest);
        if output.exit_code == 0 {
            Ok(output)
        } else {
            failed = output.exit_code;
            Err(output.stderr.trim_end().to_owned())
        }
    });
    match made {
        Ok(mut output) => {
            output.stdout = format!("{}\n{note}\n", output.stdout.trim_end());
            output
        }
        Err(message) => {
            let mut output = CommandOutput::from_result(Err(message));
            output.exit_code = failed;
            output
        }
    }
}

/// Runs one command against the app and returns what it would print.
pub fn run_command(app: &mut DemoApp, args: &[String]) -> CommandOutput {
    let Some(command) = args.first() else {
        return CommandOutput::usage(help_text());
    };
    if app.sent().is_none() && is_sent_out(args) {
        return send_out(app, args);
    }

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
                "record-value requires <assignment-id> <value> --basis=<basis> --reference=<..> [--assessor=..] [--rationale=..] [--gauge=<equipment-id>] [--date=YYYY-MM-DD] [--sample=<part or batch>] [--of=<units a count was taken in>]",
            ),
        },
        "mark-value-wrong" => match (args.get(1), args.get(2)) {
            (Some(assignment), Some(reading)) => {
                CommandOutput::from_result(app.mark_value_wrong(assignment, reading, &args[3..]))
            }
            _ => CommandOutput::usage(
                "mark-value-wrong requires <assignment-id> <value-no> --reason=<why>",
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
                "add-production-order requires <title> --product=.. --quantity=N --due=YYYY-MM-DD [--machine=<asset-id>] [--customer=..] [--work-order=<number>] [--mix=..] [--line=..] [--start=YYYY-MM-DD] [--end=YYYY-MM-DD]",
            ),
        },
        "report-production" => match (args.get(1), args.get(2)) {
            (Some(order), Some(done)) => CommandOutput::from_result(app.report_production(order, done)),
            _ => CommandOutput::usage("report-production requires <order-id> <number-done>"),
        },
        "add-analysis-item" => match args.get(1) {
            Some(title) => CommandOutput::from_result(app.add_analysis_item(title, &args[2..])),
            None => CommandOutput::usage(
                "add-analysis-item requires <title> --method=pestel|swot --category=.. [--importance=1..5] [--direction=positive|negative|neutral] [--owner=..] [--review=YYYY-MM-DD] [--note=..] [--from=<pestel item>]; pestel categories: political, economic, social, technological, environmental, legal; swot: strength, weakness, opportunity, threat",
            ),
        },
        "add-department-document" => match args.get(1) {
            Some(title) => {
                CommandOutput::from_result(app.add_department_document(title, &args[2..]))
            }
            None => CommandOutput::usage(
                "add-department-document requires <title> --from=<department> --to=<departments, comma separated> [--when=..] [--app=<page or command that makes it>] [--note=..]",
            ),
        },
        "load-department-documents" => {
            CommandOutput::from_result(app.load_department_documents())
        }
        "receive-lot" => match args.get(1) {
            Some(material) => CommandOutput::from_result(app.receive_lot(material, &args[2..])),
            None => CommandOutput::usage(
                "receive-lot requires <material> --lot=<lot number> --date=YYYY-MM-DD --quantity=N [--location=..] [--supplier=..] [--expires=YYYY-MM-DD]",
            ),
        },
        "issue-lot" => match (args.get(1), args.get(2)) {
            (Some(lot), Some(quantity)) => {
                CommandOutput::from_result(app.issue_lot(lot, quantity, &args[3..]))
            }
            _ => CommandOutput::usage(
                "issue-lot requires <lot-id> <quantity> --date=YYYY-MM-DD [--order=<production order>] [--reason=..] (first in, first out: an older lot in stock needs a reason)",
            ),
        },
        "add-receiving-inspection" => match args.get(1) {
            Some(material) => {
                CommandOutput::from_result(app.add_receiving_inspection(material, &args[2..]))
            }
            None => CommandOutput::usage(
                "add-receiving-inspection requires <material> --supplier=.. --date=YYYY-MM-DD --delivered=N --checked=N --result=accepted|accepted_with_deviation|rejected [--delivery-note=..] [--findings=..] [--inspector=..]; with --plan=<sampling plan id> --defective=N the plan says how many are checked and whether the delivery passes",
            ),
        },
        "add-sample-check" => match args.get(1) {
            Some(characteristic) => {
                CommandOutput::from_result(app.add_sample_check(characteristic, &args[2..]))
            }
            None => CommandOutput::usage(
                "add-sample-check requires <characteristic> --kind=visual|measurement --subject=<product or order> --sample=<number> --date=YYYY-MM-DD; a measurement needs --measured and --lower/--upper (the result follows from them), a visual check needs --result=pass|fail; [--nominal=..] [--unit=..] [--inspector=..] [--note=..] [--order=<production order>]",
            ),
        },
        "add-calibration" => match args.get(1) {
            Some(equipment) => CommandOutput::from_result(app.add_calibration(equipment, &args[2..])),
            None => CommandOutput::usage(
                "add-calibration requires <equipment> --date=YYYY-MM-DD --next=YYYY-MM-DD --result=pass|adjusted|fail [--standard=..] [--by=..] [--certificate=..]",
            ),
        },
        "add-delivery" => match args.get(1) {
            Some(note) => CommandOutput::from_result(app.add_delivery(note, &args[2..])),
            None => CommandOutput::usage(
                "add-delivery requires <delivery note number> --order=<order of the customer> --date=YYYY-MM-DD --quantity=N [--carrier=..]; the last pieces close the order",
            ),
        },
        "add-management-review" => match args.get(1) {
            Some(title) => CommandOutput::from_result(app.add_management_review(title, &args[2..])),
            None => CommandOutput::usage(
                "add-management-review requires <title> --date=YYYY-MM-DD [--attendees=..] [--inputs=..] [--decisions=..] [--actions=..] [--next=YYYY-MM-DD]",
            ),
        },
        "add-customer" => match args.get(1) {
            Some(name) => CommandOutput::from_result(app.add_customer(name, &args[2..])),
            None => CommandOutput::usage(
                "add-customer requires <name> --code=<customer code> [--country=..] [--contact=..] [--note=..]",
            ),
        },
        "convert-prospect" => match args.get(1) {
            Some(id) => CommandOutput::from_result(app.convert_prospect(id, &args[2..])),
            None => CommandOutput::usage(
                "convert-prospect requires <prospect id> --code=<customer code>: the prospect becomes a customer",
            ),
        },
        "add-sales-order" => match args.get(1) {
            Some(number) => CommandOutput::from_result(app.add_sales_order(number, &args[2..])),
            None => CommandOutput::usage(
                "add-sales-order requires <the customer's order number> --customer=<id or code> --date=YYYY-MM-DD --product=.. --quantity=N --delivery=YYYY-MM-DD [--product-code=..] [--order=<production order>]",
            ),
        },
        "set-sales-order-status" => match (args.get(1), args.get(2)) {
            (Some(id), Some(status)) => {
                CommandOutput::from_result(app.set_sales_order_status(id, status, &args[3..]))
            }
            _ => CommandOutput::usage(
                "set-sales-order-status requires <order-id> <in_production|delivered|cancelled> [--order=<production order>]",
            ),
        },
        "log-meeting-item" => match args.get(1) {
            Some(topic) => CommandOutput::from_result(app.log_meeting_item(topic, &args[2..])),
            None => CommandOutput::usage(
                "log-meeting-item requires <topic> --meeting=production|quality --date=YYYY-MM-DD [--discussed=..] [--kind=profile|line|event] [--line=..] [--product=..] [--work-order=<number>] [--customer=..] [--shift=..] [--status=realised|partial|not_realised|continues] [--responsible=..] [--department=..] [--plan=..] [--done=..] [--comment=..] [--downtime=minutes] [--order=<id>]",
            ),
        },
        "close-meeting-item" => match args.get(1) {
            Some(item) => CommandOutput::from_result(app.close_meeting_item(item, &args[2..])),
            None => CommandOutput::usage(
                "close-meeting-item requires <item-id> --done=YYYY-MM-DD [--status=..] [--comment=..]",
            ),
        },
        "report-shift" => match args.get(1) {
            Some(order) => CommandOutput::from_result(app.report_shift(order, &args[2..])),
            None => CommandOutput::usage(
                "report-shift requires <order-id> --date=YYYY-MM-DD --shift=.. --outcome=realised|partial|not_realised|continues [--quantity=N] [--note=..]",
            ),
        },
        "report-scrap" => match (args.get(1), args.get(2)) {
            (Some(order), Some(quantity)) => {
                CommandOutput::from_result(app.report_scrap(order, quantity, &args[3..]))
            }
            _ => CommandOutput::usage(
                "report-scrap requires <order-id> <pieces> --reason=material|setup|tool|process|handling|other [--date=YYYY-MM-DD] [--note=..]",
            ),
        },
        "add-equipment" => match args.get(1) {
            Some(name) => CommandOutput::from_result(app.add_equipment(name, &args[2..])),
            None => CommandOutput::usage(
                "add-equipment requires <name> [--class=machine|robot|tool|fixture|measuring_equipment|generic] [--location=..] [--maker=..] [--model=..] [--serial=..]",
            ),
        },
        "report-downtime" => match (args.get(1), args.get(2)) {
            (Some(machine), Some(minutes)) => {
                CommandOutput::from_result(app.report_downtime(machine, minutes, &args[3..]))
            }
            _ => CommandOutput::usage(
                "report-downtime requires <machine-id> <minutes> --reason=breakdown|changeover|material_shortage|no_operator|quality_stop|planned_stop|other [--order=<order-id>] [--date=YYYY-MM-DD] [--note=..]",
            ),
        },
        "record-waste" => match (args.get(1), args.get(2)) {
            (Some(scrap), Some(kg)) => {
                CommandOutput::from_result(app.record_waste(scrap, kg, &args[3..]))
            }
            _ => CommandOutput::usage(
                "record-waste requires <scrap-id> <kg> --disposition=reuse|rework|recycle|recovery|disposal --stream=<name> [--contractor=..]",
            ),
        },
        "add-catalog-failure" => match (args.get(1), args.get(2)) {
            (Some(area), Some(mode)) => {
                CommandOutput::from_result(app.add_catalog_failure(area, mode, &args[3..]))
            }
            _ => CommandOutput::usage(
                "add-catalog-failure requires <area> <failure mode> --effect=.. --severity=1..10 [--cause=..]   (area: production, maintenance, quality, design, ehs, logistics)",
            ),
        },
        "set-catalog-failure" => match args.get(1) {
            Some(pattern) => CommandOutput::from_result(app.set_catalog_failure(pattern, &args[2..])),
            None => CommandOutput::usage(
                "set-catalog-failure requires <pattern-id> [--mode=..] [--effect=..] [--cause=..] [--severity=1..10] (--cause=- takes it away)",
            ),
        },
        "use-catalog-failure" => match (args.get(1), args.get(2)) {
            (Some(pattern), Some(assignment)) => {
                CommandOutput::from_result(app.use_catalog_failure(pattern, assignment, &args[3..]))
            }
            _ => CommandOutput::usage(
                "use-catalog-failure requires <pattern-id> <assignment-id> [--effect-level=local|subsequent|system|end]",
            ),
        },
        "add-function" => match args.get(1) {
            Some(name) => CommandOutput::from_result(app.add_function(name, &args[2..])),
            None => CommandOutput::usage("add-function requires <what it does> [--element=..]"),
        },
        "set-function-status" => match (args.get(1), args.get(2)) {
            (Some(id), Some(status)) => CommandOutput::from_result(app.set_function_status(id, status)),
            _ => CommandOutput::usage("set-function-status requires <function-id> <active|retired>"),
        },
        "add-poka-yoke" => match (args.get(1), args.get(2)) {
            (Some(mode), Some(name)) => {
                CommandOutput::from_result(app.add_poka_yoke(mode, name, &args[3..]))
            }
            _ => CommandOutput::usage(
                "add-poka-yoke requires <failure-mode-id> <name> --mechanism=.. --reaction=.. [--kind=prevention|detection|prevention_and_detection] [--cause=<cause-id>] [--target=0..100]",
            ),
        },
        "add-record" => match (args.get(1), args.get(2)) {
            (Some(register), Some(name)) => {
                CommandOutput::from_result(app.add_record(register, name, &args[3..]))
            }
            _ => CommandOutput::usage(format!(
                "add-record requires <{}> <name> [--field=value ...] (the fields are on the page of the register)",
                crate::registers_model::register_slugs()
            )),
        },
        "accept-evidence" => match (args.get(1), args.get(2)) {
            (Some(problem), Some(record)) => {
                CommandOutput::from_result(app.accept_evidence(problem, record, &args[3..]))
            }
            _ => CommandOutput::usage(
                "accept-evidence requires <problem-id> <record-id> [--bearing=supports|refutes|context] [--hypothesis=<cause-id>]",
            ),
        },
        "link-fmea" => match (args.get(1), args.get(2)) {
            (Some(problem), Some(record)) => {
                CommandOutput::from_result(app.link_fmea(problem, record))
            }
            _ => CommandOutput::usage("link-fmea requires <problem-id> <failure-mode or cause id>"),
        },
        "set-record" => match args.get(1) {
            Some(id) => CommandOutput::from_result(app.set_record(id, &args[2..])),
            None => CommandOutput::usage(
                "set-record requires <record-id> [--new-name=..] [--field=value] (--field=- takes a value away)",
            ),
        },
        "set-record-status" => match (args.get(1), args.get(2)) {
            (Some(id), Some(status)) => CommandOutput::from_result(app.set_record_status(id, status)),
            _ => CommandOutput::usage("set-record-status requires <record-id> <status> (the statuses are on the page of the register)"),
        },
        "set-poka-yoke-status" => match (args.get(1), args.get(2)) {
            (Some(id), Some(status)) => CommandOutput::from_result(app.set_poka_yoke_status(id, status)),
            _ => CommandOutput::usage("set-poka-yoke-status requires <poka-yoke-id> <proposed|planned|implemented|verified>"),
        },
        "add-drawing" => match args.get(1) {
            Some(number) => CommandOutput::from_result(app.add_drawing(number, &args[2..])),
            None => CommandOutput::usage(
                "add-drawing requires <number> --title=.. --product=.. [--revision=A] [--kind=part|assembly|installation|other] [--file=..] [--bom=yes|no]",
            ),
        },
        "set-drawing-status" => match (args.get(1), args.get(2)) {
            (Some(drawing), Some(status)) => {
                CommandOutput::from_result(app.set_drawing_status(drawing, status))
            }
            _ => CommandOutput::usage("set-drawing-status requires <drawing-id> <draft|released|obsolete>"),
        },
        "add-bom-item" => match args.get(1) {
            Some(product) => CommandOutput::from_result(app.add_bom_item(product, &args[2..])),
            None => CommandOutput::usage(
                "add-bom-item requires <product> --part=.. --description=.. --quantity=N [--unit=pcs] [--parent=<item-id>] [--drawing=<drawing-id>]",
            ),
        },
        "add-process-bom-item" => match args.get(1) {
            Some(product) => CommandOutput::from_result(app.add_process_bom_item(product, &args[2..])),
            None => CommandOutput::usage(
                "add-process-bom-item requires <product> --operation=.. (--item=.. --quantity=N | --from=<product BOM item>) [--unit=pcs]",
            ),
        },
        "derive-process-bom" => match args.get(1) {
            Some(product) => CommandOutput::from_result(app.derive_process_bom(product, &args[2..])),
            None => CommandOutput::usage("derive-process-bom requires <product> --operation=.."),
        },
        "add-ppap-part" => match args.get(1) {
            Some(number) => CommandOutput::from_result(app.add_ppap_part(number, &args[2..])),
            None => CommandOutput::usage(
                "add-ppap-part requires <part-number> --name=.. [--customer=..] [--supplier=..] [--supplier-code=..]",
            ),
        },
        "add-ppap-submission" => match args.get(1) {
            Some(part) => CommandOutput::from_result(app.add_ppap_submission(part, &args[2..])),
            None => CommandOutput::usage(
                "add-ppap-submission requires <part-id> [--level=1..5] [--revision=A] [--reason=..]",
            ),
        },
        "set-ppap-element" => match args.get(1) {
            Some(element) => CommandOutput::from_result(app.set_ppap_element(element, &args[2..])),
            None => CommandOutput::usage(
                "set-ppap-element requires <element-id> [--status=submit|retain|customer|not_applicable] [--include=yes|no] [--file=..] [--notes=..]",
            ),
        },
        "set-ppap-result" => match (args.get(1), args.get(2)) {
            (Some(submission), Some(result)) => {
                CommandOutput::from_result(app.set_ppap_result(submission, result))
            }
            _ => CommandOutput::usage("set-ppap-result requires <submission-id> <approved|rejected|interim>"),
        },
        "add-project-document" => match (args.get(1), args.get(2)) {
            (Some(kind), Some(title)) => {
                CommandOutput::from_result(app.add_project_document(kind, title, &args[3..]))
            }
            _ => CommandOutput::usage(
                "add-project-document requires <scope|statement> <title> --body=<text>",
            ),
        },
        "add-requirement" => match args.get(1) {
            Some(requirement) => {
                CommandOutput::from_result(app.add_requirement(requirement, &args[2..]))
            }
            None => CommandOutput::usage(
                "add-requirement requires <text> [--priority=must|should|could] [--source=..]",
            ),
        },
        "cover-requirement" => match (args.get(1), args.get(2)) {
            (Some(requirement), Some(assignment)) => {
                CommandOutput::from_result(app.cover_requirement(requirement, assignment))
            }
            _ => CommandOutput::usage("cover-requirement requires <requirement-id> <assignment-id>"),
        },
        "add-validation-test" => match args.get(1) {
            Some(name) => CommandOutput::from_result(app.add_validation_test(name, &args[2..])),
            None => CommandOutput::usage(
                "add-validation-test requires <name> [--kind=functional|environmental|durability|reliability|other] [--linked=<id>,<id>] [--owner=..] [--due=YYYY-MM-DD]",
            ),
        },
        "set-validation-stage" => match (args.get(1), args.get(2), args.get(3)) {
            (Some(test), Some(stage), Some(state)) => {
                CommandOutput::from_result(app.set_validation_stage(test, stage, state))
            }
            _ => CommandOutput::usage(
                "set-validation-stage requires <test-id> <concept|design|prototype|verification|validation|release> <not_started|in_execution|completed|overdue>",
            ),
        },
        "import-object" => match (args.get(1), args.get(2)) {
            (Some(type_name), Some(old_id)) => {
                CommandOutput::from_result(app.import_object(type_name, old_id, &args[3..]))
            }
            _ => CommandOutput::usage(
                "import-object requires <type> <id-in-the-file> [name=value ...] (import-container writes these lines)",
            ),
        },
        "import-customers" | "import-meetings" | "import-events" | "import-tolerances" | "import-emails" | "import-documents" => CommandOutput::usage(
            "import-customers, import-meetings, import-events, import-tolerances <file.csv | .xlsx | .ods>, import-emails <message.eml | box.mbox | folder of .eml> and import-documents <file | folder> run through the session (the window, the shell or the browser), not as a single command",
        ),
        "import-fmea" | "import-ppap" => CommandOutput::usage(
            "import-fmea <open_fmea.container> and import-ppap <open_ppap_backup.json> run through the session (the window, the shell or the browser), not as a single command",
        ),
        "import-aqdef" => CommandOutput::usage(
            "import-aqdef <measurements.dfq> runs through the session (the window, the shell or the browser), not as a single command",
        ),
        "import-container" => CommandOutput::usage(
            "import-container <file.json> runs through the session (the window, the shell or the browser), not as a single command",
        ),
        "export-container" => match args.get(1) {
            Some(path) => match app.export_container() {
                Ok((json, count)) => match std::fs::write(path, &json) {
                    Ok(()) => CommandOutput::ok(format!(
                        "exported the container to {path}: {count} objects (JSON, as open_eqms.container)"
                    )),
                    Err(error) => {
                        CommandOutput::from_result(Err(format!("cannot write {path}: {error}")))
                    }
                },
                Err(error) => CommandOutput::from_result(Err(error)),
            },
            None => CommandOutput::usage("export-container requires <file.json>"),
        },
        "export-database" => match args.get(1) {
            Some(path) => CommandOutput::from_result(app.export_database(path)),
            None => CommandOutput::usage("export-database requires <file.db>"),
        },
        "export-html" => match args.get(1) {
            Some(path) => match app.export_html() {
                Ok((html, count)) => match std::fs::write(path, &html) {
                    Ok(()) => CommandOutput::ok(format!(
                        "wrote {path}: all pages and the container ({count} objects) in one HTML file, {} bytes",
                        html.len()
                    )),
                    Err(error) => {
                        CommandOutput::from_result(Err(format!("cannot write {path}: {error}")))
                    }
                },
                Err(error) => CommandOutput::from_result(Err(error)),
            },
            None => CommandOutput::usage("export-html requires <file.html>"),
        },
        "report" if args.len() == 2 && args[1] == "record" => CommandOutput::from_result(
            app.measurement_records().map(|found| {
                let mut said = "measurement reports: report record <id>\n".to_owned();
                for (id, words) in found {
                    said.push_str(&format!("  {id}  {words}\n"));
                }
                said
            }),
        ),
        "report" if args.len() == 2 && args[1] == "batch" => {
            let mut said = "parts and batches measured: report batch \"<name>\"\n".to_owned();
            for sample in app.measured_samples() {
                said.push_str(&format!("  {sample}\n"));
            }
            CommandOutput::ok(said)
        }
        "report" => match extract_option(&args[1..], "select")
            .and_then(|(select, rest)| extract_option(&rest, "file").map(|(file, rest)| (select, file, rest)))
            .and_then(|(select, file, rest)| {
                extract_option(&rest, "notes").map(|(notes, rest)| (select, file, notes, rest))
            })
            .and_then(|(select, file, notes, rest)| {
                extract_option(&rest, "sections").map(|(sections, rest)| (select, file, notes, sections, rest))
            }) {
            Ok((select, file, notes, sections, rest))
                if rest.len() == 2 || (rest.len() == 1 && matches!(rest[0].as_str(), "management" | "slides")) =>
            {
                let arg = match sections.as_deref() {
                    Some(sections) if rest.len() == 1 => sections,
                    _ => rest.get(1).map_or("", String::as_str),
                };
                let select = if rest[0] == "management" { notes } else { select };
                match app.report(&rest[0], arg, select.as_deref()) {
                    Ok((name, bytes)) => {
                        let path = file.unwrap_or(name);
                        match std::fs::write(&path, &bytes) {
                            Ok(()) => CommandOutput::ok(format!(
                                "wrote the report {path} ({} bytes, PDF)",
                                bytes.len()
                            )),
                            Err(error) => CommandOutput::from_result(Err(format!(
                                "cannot write {path}: {error}"
                            ))),
                        }
                    }
                    Err(error) => CommandOutput::from_result(Err(error)),
                }
            }
            Ok(_) => CommandOutput::usage(
                "report page <page-id> [--select=<record-id>] [--file=<report.pdf>] | report record [<record-id>] [--file=..] | report batch [<part or batch>] [--file=..] | report minutes <YYYY-MM-DD> [--file=..] | report management [--sections=kpi,claims,..] [--notes=<remarks for the cover>] [--file=..] | report slides [--sections=..] [--file=..]",
            ),
            Err(message) => CommandOutput::usage(message),
        },
        "make-documents" => match extract_option(&args[1..], "folder") {
            Ok((folder, rest)) if rest.len() <= 1 => {
                let folder = folder.unwrap_or_else(|| app.documents_folder());
                let source = make_source(app, args);
                let position = app.history_last_position();
                CommandOutput::from_result(crate::pdf::traced(&source, position, || {
                    app.make_documents(&folder, rest.first().map(String::as_str))
                }))
            }
            Ok(_) => CommandOutput::usage("make-documents [<document-id>] [--folder=<folder>]"),
            Err(message) => CommandOutput::usage(message),
        },
        "make-supplier-package" => match extract_option(&args[1..], "folder") {
            Ok((folder, rest)) if rest.len() == 1 => {
                let source = make_source(app, args);
                let position = app.history_last_position();
                CommandOutput::from_result(crate::pdf::traced(&source, position, || {
                    app.make_supplier_package(&rest[0], folder.as_deref())
                }))
            }
            Ok(_) => CommandOutput::usage(
                "make-supplier-package <ppap-submission-or-part-id> [--folder=<folder>]",
            ),
            Err(message) => CommandOutput::usage(message),
        },
        "make-outgoing" => {
            let source = make_source(app, args);
            let position = app.history_last_position();
            CommandOutput::from_result(crate::pdf::traced(&source, position, || {
                app.make_outgoing(&args[1..])
            }))
        }
        "link-part" => CommandOutput::usage(
            "link-part <part-id-or-number> [<record-id> ...] [--page=<page-id>]: run by the window, the browser or the shell session; it records the links",
        ),
        "software-open" | "software-use-found" => CommandOutput::usage(
            "software-open <program-record-or-name> [<file>] and software-use-found are run by the window, the browser or the shell session",
        ),
        "register-forms" => CommandOutput::usage(
            "register-forms is run by the window, the browser or the shell session: it records the forms",
        ),
        "make-medical-file" => match extract_option(&args[1..], "folder") {
            Ok((folder, rest)) if rest.is_empty() => {
                let source = make_source(app, args);
                let position = app.history_last_position();
                CommandOutput::from_result(crate::pdf::traced(&source, position, || {
                    app.make_medical_file(folder.as_deref())
                }))
            }
            Ok(_) => CommandOutput::usage("make-medical-file [--folder=<folder>]"),
            Err(message) => CommandOutput::usage(message),
        },
        "make-ppap" => match extract_option(&args[1..], "folder") {
            Ok((folder, rest)) if rest.len() == 1 => {
                let source = make_source(app, args);
                let position = app.history_last_position();
                CommandOutput::from_result(crate::pdf::traced(&source, position, || {
                    app.make_ppap(&rest[0], folder.as_deref())
                }))
            }
            Ok(_) => CommandOutput::usage(
                "make-ppap <ppap-submission-or-part-id> [--folder=<folder>]",
            ),
            Err(message) => CommandOutput::usage(message),
        },
        "ai-lead" => match args.get(1).map(String::as_str) {
            None | Some("status") => CommandOutput::ok(format!(
                "AI leads the project: {}",
                if app.ai_lead() { "on" } else { "off" }
            )),
            Some(choice @ ("on" | "off")) => {
                app.set_ai_lead(choice == "on");
                CommandOutput::ok(format!(
                    "AI leads the project: {choice}{}",
                    if choice == "on" {
                        " (an AI may read the brief and send commands over the local address)"
                    } else {
                        ""
                    }
                ))
            }
            _ => CommandOutput::usage("ai-lead [on|off|status]"),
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
        "issue-notice" => match args.get(1) {
            Some(claim) => CommandOutput::from_result(app.issue_notice(claim, &args[2..])),
            None => CommandOutput::usage(
                "issue-notice requires <claim-id> --date=YYYY-MM-DD [--kind=claim|scrap|other] [--content=..] [--informed=..] [--by=..]",
            ),
        },
        "record-decision" => match args.get(1) {
            Some(claim) => CommandOutput::from_result(app.record_decision(claim, &args[2..])),
            None => CommandOutput::usage(
                "record-decision requires <claim-id> --date=YYYY-MM-DD --justified=yes|no [--credit=N] [--actions=..] [--eight-d=required|not_required] [--defect=<pattern>]",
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
        "add-attribute-study" => match args.get(1) {
            Some(title) => CommandOutput::from_result(app.add_attribute_study(title, &args[2..])),
            None => CommandOutput::usage(
                "add-attribute-study requires <title> --appraisers=N --parts=N --trials=N --reference=<1|0,..> --values=<1|0,..> --date=YYYY-MM-DD [--gauge=<id>] [--control=<id>]",
            ),
        },
        "measure-attribute" => CommandOutput::ok(
            "An attribute study is answered with the button \"Attribute study\", in the window or \
             in the browser.\nIn the shell, record a finished one with add-attribute-study.\n",
        ),
        "add-type1-study" => match args.get(1) {
            Some(title) => CommandOutput::from_result(app.add_type1_study(title, &args[2..])),
            None => CommandOutput::usage(
                "add-type1-study requires <title> --gauge=<id> --reference=<number> --tolerance=<number> --values=<numbers> --date=YYYY-MM-DD [--control=<id>] [--resolution=<number>]",
            ),
        },
        "measure-type1" => CommandOutput::ok(
            "A type 1 study is measured with the button \"Type 1 study\", in the window or in the \
             browser.\nIn the shell, record a finished one with add-type1-study.\n",
        ),
        "add-msa-study" => match args.get(1) {
            Some(title) => CommandOutput::from_result(app.add_msa_study(title, &args[2..])),
            None => CommandOutput::usage(
                "add-msa-study requires <title> --appraisers=N --parts=N --trials=N --values=<numbers> --date=YYYY-MM-DD [--control=<id>] [--gauge=<id>] [--tolerance=<number>]",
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
            (Some(report), Some(kind), Some(text)) => {
                CommandOutput::from_result(app.add_eight_d_analysis(report, kind, text, &args[4..]))
            }
            _ => CommandOutput::usage(
                "add-8d-analysis requires <8d-id> <why|man|machine|method|material|measurement|environment> <text> [--gemba=ok|nok]",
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
        // Measuring is a sheet of the window and the browser; the shell says what is on it.
        "measure" => match args.get(1) {
            Some(assignment) => CommandOutput::from_result(app.show_measure(assignment)),
            None => CommandOutput::usage("measure requires <assignment-id>"),
        },
        "measure-study" => CommandOutput::ok(
            "A study is measured with the button \"Measure study\", in the window or in the \
             browser.\nIn the shell, record a finished one with add-msa-study.\n",
        ),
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
        crate::brand::COPYRIGHT,
        "Commands:",
        "  add-equipment <name> [--class=machine] [--location=..] [--maker=..] [--model=..] [--serial=..]",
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
        "  record-value <assignment-id> <value> --basis=.. --reference=.. [--assessor=.. --rationale=..] [--gauge=.. --date=.. --sample=<part or batch>] [--of=<units a count was taken in>]",
        "  mark-value-wrong <assignment-id> <value-no> --reason=..   (the value stays in the history and counts no more)",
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
        "  accept-evidence <problem-id> <record-id> [--bearing=supports|refutes|context] [--hypothesis=<cause-id>]   a person takes a record as evidence of a problem\n  link-fmea <problem-id> <failure-mode or cause id>   the line of the FMEA a problem is about\n  add-production-order <title> --product=.. --quantity=N --due=YYYY-MM-DD [--machine=<asset-id>] [--customer=..] [--work-order=<number>] [--mix=..] [--line=..] [--start=..] [--end=..]   a production order, planned",
        "  add-analysis-item <title> --method=pestel|swot --category=.. [--importance=1..5] [--direction=..] [--owner=..] [--review=..] [--from=<pestel item>]   an item of the PESTEL or SWOT analysis\n  add-receiving-inspection <material> --supplier=.. --date=.. --delivered=N --checked=N --result=accepted|accepted_with_deviation|rejected [--findings=..]   inspection of a delivery\n  add-sample-check <characteristic> --kind=visual|measurement --subject=.. --sample=.. --date=.. [--lower=..] [--upper=..] [--measured=..] [--result=pass|fail]   a visual or measured check of a sample\n  add-calibration <equipment> --date=.. --next=.. --result=pass|adjusted|fail   calibration of measuring equipment\n  add-delivery <delivery note> --order=<order of the customer> --date=.. --quantity=N   a delivery; the last pieces close the order\n  add-management-review <title> --date=.. [--attendees=..] [--decisions=..] [--actions=..] [--next=..]\n  add-department-document <title> --from=.. --to=.. [--when=..] [--app=..]   a document one department makes for others\n  load-department-documents   the usual documents of a plant, those not in the register yet\n  receive-lot <material> --lot=.. --date=.. --quantity=N [--location=..] [--supplier=..]   a lot comes into stock\n  issue-lot <lot-id> <quantity> --date=.. [--order=..] [--reason=..]   issue from a lot, first in first out",
        "  add-customer <name> --code=.. [--country=..] [--contact=..] [--note=..]   a customer with its code\n  convert-prospect <prospect id> --code=..   a prospect becomes a customer with that code\n  add-sales-order <number> --customer=<id or code> --date=.. --product=.. --quantity=N --delivery=.. [--product-code=..] [--order=<production order>]   an order a customer placed\n  set-sales-order-status <order-id> <in_production|delivered|cancelled> [--order=..]",
        "  log-meeting-item <topic> --meeting=production|quality --date=YYYY-MM-DD [--line=..] [--product=..] [--work-order=<number>] [--shift=..] [--status=..] [--responsible=..] [--department=..] [--plan=..] [--downtime=minutes] ...   an item of the daily production or weekly quality meeting\n  close-meeting-item <item-id> --done=YYYY-MM-DD [--status=..] [--comment=..]   the item is done",
        "  report-shift <order-id> --date=YYYY-MM-DD --shift=.. --outcome=realised|partial|not_realised|continues [--quantity=N] [--note=..]   how a shift went on an order of the plan",
        "  report-production <order-id> <number-done>   how many are done; the first starts the order, the last completes it",
        "  report-scrap <order-id> <pieces> --reason=material|setup|tool|process|handling|other [--date=YYYY-MM-DD] [--note=..]   pieces scrapped on an order",
        "  report-downtime <machine-id> <minutes> --reason=breakdown|changeover|material_shortage|no_operator|quality_stop|planned_stop|other [--order=<order-id>] [--date=YYYY-MM-DD] [--note=..]",
        "  add-catalog-failure <area> <failure mode> --effect=.. --severity=1..10 [--cause=..]   a failure pattern for the catalog of an area",
        "  export-database <file.db>   write everything into a new SQLite database, read it back and compare; a copy, the program goes on from its journal (not journaled)",
        "  Whatever can be sent out (report, export-container, export-html and every make- command) takes --for=owner|inside|partner|outside: what the recipient may not be sent is left out, and the thing says how many records that is. Classify a record with: add-record classification <record-id> --level=..\n  export-container <file.json>   write everything as the JSON of the Open-EQMS container, the shared file of the desktop, Open FMEA and Open PPAP (not journaled)",
        "  ai-lead [on|off|status]   let an AI read the brief and send commands over the local address (off until switched on; not journaled)",
        "  add-record <design-element|interface|p-diagram|software-characteristic|requirement-gap|learning-case|review|team-member|fmea-project> <name> [--field=value ...]   a record of one of the FMEA registers of Open FMEA (the fields are on its page)",
        "  set-record-status <record-id> <status>   the status of a register record that has one",
        "  set-record <record-id> [--new-name=..] [--field=value]   write over what a register record, a claim, an order, a delivery, a lot, an inspection, a calibration, a review, a meeting item, a stop of a machine, an issue from a lot, a shift report, a mass of waste, maintenance, an activity or a customer says; the history keeps what was there; --field=- takes a value away",
        "  import-fmea <open_fmea.container>   bring in an Open FMEA container: projects, team, DFMEA/PFMEA/PM-FMEA/System FMEA rows (as subjects, characteristics, failure modes and causes), actions, validations, poka-yoke, functions and the registers; each record is a journaled command, what is there is not made twice",
        "  import-ppap <open_ppap_backup.json>   bring in an Open PPAP backup: parts, submissions and the 18 elements with their status and file names",
        "  import-aqdef <measurements.dfq>   bring in measured values of a Q-DAS (AQDEF) file: part, characteristics with unit and limits, and each value as a journaled record-value; values already taken in are not taken twice; values with an attribute other than 0 and attribute characteristics are left out",
        "  import-container <file.json>   bring in a shared container (JSON of open-eqms-container): every object becomes an import-object command, referenced objects first, each journaled; an object taken in before is not taken in twice",
        "  import-object <type> <id-in-the-file> [name=value ...]   one object of a shared container (written by import-container)",
        "  import-project <scope|statement|requirements|orders|customers|meetings|events> <file>   bring in the Project Scope, the Project Statement, a list of requirements (lines or CSV) or a CSV of orders",
        "  add-function <what it does> [--element=..]   a function of the product or process, as in Open FMEA",
        "  set-function-status <function-id> <active|retired>   keep or retire a function",
        "  add-poka-yoke <failure-mode-id> <name> --mechanism=.. --reaction=.. [--kind=..] [--cause=<cause-id>] [--target=0..100]   mistake-proofing against a failure mode",
        "  set-poka-yoke-status <poka-yoke-id> <proposed|planned|implemented|verified>   how far a poka-yoke is built",
        "  add-drawing <number> --title=.. --product=.. [--revision=A] [--kind=..] [--file=..] [--bom=yes|no]   a drawing of a product; --bom=yes starts the product BOM from it",
        "  set-drawing-status <drawing-id> <draft|released|obsolete>   release or retire a drawing",
        "  add-bom-item <product> --part=.. --description=.. --quantity=N [--unit=pcs] [--parent=<item-id>] [--drawing=<drawing-id>]   an item of the product BOM (Design BOM)",
        "  add-process-bom-item <product> --operation=.. (--item=.. --quantity=N | --from=<product BOM item>) [--unit=pcs]   an item of the Process BOM of operations",
        "  derive-process-bom <product> --operation=..   take the parts of the product BOM that no operation uses into the Process BOM at one operation",
        "  add-ppap-part <part-number> --name=.. [--customer=..] [--supplier=..] [--supplier-code=..]   a part for PPAP, as in Open PPAP",
        "  add-ppap-submission <part-id> [--level=1..5] [--revision=A] [--reason=..]   a submission of the part with its 18 elements as the level asks",
        "  set-ppap-element <element-id> [--status=..] [--include=yes|no] [--file=..] [--notes=..]   what an element asks and the document that answers it",
        "  set-ppap-result <submission-id> <approved|rejected|interim>   the result of a submission",
        "  add-project-document <scope|statement> <title> --body=<text>   a part of the Project Scope or Statement",
        "  add-requirement <text> [--priority=must|should|could] [--source=..]   a requirement of the project, open until a characteristic answers it",
        "  cover-requirement <requirement-id> <assignment-id>   a characteristic on a part or process answers the requirement",
        "  add-validation-test <name> [--kind=..] [--linked=<id>,<id>] [--owner=..] [--due=YYYY-MM-DD]   a test on the validation trajectory, every stage not started",
        "  set-validation-stage <test-id> <stage> <state>   move a stage of a validation test (not_started, in_execution, completed, overdue)",
        "  use-catalog-failure <pattern-id> <assignment-id> [--effect-level=..]   take a catalog failure into the FMEA of an assignment",
        "  set-catalog-failure <pattern-id> [--mode=..] [--effect=..] [--cause=..] [--severity=..]   write over what a catalog failure says",
        "  record-waste <scrap-id> <kg> --disposition=reuse|rework|recycle|recovery|disposal --stream=<name> [--contractor=..]   measured mass of a scrap report and what became of it",
        "  set-order-status <order-id> <in_progress|completed|cancelled>",
        "  add-maintenance <title> --machine=<asset-id> --kind=preventive|corrective|inspection --planned=YYYY-MM-DD   maintenance of a machine, planned",
        "  set-maintenance-status <maintenance-id> <in_progress|completed|cancelled>",
        "  add-activity <what-happened> --kind=start_up|running|tool_change|cleaning|adjustment|material_change|stop|inspection --date=YYYY-MM-DD [--produced=N] [--scrap=N] [--order=<id>] [--machine=<asset-id>] [--claim=<id>] [--note=..]   one event on the line (see: page activity)",
        "  trace-claim <claim-id> --from=YYYY-MM-DD --to=YYYY-MM-DD [--order=<id>] [--machine=<asset-id>]   trace the activities of a period to a claim",
        "  add-claim <title> --customer=.. --received=YYYY-MM-DD [--reference=..] [--product=..] [--quantity=N] [--value=N] [--description=..]   a customer claim with its ten steps",
        "  set-claim-step <claim-id> <step> <open|in_progress|done|skipped> [--responsible=..] [--due=YYYY-MM-DD] [--note=..] [--evidence=..]   steps 1-1 to 3-3; skipping needs --note",
        "  add-claim-cause <claim-id> <failure> --cause=.. --category=man|machine|method|material|measurement|environment --severity=1-10 --action=.. [--focus=yes|no] ...   a row of the cause table",
        "  issue-notice <claim-id> --date=YYYY-MM-DD [--kind=..] [--content=..] [--informed=..] [--by=..]   a notice of poor quality\n  record-decision <claim-id> --date=YYYY-MM-DD --justified=yes|no [--credit=N] [--actions=..] [--eight-d=..]   the decision of the claims team\n  make-documents [<document-id>] [--folder=<folder>]   the project documents (one subfolder per phase; text or register, each with a PDF) made from the templates and the records; page projectdocs lists them\n  link-part <part-id-or-number> [<record-id> ...] [--page=<page-id>]   links records (or every record of a page) to a PPAP part, so that its PPAP documents and supplier package hold only what belongs to it (page partscope)\n  make-outgoing rfq|questionnaire <supplier-id> | make-outgoing quotation <quotation-id> [--by=YYYY-MM-DD] [--part=<part>] [--quantity=N] [--valid-until=YYYY-MM-DD] [--currency=..] [--folder=..]   a request for quotation or a questionnaire for a supplier, or a quotation for a customer, as an official form with its PDF; a request names a part only when records are linked to it; nothing is sent\n  register-forms   makes a controlled document record (code, revision, QMS process) for each official form of the project documents and of PPAP that has none; each issue, revision and approval is then recorded on the Documents pages and shows in the block of the form\n  make-medical-file [--folder=<folder>]   the documents of the file of a medical device (description and intended use, design plan, inputs and outputs, risk management, verification, validation, transfer, changes, device master record, equipment, labelling and traceability, complaints), each an official form with a PDF, from the records\n  make-ppap <submission-or-part-id> [--folder=<folder>]   the documents of a PPAP submission for its level: what is given for each of the 18 elements is copied, the rest is made from the records with its PDF, the Part Submission Warrant is made from the submission, and one PDF binder holds what is to be submitted\n  make-supplier-package <submission-or-part-id> [--folder=<folder>]   for a supplier who submits by PPAP: the requirements, drawings, BOM, process plan, control plan and test plans, a cover note, the list handed over and the 18 elements asked back\n  export-html <file.html>   all pages and the container in one HTML file (import-container takes it in again)\n  report page <page-id> [--select=<id>] [--file=..] | report record [<id>] | report batch [<part or batch>] | report minutes <YYYY-MM-DD> | report management [--sections=..] [--notes=..] | report slides [--sections=..]   a report as a PDF file (the management report has a cover, contents and the key sections; the slides show the same on paper on its side); each page of it says in its foot what it was made from, the position of the records and a check\n  software-use-found   takes in the programs installed on this computer (the CAD programs FreeCAD, SOLIDWORKS, Inventor, AutoCAD, Fusion, Solid Edge, NX, Creo, CATIA, DraftSight, BricsCAD, LibreCAD; the spreadsheets LibreOffice Calc and Excel; GNU Octave; KiCad) as records of the page software; add-record software <name> --kind=CAD|Spreadsheet|Calculation|Electronics|Other --path=<file of the program> takes in any other\n  software-open <program-record-or-name> [<file>]   starts the program, with a file when one is given (else the default file of the record), in the subfolder of its kind in the project folder, and on Windows places its window beside this one (--dock=no in the record to leave the windows); the page software has a button for each program\n  verify-report <report.pdf>   finds the report again from the records of the moment it was made (the foot names them) and says whether the file is exactly that report\n  add-claim-member <claim-id> <name> --role=.. [--department=..] [--contact=..]   a person of the claim team",
        "  close-claim <claim-id> <lessons-learned>   when every other step is finished",
        "  set-kpi-target <kpi-id> <target> [--warning=<number>]   the target a KPI is judged against (see: page kpi)",
        "  add-attribute-study <title> --appraisers=N --parts=N --trials=N --reference=<1|0,..> --values=<1|0,..> --date=YYYY-MM-DD [--gauge=<id>] [--control=<id>]   an attribute agreement study: 1 is OK, 0 not OK; the reference says what each part is, the values appraiser by appraiser, part by part, trial by trial",
        "  measure-attribute                     how an attribute study is answered (window or browser)",
        "  add-type1-study <title> --gauge=<id> --reference=<number> --tolerance=<number> --values=<numbers> --date=YYYY-MM-DD [--control=<id>] [--resolution=<number>]   a type 1 gage study: one gauge on one reference part, at least 10 readings (25 or more is usual); gives Cg and Cgk",
        "  measure-type1                         how a type 1 study is measured (window or browser)",
        "  add-msa-study <title> --appraisers=N --parts=N --trials=N --values=<numbers> --date=YYYY-MM-DD [--control=<id>] [--gauge=<id>] [--tolerance=<number>]   a Gage R&R study; values appraiser by appraiser, part by part, trial by trial",
        "  validate-action <action-id> <evidence-id> --result=effective|not_effective --date=YYYY-MM-DD [--note=..]   was a completed action effective",
        "  show-fmea [<subject-id>] [--as-of=<point>]   failure modes, causes, risk, actions and findings",
        "  GUI pages (View Models laid out like the Open FMEA HTML application, drawn as text):",
        "  workspace [<object-id>] [--layer=<layer>] [--select=<id>] [--as-of=<point>]   object workspace: thread, context, layers, inspect",
        "  navigation                            every page in the navigation; * marks pages that exist",
        "  page [<page-id>] [--select=<record-id>] [--as-of=<point>]   one page: KPIs, table, detail of the selected record",
        "  8D (closes only when every step is written, a root cause is analysed and the PFMEA line was updated):",
        "  open-8d <failure-mode-id> <title> --owner=.. --team=..",
        "  set-8d-step <8d-id> <D0..D8> <text>",
        "  add-8d-analysis <8d-id> <why|man|machine|method|material|measurement|environment> <text> [--gemba=ok|nok]   a why can carry its Gemba check: nok = the cause is there, ask one why deeper; ok = this branch stops",
        "  set-8d-root-cause <8d-id> <failure-cause-id>",
        "  close-8d <8d-id>",
        "  show-8d [<8d-id>]                     all 8D reports, or one with its analysis and what is missing",
        "  History (a point is a history position such as 7, or a recorded transaction such as txn-0004):",
        "  history [<object-id>]                 every recorded state change",
        "  show-state <object-id> <point>        one object as it was at that point",
        "  compare <from> <to>                   what changed between two points",
        "  value-history <assignment-id>         how an assignment's value developed",
        "  measure <assignment-id>               the measuring sheet: requirement, gauges, latest values",
        "  measure-study                         how a gage study is measured (window or browser)",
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
