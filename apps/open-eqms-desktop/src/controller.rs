//! What the window does with a click or a typed line: it turns each message from a widget
//! into a change of what is looked at, or into an ordinary journaled command, and redraws.
//! The two things that block or leave the program, the form dialog and starting a browser,
//! are handed in, so tests can drive the real widgets without them.

use crate::form_dialog::{self, Answer};
use crate::friendliness;
use crate::{
    build_ui, html_server, menu, refresh, run_line, show_output, Msg, Shown, Ui, ViewState,
};
use fltk::{app, prelude::*};
use open_eqms_demo::journal::Journal;
use open_eqms_demo::scenario::DemoApp;
use open_eqms_demo::view_model::ActionForm;

/// Shows a form, with why it was refused before, and returns what the user confirmed.
pub type AskForm = Box<dyn FnMut(&ActionForm, Option<&str>) -> Option<Answer>>;
/// Asks the user for a container file to open (`false`) or to save to (`true`).
pub type ChooseFile = Box<dyn FnMut(bool) -> Option<std::path::PathBuf>>;
/// Asks for the friendliness level, given the current one; none when the dialog is closed.
pub type ChooseLevel = Box<dyn FnMut(u8) -> Option<u8>>;
/// Opens an address in the user's browser.
pub type OpenUrl = Box<dyn FnMut(&str) -> Result<(), String>>;

/// The file dialog of the system, for the Container menu.
fn choose_container_file(save: bool) -> Option<std::path::PathBuf> {
    use fltk::dialog::{FileDialogType, NativeFileChooser};
    let mut chooser = NativeFileChooser::new(if save {
        FileDialogType::BrowseSaveFile
    } else {
        FileDialogType::BrowseFile
    });
    chooser.set_title(if save {
        "Save container as"
    } else {
        "Open container"
    });
    chooser.set_filter(
        "Containers	*.{container,journal}
All files	*",
    );
    chooser.show();
    let path = chooser.filename();
    (!path.as_os_str().is_empty()).then_some(path)
}

/// Names the file of the HTML version of Open-EQMS (the mockup), when it is not beside the program.
pub const HTML_VERSION_VARIABLE: &str = "OPEN_EQMS_HTML";

/// Names the file of Open SHARK, when it is not beside the program.
pub const SHARK_VARIABLE: &str = "OPEN_EQMS_SHARK";

/// An HTML file of the user's (not part of this repository): the file the variable names, or
/// else `file` (also inside an `open-eqms-html` folder) found by looking in the working
/// directory, beside the program, and in the folders above both.
pub fn find_html_file(variable: &str, file: &str) -> Option<std::path::PathBuf> {
    let named = std::env::var_os(variable).map(std::path::PathBuf::from);
    let starts = [
        std::env::current_dir().ok(),
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf)),
    ];
    look_for_html_file(named, file, starts.into_iter().flatten())
}

