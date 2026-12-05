//! What the window does with a click or a typed line: it turns each message from a widget
//! into a change of what is looked at, or into an ordinary journaled command, and redraws.
//! The two things that block or leave the program, the form dialog and starting a browser,
//! are handed in, so tests can drive the real widgets without them.

use crate::{
    build_ui, html_server, menu, refresh, run_line, show_output, Msg, Shown, Ui, ViewState,
};
use fltk::{app, prelude::*};
use open_eqms_demo::journal::Journal;
use open_eqms_demo::scenario::DemoApp;
use open_eqms_demo::view_model::ActionForm;

/// Shows a form and returns the command line the user confirmed, if any.
pub type AskForm = Box<dyn FnMut(&ActionForm) -> Option<String>>;
/// Opens an address in the user's browser.
pub type OpenUrl = Box<dyn FnMut(&str) -> Result<(), String>>;

pub struct Controller {
    pub ui: Ui,
    pub demo: DemoApp,
    pub state: ViewState,
    pub shown: Shown,
    journal: Journal,
    server: Option<html_server::HtmlServer>,
    sender: app::Sender<Msg>,
    ask: AskForm,
    open_url: OpenUrl,
}

impl Controller {
    /// Builds the window, on the command center as in M1. The window is not shown.
    pub fn new(
        sender: app::Sender<Msg>,
        demo: DemoApp,
        journal: Journal,
        ask: AskForm,
        open_url: OpenUrl,
    ) -> Self {
        let mut controller = Controller {
            ui: build_ui(sender),
            demo,
            state: ViewState {
                page: Some("home".to_owned()),
                ..ViewState::default()
            },
            shown: Shown::default(),
            journal,
            server: None,
            sender,
            ask,
            open_url,
        };
        controller.redraw();
        controller
    }

    fn redraw(&mut self) {
        self.shown = refresh(&mut self.ui, self.sender, &mut self.demo, &self.state);
    }

    pub fn set_status(&mut self, text: &str) {
        self.ui.status.set_label(text);
        self.ui.window.redraw();
    }

    /// Whether the HTML view is being served, so the event loop must wake up to answer it.
    pub fn serving(&self) -> bool {
        self.server.is_some()
    }

    pub fn poll_server(&mut self) {
        if let Some(server) = self.server.as_mut() {
            server.poll(&mut self.demo);
        }
    }

    /// Handles one message and shows the result at once.
    pub fn handle(&mut self, msg: Msg) {
        let before = self.state.clone();
        let outcome = self.apply(msg);
        if outcome.redraw || self.state != before {
            self.redraw();
        }
        // After the redraw, which writes its own hint into the status line.
        if let Some(text) = outcome.status {
            self.set_status(&text);
        }
    }

    /// Runs a command line as the shell would and shows its output.
    fn run(&mut self, line: &str) -> bool {
        let (text, ok) = run_line(&mut self.demo, &self.journal, line);
        show_output(&mut self.ui, &text);
        ok
    }

