//! What a page's action button means, and what happens to a typed command line. Every
//! renderer (the native window, the HTML view in a browser) uses these, so a button or a
//! command does the same thing everywhere: a command cannot exist in one and not in the other.

use crate::cli;

/// A page and its selection, from a command such as `page pfmea --select=q-0017`.
pub fn page_link(command: &str) -> Option<(String, Option<String>)> {
    let mut words = command.split_whitespace();
    if words.next()? != "page" || command.contains('<') {
        return None;
    }
    let mut page = None;
    let mut select = None;
    for word in words {
        match word.strip_prefix("--select=") {
            Some(id) => select = Some(id.to_owned()),
            None => page = Some(word.to_owned()),
        }
    }
    Some((page.unwrap_or_else(|| "home".to_owned()), select))
}

/// What a page's action button does with its command.
#[derive(Clone, Debug, PartialEq)]
pub enum ActionClick {
    Page(String, Option<String>),
    /// Back to the object workspace.
    Workspace,
    /// A complete command that changes nothing: run it and show its output.
    Run(String),
    /// A command that needs arguments or changes data: put it in the command box.
    Prefill(String),
    /// The same thing the easy view has a button for: open that button's form.
    Form(&'static str),
}

/// The easy view's button that does what a page's command does.
pub fn easy_button(verb: &str) -> Option<&'static str> {
    Some(match verb {
        "add-failure-mode" => "New risk",
        "add-failure-cause" => "Add cause",
        "set-prevention" => "Prevention",
        "easy-detection" => "Detection",
        "add-control" => "Control",
        "mark-value-wrong" => "Wrong value",
        "measure" => "Measure",
        "add-action" => "New action",
        "set-action-status" => "Action status",
        "issue-instruction" => "Instruction",
        "record-training" => "Training",
        "add-equipment" => "New machine",
        "add-gauge" => "New gauge",
        "add-msa-study" => "New study",
        "measure-study" => "Measure study",
        "measure-type1" => "Type 1 study",
        "measure-attribute" => "Attribute study",
        "report-record" => "PDF report",
        "report-batch" => "Batch report",
        "set-kpi-target" => "Set target",
        "add-production-order" => "New order",
        "report-production" => "Report production",
        "report-scrap" => "Report scrap",
        "report-shift" => "Report shift",
        "add-analysis-item" => "New SWOT item",
        "add-department-document" => "New document",
        "load-department-documents" => "Load usual documents",
        "receive-lot" => "Receive lot",
        "issue-lot" => "Issue lot",
        "add-receiving-inspection" => "Receiving inspection",
        "add-sample-check" => "Check a sample",
        "add-calibration" => "Calibration",
        "add-delivery" => "New delivery",
        "add-management-review" => "Management review",
        "add-customer" => "New customer",
        "convert-prospect" => "Make a customer",
        "add-sales-order" => "New sales order",
        "set-sales-order-status" => "Sales order status",
        "log-meeting-item" => "Meeting item",
        "close-meeting-item" => "Close item",
        "record-waste" => "Record waste",
        "add-catalog-failure" => "New catalog failure",
        "use-catalog-failure" => "Use in FMEA",
        "set-catalog-failure" => "Correct pattern",
        "add-function" => "New function",
        "set-function-status" => "Function status",
        "add-poka-yoke" => "New poka-yoke",
        "set-poka-yoke-status" => "Poka-yoke status",
        "add-drawing" => "New drawing",
        "set-drawing-status" => "Drawing status",
        "add-bom-item" => "New BOM item",
        "add-process-bom-item" => "New Process BOM item",
        "derive-process-bom" => "Derive Process BOM",
        "add-ppap-part" => "New PPAP part",
        "add-ppap-submission" => "New submission",
        "set-ppap-element" => "Set element",
        "set-ppap-result" => "Submission result",
        "add-project-document" => "New document",
        "add-requirement" => "New requirement",
        "cover-requirement" => "Cover requirement",
        "add-validation-test" => "New validation test",
        "set-validation-stage" => "Set stage",
        "report-downtime" => "Report downtime",
        "set-order-status" => "Order status",
        "add-maintenance" => "New maintenance",
        "set-maintenance-status" => "Maintenance status",
        "add-claim" => "New claim",
        "set-claim-step" => "Step status",
        "add-claim-cause" => "Claim cause",
        "add-claim-member" => "Add member",
        "close-claim" => "Close claim",
        "issue-notice" => "Issue notice",
        "record-decision" => "Record decision",
        "add-activity" => "New activity",
        "trace-claim" => "Trace to claim",
        "add-evidence" => "Add evidence",
        "validate-action" => "Validate",
        "rate-failure-cause" => "Rate cause",
        "set-control-gauge" => "Name the gauge",
        "open-8d" => "New 8D",
        "set-8d-step" => "Write step",
        "add-8d-analysis" => "Add analysis",
        "set-8d-root-cause" => "Name root cause",
        "close-8d" => "Close 8D",
        "define-characteristic" => "New characteristic",
        "assign-characteristic" => "Assign to subject",
        "add-dependency" => "New dependency",
        "add-subject" => "New subject",
        "make-outgoing-rfq" => "Request for quotation",
        "make-outgoing-questionnaire" => "Questionnaire",
        "make-outgoing-quotation" => "Make quotation",
        "make-documents" => "Make all documents",
        "make-document" => "Make this document",
        "make-medical-file" => "Make medical device file",
        "make-ppap" => "Make PPAP documents",
        "make-supplier-package" => "Make supplier package",
        _ => return None,
    })
}