fn look_for_html_file(
    named: Option<std::path::PathBuf>,
    file: &str,
    starts: impl Iterator<Item = std::path::PathBuf>,
) -> Option<std::path::PathBuf> {
    if let Some(path) = named {
        return path.is_file().then_some(path);
    }
    for start in starts {
        for folder in start.ancestors() {
            for candidate in [folder.join("open-eqms-html").join(file), folder.join(file)] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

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
    pub choose_file: ChooseFile,
    /// Where the interface level is kept between runs; none in tests.
    pub settings_file: Option<std::path::PathBuf>,
    pub choose_level: ChooseLevel,
}

impl Controller {
    /// Builds the window on the easy view; the full view behind it opens on the command
    /// center as in M1. The window is not shown.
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
                simple: true,
                level: friendliness::DEFAULT,
                ..ViewState::default()
            },
            shown: Shown::default(),
            journal,
            server: None,
            sender,
            ask,
            open_url,
            choose_file: Box::new(choose_container_file),
            settings_file: None,
            choose_level: Box::new(crate::settings_dialog::ask),
        };
        controller.redraw();
        controller
    }

    pub fn redraw(&mut self) {
        self.shown = refresh(&mut self.ui, self.sender, &mut self.demo, &self.state);
    }

    pub fn set_status(&mut self, text: &str) {
        self.ui.status.set_label(&crate::plain(text));
        self.ui.window.redraw();
    }

    /// Opens one of the user's HTML files in the browser; the text says what happened.
    fn open_html_file(&mut self, what: &str, variable: &str, file: &str) -> String {
        match find_html_file(variable, file) {
            Some(path) => {
                let shown = path.display().to_string();
                match (self.open_url)(&shown) {
                    Ok(()) => format!("Opened {what}: {shown}"),
                    Err(error) => format!("{error}. Open this file yourself: {shown}"),
                }
            }
            None => format!("{what} was not found. Set {variable} to the path of {file}."),
        }
    }

    /// Sets how friendly the window is, and with it which view is shown.
    pub fn set_level(&mut self, level: u8) {
        let level = friendliness::clamp(level);
        if level == self.state.level {
            return;
        }
        self.state.filter.clear();
        self.state.level = level;
        self.state.simple = friendliness::easy_view(level);
        if self.state.simple {
            self.state.at = None;
        }
    }

    /// Keeps the interface level for the next run, when there is a settings file.
    fn keep_interface_level(&mut self) {
        if let Some(path) = &self.settings_file {
            if let Err(error) = std::fs::write(path, friendliness::settings_text(self.state.level))
            {
                let text = format!("Could not keep the setting: {error}");
                self.set_status(&text);
            }
        }
    }

    /// Saves a copy of the container: the file that holds everything recorded so far.
    fn save_container(&mut self) -> String {
        let Some(target) = (self.choose_file)(true) else {
            return "Save cancelled.".to_owned();
        };
        let path = self.journal.path();
        let copied = if path.is_file() {
            std::fs::copy(path, &target).map(|_| ())
        } else {
            // Nothing recorded yet: the container is empty.
            std::fs::write(&target, "")
        };
        match copied {
            Ok(()) => format!("Saved the container to {}", target.display()),
            Err(error) => format!("Could not save the container: {error}"),
        }
    }

    /// Opens another container: the application is rebuilt from what that file recorded, and
    /// what is recorded from now on goes to it. Returns the text to show.
    fn open_container(&mut self) -> String {
        let Some(source) = (self.choose_file)(false) else {
            return "Open cancelled.".to_owned();
        };
        if !source.is_file() {
            return format!("{} is not a file.", source.display());
        }
        let journal = Journal::at(source.clone());
        let mut demo = DemoApp::new();
        if let Err(problem) = open_eqms_demo::session::replay_journal(&mut demo, &journal) {
            return format!("Could not open the container: {problem}");
        }
        self.demo = demo;
        self.journal = journal;
        self.state = ViewState {
            page: Some("home".to_owned()),
            simple: self.state.simple,
            level: self.state.level,
            ..ViewState::default()
        };
        format!("Opened the container {}", source.display())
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
        if self.state.level != before.level {
            self.keep_interface_level();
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

    fn selected_easy_row(&self) -> Option<String> {
        usize::try_from(self.ui.easy.table.value() - 1)
            .ok()
            .and_then(|index| self.shown.easy.rows.get(index).cloned().flatten())
    }

    /// Asks for a form until its command is accepted or the user closes it. A refused
    /// form comes back with what was typed and the reason. Returns the output of the
    /// command that was accepted.
    fn ask_and_run(&mut self, whole: &ActionForm) -> Option<String> {
        // At the friendliest level a form asks only what must be answered.
        let mut form = if friendliness::only_required_fields(self.state.level) {
            friendliness::required_only(whole).unwrap_or_else(|| whole.clone())
        } else {
            whole.clone()
        };
        let reduced = form != *whole;
        let mut refusal = None::<String>;
        loop {
            let mut answer = (self.ask)(&form, refusal.as_deref())?;
            if reduced {
                if let Some(line) = friendliness::line_with_defaults(whole, &answer.values) {
                    answer.line = line;
                }
            }
            let before = self.demo.history_last_position();
            let (text, ok) = run_line(&mut self.demo, &self.journal, &answer.line);
            show_output(&mut self.ui, &text);
            // The first line repeats the command.
            let result = text.lines().skip(1).collect::<Vec<_>>().join(" ");
            // Something was written even though saving it failed: do not offer it again.
            if ok || self.demo.history_last_position() != before {
                return Some(result);
            }
            form = form_dialog::with_values(&form, &answer.values);
            refusal = Some(result);
        }
    }

    /// A page button that does what an easy view button does opens the same form, for the
    /// selected row of the page, or its first one.
    fn page_form(&mut self, button: &str, outcome: &mut Outcome) {
        if self.state.at.is_some() {
            outcome.status = Some(
                "Changes are made to the current state: switch off \"Past state\" first."
                    .to_owned(),
            );
            return;
        }
        let select = self
            .state
            .page_select
            .clone()
            .or_else(|| self.shown.page.first.clone());
        let design = self
            .state
            .page
            .as_deref()
            .is_some_and(|page| page.starts_with("dfmea"));
        match self.demo.easy_form(select.as_deref(), button, design) {
            Ok(form) => {
                if let Some(result) = self.ask_and_run(&form) {
                    self.state.filter.clear();
                    outcome.redraw = true;
                    outcome.status = Some(format!("Saved. {result}"));
                }
            }
            Err(reason) => outcome.status = Some(reason),
        }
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
                    } else if self.ask_and_run(&form).is_some() {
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
                    Some(menu::MenuTarget::Shark) => {
                        outcome.status = Some(self.open_html_file(
                            "Open SHARK",
                            SHARK_VARIABLE,
                            "open_shark.html",
                        ));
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
                        menu::ActionClick::Form(button) => {
                            self.page_form(button, &mut outcome);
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
            Msg::Filter(text) => self.state.filter = text,
            Msg::OpenSettings => {
                if let Some(level) = (self.choose_level)(self.state.level) {
                    self.set_level(level);
                    outcome.status = Some(format!(
                        "Friendliness {}.",
                        friendliness::name(self.state.level)
                    ));
                }
            }
            // The old switch: between the easy view and a full one.
            Msg::ToggleView => {
                let level = if self.state.simple {
                    2
                } else {
                    friendliness::DEFAULT
                };
                self.set_level(level);
            }
            // The home page is a page: the full view shows it.
            Msg::Home => {
                if self.state.simple {
                    self.set_level(2);
                }
                self.state.open_page("home", None);
                outcome.redraw = true;
            }
            Msg::EasyRow(line) => {
                if let Some(id) = pick(&self.shown.easy.rows, line) {
                    self.state.easy_select = Some(id);
                } else {
                    // The header or empty space: keep the selection visible.
                    outcome.redraw = true;
                }
            }
            Msg::EasyArea(index) => {
                if index != self.state.easy_area {
                    self.state.easy_area = index;
                    self.state.easy_select = None;
                    self.state.filter.clear();
                }
            }
            Msg::Easy(index) => {
                if let Some(Some(form)) = self.shown.easy.forms.get(index).cloned() {
                    let before = self.shown.easy.rows.clone();
                    // Remember the line the button was pressed on.
                    self.state.easy_select = self.selected_easy_row();
                    // All lines, not only the ones the list is narrowed to.
                    let area = crate::easy_area_id(self.state.easy_area);
                    let before = match self.demo.easy_area_sheet(area, None) {
                        Ok(sheet) => sheet
                            .table
                            .rows
                            .into_iter()
                            .map(|row| Some(row.id))
                            .collect(),
                        Err(_) => before,
                    };
                    if let Some(result) = self.ask_and_run(&form) {
                        // So that what was just made is in sight.
                        self.state.filter.clear();
                        // A line that did not exist before is what was just made.
                        if let Ok(sheet) = self.demo.easy_area_sheet(area, None) {
                            if let Some(new) = sheet
                                .table
                                .rows
                                .iter()
                                .find(|row| !before.contains(&Some(row.id.clone())))
                            {
                                self.state.easy_select = Some(new.id.clone());
                            }
                        }
                        outcome.redraw = true;
                        outcome.status = Some(format!("Saved. {result}"));
                    }
                }
            }
            Msg::OpenContainer => {
                outcome.status = Some(self.open_container());
                outcome.redraw = true;
            }
            Msg::SaveContainer => outcome.status = Some(self.save_container()),
            Msg::OpenHtmlVersion => {
                outcome.status = Some(self.open_html_file(
                    "the EQMS browser",
                    HTML_VERSION_VARIABLE,
                    "open_eqms.html",
                ));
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
    fn the_html_version_is_found_by_name_or_by_looking_upwards() {
        let root = std::env::temp_dir().join(format!("open-eqms-html-find-{}", std::process::id()));
        let deep = root.join("apps").join("tool");
        let folder = root.join("open-eqms-html");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("open_eqms.html");
        let find = |named: Option<std::path::PathBuf>| {
            look_for_html_file(named, "open_eqms.html", [deep.clone()].into_iter())
        };
        // Nothing there yet.
        assert_eq!(find(None), None);
        std::fs::write(&file, "<html></html>").unwrap();
        // Found in the folder above, and a named file wins, but only if it exists.
        assert_eq!(find(None), Some(file.clone()));
        assert_eq!(find(Some(file.clone())), Some(file.clone()));
        assert_eq!(find(Some(root.join("missing.html"))), None);
        let _ = std::fs::remove_dir_all(&root);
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
                Box::new(move |form, _| {
                    asked_by_form.borrow_mut().push(form.label.clone());
                    // The user closes every other dialog without saving.
                    if form.label != "Define a structure level" {
                        return None;
                    }
                    Some(Answer {
                        line: "define-level Cell 4".to_owned(),
                        values: Vec::new(),
                    })
                }),
                Box::new(move |url| {
                    opened_by_button.borrow_mut().push(url.to_owned());
                    Ok(())
                }),
            ),
            receiver,
        };
        hand.press("Full view");
        assert_eq!(hand.title(), "Command center");

        // The menu opens an area and then a page of it.
        hand.menu("Quality");
        assert_eq!(hand.title(), "Control Plan");
        hand.menu("PFMEA");
        assert_eq!(hand.title(), "PFMEA");
        hand.menu("Documents");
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

        // A page button opens the same form as the easy view, for the selected line.
        let before = journal_size();
        hand.press("Add cause");
        assert_eq!(
            asked.borrow().last().map(String::as_str),
            Some("Another cause of: Temperature too high")
        );
        assert_eq!(journal_size(), before);

        // The same lines as a tree; "Find" narrows what is listed and says so.
        hand.press("Structure tree");
        assert_eq!(hand.title(), "PFMEA: structure tree");
        let lines = hand.controller.shown.page.browsers[0].size();
        hand.controller.ui.page_find_input.set_value("no such word");
        hand.controller.ui.page_find_input.do_callback();
        hand.pump();
        assert!(hand.controller.shown.page.browsers[0].size() < lines);
        hand.press("Table");
        assert_eq!(hand.controller.state.filter, "no such word");
        hand.menu("Workspace");
        assert_eq!(hand.controller.state.filter, "");
        hand.page_row(0, "q-0017");
        assert_eq!(hand.title(), "PFMEA");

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
        assert_eq!(
            asked.borrow().last().map(String::as_str),
            Some("Define a structure level")
        );
        assert!(journal_size() > before);

        // In a past state nothing can be changed.
        hand.controller.ui.past.set_checked(true);
        hand.controller.ui.past.do_callback();
        hand.pump();
        assert!(hand.controller.state.at.is_some());
        assert!(hand.controller.ui.note.label().starts_with("Past state"));
        hand.press("Define a structure level");
        assert!(hand.status().contains("switch off \"Past state\""));
        assert_eq!(asked.borrow().len(), 2);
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
        sender.send(Msg::OpenInBrowser);
        hand.pump();
        assert!(opened.borrow()[0].starts_with("http://127.0.0.1:"));
        assert!(opened.borrow()[0].ends_with("/now/p/home/-"));
        assert!(hand.controller.serving());

        // The Container menu: a copy of the file that holds everything recorded, and opening
        // it; what is recorded from then on goes to the copy, not to the first file.
        let copy = std::env::temp_dir().join(format!(
            "open-eqms-desktop-container-{}.journal",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&copy);
        let target = copy.clone();
        hand.controller.choose_file = Box::new(move |_| Some(target.clone()));
        sender.send(Msg::SaveContainer);
        hand.pump();
        assert!(hand.status().starts_with("Saved the container to"));
        assert_eq!(std::fs::read(&copy).unwrap(), std::fs::read(&path).unwrap());
        sender.send(Msg::OpenContainer);
        hand.pump();
        assert!(hand.status().starts_with("Opened the container"));
        let (first, second) = (journal_size(), std::fs::metadata(&copy).unwrap().len());
        let ran = hand.controller.run("define-level Press 2");
        assert!(
            ran,
            "{}",
            hand.controller.ui.output.buffer().unwrap().text()
        );
        assert_eq!(journal_size(), first);
        assert!(std::fs::metadata(&copy).unwrap().len() > second);
        hand.controller.choose_file = Box::new(|_| None);
        sender.send(Msg::OpenContainer);
        hand.pump();
        assert_eq!(hand.status(), "Open cancelled.");
        let _ = std::fs::remove_file(&copy);

        let _ = std::fs::remove_file(&path);
        // One test function: FLTK widgets belong to one thread.
        easy_view_from_nothing_to_detection(sender);
    }

    /// The easy view, from an empty application: item, risk, prevention, detection. The
    /// dialog is stood in for by what a user would type into its fields.
    fn easy_view_from_nothing_to_detection(sender: app::Sender<Msg>) {
        let path = std::env::temp_dir().join(format!(
            "open-eqms-desktop-easy-{}.journal",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let typed = Rc::new(RefCell::new(Vec::<Vec<&str>>::new()));
        let refusals = Rc::new(RefCell::new(Vec::<String>::new()));
        let (answers, refused) = (typed.clone(), refusals.clone());
        let ask: AskForm = Box::new(move |form, refusal| {
            if let Some(refusal) = refusal {
                refused.borrow_mut().push(refusal.to_owned());
            }
            // With nothing left to type the user closes the dialog.
            if answers.borrow().is_empty() {
                return None;
            }
            let values = answers
                .borrow_mut()
                .remove(0)
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            let line = form.command_line(&values).expect("a complete form");
            Some(Answer { line, values })
        });
        let (_, receiver) = app::channel::<Msg>();
        let mut hand = Hand {
            controller: Controller::new(
                sender,
                DemoApp::new(),
                Journal::at(path.clone()),
                ask,
                Box::new(|_| Ok(())),
            ),
            receiver,
        };
        let active = |hand: &Hand, label: &str| {
            find(&hand.controller.ui.window, label)
                .unwrap_or_else(|| panic!("no button {label}"))
                .active()
        };
        assert!(hand.controller.state.simple);
        assert!(active(&hand, "New item") && !active(&hand, "Prevention"));
        assert!(find(&hand.controller.ui.window, "Command:").is_none());

        typed
            .borrow_mut()
            .push(vec!["Press", "Porosity", "", "critical", "boolean", ""]);
        hand.press("New item");
        assert!(hand.status().starts_with("Saved."), "{}", hand.status());
        assert!(active(&hand, "New risk") && !active(&hand, "Detection"));

        typed.borrow_mut().push(vec![
            "Voids",
            "Cold mould",
            "process",
            "Leak",
            "8",
            "6",
            "8",
            "",
        ]);
        hand.press("New risk");
        let selected = hand.controller.state.easy_select.clone().unwrap();
        assert!(active(&hand, "Prevention") && active(&hand, "Detection"));

        typed.borrow_mut().push(vec!["Temperature controller", "3"]);
        hand.press("Prevention");
        assert_eq!(hand.controller.state.easy_select, Some(selected.clone()));

        // A refused form comes back with the reason; the second attempt is accepted.
        typed.borrow_mut().push(vec![
            "X-ray",
            "check_sheet",
            "none",
            "each shift",
            "quarantine",
            "4",
            "",
        ]);
        typed.borrow_mut().push(vec![
            "X-ray",
            "check_sheet",
            "5",
            "each shift",
            "quarantine",
            "4",
            "",
        ]);
        hand.press("Detection");
        assert_eq!(refusals.borrow().len(), 1);
        assert!(refusals.borrow()[0].contains("--sample"), "{refusals:?}");
        assert!(hand.status().starts_with("Saved."), "{}", hand.status());
        assert!(active(&hand, "Existing check"));
        let line = hand.controller.ui.easy.table.text(2).unwrap();
        assert!(line.contains("Temperature controller") && line.contains("X-ray"));
        assert!(line.contains("issue instruction"), "{line}");

        // "Find" narrows the easy view too: no line, nothing to act on but a new item.
        hand.controller.ui.easy.find.set_value("nothing like this");
        hand.controller.ui.easy.find.do_callback();
        hand.pump();
        assert!(active(&hand, "New item") && !active(&hand, "Prevention"));
        hand.controller.ui.easy.find.set_value("x-ray");
        hand.controller.ui.easy.find.do_callback();
        hand.pump();
        assert!(active(&hand, "Prevention"));

        // The instruction is written from what was recorded; its form asks for nothing.
        typed.borrow_mut().push(vec![]);
        hand.press("Instruction");
        assert!(hand.status().starts_with("Saved."), "{}", hand.status());
        let line = hand.controller.ui.easy.table.text(2).unwrap();
        assert!(line.contains("record training"), "{line}");
        // Saving shows everything again.
        assert_eq!(hand.controller.state.filter, "");
        typed.borrow_mut().push(vec!["Ana", "2026-12-07", ""]);
        hand.press("Training");
        assert!(hand.status().starts_with("Saved."), "{}", hand.status());
        let line = hand.controller.ui.easy.table.text(2).unwrap();
        assert!(line.contains("complete"), "{line}");

        // Closing a dialog changes nothing.
        let before = hand.controller.demo.history_last_position();
        hand.press("Control");
        assert_eq!(hand.controller.demo.history_last_position(), before);

        // A mistyped cause is corrected on the same line.
        typed.borrow_mut().push(vec![
            "Press",
            "Voids",
            "Leak",
            "Mould too cold",
            "Temperature controller",
            "X-ray",
            "each shift",
            "quarantine",
        ]);
        hand.press("Correct text");
        assert!(hand.status().starts_with("Saved."), "{}", hand.status());
        let line = hand.controller.ui.easy.table.text(2).unwrap();
        assert!(line.contains("Mould too cold"), "{line}");

        // The other areas of the easy view: one picture button each, the same kind of list
        // and tasks. A machine and an order are set up as a user would in the shell.
        for line in [
            r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
            r#"add-production-order "Housing run" --product=Housing --quantity=500 --due=2026-12-20 --machine=asset-0001"#,
        ] {
            assert!(hand.controller.run(line));
        }
        sender.send(Msg::EasyArea(2));
        hand.pump();
        assert_eq!(hand.controller.state.easy_area, 2);
        assert!(active(&hand, "Report production") && active(&hand, "New order"));
        assert!(hand
            .controller
            .ui
            .easy
            .table
            .text(2)
            .unwrap()
            .contains("Housing run"));
        typed.borrow_mut().push(vec!["120"]);
        hand.press("Report production");
        assert!(hand.status().starts_with("Saved."), "{}", hand.status());
        assert!(hand
            .controller
            .ui
            .easy
            .table
            .text(2)
            .unwrap()
            .contains("120"));
        // The KPIs are listed too; their one task needs a line, and the area is left clean.
        sender.send(Msg::EasyArea(4));
        hand.pump();
        assert!(active(&hand, "Set target"));
        sender.send(Msg::EasyArea(0));
        hand.pump();

        // What was done is in the journal and can be replayed.
        let mut replayed = DemoApp::new();
        open_eqms_demo::session::replay_journal(&mut replayed, &Journal::at(path.clone())).unwrap();
        assert!(
            replayed.worksheet(Some(&selected)).unwrap().table.rows[0]
                .cells
                .len()
                > 1
        );

        hand.press("Full view");
        assert!(!hand.controller.state.simple);
        hand.press("Simple view");
        assert!(hand.controller.state.simple);

        // Settings: the level of friendliness decides what the window shows, and is kept in
        // the settings file. The dialog is stood in for by the level a user would pick.
        let settings = std::env::temp_dir().join(format!(
            "open-eqms-desktop-settings-{}.txt",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&settings);
        hand.controller.settings_file = Some(settings.clone());
        let kept = || friendliness::from_settings(&std::fs::read_to_string(&settings).unwrap());
        let shown = |hand: &Hand, label: &str| {
            find(&hand.controller.ui.window, label).is_some_and(|widget| widget.visible())
        };
        assert_eq!(hand.controller.state.level, friendliness::DEFAULT);
        for (level, easy, command, timeline) in [
            (2, false, true, true),
            (3, false, false, true),
            (1, false, true, true),
            (5, true, false, false),
        ] {
            hand.controller.choose_level = Box::new(move |_| Some(level));
            sender.send(Msg::OpenSettings);
            hand.pump();
            assert_eq!(hand.controller.state.level, level);
            assert_eq!(hand.controller.state.simple, easy);
            assert_eq!(kept(), Some(level));
            assert_eq!(shown(&hand, "Command:"), command, "level {level}");
            assert_eq!(hand.controller.ui.timeline.visible(), timeline);
            assert!(hand.status().starts_with("Friendliness"));
        }
        // Closing the dialog changes nothing; the old button still switches the view.
        hand.controller.choose_level = Box::new(|_| None);
        sender.send(Msg::OpenSettings);
        hand.pump();
        assert_eq!(hand.controller.state.level, 5);
        hand.press("Full view");
        assert_eq!(hand.controller.state.level, 2);
        hand.press("Simple view");
        assert_eq!(hand.controller.state.level, friendliness::DEFAULT);
        let _ = std::fs::remove_file(&settings);
        let _ = std::fs::remove_file(&path);
    }
}
