//! The M1 menu of the window: what the left column lists and where a click leads. No widgets
//! here, so it can be tested without a window. The menu itself comes from the application's
//! `navigation()`; nothing about it is decided here.

use open_eqms_demo::cli;
use open_eqms_demo::view_model::navigation;

/// Where a click on a menu line leads.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuTarget {
    /// A group heading: nothing happens.
    Heading,
    /// A menu entry or page with no content in the demo yet.
    Empty(String),
    Page(String),
    /// Open SHARK, the owner's HTML tool for hunting causes: it opens in the browser.
    Shark,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenuLine {
    pub text: String,
    /// 0 group, 1 menu entry, 2 page of the open entry.
    pub depth: usize,
    pub target: MenuTarget,
    /// The line of what is shown now.
    pub current: bool,
}

/// The menu as lines. The entry that holds the shown page is opened to list its pages.
pub fn menu_lines(shown: Option<&str>) -> Vec<MenuLine> {
    // A view of a page (`dfmea-ranking`) is that page as far as the menu goes.
    let shown = shown.map(|id| id.split('-').next().unwrap_or(id));
    let mut lines = Vec::new();
    for section in navigation() {
        lines.push(MenuLine {
            text: section.title.to_owned(),
            depth: 0,
            target: MenuTarget::Heading,
            current: false,
        });
        for (area, items) in section.areas() {
            let first = items.iter().find(|item| item.available).map(|item| item.id);
            let Some(first) = first else {
                lines.push(MenuLine {
                    text: area.to_owned(),
                    depth: 1,
                    target: MenuTarget::Empty(area.to_owned()),
                    current: false,
                });
                continue;
            };
            let open = items.len() > 1 && items.iter().any(|item| Some(item.id) == shown);
            lines.push(MenuLine {
                text: area.to_owned(),
                depth: 1,
                target: MenuTarget::Page(first.to_owned()),
                current: items.len() == 1 && Some(first) == shown,
            });
            if open {
                for item in items {
                    lines.push(MenuLine {
                        text: item.title.to_owned(),
                        depth: 2,
                        target: if item.available {
                            MenuTarget::Page(item.id.to_owned())
                        } else {
                            MenuTarget::Empty(item.title.to_owned())
                        },
                        current: Some(item.id) == shown,
                    });
                }
            }
            // Open SHARK is not a page of the application but the owner's HTML tool; the
            // menu lists it right below Quality.
            if area == "Quality" {
                lines.push(MenuLine {
                    text: "SHARK".to_owned(),
                    depth: 1,
                    target: MenuTarget::Shark,
                    current: false,
                });
            }
        }
    }
    lines
}

/// The first page of a menu entry, by its name.
pub fn area_page(area: &str) -> Option<String> {
    navigation().iter().find_map(|section| {
        section
            .areas()
            .into_iter()
            .find(|(title, _)| *title == area)
            .and_then(|(_, items)| items.iter().find(|item| item.available).map(|item| item.id))
            .map(str::to_owned)
    })
}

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
fn easy_button(verb: &str) -> Option<&'static str> {
    Some(match verb {
        "add-failure-mode" => "New risk",
        "add-failure-cause" => "Add cause",
        "set-prevention" => "Prevention",
        "easy-detection" => "Detection",
        "add-control" => "Control",
        "add-action" => "New action",
        "set-action-status" => "Action status",
        "issue-instruction" => "Instruction",
        "record-training" => "Training",
        "add-msa-study" => "New study",
        "set-kpi-target" => "Set target",
        "add-production-order" => "New order",
        "report-production" => "Report production",
        "set-order-status" => "Order status",
        "add-maintenance" => "New maintenance",
        "set-maintenance-status" => "Maintenance status",
        "add-claim" => "New claim",
        "set-claim-step" => "Step status",
        "add-claim-cause" => "Claim cause",
        "add-claim-member" => "Add member",
        "close-claim" => "Close claim",
        "add-activity" => "New activity",
        "trace-claim" => "Trace to claim",
        _ => return None,
    })
}

pub fn action_click(command: &str) -> ActionClick {
    if let Some((page, select)) = page_link(command) {
        return ActionClick::Page(page, select);
    }
    if command == "workspace" {
        return ActionClick::Workspace;
    }
    let verb = command.split_whitespace().next().unwrap_or_default();
    if let Some(button) = easy_button(verb) {
        return ActionClick::Form(button);
    }
    if command.contains('<') || cli::is_mutating(verb) {
        ActionClick::Prefill(format!("{command} "))
    } else {
        ActionClick::Run(command.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(lines: &[MenuLine], depth: usize) -> Vec<&str> {
        lines
            .iter()
            .filter(|line| line.depth == depth)
            .map(|line| line.text.as_str())
            .collect()
    }

    #[test]
    fn shark_is_listed_right_below_quality_even_when_quality_is_open() {
        for shown in [None, Some("spc")] {
            let lines = menu_lines(shown);
            let quality = lines
                .iter()
                .position(|line| line.depth == 1 && line.text == "Quality")
                .unwrap();
            let shark = lines.iter().position(|line| line.text == "SHARK").unwrap();
            assert_eq!(lines[shark].target, MenuTarget::Shark);
            assert_eq!(lines[shark].depth, 1);
            // Below Quality and the pages it lists when it is open, above Engineering.
            assert!(shark > quality);
            assert_eq!(lines[shark + 1].text, "Engineering");
            assert!(lines[quality + 1..shark].iter().all(|line| line.depth == 2));
        }
    }

    #[test]
    fn the_menu_lists_the_m1_entries_and_opens_the_one_shown() {
        let closed = menu_lines(Some("home"));
        assert_eq!(
            texts(&closed, 0),
            vec![
                "OVERVIEW",
                "OPERATIONS",
                "QUALITY & ENGINEERING",
                "VALUE CHAIN",
                "SYSTEM"
            ]
        );
        assert!(texts(&closed, 2).is_empty());
        let workspace = closed.iter().find(|line| line.text == "Workspace").unwrap();
        assert!(workspace.current);
        assert_eq!(workspace.target, MenuTarget::Page("home".to_owned()));
        assert!(closed
            .iter()
            .any(|line| line.target == MenuTarget::Empty("Documents".to_owned())));

        let risks = menu_lines(Some("risktrajectory"));
        assert_eq!(
            texts(&risks, 2),
            vec![
                "Risk Matrix",
                "Risk Trajectory & Propagation",
                "Change Impact"
            ]
        );
        assert_eq!(
            risks.iter().filter(|line| line.current).count(),
            1,
            "only the shown page is marked"
        );
        assert_eq!(area_page("Risks").as_deref(), Some("riskmatrix"));
        assert_eq!(area_page("Production").as_deref(), Some("production"));
        assert_eq!(area_page("Documents"), None);
    }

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
        assert_eq!(
            action_click("open-8d"),
            ActionClick::Prefill("open-8d ".to_owned())
        );
        assert_eq!(
            action_click("show-impact <assignment-id> downstream"),
            ActionClick::Prefill("show-impact <assignment-id> downstream ".to_owned())
        );
    }
}