    fn apply(&mut self, msg: Msg) -> Outcome {
        let mut outcome = Outcome::default();
        let pick = |ids: &[Option<String>], line: i32| {
            usize::try_from(line - 1)
                .ok()
                .and_then(|index| ids.get(index).cloned().flatten())
        };
        match msg {
            Msg::ObjectRow(line) => {
                if let Some(id) = pick(&self.shown.objects, line) {
                    self.state.centre_on(&id);
                }
            }
            Msg::ThreadStep(index) => {
                if let Some(id) = self.shown.thread.get(index).cloned() {
                    self.state.centre_on(&id);
                }
            }
            Msg::LayerTab(index) => {
                if let Some(id) = self.shown.tabs.get(index).cloned() {
                    self.state.layer = Some(id);
                }
            }
            Msg::ContextRow(line) => {
                if let Some(id) = pick(&self.shown.context, line) {
                    self.state.centre_on(&id);
                }
            }
            Msg::LayerRow(line) => {
                if let Some(id) = pick(&self.shown.layer, line) {
                    self.state.inspect = Some(id);
                }
            }
            Msg::RelationRow(line) => {
                if let Some(id) = pick(&self.shown.relations, line) {
                    self.state.inspect = Some(id);
                }
            }
            Msg::CentreOnInspected => {
                if let Some(id) = self.state.inspect.clone() {
                    self.state.centre_on(&id);
                }
            }
            Msg::CloseInspect => self.state.inspect = None,
            Msg::Past(on) => {
                let last = self.demo.history_last_position();
                self.state.at = (on && last > 0).then_some(last);
                // Also when nothing changes, to put the check box back.
                outcome.redraw = true;
            }
            Msg::At(position) => {
                if self.state.at.is_some() {
                    self.state.at = Some(position.max(1));
                }
            }
            Msg::TimelineClick(position, object) => {
                self.state.at = Some(position);
                self.state.inspect = Some(object);
            }
            Msg::Search => {
                let text = self.ui.search.value().trim().to_owned();
                self.state.search = (!text.is_empty()).then_some(text);
            }
            Msg::ClearSearch => {
                self.ui.search.set_value("");
                self.state.search = None;
            }
            Msg::OpenForm(index) => {
                if let Some(form) = self.shown.forms.get(index).cloned() {
                    if self.state.at.is_some() {
                        outcome.status = Some(
                            "Changes are made to the current state: switch off \"Past state\" first."
                                .to_owned(),
                        );
                    } else if let Some(line) = (self.ask)(&form) {
                        self.run(&line);
                        outcome.redraw = true;
                    }
                }
            }
            Msg::RunCommand => {
                let line = self.ui.command.value();
                if self.run(&line) {
                    self.ui.command.set_value("");
                }
                outcome.redraw = true;
            }
            Msg::MenuRow(line) => {
                let target = usize::try_from(line - 1)
                    .ok()
                    .and_then(|index| self.shown.menu.get(index).cloned());
                match target {
                    Some(menu::MenuTarget::Page(page)) => self.state.open_page(&page, None),
                    Some(menu::MenuTarget::Empty(name)) => {
                        outcome.status = Some(format!("{name}: no content in the demo yet."));
                    }
                    Some(menu::MenuTarget::Heading) | None => {}
                }
            }
            Msg::PageRow(table, line) => {
                let click = self.shown.page.tables.get(table).and_then(|lines| {
                    usize::try_from(line - 1)
                        .ok()
                        .and_then(|index| lines.get(index).cloned().flatten())
                });
                if let Some(click) = click {
                    self.state.follow_row(click);
                }
            }
            Msg::PageAction(index) => {
                if let Some(command) = self.shown.page.actions.get(index).cloned() {
                    match menu::action_click(&command) {
                        menu::ActionClick::Page(page, select) => {
                            self.state.open_page(&page, select);
                        }
                        menu::ActionClick::Workspace => {
                            self.state.page = None;
                            self.state.page_select = None;
                        }
                        menu::ActionClick::Run(line) => {
                            self.run(&line);
                        }
                        menu::ActionClick::Prefill(line) => {
                            self.ui.command.set_value(&line);
                            let _ = self.ui.command.take_focus();
                            outcome.status =
                                Some("Complete the command below and press Enter.".to_owned());
                        }
                    }
                }
            }
            Msg::OpenInBrowser => {
                if self.server.is_none() {
                    match html_server::HtmlServer::start() {
                        Ok(started) => self.server = Some(started),
                        Err(error) => outcome.status = Some(error),
                    }
                }
                if let Some(server) = &self.server {
                    let url = server.url_for(&self.state);
                    outcome.status = Some(match (self.open_url)(&url) {
                        Ok(()) => format!("Opened in your browser: {url}"),
                        Err(error) => format!("{error}. Open this address yourself: {url}"),
                    });
                }
            }
        }
        outcome
    }
}

