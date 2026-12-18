//! The M1 menu of the window: what the left column lists and where a click leads. No widgets
//! here, so it can be tested without a window. The menu itself comes from the application's
//! `navigation()`; nothing about it is decided here.

pub use open_eqms_demo::actions::{action_click, page_link, ActionClick};
use open_eqms_demo::view_model::{menu_group, navigation};

/// Where a click on a menu line leads.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuTarget {
    /// A group heading: nothing happens.
    Heading,
    /// A menu entry or page with no content in the demo yet.
    Empty(String),
    Page(String),
    /// One of the owner's own tools (`TOOLS`): it opens in the browser.
    Tool(usize),
}

/// A tool of the owner's that is not part of this repository and is opened in the browser.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tool {
    pub name: &'static str,
    /// The environment variable that names its file or address.
    pub variable: &'static str,
    /// The HTML file, looked for as the other HTML files are.
    pub file: &'static str,
}

/// The existing GUIs, listed in the menu right below Quality and in the Browser menu.
pub const TOOLS: [Tool; 3] = [
    Tool {
        name: "SHARK",
        variable: "OPEN_EQMS_SHARK",
        file: "open_shark.html",
    },
    Tool {
        name: "Open FMEA",
        variable: "OPEN_EQMS_FMEA",
        file: "open_fmea.html",
    },
    Tool {
        name: "Open PPAP",
        variable: "OPEN_EQMS_PPAP",
        file: "open_ppap.html",
    },
];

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
            let first =
                open_eqms_demo::view_model::area_home(area, items.iter().map(|item| item.id))
                    .or_else(|| items.iter().find(|item| item.available).map(|item| item.id));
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
                let mut group = None;
                for item in items {
                    // A long list reads in groups: a quiet line names each.
                    if menu_group(item.id) != group {
                        group = menu_group(item.id);
                        if let Some(name) = group {
                            lines.push(MenuLine {
                                text: name.to_owned(),
                                depth: 2,
                                target: MenuTarget::Heading,
                                current: false,
                            });
                        }
                    }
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
            // The owner's own tools are not pages of the application; the menu lists them
            // right below Quality.
            if area == "Quality" {
                for (index, tool) in TOOLS.iter().enumerate() {
                    lines.push(MenuLine {
                        text: tool.name.to_owned(),
                        depth: 1,
                        target: MenuTarget::Tool(index),
                        current: false,
                    });
                }
            }
        }
    }
    lines
}

/// The page a menu entry of that title stands for, built or not: it gives a page not built yet
/// its own picture.
pub fn page_titled(title: &str) -> Option<&'static str> {
    navigation().iter().find_map(|section| {
        section
            .items
            .iter()
            .find(|item| item.title == title)
            .map(|item| item.id)
    })
}

