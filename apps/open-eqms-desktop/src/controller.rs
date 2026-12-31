//! What the window does with a click or a typed line: it turns each message from a widget
//! into a change of what is looked at, or into an ordinary journaled command, and redraws.
//! The two things that block or leave the program, the form dialog and starting a browser,
//! are handed in, so tests can drive the real widgets without them.

use crate::calendar_dialog::today_text;
use crate::connections_dialog::Action;
use crate::form_dialog::{self, Answer};
use crate::friendliness;
use crate::html_server::Asked;
use crate::measure_dialog;
use crate::study_dialog;
use crate::{
    build_ui, html_server, menu, refresh, run_line, show_output, Msg, Shown, Ui, ViewState,
};
use fltk::{app, prelude::*};
use open_eqms_demo::connections;
use open_eqms_demo::gage_session::GageSession;
use open_eqms_demo::journal::Journal;
use open_eqms_demo::scenario::{recipient_form, DemoApp};
use open_eqms_demo::view_model::ActionForm;
use open_eqms_demo::view_model::{starts_a_study, FormArg, MeasureSheet, Tone, MEASURE_VERB};

/// Shows a form, with why it was refused before, and returns what the user confirmed.
pub type AskForm = Box<dyn FnMut(&ActionForm, Option<&str>) -> Option<Answer>>;
/// Shows the measuring window on a sheet and a day, until it is closed.
pub type Measure = Box<dyn FnMut(&MeasureSheet, &str, &mut measure_dialog::Record)>;
/// Shows the window of a measured gage study, until it is closed.
pub type StudyWindow = Box<dyn FnMut(GageSession, &mut study_dialog::Save)>;
/// What a file dialog is opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// A container to open.
    Open,
    /// Where to save the container.
    Save,
    /// A file for the import command named (`import-documents`, ...).
    Import(&'static str),
    /// A folder for an import command.
    Folder,
}

/// Asks the user for a file or a folder.
pub type ChooseFile = Box<dyn FnMut(Pick) -> Option<std::path::PathBuf>>;
/// Asks for the friendliness level, given the current one and the file the records are kept
/// in, to show it; none when the dialog is closed.
pub type ChooseLevel =
    Box<dyn FnMut(friendliness::Settings, &str) -> Option<friendliness::Settings>>;
/// Shows the Connections window with what is kept and a line about what happened.
pub type EditConnections =
    Box<dyn FnMut(&connections::Connections, &str) -> crate::connections_dialog::Answer>;