/// What a message leads to besides a change of what is looked at.
#[derive(Default)]
struct Outcome {
    /// Data may have changed.
    redraw: bool,
    status: Option<String>,
}

/// The real widgets are driven as a user would drive them: a line is selected or a button
/// pressed, and its own callback sends the message. No window is shown.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::DATA;
    use fltk::{browser::HoldBrowser, widget::Widget};
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Hand {
        controller: Controller,
        receiver: app::Receiver<Msg>,
    }

    impl Hand {
        fn pump(&mut self) {
            while let Some(msg) = self.receiver.recv() {
                self.controller.handle(msg);
            }
        }

        fn click_line(&mut self, mut browser: HoldBrowser, text: &str) {
            let line = (1..=browser.size())
                .find(|line| {
                    browser
                        .text(*line)
                        .is_some_and(|content| content.contains(text))
                })
                .unwrap_or_else(|| panic!("no line with {text}"));
            browser.select(line);
            browser.do_callback();
            self.pump();
        }

        fn menu(&mut self, text: &str) {
            self.click_line(self.controller.ui.menu.clone(), text);
        }

        fn page_row(&mut self, table: usize, text: &str) {
            self.click_line(self.controller.shown.page.browsers[table].clone(), text);
        }

        fn press(&mut self, label_start: &str) {
            let window = self.controller.ui.window.clone();
            let mut widget = find(&window, label_start)
                .unwrap_or_else(|| panic!("no visible widget {label_start}"));
            widget.do_callback();
            self.pump();
        }

        fn type_command(&mut self, line: &str) {
            self.controller.ui.command.set_value(line);
            self.controller.ui.command.do_callback();
            self.pump();
        }

        fn title(&self) -> String {
            self.controller.ui.title.label()
        }

        fn status(&self) -> String {
            self.controller.ui.status.label()
        }
    }

    /// The first visible widget whose label starts with `label_start`.
    fn find<G: GroupExt>(group: &G, label_start: &str) -> Option<Widget> {
        (0..group.children())
            .filter_map(|index| group.child(index))
            .filter(|child| child.visible())
            .find_map(|child| {
                if child.label().starts_with(label_start) {
                    return Some(child);
                }
                child.as_group().and_then(|inner| find(&inner, label_start))
            })
    }

    #[test]
    #[cfg_attr(
        not(target_os = "windows"),
        ignore = "creates widgets; needs a display"
    )]
    fn clicking_and_typing_in_the_window_drive_the_application() {
        let path = std::env::temp_dir().join(format!(
            "open-eqms-desktop-hand-{}.journal",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let journal = Journal::at(path.clone());
        let mut demo = DemoApp::new();
        for line in DATA.lines() {
            let (text, ok) = run_line(&mut demo, &journal, line);
            assert!(ok, "{text}");
        }
        let journal_size = || std::fs::metadata(&path).map_or(0, |file| file.len());

        let _app = app::App::default();
        let (sender, receiver) = app::channel::<Msg>();
        let asked = Rc::new(RefCell::new(Vec::<String>::new()));
        let opened = Rc::new(RefCell::new(Vec::<String>::new()));
        let (asked_by_form, opened_by_button) = (asked.clone(), opened.clone());
        let mut hand = Hand {
            controller: Controller::new(
                sender,
                demo,
                journal,
                Box::new(move |form| {
                    asked_by_form.borrow_mut().push(form.label.clone());
                    Some("define-level Cell 4".to_owned())
                }),
                Box::new(move |url| {
                    opened_by_button.borrow_mut().push(url.to_owned());
                    Ok(())
                }),
            ),
            receiver,
        };
        assert_eq!(hand.title(), "Command center");

        // The menu opens an area and then a page of it.
        hand.menu("Quality");
        assert_eq!(hand.title(), "Control Plan");
        hand.menu("PFMEA");
        assert_eq!(hand.title(), "PFMEA");
        hand.menu("Production");
        assert!(hand.status().contains("no content in the demo yet"));
        assert_eq!(hand.title(), "PFMEA");

        // A row selects and inspects its record; "Centre on it" opens its workspace.
        hand.page_row(0, "q-0017");
        assert_eq!(hand.controller.state.page_select.as_deref(), Some("q-0017"));
        assert_eq!(
            hand.controller.ui.card_title.label(),
            "Cooling pump failure"
        );
        hand.press("Centre on it");
        assert_eq!(hand.controller.state.page, None);
        assert!(hand.title().starts_with("Cooling pump failure"));
        hand.press("Controls (");
        assert_eq!(hand.controller.state.layer.as_deref(), Some("controls"));
        hand.press("Quench step");
        assert!(hand.title().starts_with("Quench step"));

        // Back to the command center; an attention row opens the page that explains it.
        hand.menu("Workspace");
        assert_eq!(hand.title(), "Command center");
        hand.page_row(0, "q-0017");
        assert_eq!(hand.title(), "PFMEA");
        assert_eq!(hand.controller.state.page_select.as_deref(), Some("q-0017"));

        // A page button for a changing command only prepares it.
        let before = journal_size();
        hand.press("New cause");
        assert_eq!(hand.controller.ui.command.value(), "add-failure-cause ");
        assert!(hand.status().contains("Complete the command"));
        assert_eq!(journal_size(), before);

        // A typed command that is refused shows why and stays in the box to be corrected.
        // (The journal records it too: replay repeats every command that reached the app.)
        hand.type_command("add-action q-9999 X --type=design --responsible=E --due=2027-01-15");
        assert!(!hand.controller.ui.command.value().is_empty());
        let output = hand.controller.ui.output.buffer().unwrap().text();
        assert!(output.contains("q-9999"), "{output}");
        let before = journal_size();
        hand.type_command(
            "add-action q-0017 \"Second pump\" --type=design --responsible=E --due=2027-01-15",
        );
        assert_eq!(hand.controller.ui.command.value(), "");
        assert!(journal_size() > before);
        // The PFMEA line's Actions column: one of two actions done.
        assert!(hand.controller.shown.page.browsers[0]
            .text(2)
            .is_some_and(|line| line.ends_with("1/2")));

        // A form in the context panel asks, then runs what was confirmed.
        hand.menu("Workspace");
        let before = journal_size();
        hand.press("Define a structure level");
        assert_eq!(*asked.borrow(), vec!["Define a structure level"]);
        assert!(journal_size() > before);

        // In a past state nothing can be changed.
        hand.controller.ui.past.set_checked(true);
        hand.controller.ui.past.do_callback();
        hand.pump();
        assert!(hand.controller.state.at.is_some());
        assert!(hand.controller.ui.note.label().starts_with("Past state"));
        hand.press("Define a structure level");
        assert!(hand.status().contains("switch off \"Past state\""));
        assert_eq!(asked.borrow().len(), 1);
        hand.controller.ui.past.set_checked(false);
        hand.controller.ui.past.do_callback();
        hand.pump();
        assert_eq!(hand.controller.state.at, None);

        // Search, and the HTML view of what is shown.
        hand.controller.ui.search.set_value("q-0012");
        hand.controller.ui.search.do_callback();
        hand.pump();
        assert_eq!(hand.controller.ui.objects_heading.label(), "Search results");
        hand.press("Clear search");
        assert_eq!(hand.controller.ui.objects_heading.label(), "Objects");
        hand.press("Open in browser");
        assert!(opened.borrow()[0].starts_with("http://127.0.0.1:"));
        assert!(opened.borrow()[0].ends_with("/now/p/home/-"));
        assert!(hand.controller.serving());

        let _ = std::fs::remove_file(&path);
    }
}