pub use open_eqms_demo::view_model::area_page;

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
            assert_eq!(lines[shark].target, MenuTarget::Tool(0));
            assert_eq!(lines[shark].depth, 1);
            // The other tools follow it, then the Failure catalog.
            assert_eq!(lines[shark + 1].text, "Open FMEA");
            assert_eq!(lines[shark + 2].text, "Open PPAP");
            // Below Quality and the pages it lists when it is open, above the Failure catalog.
            assert!(shark > quality);
            assert_eq!(lines[shark + 3].text, "Failure catalog");
            assert!(lines[quality + 1..shark].iter().all(|line| line.depth == 2));
        }
    }

    #[test]
    fn the_menu_lists_the_m1_entries_and_opens_the_one_shown() {
        let closed = menu_lines(Some("home"));
        assert_eq!(
            texts(&closed, 0),
            vec![
                "Workplace",
                "Research & Engineering",
                "Operations",
                "Plant Management",
                "Quality & Compliance",
                "People & Organization",
                "Environment, Health & Safety",
                "Data & Analytics",
                "AI Pilot",
                "Sales & Value Chain",
                "Finance & Cost",
                "Improvement & Knowledge",
                "Enterprise",
                "System"
            ]
        );
        assert!(texts(&closed, 2).is_empty());
        let workspace = closed.iter().find(|line| line.text == "Home").unwrap();
        assert!(workspace.current);
        assert_eq!(workspace.target, MenuTarget::Page("home".to_owned()));
        assert!(closed
            .iter()
            .any(|line| line.target == MenuTarget::Page("documents".to_owned())));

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
        assert_eq!(area_page("Documents"), Some("documents".to_owned()));
        assert_eq!(
            area_page("Education & Training"),
            Some("training".to_owned())
        );
        assert_eq!(area_page("Pilot workspace"), Some("aipilot".to_owned()));
        // The failure catalog is built: its area opens its first page.
        assert_eq!(
            area_page("Failure catalog").as_deref(),
            Some("failurecatalog")
        );
    }

    /// Every page, with data in it, offers only links that lead somewhere: a page that exists,
    /// and a selection that exists on it.
    #[test]
    fn no_page_offers_a_link_that_leads_nowhere() {
        use open_eqms_demo::cli;
        use open_eqms_demo::scenario::DemoApp;
        use open_eqms_demo::view_model::{Page, AVAILABLE_PAGES};
        let mut demo = DemoApp::new();
        let mut lines = crate::snapshot::DATA
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        lines.extend([
            r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#.to_owned(),
            r#"add-production-order "Housing run" --product=Housing --quantity=100 --due=2026-12-20 --machine=asset-0002"#.to_owned(),
            r#"add-maintenance "Spindle service" --machine=asset-0002 --kind=corrective --planned=2026-12-09"#.to_owned(),
        ]);
        for line in &lines {
            let args = cli::split_command_line(line).unwrap();
            let output = cli::run_command(&mut demo, &args);
            assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
        }
        let links = |page: &Page| -> Vec<String> {
            let mut found = page
                .actions
                .iter()
                .map(|action| action.command.clone())
                .collect::<Vec<_>>();
            for table in &page.tables {
                for row in &table.rows {
                    found.extend(row.cells.iter().map(|cell| cell.plain()));
                }
            }
            found
                .into_iter()
                .filter(|text| page_link(text).is_some())
                .collect()
        };
        let mut checked = 0;
        for id in AVAILABLE_PAGES {
            let first = demo
                .page(id, None)
                .unwrap_or_else(|error| panic!("{id}: {error}"));
            let selection = first.first_row();
            let mut pages = vec![first];
            if let Some(row) = selection {
                if let Ok(selected) = demo.page(id, Some(&row)) {
                    pages.push(selected);
                }
            }
            for page in pages {
                for text in links(&page) {
                    let (target, select) = page_link(&text).unwrap();
                    // A view of a page (`dfmea-structure`) is a page as far as links go.
                    assert!(
                        demo.page(&target, select.as_deref()).is_ok(),
                        "{id} offers {text}, which leads nowhere"
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 30, "only {checked} links were looked at");
        // A button that is not a page names a command the shell knows.
        let help = cli::help_text();
        for id in AVAILABLE_PAGES {
            for action in demo.page(id, None).unwrap().actions {
                if page_link(&action.command).is_some() || action.command == "workspace" {
                    continue;
                }
                let verb = action.command.split_whitespace().next().unwrap_or_default();
                assert!(
                    help.lines().any(|line| line.trim_start().starts_with(verb)),
                    "{id}: the button {} runs {verb}, which is not a command",
                    action.label
                );
            }
        }
    }

    /// A line that names its own record can be picked on its page: in the browser it is a
    /// link there, in the window a click does the same.
    #[test]
    fn every_record_a_page_lists_can_be_picked_on_it() {
        use open_eqms_demo::view_model::{Cell, AVAILABLE_PAGES};
        let (mut demo, _, _, machine) = crate::snapshot::sample_app();
        let mut failed = Vec::new();
        let mut checked = 0;
        for id in AVAILABLE_PAGES {
            let first = demo.page(id, None).unwrap();
            // Also the lines that only show once a line of the first list, or a machine, is
            // picked.
            let mut pages = vec![None];
            pages.extend(first.first_row().map(Some));
            if id == "operations" {
                pages.push(Some(machine.clone()));
            }
            for select in pages {
                let Ok(page) = demo.page(id, select.as_deref()) else {
                    continue;
                };
                for table in &page.tables {
                    for row in &table.rows {
                        let own =
                            matches!(row.cells.first(), Some(Cell::Link(link)) if *link == row.id);
                        if !own || page_link(&row.id).is_some() {
                            continue;
                        }
                        checked += 1;
                        if let Err(error) = demo.page(id, Some(&row.id)) {
                            failed.push(format!("{id} / {} / {}: {error}", table.title, row.id));
                        }
                    }
                }
            }
        }
        assert!(checked > 100, "only {checked} lines were looked at");
        assert!(failed.is_empty(), "{:#?}", failed);
    }
}