/// What the address of a form names a page's command by: its verb, and for a register also
/// which register (`add-record_tolerance`), since the verb alone does not say.
pub fn form_key(command: &str) -> String {
    let mut words = command.split_whitespace();
    let verb = words.next().unwrap_or_default();
    match words.next() {
        // The two measurement reports that ask of what.
        Some(kind @ ("record" | "batch")) if verb == "report" && words.clone().next().is_none() => {
            format!("report-{kind}")
        }
        // One command makes three documents, each with a form of its own.
        Some(kind @ ("rfq" | "questionnaire" | "quotation")) if verb == "make-outgoing" => {
            format!("{verb}-{kind}")
        }
        // One document picked has a button of its own beside the one for the whole set.
        Some(_) if verb == "make-documents" => "make-document".to_owned(),
        // A gauge is equipment too, but it has a button of its own.
        Some("--class=measuring_equipment") if verb == "add-equipment" => "add-gauge".to_owned(),
        Some(slug) if crate::registers_model::button_of_command(command).is_some() => {
            format!("{verb}_{slug}")
        }
        _ => verb.to_owned(),
    }
}

/// The button of the form `form_key` names.
pub fn button_of_key(key: &str) -> Option<&'static str> {
    match key.split_once('_') {
        Some((verb, slug)) => crate::registers_model::button_of_command(&format!("{verb} {slug}")),
        None => easy_button(key),
    }
}

/// Whether a form that makes something from nothing (a structure level, a top subject, a
/// piece of equipment, a characteristic) belongs on a page. The home page and the start of the
/// workspace, where an empty container begins, offer them all; a page about something else
/// offers none.
pub fn start_form_belongs(page: Option<&str>, verb: &str) -> bool {
    let Some(page) = page else {
        return true;
    };
    let fmea = page.starts_with("pfmea") || page.starts_with("dfmea");
    let on = |pages: &[&str]| pages.contains(&page);
    if page == "home" {
        return true;
    }
    match verb {
        "define-level" | "add-subject" => on(&["designelements", "systemchars", "processflow"]),
        "define-characteristic" => {
            fmea || page.starts_with("spc")
                || on(&[
                    "designelements",
                    "systemchars",
                    "softwarechars",
                    "processflow",
                    "processctrl",
                    "productcontrols",
                ])
        }
        "add-equipment" => on(&["operations", "maintenance", "calibration", "msa"]),
        _ => true,
    }
}

pub fn action_click(command: &str) -> ActionClick {
    if let Some((page, select)) = page_link(command) {
        return ActionClick::Page(page, select);
    }
    if command == "workspace" {
        return ActionClick::Workspace;
    }
    let verb = command.split_whitespace().next().unwrap_or_default();
    if let Some(button) = button_of_key(&form_key(command)) {
        return ActionClick::Form(button);
    }
    if command.contains('<') || cli::is_mutating(verb) {
        ActionClick::Prefill(format!("{command} "))
    } else {
        ActionClick::Run(command.to_owned())
    }
}

/// A `<...>` placeholder from an action template: `<` then a word without spaces, then `>`.
/// Values such as `<= 30 s` are not placeholders.
pub fn has_placeholder(line: &str) -> bool {
    line.match_indices('<').any(|(start, _)| {
        let rest = &line[start + 1..];
        match rest.find('>') {
            Some(end) => end > 0 && !rest[..end].contains(char::is_whitespace),
            None => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_links_and_action_buttons_are_told_apart() {
        assert_eq!(
            page_link("page pfmea --select=q-0017"),
            Some(("pfmea".to_owned(), Some("q-0017".to_owned())))
        );
        assert_eq!(page_link("page"), Some(("home".to_owned(), None)));
        assert_eq!(page_link("page riskmatrix --select=<S>-<O>"), None);
        assert_eq!(page_link("show-fmea"), None);

        assert_eq!(
            action_click("page eightd"),
            ActionClick::Page("eightd".to_owned(), None)
        );
        assert_eq!(action_click("workspace"), ActionClick::Workspace);
        assert_eq!(
            action_click("show-statistics"),
            ActionClick::Run("show-statistics".to_owned())
        );
        // Changing commands are never run by a button without the user completing them:
        // either in the same form the easy view uses, or in the command box.
        assert_eq!(action_click("add-control"), ActionClick::Form("Control"));
        assert_eq!(action_click("open-8d"), ActionClick::Form("New 8D"));
        assert_eq!(
            action_click("import-object"),
            ActionClick::Prefill("import-object ".to_owned())
        );
        assert_eq!(
            action_click("show-impact <assignment-id> downstream"),
            ActionClick::Prefill("show-impact <assignment-id> downstream ".to_owned())
        );
    }

    #[test]
    fn placeholders_are_found_but_comparison_values_are_not() {
        assert!(has_placeholder(
            "add-action q-1 \"<title>\" --due=<YYYY-MM-DD>"
        ));
        assert!(has_placeholder("set-action-status q-1 <open|closed>"));
        assert!(!has_placeholder(
            "assign-characteristic q-1 q-2 --requirement=\"<= 30 s\""
        ));
        assert!(!has_placeholder(
            "assign-characteristic q-1 q-2 --requirement=\">= 55 HRC\""
        ));
    }
}
