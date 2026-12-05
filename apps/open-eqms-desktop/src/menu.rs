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
}

pub fn action_click(command: &str) -> ActionClick {
    if let Some((page, select)) = page_link(command) {
        return ActionClick::Page(page, select);
    }
    if command == "workspace" {
        return ActionClick::Workspace;
    }
    let verb = command.split_whitespace().next().unwrap_or_default();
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
            .any(|line| line.target == MenuTarget::Empty("Production".to_owned())));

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
        assert_eq!(area_page("Production"), None);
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
        // Changing commands are never run by a button without the user completing them.
        assert_eq!(
            action_click("add-control"),
            ActionClick::Prefill("add-control ".to_owned())
        );
        assert_eq!(
            action_click("show-impact <assignment-id> downstream"),
            ActionClick::Prefill("show-impact <assignment-id> downstream ".to_owned())
        );
    }
}