/// Asks which sections a report for the management is to have.
pub type ChooseSections =
    Box<dyn FnMut(&'static [(&'static str, &'static str)]) -> crate::report_dialog::Answer>;
/// Opens an address in the user's browser.
pub type OpenUrl = Box<dyn FnMut(&str) -> Result<(), String>>;

/// The file dialog of the system, for the Container menu.
fn choose_container_file(pick: Pick) -> Option<std::path::PathBuf> {
    use fltk::dialog::{FileDialogType, NativeFileChooser};
    let mut chooser = NativeFileChooser::new(match pick {
        Pick::Save => FileDialogType::BrowseSaveFile,
        Pick::Folder => FileDialogType::BrowseDir,
        Pick::Open | Pick::Import(_) => FileDialogType::BrowseFile,
    });
    chooser.set_title(match pick {
        Pick::Save => "Save container as",
        Pick::Open => "Open container",
        Pick::Import(_) => "Import a file",
        Pick::Folder => "Import a folder",
    });
    // The files the import reads are offered first.
    let filter = match pick {
        Pick::Folder => None,
        Pick::Import("import-emails") => Some("E-mail\t*.{eml,msg,mbox}"),
        Pick::Import("import-documents") => {
            Some("Documents\t*.{docx,docm,doc,xlsx,xlsm,xls,pptx,pptm,ppt,pps,odt,ods,odp,pdf,txt,md,csv,html,htm}")
        }
        Pick::Import(
            "import-customers" | "import-meetings" | "import-events" | "import-tolerances",
        ) => Some("Lists\t*.{csv,xlsx,xlsm,xls,ods,docx,doc,odt}"),
        Pick::Import("import-ppap") => Some("PPAP backup\t*.json"),
        Pick::Import("import-aqdef") => Some("Q-DAS measurements\t*.dfq"),
        Pick::Open | Pick::Save | Pick::Import(_) => Some("Containers\t*.{container,journal}"),
    };
    if let Some(filter) = filter {
        chooser.set_filter(&format!("{filter}\nAll files\t*"));
    }
    chooser.show();
    let path = chooser.filename();
    (!path.as_os_str().is_empty()).then_some(path)
}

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
            for candidate in [
                folder.join("open-eqms-html").join(file),
                folder.join("open_fmea").join(file),
                folder.join(file),
            ] {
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
    /// The measuring window.
    pub measure: Measure,
    /// The window of a measured gage study.
    pub study: StudyWindow,
    /// Where the connections are kept; none in tests that do not set it.
    pub connections_file: Option<std::path::PathBuf>,
    /// Shows the Connections window.
    pub edit_connections: EditConnections,
    pub choose_sections: ChooseSections,
    /// A fetch that runs beside the window.
    fetching: Option<std::sync::mpsc::Receiver<connections::Round>>,
    /// The sign-in that was started and is not finished.
    signing_in: Option<connections::DeviceCode>,
    /// Minutes since the connections were last looked at.
    since_fetch: u32,
    /// The pages shown, newest last, and where in them the window stands (Back and Forward).
    trail: Vec<(Option<String>, Option<String>)>,
    trail_at: usize,
    /// The window a cartoon was made bigger in, kept so it is not dropped while it is shown.
    cartoon_window: Option<fltk::window::Window>,
    /// The panel of the browser pages, made once for each cartoon.
    browser_panel: Option<(usize, Option<String>)>,
    /// The level the window had before the terminal view, to go back to.
    level_before_terminal: u8,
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
                cartoons: true,
                // A different cartoon at each start.
                cartoon: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |time| time.subsec_nanos() as usize),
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
            measure: Box::new(measure_dialog::run),
            study: Box::new(study_dialog::run),
            connections_file: None,
            edit_connections: Box::new(crate::connections_dialog::ask),
            choose_sections: Box::new(crate::report_dialog::ask),
            fetching: None,
            signing_in: None,
            // The first minute looks at once, when a time is set.
            since_fetch: u32::MAX,
            cartoon_window: None,
            browser_panel: None,
            level_before_terminal: friendliness::DEFAULT,
            trail: vec![(Some("home".to_owned()), None)],
            trail_at: 0,
        };
        controller.redraw();
        controller
    }

    pub fn redraw(&mut self) {
        self.shown = refresh(&mut self.ui, self.sender, &mut self.demo, &self.state);
        // `end()` of a group that was reopened makes its parent the current group; leaving it
        // so would pull every window created later (the dialogs) into the main window.
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
    }

    pub fn set_status(&mut self, text: &str) {
        self.ui.status.set_label(&crate::plain(text));
        self.ui.window.redraw();
    }

    /// Makes the local address an AI (Claude, ChatGPT, Ollama on this computer) leads the project
    /// through: starts the local server when it is not running, puts what to tell the AI on the
    /// clipboard and in a file next to the journal, and says so.
    fn connect_ai(&mut self) -> String {
        if self.server.is_none() {
            match html_server::HtmlServer::start() {
                Ok(started) => self.server = Some(started),
                Err(error) => return error,
            }
        }
        let Some(server) = &self.server else {
            return "The local server is not running.".to_owned();
        };
        let prompt = server.ai_prompt();
        fltk::app::copy(&prompt);
        let file = self
            .journal
            .path()
            .parent()
            .map_or_else(
                || std::path::PathBuf::from("."),
                std::path::Path::to_path_buf,
            )
            .join("open-eqms-ai-connection.txt");
        match std::fs::write(&file, &prompt) {
            Ok(()) => format!(
                "An AI can lead the project at {} (copied to the clipboard; also in {}). The address works until the application is closed.",
                server.ai_url(),
                file.display()
            ),
            Err(error) => format!(
                "An AI can lead the project at {} (copied to the clipboard); the file {} could not be written: {error}",
                server.ai_url(),
                file.display()
            ),
        }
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

    /// Opens one of the owner's tools (an HTML file) in the browser.
    fn open_tool(&mut self, index: usize) -> String {
        let Some(tool) = menu::TOOLS.get(index) else {
            return "That tool is not known.".to_owned();
        };
        self.open_html_file(tool.name, tool.variable, tool.file)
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
            let settings = friendliness::Settings {
                level: self.state.level,
                cartoons: self.state.cartoons,
            };
            if let Err(error) = std::fs::write(path, friendliness::settings_text(settings)) {
                let text = format!("Could not keep the setting: {error}");
                self.set_status(&text);
            }
        }
    }

    /// Saves a copy of the container: the file that holds everything recorded so far.
    fn save_container(&mut self) -> String {
        let Some(target) = (self.choose_file)(Pick::Save) else {
            return "Save cancelled.".to_owned();
        };
        let path = self.journal.path();
        let copied = if path.is_file() {
            std::fs::copy(path, &target).and_then(|_| {
                open_eqms_demo::kept::copy(path, &target).map_err(std::io::Error::other)
            })
        } else {
            // Nothing recorded yet: the container is empty.
            std::fs::write(&target, "")
        };
        match copied {
            Ok(()) => format!("Saved the container to {}", target.display()),
            Err(error) => format!("Could not save the container: {error}"),
        }
    }

    /// Writes everything as the JSON of the shared container, the file Open FMEA and Open PPAP
    /// read too; the text says what happened.
    /// Who something is to be sent to, asked before it is made (ADR-0016); `None` when the
    /// dialog is closed.
    fn ask_recipient(&mut self, what: &str) -> Option<String> {
        let form = recipient_form(what, "export", &[], "owner");
        (self.ask)(&form, None)?.values.into_iter().next()
    }

    fn export_container(&mut self) -> String {
        let Some(to) = self.ask_recipient("Export the shared container") else {
            return "Export cancelled.".to_owned();
        };
        let Some(target) = (self.choose_file)(Pick::Save) else {
            return "Export cancelled.".to_owned();
        };
        match self.demo.sending_to(&to, |demo| demo.export_container()) {
            Ok((json, count)) => match std::fs::write(&target, json) {
                Ok(()) => format!(
                    "Exported {count} objects to the shared container {}",
                    target.display()
                ),
                Err(error) => format!("Could not write the shared container: {error}"),
            },
            Err(error) => format!("Could not export the shared container: {error}"),
        }
    }

    /// Writes every page and the container as one HTML file; the text says what happened.
    fn export_html(&mut self) -> String {
        let Some(to) = self.ask_recipient("Everything as one HTML file") else {
            return "Export cancelled.".to_owned();
        };
        let Some(target) = (self.choose_file)(Pick::Save) else {
            return "Export cancelled.".to_owned();
        };
        match self.demo.sending_to(&to, |demo| demo.export_html()) {
            Ok((html, count)) => match std::fs::write(&target, html) {
                Ok(()) => format!(
                    "Wrote all pages and the container ({count} objects) to {}",
                    target.display()
                ),
                Err(error) => format!("Could not write the HTML file: {error}"),
            },
            Err(error) => format!("Could not make the HTML file: {error}"),
        }
    }

    /// Makes a report as a PDF in the folder `reports` beside the container and opens it: of
    /// the page shown, of the record picked, or the latest minutes of the claims team.
    /// Asks for the sections, then makes what was asked for.
    fn choose_report(&mut self) -> String {
        match (self.choose_sections)(open_eqms_demo::scenario::DemoApp::report_sections()) {
            Some((kind, sections)) => self.make_report_of(kind, &sections),
            None => "No report was made.".to_owned(),
        }
    }

    /// A "report" form: asked of what, then made like the reports of the menu. `None` when
    /// the user closed it.
    fn report_from_form(&mut self, form: &ActionForm) -> Option<String> {
        let answer = (self.ask)(form, None)?;
        let words = open_eqms_demo::cli::split_command_line(&answer.line).unwrap_or_default();
        Some(match words.as_slice() {
            [_, kind, of, recipient] => {
                let to = recipient.strip_prefix("--for=").unwrap_or_default();
                self.write_report(kind, of, None, to)
            }
            _ => "No report was made.".to_owned(),
        })
    }

    fn make_report(&mut self, kind: &str) -> String {
        self.make_report_of(kind, "all")
    }

    fn make_report_of(&mut self, kind: &str, sections: &str) -> String {
        let (arg, select) = match kind {
            "page" => {
                let page = if self.state.simple {
                    // The easy view's list of risks is the process FMEA page.
                    match crate::easy_area_id(self.state.easy_area) {
                        "risks" => "pfmea",
                        other => other,
                    }
                    .to_owned()
                } else {
                    self.state.page.clone().unwrap_or_else(|| "home".to_owned())
                };
                // The line picked in the easy view is a record of its own list, not of the page.
                let select = if self.state.simple {
                    None
                } else {
                    self.state.page_select.clone()
                };
                (page, select)
            }
            "record" => {
                let picked = if self.state.simple {
                    self.state.easy_select.clone()
                } else {
                    self.state
                        .page_select
                        .clone()
                        .or(self.state.inspect.clone())
                };
                match picked {
                    Some(id) => (id, None),
                    None => {
                        return "Pick a record first: a claim, a notice or a decision.".to_owned()
                    }
                }
            }
            "management" | "slides" => (sections.to_owned(), None),
            _ => match self.demo.latest_decision_date() {
                Some(date) => (date, None),
                None => return "No decision of the claims team is recorded yet.".to_owned(),
            },
        };
        match self.ask_recipient("Report as PDF") {
            Some(to) => self.write_report(kind, &arg, select.as_deref(), &to),
            None => "No report was made.".to_owned(),
        }
    }

    /// Makes the report, writes it into the folder `reports` and opens it.
    fn write_report(&mut self, kind: &str, arg: &str, select: Option<&str>, to: &str) -> String {
        let made = self
            .demo
            .sending_to(to, |demo| demo.report(kind, arg, select));
        let (name, bytes) = match made {
            Ok(report) => report,
            Err(error) => return format!("No report was made: {error}"),
        };
        let folder = self
            .journal
            .path()
            .parent()
            .map(std::path::Path::to_path_buf)
            .unwrap_or_default()
            .join("reports");
        let target = folder.join(&name);
        if let Err(error) =
            std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&target, &bytes))
        {
            return format!("Could not write the report {}: {error}", target.display());
        }
        let shown = target.display().to_string();
        match (self.open_url)(&shown) {
            Ok(()) => format!("Made the report {shown}"),
            Err(error) => format!("Made the report {shown} ({error})"),
        }
    }

    /// The Connections window, until it is closed or a fetch is started.
    fn show_connections(&mut self) -> String {
        let Some(file) = self.connections_file.clone() else {
            return "Connections are not available here.".to_owned();
        };
        let mut status = String::new();
        loop {
            let kept = connections::Connections::load(&file);
            let Some((entered, action)) = (self.edit_connections)(&kept, &status) else {
                return "Connections closed.".to_owned();
            };
            let mut updated = match kept.with(&entered) {
                Ok(updated) => updated,
                Err(problem) => {
                    status = problem;
                    continue;
                }
            };
            if action == Action::Forget {
                updated.forget_secrets();
            }
            if let Err(problem) = updated.save(&file) {
                status = problem;
                continue;
            }
            match action {
                Action::Save => return "Connections saved.".to_owned(),
                Action::Fetch => return self.start_fetch(),
                Action::Forget => status = "Passwords and sign-ins forgotten.".to_owned(),
                Action::SignIn => {
                    let mut curl = connections::SystemCurl;
                    match connections::sign_in_start(&updated.microsoft, &mut curl) {
                        Ok(code) => {
                            status = format!(
                                "Open {} and type the code {}. Then press \"I have signed in\".",
                                code.page, code.user_code
                            );
                            if let Err(problem) = (self.open_url)(&code.page) {
                                status = format!("{status} ({problem})");
                            }
                            self.signing_in = Some(code);
                        }
                        Err(problem) => status = problem,
                    }
                }
                Action::FinishSignIn => {
                    let Some(code) = self.signing_in.clone() else {
                        status = "Press \"Sign in...\" first.".to_owned();
                        continue;
                    };
                    let mut curl = connections::SystemCurl;
                    match connections::sign_in_finish(&mut updated.microsoft, &code, &mut curl) {
                        Ok(()) => {
                            self.signing_in = None;
                            status = updated
                                .save(&file)
                                .map_or_else(|problem| problem, |()| "Signed in.".to_owned());
                        }
                        Err(problem) => status = problem,
                    }
                }
            }
        }
    }

    /// Starts a look at the connections beside the window; `Msg::Fetched` says it is done.
    fn start_fetch(&mut self) -> String {
        let Some(file) = self.connections_file.clone() else {
            return "Connections are not available here.".to_owned();
        };
        if self.fetching.is_some() {
            return "A fetch is already running.".to_owned();
        }
        let kept = connections::Connections::load(&file);
        if !kept.any() {
            return "Nothing to fetch from yet: set up a connection first.".to_owned();
        }
        self.since_fetch = 0;
        let (done, received) = std::sync::mpsc::channel();
        let sender = self.sender;
        std::thread::spawn(move || {
            let round = connections::fetch_all(
                &kept,
                &mut connections::SystemCurl,
                &connections::work_folder(),
            );
            if done.send(round).is_ok() {
                sender.send(Msg::Fetched);
                app::awake();
            }
        });
        self.fetching = Some(received);
        "Fetching from your connections...".to_owned()
    }

    /// Takes in what the fetch brought, if it is done.
    fn take_fetched(&mut self) -> Option<String> {
        let round = self.fetching.as_ref()?.try_recv().ok()?;
        self.fetching = None;
        let file = self.connections_file.clone()?;
        let (said, _) = connections::take_in(&mut self.demo, &self.journal, &file, round);
        show_output(&mut self.ui, &said);
        Some(said.lines().collect::<Vec<_>>().join("; "))
    }

    /// Once a minute: fetches when the time the person set has passed.
    fn minute_passed(&mut self) -> Option<String> {
        let file = self.connections_file.as_ref()?;
        let kept = connections::Connections::load(file);
        self.since_fetch = self.since_fetch.saturating_add(1);
        (kept.every > 0 && self.since_fetch >= kept.every && kept.any()).then(|| self.start_fetch())
    }

    /// Takes a file in with an import command (`import-container`, `import-fmea`, `import-ppap`):
    /// each record becomes a recorded command, so the journal holds the result. The text says
    /// what was taken in; the output of the command is shown in the output area.
    fn import_file(&mut self, command: &'static str, what: &str) -> String {
        let Some(source) = (self.choose_file)(Pick::Import(command)) else {
            return "Import cancelled.".to_owned();
        };
        if !source.is_file() {
            return format!("{} is not a file.", source.display());
        }
        self.import_path(command, what, &source)
    }

    /// Takes in what is under a folder with an import command that reads folders.
    fn import_folder(&mut self, command: &str, what: &str) -> String {
        let Some(source) = (self.choose_file)(Pick::Folder) else {
            return "Import cancelled.".to_owned();
        };
        if !source.is_dir() {
            return format!("{} is not a folder.", source.display());
        }
        self.import_path(command, what, &source)
    }

    fn import_path(&mut self, command: &str, what: &str, source: &std::path::Path) -> String {
        let ok = self.run(&format!("{command} \"{}\"", source.display()));
        if ok {
            format!("Imported the {what} {}", source.display())
        } else {
            format!("The {what} was not taken in; see the output.")
        }
    }

    /// Opens another container: the application is rebuilt from what that file recorded, and
    /// what is recorded from now on goes to it. Returns the text to show.
    fn open_container(&mut self) -> String {
        let Some(source) = (self.choose_file)(Pick::Open) else {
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
        let told = open_eqms_demo::kept::open(&mut demo, &journal);
        self.demo = demo;
        self.journal = journal;
        self.state = ViewState {
            page: Some("home".to_owned()),
            simple: self.state.simple,
            level: self.state.level,
            cartoon: self.state.cartoon,
            cartoons: self.state.cartoons,
            menu_hidden: self.state.menu_hidden,
            context_hidden: self.state.context_hidden,
            context_wide: self.state.context_wide,
            ..ViewState::default()
        };
        let mut text = format!("Opened the container {}", source.display());
        for line in told {
            text.push('\n');
            text.push_str(&line);
        }
        text
    }

    /// Whether the HTML view is being served, so the event loop must wake up to answer it.
    pub fn serving(&self) -> bool {
        self.server.is_some()
    }

    pub fn poll_server(&mut self) {
        if let Some(server) = self.server.as_mut() {
            let cartoon = self.state.cartoon;
            server.panel = if !self.state.cartoons {
                None
            } else {
                match &self.browser_panel {
                    Some((made, panel)) if *made == cartoon => panel.clone(),
                    _ => {
                        let panel = crate::cartoon_panel::html(
                            open_eqms_demo::cartoons::cartoon_for(cartoon),
                        );
                        self.browser_panel = Some((cartoon, panel.clone()));
                        panel
                    }
                }
            };
            server.settings = friendliness::Settings {
                level: self.state.level,
                cartoons: self.state.cartoons,
            };
        }
        let before = (self.demo.history_last_position(), self.demo.ai_lead());
        let Some(server) = self.server.as_mut() else {
            return;
        };
        server.connections_file.clone_from(&self.connections_file);
        server.poll(&mut self.demo, &self.journal);
        if let Some(asked) = server.asked.take() {
            if let Some(said) = self.do_asked(asked) {
                if let Some(server) = self.server.as_mut() {
                    server.notice = Some((said, true));
                }
            }
        }
        // What was done in the browser shows in the window, too.
        if before != (self.demo.history_last_position(), self.demo.ai_lead()) {
            self.redraw();
        }
    }

    /// Does what a browser asked for, as the window's own control does; what it said.
    fn do_asked(&mut self, asked: Asked) -> Option<String> {
        match asked {
            Asked::Settings(chosen) => {
                self.set_level(chosen.level);
                self.state.cartoons = chosen.cartoons;
                self.keep_interface_level();
                self.redraw();
                None
            }
            Asked::Fetch => Some(self.start_fetch()),
            Asked::NextCartoon => self.handle(Msg::NextCartoon),
            Asked::AiLead(on) => self.handle(Msg::AiLead(on)),
            Asked::Tool(index) => self.handle(Msg::OpenTool(index)),
        }
    }

    /// Handles one message and shows the result at once; what it said.
    pub fn handle(&mut self, msg: Msg) -> Option<String> {
        // The timer only changes the panel: lists keep their place and their selection.
        if matches!(msg, Msg::NextCartoon) {
            self.state.cartoon = self.state.cartoon.wrapping_add(1);
            crate::show_view(&mut self.ui, &self.state);
            self.ui.window.redraw();
            return None;
        }
        let before = self.state.clone();
        let walking = matches!(msg, Msg::Back | Msg::Forward);
        let outcome = if walking {
            self.walk(&msg)
        } else {
            self.apply(msg)
        };
        if !walking {
            self.remember_page(&before);
        }
        if outcome.redraw || self.state != before {
            self.redraw();
        }
        if self.state.level != before.level || self.state.cartoons != before.cartoons {
            self.keep_interface_level();
        }
        // After the redraw, which writes its own hint into the status line.
        if let Some(text) = &outcome.status {
            self.set_status(text);
        }
        outcome.status
    }

    /// Notes a page the window has moved to, so Back can return to it. Going somewhere new
    /// drops what was ahead, as a browser does.
    fn remember_page(&mut self, before: &ViewState) {
        let now = (self.state.page.clone(), self.state.page_select.clone());
        if self.state.simple
            || now.0.is_none()
            || now == (before.page.clone(), before.page_select.clone())
            || self.trail.get(self.trail_at) == Some(&now)
        {
            return;
        }
        self.trail.truncate(self.trail_at + 1);
        self.trail.push(now);
        // Fifty pages are enough to find the way back.
        if self.trail.len() > 50 {
            self.trail.remove(0);
        }
        self.trail_at = self.trail.len() - 1;
    }

    /// Back and Forward along the pages shown.
    fn walk(&mut self, msg: &Msg) -> Outcome {
        let mut outcome = Outcome::default();
        if self.state.simple {
            outcome.status = Some("Back and Forward work in the full view.".to_owned());
            return outcome;
        }
        let target = match msg {
            Msg::Back if self.trail_at > 0 => Some(self.trail_at - 1),
            Msg::Forward if self.trail_at + 1 < self.trail.len() => Some(self.trail_at + 1),
            _ => None,
        };
        match target {
            Some(index) => {
                self.trail_at = index;
                let (page, select) = self.trail[index].clone();
                if let Some(page) = page {
                    self.state.open_page(&page, select);
                }
                outcome.redraw = true;
            }
            None => {
                outcome.status = Some(
                    if matches!(msg, Msg::Back) {
                        "There is no earlier page."
                    } else {
                        "There is no later page."
                    }
                    .to_owned(),
                );
            }
        }
        outcome
    }

    /// Runs a command line as the shell would and shows its output.
    fn run(&mut self, line: &str) -> bool {
        let (text, ok) = run_line(&mut self.demo, &self.journal, line);
        if friendliness::terminal(self.state.level) {
            // A terminal keeps what was typed and answered above the next line.
            let before = self.ui.output.buffer().map(|buffer| buffer.text());
            let kept = before.filter(|old| !old.starts_with("Open-EQMS terminal."));
            let all = match kept {
                Some(old) if !old.is_empty() => format!(
                    "{old}
{text}"
                ),
                _ => text,
            };
            show_output(&mut self.ui, &all);
            self.ui.output.scroll(i32::MAX / 2, 0);
        } else {
            show_output(&mut self.ui, &text);
        }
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
        if whole.verb == MEASURE_VERB {
            let id = match whole.args.first() {
                Some(FormArg::Fixed(id)) => id.clone(),
                // Of what, when no line said it.
                _ => (self.ask)(whole, None)?.values.into_iter().next()?,
            };
            return self.measure_series(&id);
        }
        if starts_a_study(&whole.verb) {
            return self.measure_study(whole);
        }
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

    /// Asks what the study is of, then takes its readings. What was recorded, if anything.
    fn measure_study(&mut self, whole: &ActionForm) -> Option<String> {
        let mut form = whole.clone();
        let mut refusal = None::<String>;
        let session = loop {
            let answer = (self.ask)(&form, refusal.as_deref())?;
            match self.demo.gage_session(&answer.line, &today_text()) {
                Ok(session) => break session,
                Err(why) => {
                    form = form_dialog::with_values(&form, &answer.values);
                    refusal = Some(why);
                }
            }
        };
        let mut recorded = None;
        let mut said = Vec::new();
        {
            let (demo, journal) = (&mut self.demo, &self.journal);
            let mut save = |line: &str| {
                let (text, ok) = run_line(demo, journal, line);
                said.push(text.clone());
                let result = text.lines().skip(1).collect::<Vec<_>>().join(" ");
                if ok {
                    recorded = Some(result.clone());
                }
                (result, ok)
            };
            (self.study)(session, &mut save);
        }
        for text in said {
            show_output(&mut self.ui, &text);
        }
        recorded
    }

    /// The measuring window on one characteristic of one element: each reading is recorded
    /// as it comes. What was recorded, when anything was.
    fn measure_series(&mut self, assignment: &str) -> Option<String> {
        let sheet = match self.demo.measure_sheet(assignment) {
            Ok(sheet) => sheet,
            Err(reason) => {
                show_output(&mut self.ui, &reason);
                return None;
            }
        };
        let mut recorded = 0;
        let mut said = Vec::new();
        {
            let (demo, journal) = (&mut self.demo, &self.journal);
            let mut now = sheet.clone();
            let mut record = |entry: &measure_dialog::Entry| {
                let before = demo.history_last_position();
                let line = demo.measure_line(
                    assignment,
                    &entry.typed,
                    &entry.gauge,
                    &entry.day,
                    &entry.sample,
                );
                let (message, tone) = match line {
                    Ok(line) => {
                        let (text, ok) = run_line(demo, journal, &line);
                        said.push(text.clone());
                        // The first line repeats the command.
                        let result = text.lines().skip(1).collect::<Vec<_>>().join(" ");
                        let tone = if !ok || result.contains("OUTSIDE") {
                            Tone::Red
                        } else if result.contains("CAUTION") {
                            Tone::Orange
                        } else {
                            Tone::Green
                        };
                        (result, tone)
                    }
                    Err(refusal) => (refusal, Tone::Red),
                };
                if demo.history_last_position() != before {
                    recorded += 1;
                }
                if let Ok(sheet) = demo.measure_sheet(assignment) {
                    now = sheet;
                }
                measure_dialog::Turn {
                    sheet: now.clone(),
                    message,
                    tone,
                }
            };
            (self.measure)(&sheet, &today_text(), &mut record);
        }
        for text in said {
            show_output(&mut self.ui, &text);
        }
        let values = if recorded == 1 { "value" } else { "values" };
        (recorded > 0).then(|| format!("{recorded} {values} measured on {assignment}"))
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
            // A report changes nothing: nothing is "saved" and nothing needs redrawing.
            Ok(form) if form.verb == "report" => {
                if let Some(said) = self.report_from_form(&form) {
                    outcome.status = Some(said);
                }
            }
            Ok(form) => {
                if let Some(result) = self.ask_and_run(&form) {
                    self.state.filter.clear();
                    outcome.redraw = true;
                    // A document made for someone outside is a file: nothing is recorded.
                    outcome.status = Some(if form.verb.starts_with("make-") {
                        result
                    } else {
                        format!("Saved. {result}")
                    });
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
                    Some(menu::MenuTarget::Tool(index)) => {
                        outcome.status = Some(self.open_tool(index));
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
                    // A line of a sum (scrap by reason, mass by stream) is no record: the
                    // page has nothing to show for it and stays as it is.
                    let sum = click.link.is_none()
                        && menu::area_page(&click.id).is_none()
                        && self
                            .state
                            .page
                            .as_deref()
                            .is_some_and(|page| self.demo.page(page, Some(&click.id)).is_err());
                    if !sum {
                        self.state.follow_row(click);
                    }
                }
            }
            Msg::GraphNode(id) => self
                .state
                .follow_row(crate::page_view::RowClick { id, link: None }),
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
                let now = friendliness::Settings {
                    level: self.state.level,
                    cartoons: self.state.cartoons,
                };
                let records = self.journal.full_path().display().to_string();
                if let Some(chosen) = (self.choose_level)(now, &records) {
                    self.set_level(chosen.level);
                    self.state.cartoons = chosen.cartoons;
                    outcome.status = Some(format!(
                        "Friendliness {}.",
                        friendliness::name(self.state.level)
                    ));
                }
            }
            Msg::ToggleMenu => self.state.menu_hidden = !self.state.menu_hidden,
            Msg::ToggleContext => self.state.context_hidden = !self.state.context_hidden,
            Msg::WidenContext => self.state.context_wide = !self.state.context_wide,
            Msg::ToggleTerminal => {
                if friendliness::terminal(self.state.level) {
                    self.set_level(self.level_before_terminal);
                } else {
                    self.level_before_terminal = self.state.level;
                    self.set_level(0);
                }
                outcome.redraw = true;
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
            // The guidelines of the page shown; they are a page of the full view.
            Msg::Guide => {
                let shown = if self.state.simple {
                    match crate::easy_area_id(self.state.easy_area) {
                        "risks" => Some("pfmea".to_owned()),
                        other => Some(other.to_owned()),
                    }
                } else {
                    self.state.page.clone()
                };
                if shown.as_deref() != Some("guidelines") {
                    if self.state.simple {
                        self.set_level(2);
                    }
                    self.state.open_page("guidelines", shown);
                }
                outcome.redraw = true;
            }
            // The home page of the view that is shown.
            Msg::Home => {
                if self.state.simple {
                    // The easy view has its own home: the first of its areas.
                    self.state.easy_area = 0;
                    self.state.cartoon = self.state.cartoon.wrapping_add(1);
                    self.state.easy_select = None;
                    self.state.filter.clear();
                } else {
                    self.state.open_page("home", None);
                }
                outcome.redraw = true;
            }
            Msg::Resized => outcome.redraw = true,
            Msg::Refresh => {
                outcome.redraw = true;
                let read = open_eqms_demo::session::reload_if_grown(&mut self.demo, &self.journal);
                outcome.status = Some(match read {
                    Ok(true) => "Another program added records: they were read again.".to_owned(),
                    Ok(false) => "Drawn again from the recorded facts.".to_owned(),
                    Err(problem) => problem,
                });
            }
            // Back and Forward are walked in `handle`, which keeps the trail.
            Msg::Back | Msg::Forward => {}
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
                let chosen = self.shown.easy.forms.get(index).cloned().flatten();
                if let Some(form) = chosen.as_ref().filter(|form| form.verb == "report") {
                    if let Some(said) = self.report_from_form(form) {
                        outcome.status = Some(said);
                    }
                } else if let Some(form) = chosen {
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
            Msg::ExportContainer => outcome.status = Some(self.export_container()),
            Msg::ExportHtml => outcome.status = Some(self.export_html()),
            Msg::ImportContainer => {
                outcome.status = Some(self.import_file("import-container", "shared container"));
                outcome.redraw = true;
            }
            Msg::ReportPage => outcome.status = Some(self.make_report("page")),
            Msg::ReportRecord => outcome.status = Some(self.make_report("record")),
            Msg::ReportMinutes => outcome.status = Some(self.make_report("minutes")),
            Msg::ReportManagement => outcome.status = Some(self.make_report("management")),
            Msg::ReportSlides => outcome.status = Some(self.make_report("slides")),
            Msg::ReportChoose => outcome.status = Some(self.choose_report()),
            Msg::ImportFmea => {
                outcome.status = Some(self.import_file("import-fmea", "Open FMEA container"));
                outcome.redraw = true;
            }
            Msg::ImportAqdef => {
                outcome.status = Some(self.import_file("import-aqdef", "measurement file"));
                outcome.redraw = true;
            }
            Msg::ImportPpap => {
                outcome.status = Some(self.import_file("import-ppap", "Open PPAP backup"));
                outcome.redraw = true;
            }
            Msg::ImportCustomers => {
                outcome.status = Some(self.import_file("import-customers", "list of customers"));
                outcome.redraw = true;
            }
            Msg::ImportMeetings => {
                outcome.status = Some(self.import_file("import-meetings", "daily meeting log"));
                outcome.redraw = true;
            }
            Msg::ImportTolerances => {
                outcome.status = Some(self.import_file("import-tolerances", "tolerance table"));
                outcome.redraw = true;
            }
            Msg::Connections => {
                outcome.status = Some(self.show_connections());
                outcome.redraw = true;
            }
            Msg::AutoFetch => {
                if let Some(said) = self.minute_passed() {
                    outcome.status = Some(said);
                }
            }
            Msg::Fetched => {
                if let Some(said) = self.take_fetched() {
                    outcome.status = Some(said);
                    outcome.redraw = true;
                }
            }
            Msg::ImportEmailFolder => {
                outcome.status = Some(self.import_folder("import-emails", "e-mail messages"));
                outcome.redraw = true;
            }
            Msg::ImportDocument => {
                outcome.status = Some(self.import_file("import-documents", "document"));
                outcome.redraw = true;
            }
            Msg::ImportDocumentFolder => {
                outcome.status = Some(self.import_folder("import-documents", "documents"));
                outcome.redraw = true;
            }
            Msg::ImportEmails => {
                outcome.status = Some(self.import_file("import-emails", "e-mail messages"));
                outcome.redraw = true;
            }
            Msg::ImportEvents => {
                outcome.status = Some(self.import_file("import-events", "weekly quality events"));
                outcome.redraw = true;
            }
            Msg::NextCartoon => {}
            Msg::EnlargeCartoon => {
                if let Some(mut old) = self.cartoon_window.take() {
                    old.hide();
                }
                self.cartoon_window = crate::easy_view::show_cartoon(
                    open_eqms_demo::cartoons::cartoon_for(self.state.cartoon),
                );
            }
            Msg::HideCartoon => self.state.cartoons = false,
            Msg::OpenTool(index) => outcome.status = Some(self.open_tool(index)),
            Msg::AiLead(on) => {
                self.demo.set_ai_lead(on);
                outcome.status = Some(if on {
                    self.connect_ai()
                } else {
                    "AI no longer leads the project: the local address refuses it.".to_owned()
                });
                // Also when nothing changes, to put the check box back.
                outcome.redraw = true;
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

        /// Clicks the first line of the menu that names `text`; a group heading is not one
        /// ("Quality & Compliance" is not the entry "Quality").
        fn menu(&mut self, text: &str) {
            let mut browser = self.controller.ui.menu.clone();
            let line = (1..=browser.size())
                .find(|line| {
                    let is_heading = usize::try_from(line - 1)
                        .ok()
                        .and_then(|index| self.controller.shown.menu.get(index))
                        .is_some_and(|target| *target == menu::MenuTarget::Heading);
                    !is_heading
                        && browser
                            .text(*line)
                            .is_some_and(|content| content.contains(text))
                })
                .unwrap_or_else(|| panic!("no menu line with {text}"));
            browser.select(line);
            browser.do_callback();
            self.pump();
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
        let _ = std::fs::remove_dir_all(&deep);
        std::fs::create_dir_all(&deep).unwrap();
        let _ = std::fs::remove_dir_all(&folder);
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
        // No group is left open: a dialog made now would become a part of the window.
        assert!(
            fltk::group::Group::try_current().is_none(),
            "after building"
        );
        hand.press("Full view");
        assert!(
            fltk::group::Group::try_current().is_none(),
            "after Full view"
        );
        assert_eq!(hand.title(), "Command center");

        // The menu opens an area and then a page of it.
        hand.menu("Quality");
        assert_eq!(hand.title(), "Control Plan");
        hand.menu("PFMEA");
        assert_eq!(hand.title(), "PFMEA");
        hand.menu("Documents");
        assert_eq!(hand.title(), "Documents");
        hand.menu("Quality");
        hand.menu("PFMEA");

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
        hand.menu("Home");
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
        hand.menu("Home");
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
        hand.menu("Home");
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

        // What is recorded in the browser shows in the window at once.
        let address = opened.borrow()[0].trim_start_matches("http://").to_owned();
        let (host, served) = address.split_once('/').unwrap();
        let body = "line=add-record+supplier+%22Browser+Co%22";
        let request = format!(
            "POST /{}/run HTTP/1.1\r\nHost: {host}\r\nContent-Length: {}\r\n\r\n{body}",
            served.split('/').next().unwrap(),
            body.len()
        );
        let host = host.to_owned();
        let before = hand.controller.demo.history_last_position();
        let browser = std::thread::spawn(move || {
            use std::io::{Read, Write};
            let mut stream = std::net::TcpStream::connect(host).unwrap();
            stream.write_all(request.as_bytes()).unwrap();
            let mut answer = Vec::new();
            stream.read_to_end(&mut answer).unwrap();
        });
        while !browser.is_finished() {
            hand.controller.poll_server();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        browser.join().unwrap();
        let last = hand.controller.demo.history_last_position();
        assert!(last > before);
        assert_eq!(hand.controller.ui.slider.maximum() as u64, last);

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

        // A line of a sum is no record: clicking it leaves the page as it is. (Here and not in
        // a test of its own, as widgets must be made on one thread.)
        hand.controller.ui.past.set_checked(false);
        hand.controller.ui.past.do_callback();
        hand.pump();
        let (demo, order, _, _) = crate::snapshot::sample_app();
        hand.controller.demo = demo;
        hand.controller
            .state
            .open_page("production", Some(order.clone()));
        hand.controller.redraw();
        let sums = hand
            .controller
            .demo
            .page("production", Some(&order))
            .unwrap()
            .tables
            .iter()
            .position(|table| table.title == "Scrap by reason")
            .expect("the sums of the scrap");
        // Line 1 is the header.
        hand.controller.handle(Msg::PageRow(sums, 2));
        assert_eq!(hand.controller.state.page_select, Some(order));
        assert_eq!(hand.title(), "Production");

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
        // The easy view opens on its home: what needs attention, with no task of its own.
        assert_eq!(hand.controller.state.easy_area, 0);
        assert!(find(&hand.controller.ui.window, "New item").is_none());
        sender.send(Msg::EasyArea(1));
        hand.pump();
        assert!(active(&hand, "New item") && !active(&hand, "Prevention"));
        // Home takes any area back to it, and stays in the easy view.
        sender.send(Msg::EasyArea(3));
        sender.send(Msg::Home);
        hand.pump();
        assert!(hand.controller.state.simple && hand.controller.state.easy_area == 0);
        // Guide shows the guidelines of what is on the screen, as a page of the full view.
        sender.send(Msg::Guide);
        hand.pump();
        assert!(!hand.controller.state.simple);
        assert_eq!(hand.controller.state.page.as_deref(), Some("guidelines"));
        assert!(hand.controller.state.page_select.is_some());
        sender.send(Msg::ToggleView);
        hand.pump();
        assert!(hand.controller.state.simple);
        sender.send(Msg::EasyArea(1));
        hand.pump();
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
        sender.send(Msg::EasyArea(3));
        hand.pump();
        assert_eq!(hand.controller.state.easy_area, 3);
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
        sender.send(Msg::EasyArea(5));
        hand.pump();
        assert!(active(&hand, "Set target"));
        sender.send(Msg::EasyArea(1));
        hand.pump();

        // A gauge types its readings into the measuring window, one after another.
        for line in [
            r#"add-equipment "Calliper" --class=measuring_equipment"#,
            r#"easy-item Press "Wall thickness" --requirement="20-30 mm" --unit=mm"#,
        ] {
            assert!(hand.controller.run(line), "{line}");
        }
        let messages = Rc::new(RefCell::new(Vec::<String>::new()));
        let heard = messages.clone();
        hand.controller.measure = Box::new(move |sheet, day, record| {
            let mut dialog = crate::measure_dialog::build(sheet, day);
            // A gauge must be chosen before anything is recorded.
            dialog.reading.set_value("24,5");
            dialog.reading.do_callback();
            dialog.take_pending(record);
            heard.borrow_mut().push(dialog.message.label());
            dialog.choose_gauge(&sheet.gauges[0].0);
            // As a barcode reader sends it; it stays for the readings that follow.
            dialog.sample.set_value("SN 17");
            dialog.sample.do_callback();
            for typed in ["24,5", "24,5", "31", "  "] {
                dialog.reading.set_value(typed);
                // Enter, or the button beside the field.
                if typed == "31" {
                    dialog.record.do_callback();
                } else {
                    dialog.reading.do_callback();
                }
                assert_eq!(dialog.reading.value(), "", "empty for the next reading");
                dialog.take_pending(record);
                heard.borrow_mut().push(dialog.message.label());
            }
            // Three values were added to the list, under its heading.
            assert!(dialog.list.size() >= 4);
            assert_eq!(dialog.sample.value(), "SN 17");
            assert!(dialog
                .list
                .text(2)
                .is_some_and(|line| line.ends_with("SN 17")));
        });
        sender.send(Msg::EasyArea(6));
        hand.pump();
        let before = hand.controller.demo.history_last_position();
        hand.press("Measure");
        assert_eq!(hand.controller.demo.history_last_position(), before + 3);
        let messages = messages.borrow();
        assert!(messages[0].contains("choose the gauge"), "{messages:?}");
        assert!(
            messages[1].contains("recorded value 24.5 on q-"),
            "{messages:?}"
        );
        assert!(messages[3].contains("OUTSIDE"), "{messages:?}");
        assert!(
            hand.status().contains("3 values measured on q-"),
            "{}",
            hand.status()
        );
        // A gage study: the form says of what, the window takes it turn by turn.
        hand.controller.study = Box::new(|session, save| {
            let mut dialog = crate::study_dialog::build(session);
            assert!(dialog.prompt.label().contains("Appraiser 1"));
            assert!(!dialog.save.active());
            for typed in ["10", "20", "99"] {
                dialog.reading.set_value(typed);
                dialog.reading.do_callback();
            }
            dialog.take_back.do_callback();
            assert!(dialog.message().contains("taken back 99"));
            // Closing now would lose readings: it warns first.
            dialog.close.do_callback();
            assert!(dialog.message().contains("2 readings are not recorded"));
            while dialog.session.borrow().next().is_some() {
                let value = 10 + dialog.session.borrow().done() % 3;
                dialog.reading.set_value(&value.to_string());
                dialog.reading.do_callback();
            }
            assert!(dialog.save.active() && !dialog.reading.active());
            dialog.save.do_callback();
            dialog.take_save(save);
            assert!(
                dialog.message().contains("measurement system")
                    || dialog.message().contains("msa-study"),
                "{}",
                dialog.message()
            );
        });
        let form = hand.controller.demo.easy_area_sheet("msa", None).unwrap();
        let form = form
            .buttons
            .into_iter()
            .find(|button| button.label == "Measure study")
            .and_then(|button| button.form)
            .expect("a gauge is registered");
        let gauge = hand.controller.demo.measure_sheet("q-0012").map_or_else(
            |_| String::new(),
            |sheet| sheet.gauges.last().expect("a gauge").0.clone(),
        );
        let values: Vec<&'static str> = form
            .fields()
            .iter()
            .map(|field| match field.label.as_str() {
                "Study" => "Window study",
                "Gauge" => Box::leak(gauge.clone().into_boxed_str()),
                "Appraisers" | "Parts" | "Trials each" => "2",
                _ => "",
            })
            .collect();
        typed.borrow_mut().push(values);
        let before = hand.controller.demo.history_last_position();
        sender.send(Msg::EasyArea(7));
        hand.pump();
        hand.press("Measure study");
        assert_eq!(hand.controller.demo.history_last_position(), before + 1);
        assert!(hand.status().starts_with("Saved."), "{}", hand.status());

        // An attribute study: answered with the two buttons, and no gauge is needed.
        hand.controller.study = Box::new(|session, save| {
            let mut dialog = crate::study_dialog::build(session);
            assert!(dialog.prompt.label().contains("what it really is"));
            assert!(!dialog.reading.visible());
            // Five parts, the last one bad; then one appraiser who is right, twice.
            for press in [0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] {
                dialog.answers[press].do_callback();
            }
            assert!(dialog.save.active() && !dialog.answers[0].active());
            dialog.save.do_callback();
            dialog.take_save(save);
            assert!(
                dialog.message().contains("attribute"),
                "{}",
                dialog.message()
            );
        });
        let form = hand
            .controller
            .demo
            .easy_area_sheet("msa", None)
            .unwrap()
            .buttons
            .into_iter()
            .find(|button| button.label == "Attribute study")
            .and_then(|button| button.form)
            .expect("always there");
        let values = form
            .fields()
            .iter()
            .map(|field| match field.label.as_str() {
                "Study" => "Window inspection",
                "Appraisers" => "1",
                "Parts" => "5",
                "Trials each" => "2",
                _ => "",
            })
            .collect();
        typed.borrow_mut().push(values);
        let before = hand.controller.demo.history_last_position();
        sender.send(Msg::EasyArea(7));
        hand.pump();
        hand.press("Attribute study");
        assert_eq!(hand.controller.demo.history_last_position(), before + 1);

        // The study just answered comes out as a PDF beside the container.
        let latest = hand.controller.demo.measurement_records().unwrap();
        let study = latest
            .iter()
            .find(|(_, words)| words.starts_with("Attribute:"))
            .map(|(id, _)| id.clone())
            .expect("the study");
        typed
            .borrow_mut()
            .push(vec![Box::leak(study.clone().into_boxed_str()), "owner"]);
        let made = std::env::temp_dir()
            .join("reports")
            .join(format!("study-{study}.pdf"));
        let _ = std::fs::remove_file(&made);
        hand.press("PDF report");
        assert_eq!(hand.controller.demo.history_last_position(), before + 1);
        assert!(
            hand.status().starts_with("Made the report"),
            "{}",
            hand.status()
        );
        assert!(std::fs::read(&made).unwrap().starts_with(b"%PDF-1.4"));
        let _ = std::fs::remove_file(&made);

        sender.send(Msg::EasyArea(1));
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
            hand.controller.choose_level = Box::new(move |_, _| {
                Some(friendliness::Settings {
                    level,
                    cartoons: true,
                })
            });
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
        hand.controller.choose_level = Box::new(|_, _| None);
        sender.send(Msg::OpenSettings);
        hand.pump();
        assert_eq!(hand.controller.state.level, 5);
        hand.press("Full view");
        assert_eq!(hand.controller.state.level, 2);
        hand.press("Simple view");
        assert_eq!(hand.controller.state.level, friendliness::DEFAULT);

        // Reports: the page shown becomes a PDF in the folder `reports` beside the container.
        typed.borrow_mut().push(vec!["owner"]);
        sender.send(Msg::ReportPage);
        hand.pump();
        assert!(
            hand.status().starts_with("Made the report"),
            "{}",
            hand.status()
        );
        let made = std::env::temp_dir().join("reports").join("pfmea.pdf");
        assert!(std::fs::read(&made).unwrap().starts_with(b"%PDF-1.4"));
        let _ = std::fs::remove_file(&made);
        sender.send(Msg::ReportRecord);
        hand.pump();
        assert!(hand.status().starts_with("Pick a record first"));
        sender.send(Msg::ReportMinutes);
        hand.pump();
        assert!(hand.status().starts_with("No decision of the claims team"));
        typed.borrow_mut().push(vec!["owner"]);
        sender.send(Msg::ReportManagement);
        hand.pump();
        assert!(
            hand.status().starts_with("Made the report"),
            "{}",
            hand.status()
        );
        let management = std::env::temp_dir()
            .join("reports")
            .join("management-report.pdf");
        assert!(std::fs::read(&management).unwrap().starts_with(b"%PDF-1.4"));
        let _ = std::fs::remove_file(&management);
        typed.borrow_mut().push(vec!["owner"]);
        sender.send(Msg::ReportSlides);
        hand.pump();
        assert!(
            hand.status().starts_with("Made the report"),
            "{}",
            hand.status()
        );
        let slides = std::env::temp_dir().join("reports").join("slides.pdf");
        assert!(std::fs::read(&slides).unwrap().starts_with(b"%PDF-1.4"));
        // Only the sections chosen.
        hand.controller.choose_sections = Box::new(|sections| {
            assert_eq!(sections.len(), 11);
            Some(("management", "kpi,claims".to_owned()))
        });
        typed.borrow_mut().push(vec!["owner"]);
        sender.send(Msg::ReportChoose);
        hand.pump();
        assert!(
            hand.status().starts_with("Made the report"),
            "{}",
            hand.status()
        );
        let _ = std::fs::remove_file(&slides);

        // The Connections window: a shared folder is entered and fetched; the fetch runs
        // beside the window and is taken in when it is done.
        let shared = std::env::temp_dir().join(format!("oeqms-hand-shared-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&shared);
        std::fs::create_dir_all(&shared).unwrap();
        std::fs::write(shared.join("plan.txt"), "A plan.").unwrap();
        let links_file = shared.with_extension("connections");
        let _ = std::fs::remove_file(&links_file);
        hand.controller.connections_file = Some(links_file.clone());
        let folder = shared.display().to_string();
        hand.controller.edit_connections = Box::new(move |connections, _| {
            let mut entered = open_eqms_demo::connections::Entered::of(connections);
            entered.watched.clone_from(&folder);
            Some((entered, crate::connections_dialog::Action::Fetch))
        });
        sender.send(Msg::Connections);
        hand.pump();
        // A quick fetch may be taken in by the same pump.
        let status = hand.status();
        assert!(
            status.starts_with("Fetching") || status.contains("entries"),
            "{status}"
        );
        let started = std::time::Instant::now();
        while hand.controller.fetching.is_some() && started.elapsed().as_secs() < 30 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            hand.controller.handle(Msg::Fetched);
        }
        assert!(
            hand.status().contains("1 of 1 entries"),
            "{}",
            hand.status()
        );
        assert_eq!(
            open_eqms_demo::connections::Connections::load(&links_file)
                .watched
                .seen
                .len(),
            1
        );
        hand.pump();
        let _ = std::fs::remove_dir_all(&shared);
        let _ = std::fs::remove_file(&links_file);

        // The terminal view: only the command line and its answer; pressing it again goes back.
        hand.press("Terminal");
        assert_eq!(hand.controller.state.level, 0);
        assert!(!hand.controller.ui.body.visible() && !hand.controller.ui.easy.root.visible());
        assert!(shown(&hand, "Command:") && hand.controller.ui.output.visible());
        assert_eq!(kept(), Some(0));
        assert!(hand.controller.run("help"));
        hand.press("Terminal");
        assert_eq!(hand.controller.state.level, friendliness::DEFAULT);

        // The full view's columns: the menu goes with one press, the context panel grows to
        // most of the window, goes, and comes back.
        hand.press("Full view");
        assert!(hand.controller.ui.left.visible() && hand.controller.ui.panel.visible());
        hand.press("Menu");
        assert!(hand.controller.state.menu_hidden && !hand.controller.ui.left.visible());
        hand.press("Menu");
        assert!(hand.controller.ui.left.visible());
        hand.press("Wider");
        assert!(hand.controller.state.context_wide && hand.controller.ui.panel.visible());
        hand.press("Narrower");
        assert!(!hand.controller.state.context_wide);
        hand.press("Context");
        assert!(!hand.controller.ui.panel.visible());
        assert!(
            !hand.controller.ui.widen_toggle.visible(),
            "nothing to widen while the panel is hidden"
        );
        hand.press("Context");
        assert!(hand.controller.ui.panel.visible());
        assert!(!hand.controller.state.context_hidden);
        let _ = std::fs::remove_file(&settings);
        let _ = std::fs::remove_file(&path);
    }
}
