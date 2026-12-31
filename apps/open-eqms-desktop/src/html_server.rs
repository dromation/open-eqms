//! Optional HTML view (ADR-0008, amended): the same View Models as the window, drawn as plain
//! HTML with links and forms and no scripts, so any browser on this computer can show them
//! and can do what the window does: the same action buttons, the same forms, the same command
//! bar. Every command goes through `session::run_line`, as the window's does, so it is
//! journaled and audited the same way.
//!
//! The server listens on 127.0.0.1 only, on a port the system picks, and answers only paths
//! that start with a random token made when it starts, so other programs and users on the
//! same computer cannot guess the address. It checks the `Host` header (against DNS
//! rebinding) and, for POST, the `Origin` header (against other web pages sending commands),
//! and tells the browser to load nothing from elsewhere. It uses only the standard library
//! and is polled from the window's event loop on the UI thread, so it works on the same
//! application state as the window.

use crate::calendar_dialog::today_text as today;
use crate::friendliness::{self, Settings};
use crate::menu::TOOLS;
use crate::{build, ViewState};
use open_eqms_demo::actions::button_of_key;
use open_eqms_demo::connections;
use open_eqms_demo::gage_session::GageSession;
use open_eqms_demo::journal::Journal;
use open_eqms_demo::scenario::DemoApp;
use open_eqms_demo::session;
use open_eqms_demo::view_model::{
    render_command_html, render_easy_html, render_form_html_in, render_measure_html,
    render_settings_html, render_start_html, render_study_html, render_workspace_html,
    starts_a_study, ActionForm, ContainerLinks, EasyHtml, FindBox, FormArg, HistoryLinks,
    HtmlCommands, SettingsHtml, EASY_AREAS, IMPORTS, MEASURE_VERB, THEME_BACK,
};
use open_eqms_demo::view_model::{
    render_connections_html, render_recipient_html, render_report_choice_html, ConnectionsHtml,
};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// What an AI is told while the person has not allowed it to lead.
const AI_OFF: &str = "AI is not allowed to lead this project: the person has to tick AI leads in the window (or run: ai-lead on).";

/// The most a request body may hold.
const MOST_BODY: usize = 32 * 1024 * 1024;

/// What a browser asked for that only the application itself can do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    Settings(Settings),
    AiLead(bool),
    /// One of the owner's tools (`menu::TOOLS`).
    Tool(usize),
    NextCartoon,
    /// Look at the connections now.
    Fetch,
}

pub struct HtmlServer {
    /// Where the connections are kept; the controller says.
    pub connections_file: Option<std::path::PathBuf>,
    /// The sign-in started from the page and not yet finished.
    signing_in: Option<connections::DeviceCode>,
    connections_notice: Option<(String, bool)>,
    /// The gauge and the day of the last reading sent from a measuring sheet.
    measuring: Option<(String, String, String)>,
    /// The gage study being measured from the browser; lost when the program ends.
    study: Option<GageSession>,
    listener: TcpListener,
    base: String,
    port: u16,
    token: String,
    /// The token of the address an AI is given: it opens the brief and the AI's command line,
    /// and nothing else, so that switching the AI off cannot be walked around.
    ai_token: String,
    /// What the last command said, shown once on the next page.
    pub notice: Option<(String, bool)>,
    /// The cartoon panel put at the bottom left of each page, when there is one.
    pub panel: Option<String>,
    /// `light` or `dark` when the person chose one; else the browser follows the computer.
    theme: Option<&'static str>,
    /// The application's settings, kept current by it.
    pub settings: Settings,
    /// Waiting for the application to do; no further request is answered before it.
    pub asked: Option<Asked>,
}

/// The panel with the addresses of its "Next" button: where it posts and what to come back to.
fn panel_for(panel: &str, next: &str, back: &str) -> String {
    panel
        .replace("__SKEC_NEXT__", next)
        .replace("__SKEC_BACK__", back)
}

/// The page in the chosen theme, with the place its theme buttons come back to.
fn themed(body: Vec<u8>, theme: Option<&str>, back: &str) -> Vec<u8> {
    let mut text = match String::from_utf8(body) {
        Ok(text) => text,
        Err(error) => return error.into_bytes(),
    };
    if let Some(theme) = theme {
        text = text.replacen(
            "<html lang=\"en\">",
            &format!("<html lang=\"en\" class=\"theme-{theme}\">"),
            1,
        );
    }
    // `back` is one of this server's own addresses: no quote or angle bracket can be in it.
    let back = back.replace('&', "&amp;").replace('"', "&quot;");
    text.replacen(
        &format!("value=\"{THEME_BACK}\""),
        &format!("value=\"{back}\""),
        1,
    )
    .into_bytes()
}

/// The page with the panel before the end of its body; unchanged when it has none.
fn with_panel(body: Vec<u8>, panel: &str) -> Vec<u8> {
    const END: &[u8] = b"</body>";
    let Some(at) = body.windows(END.len()).rposition(|window| window == END) else {
        return body;
    };
    let mut out = body[..at].to_vec();
    out.extend_from_slice(panel.as_bytes());
    out.extend_from_slice(&body[at..]);
    out
}

fn random_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    (0..2)
        .map(|round| {
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_u128(nanos);
            hasher.write_u32(std::process::id());
            hasher.write_u8(round);
            format!("{:016x}", hasher.finish())
        })
        .collect()
}

/// Ids, layer names and positions are short ASCII words; anything else is refused.
fn plain_segment(segment: &str) -> Option<&str> {
    short_word(segment, "-_")
}

/// The same for a part of a page address, where what is picked may also be a part of
/// something: a lane (`thing~lane`) or an event (`thing@event`).
fn page_segment(segment: &str) -> Option<&str> {
    short_word(segment, "-_~@")
}

fn short_word<'a>(segment: &'a str, marks: &str) -> Option<&'a str> {
    (!segment.is_empty()
        && segment.len() <= 64
        && segment
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || marks.contains(character)))
    .then_some(segment)
}

/// The identity a "Measure" button is for.
fn measured(form: &ActionForm) -> &str {
    match form.args.first() {
        Some(FormArg::Fixed(id)) => id,
        _ => "",
    }
}

fn optional(segment: &str) -> Option<String> {
    (segment != "-").then(|| segment.to_owned())
}

/// A form of the window, found by its address.
#[derive(Clone, Debug, PartialEq)]
enum FormRoute {
    /// The button of a page: `f/<page>/<select or ->/<verb of the button's command>`.
    Page {
        page: String,
        select: Option<String>,
        verb: String,
    },
    /// An action of the centre object: `c/<object>/<number>`.
    Object { centre: String, index: usize },
    /// What can be created before anything is centred: `n/<number>`.
    Start { index: usize },
    /// A button of the easy view: `ef/<area>/<line or ->/<number>`.
    Easy {
        area: String,
        select: Option<String>,
        index: usize,
    },
}

/// What the request asks for.
#[derive(Clone, Debug, PartialEq)]
enum Route {
    View(ViewState),
    /// The easy view: `e/<area>/<line or ->`.
    Easy {
        area: String,
        select: Option<String>,
    },
    Form(FormRoute),
    /// `find`: the list of a page or of the easy view, narrowed to a text (POST only).
    Find,
    /// `goto`: the same view at another history position (POST only).
    Goto,
    /// `run`: a command line from the command box or a button (POST only).
    Run,
    /// `prefill`: a command to complete in the command box (POST only).
    Prefill,
    /// `search`: what has the identity or the words typed in the Search box (POST only).
    Search,
    /// `ai`: the brief an AI reads to lead the project, as plain text (GET).
    AiBrief,
    /// `ai/run`: one command line from an AI, answered as plain text (POST).
    AiRun,
    /// `settings`: the window's Settings, AI switch and tools (GET shows, POST saves).
    Settings,
    /// `connections`: what brings content in by itself (GET shows, POST saves).
    Connections,
    /// `choose-report`: which sections the report has (GET shows, POST gives the PDF).
    ChooseReport,
    /// `study`: the gage study being measured (GET shows, POST takes a reading and so on).
    Study,
    /// `ai-lead`, `tool`, `next-cartoon`: what the application is asked to do (POST only).
    AiLead,
    Tool,
    NextCartoon,
    /// `theme`: light, dark or as the computer (POST only).
    Theme,
    /// `export`: the shared container as JSON, to download (GET).
    Export,
    /// `export-html`: every page and the container as one HTML file, to download (GET).
    ExportHtml,
    /// `journal`: the container itself, the journal of commands, to download (GET).
    JournalFile,
    /// `import/<container|fmea|ppap>`: a file posted from the page, taken in (POST, multipart).
    Import(&'static str),
    /// `report/<page|record|minutes>/<what>[/<record>]`: a report as a PDF to download (GET).
    Report {
        kind: String,
        what: String,
        select: Option<String>,
    },
}

struct Request {
    method: String,
    path: String,
    host: Option<String>,
    origin: Option<String>,
    body: String,
    /// The body as it arrived: a file posted from a page is taken from these bytes, so that
    /// a message in an old character set is not damaged.
    bytes: Vec<u8>,
    /// The body was larger than what is taken; nothing of it was kept.
    too_large: bool,
}

/// The files in a `multipart/form-data` body (the parts that have a file name): the name of
/// each without any folder, and its bytes as they are.
fn multipart_files(body: &[u8]) -> Vec<(String, Vec<u8>)> {
    fn find(all: &[u8], what: &[u8]) -> Option<usize> {
        all.windows(what.len()).position(|window| window == what)
    }
    let mut files = Vec::new();
    let Some(end) = find(body, b"\r\n") else {
        return files;
    };
    let boundary = &body[..end];
    if !boundary.starts_with(b"--") {
        return files;
    }
    let mut rest = &body[end..];
    loop {
        let next = find(rest, boundary);
        let part = &rest[..next.unwrap_or(rest.len())];
        let Some(head) = find(part, b"\r\n\r\n") else {
            break;
        };
        if let Some(at) = find(&part[..head], b"filename=") {
            let named = String::from_utf8_lossy(&part[at + 9..head]).into_owned();
            let named = named.split('"').nth(1).unwrap_or_default();
            let content = &part[head + 4..];
            let content = content.strip_suffix(b"\r\n").unwrap_or(content);
            // A form sent with no file chosen has a nameless, empty part.
            if !named.is_empty() || !content.is_empty() {
                files.push((plain_file_name(named), content.to_vec()));
            }
        }
        let Some(next) = next else {
            break;
        };
        rest = &rest[next + boundary.len()..];
    }
    files
}

/// Keeps the files of a page in a folder of their own, under their own names (what a file
/// is, is read from the name), and imports them: one file by itself, several messages or
/// documents as a folder, so that they are told in the order of their times.
fn take_in_files(
    app: &mut DemoApp,
    journal: &Journal,
    kind: &str,
    files: Vec<(String, Vec<u8>)>,
) -> (String, bool) {
    if files.is_empty() {
        return ("No file was sent.".to_owned(), false);
    }
    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let folder = std::env::temp_dir().join(format!(
        "open-eqms-import-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let mut kept = Vec::new();
    let written = std::fs::create_dir_all(&folder).and_then(|()| {
        for (name, content) in &files {
            let mut file = folder.join(name);
            for number in 2.. {
                if !file.exists() {
                    break;
                }
                file = folder.join(format!("{number}-{name}"));
            }
            std::fs::write(&file, content)?;
            kept.push(file);
        }
        Ok(())
    });
    if let Err(error) = written {
        let _ = std::fs::remove_dir_all(&folder);
        return (format!("Could not keep the file: {error}"), false);
    }
    let single_messages = kept.iter().all(|file| {
        file.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("eml") || e.eq_ignore_ascii_case("msg"))
    });
    let together = kept.len() > 1 && (kind == "documents" || (kind == "emails" && single_messages));
    let paths = if together { vec![folder.clone()] } else { kept };
    let (mut said, mut ok) = (Vec::new(), true);
    for path in paths {
        let (text, fine) = session::run_line(
            app,
            journal,
            &format!("import-{kind} \"{}\"", path.display()),
        );
        said.push(text.trim_end().to_owned());
        ok &= fine;
    }
    let _ = std::fs::remove_dir_all(&folder);
    (said.join("\n"), ok)
}

/// A name that is safe to write in a folder of ours: the last part of what was sent, without
/// the characters a file system or a command line reads as more than a letter.
fn plain_file_name(sent: &str) -> String {
    let last = sent.rsplit(['/', '\\']).next().unwrap_or_default();
    let name = last
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect::<String>();
    let name = name.trim_matches([' ', '.']).to_owned();
    if name.is_empty() {
        "upload".to_owned()
    } else {
        name
    }
}

/// The `name=value` pairs of a form body.
fn form_pairs(body: &str) -> Vec<(String, String)> {
    fn decode(text: &str) -> String {
        let bytes = text.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut at = 0;
        while at < bytes.len() {
            match bytes[at] {
                b'+' => out.push(b' '),
                b'%' if at + 2 < bytes.len() => {
                    let digit = |byte: u8| (byte as char).to_digit(16);
                    match (digit(bytes[at + 1]), digit(bytes[at + 2])) {
                        (Some(high), Some(low)) => {
                            out.push((high * 16 + low) as u8);
                            at += 2;
                        }
                        _ => out.push(b'%'),
                    }
                }
                other => out.push(other),
            }
            at += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }
    body.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| match pair.split_once('=') {
            Some((name, value)) => (decode(name), decode(value)),
            None => (decode(pair), String::new()),
        })
        .collect()
}

fn pair<'a>(pairs: &'a [(String, String)], name: &str) -> &'a str {
    pairs
        .iter()
        .find(|(key, _)| key == name)
        .map_or("", |(_, value)| value.as_str())
}

impl HtmlServer {
    pub fn start() -> Result<Self, String> {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .map_err(|error| format!("could not start the HTML view: {error}"))?;
        listener
            .set_nonblocking(true)
            .map_err(|error| format!("could not start the HTML view: {error}"))?;
        let port = listener
            .local_addr()
            .map_err(|error| format!("could not start the HTML view: {error}"))?
            .port();
        Ok(Self {
            listener,
            base: format!("http://127.0.0.1:{port}"),
            port,
            token: random_token(),
            ai_token: random_token(),
            notice: None,
            panel: None,
            theme: None,
            settings: Settings {
                level: friendliness::DEFAULT,
                cartoons: true,
            },
            asked: None,
            connections_file: None,
            signing_in: None,
            connections_notice: None,
            measuring: None,
            study: None,
        })
    }

    fn at_text(at: Option<u64>) -> String {
        at.map(|position| position.to_string())
            .unwrap_or_else(|| "now".to_owned())
    }

    /// The address of an area of the easy view, which shows the current state only.
    fn easy_path(&self, area: &str, select: Option<&str>) -> String {
        format!(
            "/{}/now/e/{area}/{}",
            self.token,
            select.and_then(plain_segment).unwrap_or("-")
        )
    }

    fn path_for(&self, state: &ViewState) -> String {
        if state.simple {
            return self.easy_path(
                crate::easy_area_id(state.easy_area),
                state.easy_select.as_deref(),
            );
        }
        let at = Self::at_text(state.at);
        if let Some(page) = &state.page {
            return format!(
                "/{}/{at}/p/{page}/{}",
                self.token,
                state.page_select.as_deref().unwrap_or("-")
            );
        }
        match &state.centre {
            None => format!("/{}/{at}/", self.token),
            Some(centre) => format!(
                "/{}/{at}/w/{centre}/{}/{}",
                self.token,
                state.layer.as_deref().unwrap_or("-"),
                state.select.as_deref().unwrap_or("-")
            ),
        }
    }

    fn form_path(&self, at: Option<u64>, route: &FormRoute) -> String {
        let at = Self::at_text(at);
        match route {
            FormRoute::Page { page, select, verb } => format!(
                "/{}/{at}/f/{page}/{}/{verb}",
                self.token,
                select.as_deref().unwrap_or("-")
            ),
            FormRoute::Object { centre, index } => {
                format!("/{}/{at}/c/{centre}/{index}", self.token)
            }
            FormRoute::Start { index } => format!("/{}/{at}/n/{index}", self.token),
            FormRoute::Easy {
                area,
                select,
                index,
            } => format!(
                "/{}/{at}/ef/{area}/{}/{index}",
                self.token,
                select.as_deref().unwrap_or("-")
            ),
        }
    }

    /// The address of what the window shows now.
    pub fn url_for(&self, state: &ViewState) -> String {
        format!("{}{}", self.base, self.path_for(state))
    }

    /// Answers every request that is waiting, without blocking.
    pub fn poll(&mut self, app: &mut DemoApp, journal: &Journal) {
        while let Ok((stream, _)) = self.listener.accept() {
            let _ = self.answer(stream, app, journal);
            // What the application has to do comes before the browser's next page.
            if self.asked.is_some() {
                break;
            }
        }
    }

    #[cfg(test)]
    fn parse(&self, path: &str) -> Option<ViewState> {
        match self.route(path)? {
            (Route::View(state), _) => Some(state),
            _ => None,
        }
    }

    /// What a path asks for, and the history position it is looked at in.
    fn route(&self, path: &str) -> Option<(Route, Option<u64>)> {
        if let Some(rest) = path
            .strip_prefix('/')
            .and_then(|rest| rest.strip_prefix(self.ai_token.as_str()))
        {
            return match rest.trim_matches('/') {
                "ai" => Some((Route::AiBrief, None)),
                "ai/run" => Some((Route::AiRun, None)),
                _ => None,
            };
        }
        let rest = path.strip_prefix('/')?.strip_prefix(self.token.as_str())?;
        let rest = rest.trim_matches('/');
        match rest {
            "run" => return Some((Route::Run, None)),
            "find" => return Some((Route::Find, None)),
            "goto" => return Some((Route::Goto, None)),
            "search" => return Some((Route::Search, None)),
            "prefill" => return Some((Route::Prefill, None)),
            "settings" => return Some((Route::Settings, None)),
            "connections" => return Some((Route::Connections, None)),
            "choose-report" => return Some((Route::ChooseReport, None)),
            "study" => return Some((Route::Study, None)),
            "ai-lead" => return Some((Route::AiLead, None)),
            "tool" => return Some((Route::Tool, None)),
            "next-cartoon" => return Some((Route::NextCartoon, None)),
            "theme" => return Some((Route::Theme, None)),
            "export" => return Some((Route::Export, None)),
            "export-html" => return Some((Route::ExportHtml, None)),
            "journal" => return Some((Route::JournalFile, None)),
            _ => {}
        }
        if let Some(kind) = rest.strip_prefix("import/") {
            return IMPORTS
                .iter()
                .find(|(known, _)| *known == kind)
                .map(|(known, _)| (Route::Import(known), None));
        }
        if let Some(report) = rest.strip_prefix("report/") {
            let parts = report
                .split('/')
                .map(plain_segment)
                .collect::<Option<Vec<_>>>()?;
            return match parts.as_slice() {
                [kind, what] | [kind, what, _]
                    if matches!(
                        *kind,
                        "page" | "record" | "minutes" | "management" | "slides"
                    ) =>
                {
                    Some((
                        Route::Report {
                            kind: (*kind).to_owned(),
                            what: (*what).to_owned(),
                            select: parts.get(2).and_then(|select| optional(select)),
                        },
                        None,
                    ))
                }
                _ => None,
            };
        }
        let parts = rest
            .split('/')
            .map(page_segment)
            .collect::<Option<Vec<_>>>()?;
        let at = match parts.first()? {
            &"now" => None,
            position => Some(position.parse::<u64>().ok()?),
        };
        let route = match parts.as_slice() {
            [_, "settings"] => Route::Settings,
            [_] => Route::View(ViewState {
                at,
                ..ViewState::default()
            }),
            [_, "w", centre, layer, select] => Route::View(ViewState {
                centre: Some((*centre).to_owned()),
                layer: optional(layer),
                select: optional(select),
                at,
                ..ViewState::default()
            }),
            [_, "p", page, select] => Route::View(ViewState {
                page: Some((*page).to_owned()),
                page_select: optional(select),
                at,
                ..ViewState::default()
            }),
            [_, "f", page, select, verb] => Route::Form(FormRoute::Page {
                page: (*page).to_owned(),
                select: optional(select),
                verb: (*verb).to_owned(),
            }),
            [_, "c", centre, index] => Route::Form(FormRoute::Object {
                centre: (*centre).to_owned(),
                index: index.parse().ok()?,
            }),
            [_, "n", index] => Route::Form(FormRoute::Start {
                index: index.parse().ok()?,
            }),
            [_, "e", area, select] => Route::Easy {
                area: (*area).to_owned(),
                select: optional(select),
            },
            [_, "ef", area, select, index] => Route::Form(FormRoute::Easy {
                area: (*area).to_owned(),
                select: optional(select),
                index: index.parse().ok()?,
            }),
            _ => return None,
        };
        Some((route, at))
    }

    fn read_request(stream: &TcpStream) -> std::io::Result<Request> {
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut request_line = String::new();
        reader.read_line(&mut request_line)?;
        let (mut host, mut origin, mut length) = (None, None, 0usize);
        loop {
            let mut header = String::new();
            if reader.read_line(&mut header)? <= 2 {
                break;
            }
            if let Some((name, value)) = header.split_once(':') {
                let value = value.trim().to_owned();
                match name.trim().to_ascii_lowercase().as_str() {
                    "host" => host = Some(value),
                    "origin" => origin = Some(value),
                    "content-length" => length = value.parse().unwrap_or(0),
                    _ => {}
                }
            }
        }
        let mut body = Vec::new();
        // A part of a file is not the file: what is too large is read to its end, so that
        // the answer reaches the browser, and thrown away.
        let too_large = length > MOST_BODY;
        if too_large {
            std::io::copy(
                &mut reader.by_ref().take(length as u64),
                &mut std::io::sink(),
            )?;
        } else if length > 0 {
            reader.by_ref().take(length as u64).read_to_end(&mut body)?;
        }
        let mut words = request_line.split_whitespace();
        Ok(Request {
            method: words.next().unwrap_or("").to_owned(),
            path: words.next().unwrap_or("").to_owned(),
            host,
            origin,
            body: String::from_utf8_lossy(&body).into_owned(),
            bytes: body,
            too_large,
        })
    }

    fn host_is_ours(&self, host: Option<&str>) -> bool {
        host.is_some_and(|host| {
            host == format!("127.0.0.1:{}", self.port) || host == format!("localhost:{}", self.port)
        })
    }

    fn origin_is_ours(&self, origin: Option<&str>) -> bool {
        origin.is_none_or(|origin| {
            origin == self.base || origin == format!("http://localhost:{}", self.port)
        })
    }

    fn answer(
        &mut self,
        stream: TcpStream,
        app: &mut DemoApp,
        journal: &Journal,
    ) -> std::io::Result<()> {
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        let request = Self::read_request(&stream)?;
        let reply = if !self.host_is_ours(request.host.as_deref()) {
            Reply::text("403 Forbidden", "Wrong host.")
        } else {
            // A page shows what is recorded now, also what another program added. Should the
            // file not be readable, the page shows what was read before, and writing says why.
            let _ = session::reload_if_grown(app, journal);
            match request.method.as_str() {
                "GET" => self.get(app, journal, &request.path),
                "POST" if self.origin_is_ours(request.origin.as_deref()) => {
                    self.post(app, journal, &request.path, &request)
                }
                "POST" => Reply::text("403 Forbidden", "Wrong origin."),
                _ => Reply::text("405 Method Not Allowed", "Only GET and POST are supported."),
            }
        };
        let mut reply = reply;
        // A page of the application (not a download, a file or a redirect) gets the panel.
        let is_page = !reply.plain
            && reply.download.is_none()
            && reply.content_type.is_none()
            && reply.location.is_none();
        if is_page {
            let back = if request.method == "GET" {
                self.safe_back(&request.path)
            } else {
                self.home(None)
            };
            reply.body = themed(reply.body, self.theme, &back);
        }
        if let Some(panel) = self.panel.as_deref().filter(|_| is_page) {
            let back = if request.method == "GET" {
                self.safe_back(&request.path)
            } else {
                self.home(None)
            };
            let next = format!("/{}/next-cartoon", self.token);
            reply.body = with_panel(reply.body, &panel_for(panel, &next, &back));
        }
        let mut stream = stream;
        let location = reply
            .location
            .map(|location| format!("Location: {location}\r\n"))
            .unwrap_or_default();
        let location = match reply.download {
            Some(name) => {
                format!("{location}Content-Disposition: attachment; filename=\"{name}\"\r\n")
            }
            None => location,
        };
        write!(
            stream,
            "HTTP/1.1 {}\r\nContent-Type: {}\r\n{location}Content-Length: {}\r\n\
             Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\
             Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; img-src data:; form-action 'self'\r\n\
             Connection: close\r\n\r\n",
            reply.status,
            reply.content_type.unwrap_or(if reply.plain {
                "text/plain; charset=utf-8"
            } else {
                "text/html; charset=utf-8"
            }),
            reply.body.len(),
        )?;
        stream.write_all(&reply.body)?;
        stream.flush()
    }

    fn get(&mut self, app: &mut DemoApp, journal: &Journal, path: &str) -> Reply {
        // What can be sent out is asked for with who it is for (ADR-0016): /<token>/for/<name>/...
        let (recipient, path) = match path
            .strip_prefix(&format!("/{}/for/", self.token))
            .and_then(|rest| rest.split_once('/'))
        {
            Some((to, rest)) => (Some(to.to_owned()), format!("/{}/{rest}", self.token)),
            None => (None, path.to_owned()),
        };
        let route = self.route(&path);
        let sent_out = matches!(
            route,
            Some((Route::ExportHtml | Route::Export | Route::Report { .. }, _))
        );
        if recipient.is_some() && !sent_out {
            return Reply::text("404 Not Found", "Not found.");
        }
        let to = match recipient {
            Some(to) => to,
            None if sent_out => {
                let rest = path
                    .strip_prefix(&format!("/{}/", self.token))
                    .unwrap_or_default();
                let links = open_eqms_demo::scenario::recipients()
                    .into_iter()
                    .map(|(name, said)| {
                        (
                            said.to_owned(),
                            format!("/{}/for/{name}/{rest}", self.token),
                        )
                    })
                    .collect::<Vec<_>>();
                return Reply::page(render_recipient_html(&links, &self.home(None)));
            }
            None => String::new(),
        };
        match route {
            Some((Route::ExportHtml, _)) => match app.sending_to(&to, |app| app.export_html()) {
                Ok((html, _)) => {
                    Reply::download_as("open-eqms.html", "text/html; charset=utf-8", html)
                }
                Err(error) => Reply::plain("500 Internal Server Error", &error),
            },
            Some((Route::Export, _)) => match app.sending_to(&to, |app| app.export_container()) {
                Ok((json, _)) => Reply::download("open-eqms-container.json", json),
                Err(error) => Reply::plain("500 Internal Server Error", &error),
            },
            Some((Route::Report { kind, what, select }, _)) => {
                // The latest minutes: the day of the last decision recorded.
                let what = if kind == "minutes" && what == "latest" {
                    app.latest_decision_date().unwrap_or(what)
                } else {
                    what
                };
                match app.sending_to(&to, |app| app.report(&kind, &what, select.as_deref())) {
                    Ok((name, bytes)) => Reply::pdf(&name, bytes),
                    Err(error) => Reply::plain("404 Not Found", &error),
                }
            }
            Some((Route::JournalFile, _)) => {
                let text = std::fs::read_to_string(journal.path()).unwrap_or_default();
                Reply::download("open-eqms.container", text)
            }
            Some((Route::View(state), _)) => Reply::page(self.render(app, &state)),
            Some((Route::Easy { area, select }, _)) => {
                Reply::page(self.render_easy(app, &area, select, ""))
            }
            Some((Route::Form(route), at)) => self.show_form(app, &route, at, &[], None),
            Some((Route::Settings, _)) => Reply::page(self.render_settings(app, journal)),
            Some((Route::Connections, _)) => self.show_connections(),
            Some((Route::Study, _)) => self.show_study(),
            Some((Route::ChooseReport, _)) => Reply::page(render_report_choice_html(
                &format!("/{}/choose-report", self.token),
                DemoApp::report_sections(),
                &self.home(None),
            )),
            Some((Route::AiBrief, _)) if !app.ai_lead() => Reply::plain("403 Forbidden", AI_OFF),
            Some((Route::AiBrief, _)) => match app.for_ai(|app| app.ai_brief()) {
                Ok(brief) => Reply::plain("200 OK", &brief),
                Err(error) => Reply::plain("500 Internal Server Error", &error),
            },
            _ => Reply::text("404 Not Found", "Not found."),
        }
    }

    fn render_settings(&mut self, app: &mut DemoApp, journal: &Journal) -> String {
        let levels = (friendliness::LOWEST..=friendliness::HIGHEST)
            .map(|level| {
                (
                    level,
                    friendliness::name(level),
                    friendliness::describe(level),
                )
            })
            .collect::<Vec<_>>();
        let tools = TOOLS.iter().map(|tool| tool.name).collect::<Vec<_>>();
        let page = SettingsHtml {
            levels: &levels,
            level: self.settings.level,
            cartoons: self.settings.cartoons,
            ai_lead: app.ai_lead(),
            ai_prompt: app.ai_lead().then(|| self.ai_prompt()),
            tools: &tools,
            settings_url: format!("/{}/settings", self.token),
            ai_url: format!("/{}/ai-lead", self.token),
            tool_url: format!("/{}/tool", self.token),
            notice: self.notice.take(),
            records: journal.full_path().display().to_string(),
        };
        render_settings_html(&page, &self.home(None))
    }

    /// The address an AI reads the brief at.
    pub fn ai_url(&self) -> String {
        format!("{}/{}/ai", self.base, self.ai_token)
    }

    /// What to tell an AI so that it can lead the project: where to read, where to send.
    pub fn ai_prompt(&self) -> String {
        format!(
            "You lead an Open-EQMS quality project on this computer.\n\
             1. Read the brief (state, proposed next steps, every command): GET {url}\n\
             2. Run one command line at a time: POST the line as the body (plain text) to {url}/run\n\
             3. The answer says OK or REFUSED and what happened; read the brief again to see the new state.\n\
             Use the proposed steps in order, ask the person before anything that is not proposed, and never invent identities.\n\
             To see any page as text, run: page <page-id>   (for example: page aipilot)\n",
            url = self.ai_url()
        )
    }

    fn post(
        &mut self,
        app: &mut DemoApp,
        journal: &Journal,
        path: &str,
        request: &Request,
    ) -> Reply {
        let body = request.body.as_str();
        let pairs = form_pairs(body);
        match self.route(path) {
            Some((Route::ChooseReport, _)) => {
                let chosen = pairs
                    .iter()
                    .filter(|(name, _)| name == "section")
                    .map(|(_, value)| value.as_str())
                    .collect::<Vec<_>>()
                    .join(",");
                // Nothing ticked: the page again, not a report of everything.
                if chosen.is_empty() {
                    return Reply::redirect(format!("/{}/choose-report", self.token));
                }
                let kind = pair(&pairs, "kind").to_owned();
                match app.sending_to(pair(&pairs, "for"), |app| app.report(&kind, &chosen, None)) {
                    Ok((name, bytes)) => Reply::pdf(&name, bytes),
                    Err(error) => Reply::plain("404 Not Found", &error),
                }
            }
            Some((Route::Study, _)) => self.take_study(app, journal, &pairs),
            Some((Route::Connections, _)) => {
                self.save_connections(&pairs);
                Reply::redirect(self.connections_path())
            }
            Some((Route::Settings, _)) => {
                let Ok(level) = pair(&pairs, "level").parse::<u8>() else {
                    return Reply::redirect(self.settings_path());
                };
                let chosen = Settings {
                    level: friendliness::clamp(level),
                    cartoons: pair(&pairs, "cartoons") == "on",
                };
                self.settings = chosen;
                self.asked = Some(Asked::Settings(chosen));
                // The view the level stands for, as the window changes to it.
                Reply::redirect(if friendliness::easy_view(chosen.level) {
                    self.easy_path("home", None)
                } else {
                    format!("{}p/home/-", self.home(None))
                })
            }
            Some((Route::AiLead, _)) => {
                self.asked = Some(Asked::AiLead(pair(&pairs, "on") == "1"));
                Reply::redirect(self.settings_path())
            }
            Some((Route::Tool, _)) => {
                let tool = pair(&pairs, "tool").parse::<usize>().ok();
                self.asked = tool.filter(|tool| *tool < TOOLS.len()).map(Asked::Tool);
                Reply::redirect(self.settings_path())
            }
            Some((Route::Theme, _)) => {
                self.theme = match pair(&pairs, "theme") {
                    "light" => Some("light"),
                    "dark" => Some("dark"),
                    _ => None,
                };
                Reply::redirect(self.safe_back(pair(&pairs, "back")))
            }
            Some((Route::NextCartoon, _)) => {
                self.asked = Some(Asked::NextCartoon);
                Reply::redirect(self.safe_back(pair(&pairs, "back")))
            }
            Some((Route::Find, _)) => {
                let view = self.safe_back(pair(&pairs, "view"));
                let text = pair(&pairs, "text").trim().to_owned();
                match self.route(&view) {
                    Some((Route::View(mut state), _)) => {
                        state.filter = text;
                        Reply::page(self.render(app, &state))
                    }
                    Some((Route::Easy { area, select }, _)) => {
                        Reply::page(self.render_easy(app, &area, select, &text))
                    }
                    _ => Reply::redirect(view),
                }
            }
            Some((Route::Goto, _)) => {
                let view = self.safe_back(pair(&pairs, "view"));
                let position = pair(&pairs, "position").trim().parse::<u64>().ok();
                match (self.route(&view), position) {
                    (Some((Route::View(mut state), _)), Some(position)) => {
                        let last = app.history_last_position().max(1);
                        state.at = Some(position.clamp(1, last));
                        Reply::redirect(self.path_for(&state))
                    }
                    _ => Reply::redirect(view),
                }
            }
            Some((Route::Run, _)) => {
                let back = self.safe_back(pair(&pairs, "back"));
                let (text, ok) = session::run_line(app, journal, pair(&pairs, "line"));
                self.notice = Some((text, ok));
                Reply::redirect(back)
            }
            // The window's Search: what has this identity or these words.
            Some((Route::Search, _)) => {
                let home = self.home(None);
                let text = pair(&pairs, "text").trim().to_owned();
                if text.is_empty() {
                    return Reply::redirect(home);
                }
                match app.workspace_search(&text, None) {
                    Ok(page) => {
                        let href = |id: &str, layer: Option<&str>, select: Option<&str>| {
                            self.path_for(&ViewState {
                                centre: Some(id.to_owned()),
                                layer: layer.map(str::to_owned),
                                select: select.map(str::to_owned),
                                ..ViewState::default()
                            })
                        };
                        Reply::page(render_start_html(&page, &home, &href, None))
                    }
                    Err(error) => Reply::page(error_page(&error, &home)),
                }
            }
            Some((Route::Prefill, _)) => {
                let back = self.safe_back(pair(&pairs, "back"));
                Reply::page(render_command_html(
                    pair(&pairs, "line"),
                    None,
                    &format!("/{}/run", self.token),
                    &back,
                    &self.home(None),
                ))
            }
            Some((Route::Form(route), at)) => {
                let values = (0..64)
                    .map(|index| format!("f{index}"))
                    .take_while(|name| pairs.iter().any(|(key, _)| key == name))
                    .map(|name| pair(&pairs, &name).to_owned())
                    .collect::<Vec<_>>();
                self.submit_form(app, journal, &route, at, &values)
            }
            Some((Route::Import(kind), _)) => {
                self.notice = Some(if request.too_large {
                    (
                        format!(
                            "Too much at once: the page takes at most {} MB. Choose fewer files, or import the folder in the window.",
                            MOST_BODY / (1024 * 1024)
                        ),
                        false,
                    )
                } else {
                    take_in_files(app, journal, kind, multipart_files(&request.bytes))
                });
                Reply::redirect(self.home(None))
            }
            Some((Route::AiRun, _)) if !app.ai_lead() => Reply::plain("403 Forbidden", AI_OFF),
            Some((Route::AiRun, _)) => {
                let line = body.strip_prefix("line=").map_or_else(
                    || body.trim().to_owned(),
                    |_| pair(&pairs, "line").to_owned(),
                );
                let run = session::run_line_for_ai(app, journal, &line);
                self.notice = Some((run.shown, run.ok));
                Reply::plain(
                    "200 OK",
                    &format!("{}\n{}", if run.ok { "OK" } else { "REFUSED" }, run.told),
                )
            }
            _ => Reply::text("404 Not Found", "Not found."),
        }
    }

    fn connections_path(&self) -> String {
        format!("/{}/connections", self.token)
    }

    fn show_connections(&mut self) -> Reply {
        let Some(file) = &self.connections_file else {
            return Reply::text("404 Not Found", "Connections are not available here.");
        };
        let kept = connections::Connections::load(file);
        let page = ConnectionsHtml {
            url: self.connections_path(),
            entered: connections::Entered::of(&kept),
            has_password: !kept.mailbox.password.is_empty(),
            signed_in: !kept.microsoft.token.is_empty(),
            notice: self.connections_notice.take(),
        };
        Reply::page(render_connections_html(&page, &self.home(None)))
    }

    /// What the form of the Connections page asks for, as the window's buttons do it.
    fn save_connections(&mut self, pairs: &[(String, String)]) {
        let Some(file) = self.connections_file.clone() else {
            return;
        };
        let entered = connections::Entered {
            server: pair(pairs, "server").to_owned(),
            user: pair(pairs, "user").to_owned(),
            password: pair(pairs, "password").to_owned(),
            folder: pair(pairs, "folder").to_owned(),
            sent: pair(pairs, "sent") == "on",
            days: pair(pairs, "days").to_owned(),
            tenant: pair(pairs, "tenant").to_owned(),
            client: pair(pairs, "client").to_owned(),
            site: pair(pairs, "site").to_owned(),
            mail: pair(pairs, "mail") == "on",
            watched: pair(pairs, "watched").to_owned(),
            watched_mail: pair(pairs, "watched_mail") == "on",
            every: pair(pairs, "every").to_owned(),
        };
        let action = pair(pairs, "action");
        let done = (|| {
            let mut kept = connections::Connections::load(&file).with(&entered)?;
            if action == "forget" {
                kept.forget_secrets();
            }
            kept.save(&file)?;
            match action {
                "fetch" => {
                    self.asked = Some(Asked::Fetch);
                    Ok("Fetching from your connections...".to_owned())
                }
                "forget" => Ok("Passwords and sign-ins forgotten.".to_owned()),
                "signin" => {
                    let code =
                        connections::sign_in_start(&kept.microsoft, &mut connections::SystemCurl)?;
                    let told = format!(
                        "Open {} and type the code {}. Then press \"I have signed in\".",
                        code.page, code.user_code
                    );
                    self.signing_in = Some(code);
                    Ok(told)
                }
                "finish" => {
                    let code = self
                        .signing_in
                        .clone()
                        .ok_or("Press \"Sign in...\" first.")?;
                    connections::sign_in_finish(
                        &mut kept.microsoft,
                        &code,
                        &mut connections::SystemCurl,
                    )?;
                    kept.save(&file)?;
                    self.signing_in = None;
                    Ok("Signed in.".to_owned())
                }
                _ => Ok("Connections saved.".to_owned()),
            }
        })();
        self.connections_notice = Some(match done {
            Ok(told) => (told, true),
            Err(problem) => (problem, false),
        });
    }

    fn settings_path(&self) -> String {
        format!("{}settings", self.home(None))
    }

    fn home(&self, at: Option<u64>) -> String {
        self.path_for(&ViewState {
            at,
            ..ViewState::default()
        })
    }

    /// A place to go back to: one of this server's own addresses, else the home page.
    fn safe_back(&self, back: &str) -> String {
        let own = format!("/{}/", self.token);
        let plain = back.strip_prefix(&own).is_some_and(|rest| {
            rest.split('/')
                .all(|part| part.is_empty() || plain_segment(part).is_some())
        });
        if plain {
            back.to_owned()
        } else {
            self.home(None)
        }
    }

    /// The form behind an address, and where to go after it is saved.
    fn find_form(
        &self,
        app: &mut DemoApp,
        route: &FormRoute,
        at: Option<u64>,
    ) -> Result<(ActionForm, String), String> {
        if at.is_some() {
            return Err(
                "Changes are made to the current state: leave the past state first.".to_owned(),
            );
        }
        match route {
            FormRoute::Page { page, select, verb } => {
                let button = button_of_key(verb).ok_or_else(|| format!("{verb} has no form"))?;
                // A page without a selection acts on its first row, as in the window.
                let select = match select {
                    Some(select) => Some(select.clone()),
                    None => app
                        .page_at(page, None, None)
                        .ok()
                        .and_then(|page| page.first_row()),
                };
                let form = app.easy_form(select.as_deref(), button, page.starts_with("dfmea"))?;
                let back = self.path_for(&ViewState {
                    page: Some(page.clone()),
                    page_select: select_for_back(route),
                    ..ViewState::default()
                });
                Ok((form, back))
            }
            FormRoute::Object { centre, index } => {
                let card = app.object_card_at(centre, None)?;
                let form = card
                    .actions
                    .get(*index)
                    .cloned()
                    .ok_or_else(|| format!("{centre} has no action {index}"))?;
                let back = self.path_for(&ViewState {
                    centre: Some(centre.clone()),
                    ..ViewState::default()
                });
                Ok((form, back))
            }
            FormRoute::Easy {
                area,
                select,
                index,
            } => {
                let sheet = app.easy_area_sheet(area, select.as_deref())?;
                let form = sheet
                    .buttons
                    .get(*index)
                    .and_then(|button| button.form.clone())
                    .ok_or_else(|| "that does not apply to this line".to_owned())?;
                Ok((form, self.easy_path(area, select.as_deref())))
            }
            FormRoute::Start { index } => {
                let form = app
                    .workspace_start_forms(None)?
                    .get(*index)
                    .cloned()
                    .ok_or_else(|| format!("there is no form {index}"))?;
                Ok((form, self.home(None)))
            }
        }
    }

    fn show_form(
        &mut self,
        app: &mut DemoApp,
        route: &FormRoute,
        at: Option<u64>,
        values: &[String],
        error: Option<&str>,
    ) -> Reply {
        match self.find_form(app, route, at) {
            Ok((form, _)) if starts_a_study(&form.verb) && self.study.is_some() => {
                Reply::redirect(self.study_path())
            }
            // Measuring is a sheet of its own that stays: one reading after another.
            Ok((form, back)) if form.verb == MEASURE_VERB && !measured(&form).is_empty() => {
                self.show_measure(app, &form, route, at, &back)
            }
            Ok((form, back)) => Reply::page(render_form_html_in(
                &self.asked_form(&form),
                &self.form_path(at, route),
                values,
                error,
                &self.home(at),
                !matches!(route, FormRoute::Easy { .. }),
                Some(&back),
            )),
            Err(error) => Reply::page(error_page(&error, &self.home(at))),
        }
    }

    fn study_path(&self) -> String {
        format!("/{}/study", self.token)
    }

    fn show_study(&mut self) -> Reply {
        let notice = self.notice.take();
        match &self.study {
            Some(session) => Reply::page(render_study_html(
                session,
                &self.study_path(),
                notice.as_ref().map(|(text, ok)| (text.as_str(), *ok)),
                &self.home(None),
            )),
            None => Reply::redirect(format!("/{}/now/p/msa/-", self.token)),
        }
    }

    /// The buttons of the study page. Each answers with a redirect, so that reloading the
    /// page takes no reading twice.
    fn take_study(
        &mut self,
        app: &mut DemoApp,
        journal: &Journal,
        pairs: &[(String, String)],
    ) -> Reply {
        let back = format!("/{}/now/p/msa/-", self.token);
        let Some(session) = &mut self.study else {
            return Reply::redirect(back);
        };
        match pair(pairs, "do") {
            "enter" => {
                self.notice = Some(match session.enter(pair(pairs, "reading")) {
                    Ok((turn, value)) => (format!("{}: {value}", turn.text()), true),
                    Err(refusal) => (refusal, false),
                });
            }
            "back" => {
                self.notice = session.take_back().map(|(turn, value)| {
                    (
                        format!("taken back {value}: measure {} again", turn.text()),
                        true,
                    )
                });
            }
            "discard" => {
                self.study = None;
                self.notice = Some(("the study was thrown away".to_owned(), true));
                return Reply::redirect(back);
            }
            "save" => match session.command_line() {
                Ok(line) => {
                    let before = app.history_last_position();
                    let (text, ok) = session::run_line(app, journal, &line);
                    // Recorded, even if saving it failed: it is not offered again.
                    if ok || app.history_last_position() != before {
                        self.study = None;
                        self.notice = Some((text, ok));
                        return Reply::redirect(back);
                    }
                    self.notice = Some((text, false));
                }
                Err(refusal) => self.notice = Some((refusal, false)),
            },
            _ => {}
        }
        Reply::redirect(self.study_path())
    }

    fn show_measure(
        &mut self,
        app: &mut DemoApp,
        form: &ActionForm,
        route: &FormRoute,
        at: Option<u64>,
        back: &str,
    ) -> Reply {
        match app.measure_sheet(measured(form)) {
            Ok(mut sheet) => {
                // The gauge, the day and the part stay as they were for the last reading.
                let (gauge, day, sample) = self.measuring.clone().unwrap_or_default();
                if sheet.gauges.iter().any(|(id, _)| *id == gauge) {
                    sheet.gauge = Some(gauge);
                }
                let day = if day.is_empty() { today() } else { day };
                let notice = self.notice.take();
                Reply::page(render_measure_html(
                    &sheet,
                    &self.form_path(at, route),
                    &day,
                    &sample,
                    notice.as_ref().map(|(text, ok)| (text.as_str(), *ok)),
                    &self.home(at),
                    back,
                ))
            }
            Err(error) => Reply::page(error_page(&error, &self.home(at))),
        }
    }

    /// One reading sent from the measuring sheet; the sheet is then asked for again, so that
    /// reloading it records nothing twice.
    fn take_reading(
        &mut self,
        app: &mut DemoApp,
        journal: &Journal,
        form: &ActionForm,
        route: &FormRoute,
        at: Option<u64>,
        values: &[String],
    ) -> Reply {
        let sent = |index: usize| values.get(index).map_or("", String::as_str);
        let (typed, gauge, day, sample) = (sent(0), sent(1), sent(2), sent(3));
        self.measuring = Some((gauge.to_owned(), day.to_owned(), sample.to_owned()));
        self.notice = Some(
            match app.measure_line(measured(form), typed, gauge, day, sample) {
                Ok(line) => {
                    // A value that does not meet the requirement, or comes with a caution, is
                    // not reported as if all were well.
                    let (text, ok) = session::run_line(app, journal, &line);
                    let well = ok && !text.contains("OUTSIDE") && !text.contains("CAUTION");
                    (text, well)
                }
                Err(refusal) => (refusal, false),
            },
        );
        Reply::redirect(self.form_path(at, route))
    }

    /// The form as it is asked: at the friendliest level only what must be answered.
    fn asked_form(&self, whole: &ActionForm) -> ActionForm {
        // What a study is of is asked whole: its control and day matter to the result.
        (friendliness::only_required_fields(self.settings.level) && !starts_a_study(&whole.verb))
            .then(|| friendliness::required_only(whole))
            .flatten()
            .unwrap_or_else(|| whole.clone())
    }

    fn submit_form(
        &mut self,
        app: &mut DemoApp,
        journal: &Journal,
        route: &FormRoute,
        at: Option<u64>,
        values: &[String],
    ) -> Reply {
        let (whole, back) = match self.find_form(app, route, at) {
            Ok(found) => found,
            Err(error) => return Reply::page(error_page(&error, &self.home(at))),
        };
        if whole.verb == MEASURE_VERB {
            if !measured(&whole).is_empty() {
                return self.take_reading(app, journal, &whole, route, at, values);
            }
            // Of what was chosen: the measuring sheet of that.
            let chosen = values.first().filter(|id| !id.is_empty()).cloned();
            if chosen.is_none() {
                return self.show_form(app, route, at, values, Some("choose of what"));
            }
            let mut sheet = route.clone();
            if let FormRoute::Page { select, .. } | FormRoute::Easy { select, .. } = &mut sheet {
                *select = chosen;
            }
            return Reply::redirect(self.form_path(at, &sheet));
        }
        if starts_a_study(&whole.verb) {
            if self.study.is_some() {
                return Reply::redirect(self.study_path());
            }
            let mut values = values.to_vec();
            values.resize(whole.fields().len(), String::new());
            let started = whole
                .command_line(&values)
                .and_then(|line| app.gage_session(&line, &today()));
            return match started {
                Ok(session) => {
                    self.study = Some(session);
                    Reply::redirect(self.study_path())
                }
                Err(refusal) => self.show_form(app, route, at, &values, Some(&refusal)),
            };
        }
        // A report form is answered with the file itself: nothing is recorded.
        if whole.verb == "report" {
            let mut values = values.to_vec();
            values.resize(whole.fields().len(), String::new());
            let made = whole.command_line(&values).and_then(|line| {
                match open_eqms_demo::cli::split_command_line(&line)?.as_slice() {
                    [_, kind, of, recipient] => {
                        let to = recipient.strip_prefix("--for=").unwrap_or_default();
                        app.sending_to(to, |app| app.report(kind, of, None))
                    }
                    _ => Err("say what the report is of".to_owned()),
                }
            });
            return match made {
                Ok((name, bytes)) => Reply::pdf(&name, bytes),
                Err(refusal) => self.show_form(app, route, at, &values, Some(&refusal)),
            };
        }
        let form = self.asked_form(&whole);
        let mut values = values.to_vec();
        values.resize(form.fields().len(), String::new());
        let mut line = match form.command_line(&values) {
            Ok(line) => line,
            Err(refusal) => return self.show_form(app, route, at, &values, Some(&refusal)),
        };
        if form != whole {
            if let Some(with_defaults) = friendliness::line_with_defaults(&whole, &values) {
                line = with_defaults;
            }
        }
        let before = app.history_last_position();
        let lines = easy_lines(app, route);
        let (text, ok) = session::run_line(app, journal, &line);
        // Something was written even though saving it failed: do not offer it again.
        if ok || app.history_last_position() != before {
            self.notice = Some((text, ok));
            // As in the window: a line that did not exist before is what was just made.
            if let FormRoute::Easy { area, .. } = route {
                if let Some(new) = easy_lines(app, route)
                    .into_iter()
                    .find(|id| !lines.contains(id))
                {
                    return Reply::redirect(self.easy_path(area, Some(&new)));
                }
            }
            return Reply::redirect(back);
        }
        let why = text.lines().skip(1).collect::<Vec<_>>().join(" ");
        self.show_form(app, route, at, &values, Some(&why))
    }

    /// The easy view of an area, narrowed to `filter` when that is not empty.
    fn render_easy(
        &mut self,
        app: &mut DemoApp,
        area: &str,
        select: Option<String>,
        filter: &str,
    ) -> String {
        let notice = self.notice.take();
        let home = self.home(None);
        let Some(index) = EASY_AREAS.iter().position(|(id, _)| *id == area) else {
            return error_page(&format!("{area} is not an area of the easy view"), &home);
        };
        let state = ViewState {
            simple: true,
            easy_area: index,
            easy_select: select,
            filter: filter.to_owned(),
            ..ViewState::default()
        };
        let sheet = match crate::found_worksheet(app, &state) {
            Ok(sheet) => sheet,
            Err(error) => return error_page(&error, &home),
        };
        let news = if area == "home" {
            app.buzz_news(4, state.cartoon)
        } else {
            Vec::new()
        };
        let picked = sheet.selected.clone();
        let easy = EasyHtml {
            worksheet: &sheet,
            area,
            news: &news,
            area_url: &|area| self.easy_path(area, None),
            row_url: &|id| self.easy_path(area, Some(id)),
            form_url: &|button| {
                self.form_path(
                    None,
                    &FormRoute::Easy {
                        area: area.to_owned(),
                        select: picked.clone(),
                        index: button,
                    },
                )
            },
            find: FindBox {
                url: format!("/{}/find", self.token),
                view: self.easy_path(area, picked.as_deref()),
                text: filter.to_owned(),
            },
            full_url: format!("{home}p/home/-"),
            notice,
        };
        let href = |object: &str, layer: Option<&str>, select: Option<&str>| {
            self.path_for(&ViewState {
                centre: Some(object.to_owned()),
                layer: layer.map(str::to_owned),
                select: select.map(str::to_owned),
                ..ViewState::default()
            })
        };
        render_easy_html(&easy, &home, &href)
    }

    /// The window's "Past state" switch and slider for the view shown.
    fn history_links(&self, state: &ViewState, last: u64) -> HistoryLinks {
        let at_position = |at: Option<u64>| {
            self.path_for(&ViewState {
                at,
                ..state.clone()
            })
        };
        let shown = state.at.unwrap_or(last);
        HistoryLinks {
            at: state.at,
            last,
            past_url: at_position(Some(last)),
            now_url: at_position(None),
            earlier_url: at_position(Some(shown.saturating_sub(1).max(1))),
            later_url: at_position(Some(shown.saturating_add(1).min(last.max(1)))),
            goto_url: format!("/{}/goto", self.token),
            view: at_position(state.at),
            at_template: at_position(Some(u64::MAX)).replace(&u64::MAX.to_string(), "{at}"),
        }
    }

    fn render(&mut self, app: &mut DemoApp, state: &ViewState) -> String {
        let at = state.at;
        let notice = self.notice.take();
        let home = self.home(at);
        let href = |object: &str, layer: Option<&str>, select: Option<&str>| {
            self.path_for(&ViewState {
                centre: Some(object.to_owned()),
                layer: layer.map(str::to_owned),
                select: select.map(str::to_owned),
                at,
                ..ViewState::default()
            })
        };
        let page_url = |id: &str, select: Option<&str>| {
            self.path_for(&ViewState {
                page: Some(id.to_owned()),
                page_select: select.map(str::to_owned),
                at,
                ..ViewState::default()
            })
        };
        let history = self.history_links(state, app.history_last_position());
        let recent = if state.page.is_some() {
            app.recent_changes(60)
        } else {
            Vec::new()
        };
        let page_name = state.page.clone().unwrap_or_default();
        let page_select = state.page_select.clone();
        let form_url = |verb: &str| {
            self.form_path(
                at,
                &FormRoute::Page {
                    page: page_name.clone(),
                    select: page_select.clone(),
                    verb: verb.to_owned(),
                },
            )
        };
        let commands = |forms: Vec<(String, String)>| HtmlCommands {
            run_url: format!("/{}/run", self.token),
            prefill_url: format!("/{}/prefill", self.token),
            container: Some(ContainerLinks {
                export_url: format!("/{}/export", self.token),
                journal_url: format!("/{}/journal", self.token),
                import_url: format!("/{}/import", self.token),
                html_url: format!("/{}/export-html", self.token),
                connections_url: format!("/{}/connections", self.token),
                reports: {
                    let report = |what: &str| format!("/{}/report/{what}", self.token);
                    let mut links = Vec::new();
                    if let Some(page) = &state.page {
                        let select = state.page_select.as_deref().unwrap_or("-");
                        links.push((
                            "This page as PDF".to_owned(),
                            report(&format!("page/{page}/{select}")),
                        ));
                    }
                    if let Some(record) = &state.page_select {
                        links.push((
                            "Selected record as PDF".to_owned(),
                            report(&format!("record/{record}")),
                        ));
                    }
                    links.push((
                        "Minutes of the claims team (latest) as PDF".to_owned(),
                        report("minutes/latest"),
                    ));
                    links.push((
                        "Report for the management as PDF".to_owned(),
                        report("management/all"),
                    ));
                    links.push(("Slides of the same as PDF".to_owned(), report("slides/all")));
                    links.push((
                        "Report or slides: choose the sections".to_owned(),
                        format!("/{}/choose-report", self.token),
                    ));
                    links
                },
            }),
            back: self.path_for(state),
            page_url: &page_url,
            shown: state
                .page
                .clone()
                .map(|page| (page, state.page_select.clone())),
            workspace_url: home.clone(),
            form_url: &form_url,
            forms,
            notice: notice.clone(),
            history: Some(history.clone()),
            find: state.page.as_ref().map(|_| FindBox {
                url: format!("/{}/find", self.token),
                view: self.path_for(state),
                text: state.filter.clone(),
            }),
            recent: recent.clone(),
        };
        let start_forms = |app: &mut DemoApp| {
            app.workspace_start_forms(at.map(|position| position.to_string()).as_deref())
                .unwrap_or_default()
                .iter()
                .enumerate()
                .filter(|(_, form)| {
                    open_eqms_demo::actions::start_form_belongs(state.page.as_deref(), &form.verb)
                })
                .map(|(index, form)| {
                    (
                        form.label.clone(),
                        self.form_path(at, &FormRoute::Start { index }),
                    )
                })
                .collect::<Vec<_>>()
        };
        if let Some(id) = &state.page {
            let position = at.map(|position| position.to_string());
            // As in the window: what cannot be picked on a page shows it without a pick.
            let built = app
                .page_at(id, state.page_select.as_deref(), position.as_deref())
                .or_else(|_| app.page_at(id, None, position.as_deref()));
            return match built {
                Ok(mut page) => {
                    for table in &mut page.tables {
                        *table = table.filtered(&state.filter);
                    }
                    let forms = start_forms(app);
                    render_start_html(&page, &home, &href, Some(&commands(forms)))
                }
                Err(error) => error_page(&error, &home),
            };
        }
        let (start, workspace) = build(app, state);
        match (workspace, start) {
            (Some(Ok(workspace)), _) => {
                let forms = workspace
                    .actions
                    .iter()
                    .enumerate()
                    .map(|(index, form)| {
                        (
                            form.label.clone(),
                            self.form_path(
                                at,
                                &FormRoute::Object {
                                    centre: workspace.object_id.clone(),
                                    index,
                                },
                            ),
                        )
                    })
                    .collect();
                render_workspace_html(&workspace, &home, &href, Some(&commands(forms)))
            }
            (Some(Err(error)), _) | (None, Err(error)) => error_page(&error, &home),
            (None, Ok(page)) => {
                let forms = start_forms(app);
                render_start_html(&page, &home, &href, Some(&commands(forms)))
            }
        }
    }
}

/// The lines of the easy view area a form belongs to; none for other forms.
fn easy_lines(app: &mut DemoApp, route: &FormRoute) -> Vec<String> {
    let FormRoute::Easy { area, .. } = route else {
        return Vec::new();
    };
    app.easy_area_sheet(area, None)
        .map(|sheet| sheet.table.rows.into_iter().map(|row| row.id).collect())
        .unwrap_or_default()
}

/// What a page keeps selected after a form is saved: the selection it was opened with.
fn select_for_back(route: &FormRoute) -> Option<String> {
    match route {
        FormRoute::Page { select, .. } => select.clone(),
        _ => None,
    }
}

struct Reply {
    status: &'static str,
    body: Vec<u8>,
    location: Option<String>,
    plain: bool,
    /// The name of the file a browser saves the body as, for a download.
    download: Option<String>,
    /// A kind of content of its own (a PDF), instead of text or HTML.
    content_type: Option<&'static str>,
}

impl Reply {
    fn page(body: String) -> Self {
        Self {
            status: "200 OK",
            body: body.into_bytes(),
            location: None,
            plain: false,
            download: None,
            content_type: None,
        }
    }

    fn text(status: &'static str, body: &str) -> Self {
        Self {
            status,
            body: body.as_bytes().to_vec(),
            location: None,
            plain: false,
            download: None,
            content_type: None,
        }
    }

    /// A text file of a kind of its own that the browser saves instead of showing.
    fn download_as(name: &str, content_type: &'static str, body: String) -> Self {
        Self {
            content_type: Some(content_type),
            ..Self::download(name, body)
        }
    }

    fn download(name: &str, body: String) -> Self {
        Self {
            status: "200 OK",
            body: body.into_bytes(),
            location: None,
            plain: true,
            download: Some(name.to_owned()),
            content_type: None,
        }
    }

    /// A PDF the browser saves or shows.
    fn pdf(name: &str, body: Vec<u8>) -> Self {
        Self {
            status: "200 OK",
            body,
            location: None,
            plain: false,
            download: Some(name.to_owned()),
            content_type: Some("application/pdf"),
        }
    }

    fn plain(status: &'static str, body: &str) -> Self {
        Self {
            plain: true,
            ..Self::text(status, body)
        }
    }

    fn redirect(location: String) -> Self {
        Self {
            status: "303 See Other",
            body: Vec::new(),
            location: Some(location),
            plain: false,
            download: None,
            content_type: None,
        }
    }
}

fn error_page(error: &str, home: &str) -> String {
    format!(
        "<!DOCTYPE html><meta charset=\"utf-8\"><title>Open-EQMS</title><p>{}</p><p><a href=\"{home}\">Objects</a></p>",
        error.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_eqms_demo::cli;
    use std::io::Read;

    const DATA: &str = r#"define-level System 1
add-subject "Cooling line" System
define-characteristic "Water temperature" --kind=process --value-space=quantitative --unit=C
assign-characteristic q-0003 q-0002 --role=controlled --requirement="20-30 C"
add-failure-mode q-0004 "Temperature too high" --effect="Soft <parts>" --effect-level=end --severity=7"#;

    fn app() -> DemoApp {
        let mut app = DemoApp::new();
        for line in DATA.lines() {
            let output = cli::run_command(&mut app, &cli::split_command_line(line).unwrap());
            assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
        }
        app
    }

    thread_local! {
        /// The journal the commands of a test are recorded in; fresh for each test.
        static JOURNAL: Journal = {
            let path = std::env::temp_dir().join(format!(
                "open-eqms-html-test-{}-{:?}.journal",
                std::process::id(),
                std::thread::current().id()
            ));
            let _ = std::fs::remove_file(&path);
            Journal::at(path)
        };
    }

    /// Sends one request from another thread while this thread polls the server.
    fn fetch(server: &mut HtmlServer, app: &mut DemoApp, request: String) -> String {
        let address = server.base.trim_start_matches("http://").to_owned();
        let client = std::thread::spawn(move || {
            let mut stream = TcpStream::connect(address).unwrap();
            stream.write_all(request.as_bytes()).unwrap();
            let mut response = Vec::new();
            stream.read_to_end(&mut response).unwrap();
            String::from_utf8_lossy(&response).into_owned()
        });
        while !client.is_finished() {
            JOURNAL.with(|journal| server.poll(app, journal));
            std::thread::sleep(Duration::from_millis(5));
        }
        client.join().unwrap()
    }

    fn get(server: &mut HtmlServer, app: &mut DemoApp, path: &str) -> String {
        let host = format!("127.0.0.1:{}", server.port);
        fetch(
            server,
            app,
            format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n"),
        )
    }

    /// Writes some pages of the browser view as files to look at: `OPEN_EQMS_SNAPSHOT_DIR`.
    #[test]
    #[ignore = "writes files to look at; needs OPEN_EQMS_SNAPSHOT_DIR"]
    fn write_the_pages_to_look_at() {
        let Ok(dir) = std::env::var("OPEN_EQMS_SNAPSHOT_DIR") else {
            return;
        };
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        for (page, at) in [
            ("home", "home/-"),
            ("projectdocs", "projectdocs/-"),
            ("layouts", "layouts/-"),
            ("summary", "layouts/systemchars_summary"),
            ("sheet", "layouts/dfmea_sheet"),
            ("board", "layouts/systemchars_cards"),
        ] {
            let body = get(&mut server, &mut app, &format!("/{token}/now/p/{at}"));
            let html = body.split("\r\n\r\n").nth(1).unwrap_or_default();
            std::fs::write(format!("{dir}/{page}.html"), html).unwrap();
        }
    }

    #[test]
    fn the_header_menus_lead_somewhere_and_the_theme_is_kept() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let page = get(
            &mut server,
            &mut app,
            &format!("/{token}/now/p/dashboard/-"),
        );
        assert!(page.contains("Records open and finished"), "{page}");
        for verb in [
            "add-claim",
            "add-record_nonconformity",
            "add-record_capa",
            "add-record_audit",
            "add-record_project",
        ] {
            let path = format!("/{token}/now/f/dashboard/-/{verb}");
            assert!(page.contains(&path), "{path}");
            let form = get(&mut server, &mut app, &path);
            assert!(
                form.contains("<form") && !form.contains("has no form"),
                "{form}"
            );
        }
        let chosen = themed(
            b"<html lang=\"en\"><input value=\"__THEME_BACK__\">".to_vec(),
            Some("light"),
            "/a/now/",
        );
        assert_eq!(
            chosen,
            b"<html lang=\"en\" class=\"theme-light\"><input value=\"/a/now/\">"
        );
    }

    #[test]
    fn serves_the_workspace_as_html_behind_a_token() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        assert!(server.base.starts_with("http://127.0.0.1:"));

        let state = ViewState {
            centre: Some("q-0004".to_owned()),
            layer: Some("fmea".to_owned()),
            select: Some("q-0005".to_owned()),
            at: None,
            ..ViewState::default()
        };
        let path = server.path_for(&state);
        assert_eq!(server.parse(&path), Some(state));

        let token = server.token.clone();
        let page = get(&mut server, &mut app, &path);
        assert!(page.starts_with("HTTP/1.1 200 OK"), "{page}");
        assert!(page.contains("Water temperature @ Cooling line"));
        assert!(page.contains("class=\"on\">FMEA (1)"));
        assert!(page.contains("Soft &lt;parts&gt;"), "data is escaped");
        assert!(page.contains("Inspect q-0005"));
        assert!(!page.contains("<script"), "no scripts");

        let start = get(&mut server, &mut app, &format!("/{}/now/", token));
        assert!(start.contains("Cooling line"));
        let past = get(&mut server, &mut app, &format!("/{}/2/w/q-0004/-/-", token));
        assert!(
            past.contains("q-0004 is not a quality.assignment"),
            "{past}"
        );

        // A menu page is served too, with its selection and past state.
        let page_state = ViewState {
            page: Some("pfmea".to_owned()),
            ..ViewState::default()
        };
        let path = server.path_for(&page_state);
        assert_eq!(server.parse(&path), Some(page_state));
        let served = get(&mut server, &mut app, &path);
        assert!(
            served.contains("PFMEA</h2>") && served.contains("data:image/png;base64,"),
            "{served}"
        );
        let home_page = get(&mut server, &mut app, &format!("/{}/now/p/home/-", token));
        assert!(home_page.contains("Command center</h2>"), "{home_page}");
        let unknown = get(&mut server, &mut app, &format!("/{}/now/p/nope/-", token));
        assert!(unknown.contains("there is no page nope"), "{unknown}");

        let wrong_token = get(&mut server, &mut app, "/0000/now/");
        assert!(wrong_token.starts_with("HTTP/1.1 404"));
        let odd = get(&mut server, &mut app, &format!("/{}/now/w/<x>/-/-", token));
        assert!(odd.starts_with("HTTP/1.1 404"));
        let host = format!("127.0.0.1:{}", server.port);
        let put = fetch(
            &mut server,
            &mut app,
            format!("PUT /{token}/now/ HTTP/1.1\r\nHost: {host}\r\n\r\n"),
        );
        assert!(put.starts_with("HTTP/1.1 405"));
        let foreign = fetch(
            &mut server,
            &mut app,
            format!("GET /{token}/now/ HTTP/1.1\r\nHost: evil.example\r\n\r\n"),
        );
        assert!(foreign.starts_with("HTTP/1.1 403"), "{foreign}");
    }

    fn post(
        server: &mut HtmlServer,
        app: &mut DemoApp,
        path: &str,
        body: &str,
        origin: Option<&str>,
    ) -> String {
        let host = format!("127.0.0.1:{}", server.port);
        let origin = origin
            .map(|origin| format!("Origin: {origin}\r\n"))
            .unwrap_or_default();
        fetch(
            server,
            app,
            format!(
                "POST {path} HTTP/1.1\r\nHost: {host}\r\n{origin}Content-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            ),
        )
    }

    fn location(response: &str) -> String {
        response
            .lines()
            .find_map(|line| line.strip_prefix("Location: "))
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn the_easy_view_works_in_a_browser_from_an_empty_application() {
        let mut app = DemoApp::new();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();

        // The window in its easy view opens the browser there, too.
        let state = ViewState {
            simple: true,
            easy_area: 1,
            ..ViewState::default()
        };
        assert_eq!(
            server.url_for(&state),
            format!("{}/{token}/now/e/risks/-", server.base)
        );

        let home = get(&mut server, &mut app, &format!("/{token}/now/e/home/-"));
        assert!(home.starts_with("HTTP/1.1 200 OK"), "{home}");
        for (id, name) in EASY_AREAS {
            assert!(home.contains(&format!("/{token}/now/e/{id}/-")), "{id}");
            assert!(home.contains(name), "{name}");
        }
        assert!(home.contains("Buzz news") && home.contains("Full view"));
        assert!(!home.contains("<script"));

        // The first task of the risk list: its form, then a line that is picked at once.
        let risks = get(&mut server, &mut app, &format!("/{token}/now/e/risks/-"));
        let button = format!("/{token}/now/ef/risks/-/0");
        assert!(risks.contains(&button), "{risks}");
        let form = get(&mut server, &mut app, &button);
        assert!(
            form.contains("<h1>") && form.contains("name=\"f0\""),
            "{form}"
        );
        let saved = post(
            &mut server,
            &mut app,
            &button,
            "f0=Bracket&f1=Welding",
            None,
        );
        let to = location(&saved);
        assert!(to.contains("/now/e/risks/q-"), "{saved}");
        let line = get(&mut server, &mut app, &to);
        assert!(
            line.contains("class=\"picked\"") && line.contains("Bracket"),
            "{line}"
        );
        assert!(line.contains("Selected line"));

        // "Find" narrows the list, and clearing it brings the lines back.
        let view = to.clone();
        let none = post(
            &mut server,
            &mut app,
            &format!("/{token}/find"),
            &format!("view={view}&text=nothing+like+this"),
            None,
        );
        assert!(none.contains("Nothing matches"), "{none}");
        let found = post(
            &mut server,
            &mut app,
            &format!("/{token}/find"),
            &format!("view={view}&text=brack"),
            None,
        );
        assert!(found.contains("Bracket") && found.contains("value=\"brack\""));

        // A button that does not apply, and an area that is not there, say so.
        let wrong = get(
            &mut server,
            &mut app,
            &format!("/{token}/now/ef/risks/-/99"),
        );
        assert!(wrong.contains("does not apply"), "{wrong}");
        let none = get(&mut server, &mut app, &format!("/{token}/now/e/nowhere/-"));
        assert!(none.contains("not an area"), "{none}");
    }

    #[test]
    fn the_past_state_and_find_work_on_a_page_in_a_browser() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let last = app.history_last_position();
        let now = format!("/{token}/now/p/pfmea/-");

        let page = get(&mut server, &mut app, &now);
        let latest = format!("/{token}/{last}/p/pfmea/-");
        assert!(
            page.contains(&latest) && page.contains("Past state"),
            "{page}"
        );

        let past = get(&mut server, &mut app, &latest);
        assert!(past.contains(&format!("Past state: step {last} of {last}.")));
        assert!(past.contains(&format!("/{token}/{}/p/pfmea/-", last - 1)));
        assert!(past.contains(&now), "the way back to now");

        // A step typed in is gone to, and one past the end is the last one.
        let to = |server: &mut HtmlServer, app: &mut DemoApp, step: u64| {
            location(&post(
                server,
                app,
                &format!("/{token}/goto"),
                &format!("position={step}&view={latest}"),
                None,
            ))
        };
        assert_eq!(
            to(&mut server, &mut app, 2),
            format!("/{token}/2/p/pfmea/-")
        );
        assert_eq!(to(&mut server, &mut app, 999), latest);

        // Nothing is changed in the past: a button of the page says why.
        let refused = get(&mut server, &mut app, &format!("/{token}/2/ef/risks/-/0"));
        assert!(refused.contains("leave the past state"), "{refused}");

        // "Find" keeps the rows of the list that hold the word.
        for name in ["Alpha Plastics", "Beta Metals"] {
            let line = format!("add-record supplier \"{name}\"");
            let args = cli::split_command_line(&line).unwrap();
            assert_eq!(cli::run_command(&mut app, &args).exit_code, 0, "{line}");
        }
        let list = format!("/{token}/now/p/suppliers/-");
        let whole = get(&mut server, &mut app, &list);
        assert!(whole.contains("Alpha Plastics") && whole.contains("Beta Metals"));
        let narrowed = post(
            &mut server,
            &mut app,
            &format!("/{token}/find"),
            &format!("view={list}&text=beta"),
            None,
        );
        // As in the window, the list is narrowed; the picked record's panel stays.
        assert!(
            narrowed.contains("(1 of 2 shown for &quot;beta&quot;)"),
            "{narrowed}"
        );
    }

    /// A development aid: `OPEN_EQMS_SERVE=<file>` and `OPEN_EQMS_CARTOONS=<folder>`, then
    /// `cargo test -p open-eqms-desktop serves_for_a_look -- --ignored` serves the pages for
    /// five minutes and writes the address into the file. `OPEN_EQMS_EMPTY=1` serves the
    /// easy view of an application with nothing in it, as a new user meets it.
    #[test]
    fn the_browser_lays_itself_out_like_the_window() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let last = app.history_last_position();

        // The full view: the menu beside the page, and the view switch in the header.
        let full = get(&mut server, &mut app, &format!("/{token}/now/p/dfmea/-"));
        assert!(full.contains("<nav class=\"side\""), "{full}");
        assert!(full.contains("Simple view"), "{full}");

        // The easy view: no menu; the header leads back to the full view.
        let easy = get(&mut server, &mut app, &format!("/{token}/now/e/home/-"));
        assert!(!easy.contains("<nav class=\"side\""), "{easy}");
        assert!(easy.contains("Full view"), "{easy}");

        // A page that is not about one object shows the latest changes of everything.
        assert!(full.contains("class=\"timeline\""), "{full}");

        // A button of the easy view opens its form in the easy layout too.
        let form = get(
            &mut server,
            &mut app,
            &format!("/{token}/now/ef/operations/-/0"),
        );
        assert!(!form.contains("<nav class=\"side\""), "{form}");

        // An object's page: the actions under the Context, the timeline dots as links to the
        // past, the command line in its own bar.
        let page = get(&mut server, &mut app, &format!("/{token}/now/w/q-0004/-/-"));
        assert!(page.contains("class=\"cols ws\""), "{page}");
        assert!(page.contains("class=\"timeline\""), "{page}");
        assert!(page.contains("class=\"term\""), "{page}");
        let dot = page.split("class=\"dot").nth(1).expect("a dot");
        let at = dot
            .split("href=\"/")
            .nth(1)
            .and_then(|rest| rest.split('/').nth(1))
            .expect("the position of the dot");
        assert!(
            at.parse::<u64>().is_ok_and(|at| (1..=last).contains(&at)),
            "{at}"
        );
        let past = get(
            &mut server,
            &mut app,
            &format!("/{token}/{at}/w/q-0004/-/-"),
        );
        assert!(past.contains("Past state: step"), "{past}");
    }

    #[test]
    #[ignore = "serves the browser pages for a while, to look at them"]
    fn serves_for_a_look() {
        let target = std::env::var("OPEN_EQMS_SERVE").expect("OPEN_EQMS_SERVE");
        let mut app = app();
        let line = r#"add-record tolerance "Own A" --over=0 --upto=10 --plus=0,25"#;
        let args = cli::split_command_line(line).unwrap();
        assert_eq!(cli::run_command(&mut app, &args).exit_code, 0);
        // Some records to look at: the data of the window's snapshot and a rising series.
        let mut app = crate::snapshot::sample_app().0;
        let rising = (0..14).map(|i| {
            format!(
                "record-value q-0012 {} --basis=measured --reference=TC-3",
                22 + i / 2
            )
        });
        for line in rising {
            let args = cli::split_command_line(&line).unwrap();
            assert_eq!(cli::run_command(&mut app, &args).exit_code, 0, "{line}");
        }
        let machine = r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#;
        let stops = ["2026-11-01", "2026-11-11", "2026-12-01"]
            .map(|date| format!("report-downtime asset-0002 30 --reason=breakdown --date={date}"));
        let registers = [
            r#"add-record budget Tooling --period=2026 --budgeted=40000 --actual=46500"#,
            r#"add-record budget Training --period=2027 --budgeted=8000 --actual=5200"#,
            r#"add-record investment "Second press" --amount=120000 --saving=30000"#,
            r#"add-record supplier "Alpha Plastics" --code=S-01 --rating=c --late=2"#,
            r#"add-record prospect "Acme Tools" --country=SI --contact="Ana Novak" --source=fair --step="Send offer" --next=2027-02-01 --owner=Person-A"#,
            r#"add-record prospect "Beta Metals" --source=referral"#,
            r#"add-record lead "Line for Acme" --customer="Acme Tools" --value=120000 --owner=Person-A"#,
            r#"add-record lead "Spare parts" --customer="Beta Metals" --value=15000"#,
            r#"add-record quotation "RFQ 7" --customer="Acme Tools" --price=118000"#,
            r#"add-record investor "Angel A" --kind=business_angel --round=Seed --amount=100000 --committed=40000 --next=2027-03-01"#,
            r#"add-record investor "Fund B" --kind=venture_fund --round=Seed --amount=250000"#,
            r#"add-record communication "2026-12-07 08:15 Ana Novak: Claim q-0018" --kind=email --date=2026-12-07 --time=08:15 --from="Ana Novak" --about="q-0018 q-0017" --excerpt="The part is soft.""#,
            r#"add-record communication "2026-12-08 09:00 Person-A: Reply" --kind=email --date=2026-12-08 --time=09:00 --from=Person-A --about="q-0018" --attachments="8d.pdf""#,
        ]
        .map(str::to_owned);
        let first = std::iter::once(machine.to_owned()).chain(stops);
        for line in first.chain(registers) {
            let args = cli::split_command_line(&line).unwrap();
            assert_eq!(cli::run_command(&mut app, &args).exit_code, 0, "{line}");
        }
        let empty = std::env::var_os("OPEN_EQMS_EMPTY").is_some();
        if empty {
            app = DemoApp::new();
        }
        let mut server = HtmlServer::start().unwrap();
        server.panel = crate::cartoon_panel::html(open_eqms_demo::cartoons::cartoon_for(4));
        let state = ViewState {
            page: Some("finance".to_owned()),
            simple: empty,
            ..ViewState::default()
        };
        // A connections file of its own, so that the person's own is never shown or changed.
        server.connections_file =
            Some(std::env::temp_dir().join(format!("oeqms-look-links-{}", std::process::id())));
        std::fs::write(target, server.url_for(&state)).unwrap();
        let path = std::env::temp_dir().join(format!("oeqms-look-{}", std::process::id()));
        let journal = Journal::at(path);
        for _ in 0..3000 {
            server.poll(&mut app, &journal);
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }

    #[test]
    fn a_gauge_types_its_readings_into_the_browser() {
        let mut app = DemoApp::new();
        for line in crate::snapshot::DATA
            .lines()
            .chain([r#"add-equipment "Calliper" --class=measuring_equipment"#])
        {
            let args = cli::split_command_line(line).unwrap();
            assert_eq!(cli::run_command(&mut app, &args).exit_code, 0, "{line}");
        }
        let gauge = app.measure_sheet("q-0012").unwrap().gauges[0].0.clone();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let path = format!("/{token}/now/f/spc/q-0012/measure");
        let sheet = get(&mut server, &mut app, &path);
        assert!(sheet.contains("Measure: Water temperature"), "{sheet}");
        assert!(sheet.contains("autofocus") && !sheet.contains("<script"));

        let before = app.history_last_position();
        let body = format!("f1={gauge}&f2=2026-12-14&f3=LOT+7%2F26&f0=%2B024%2C5");
        let origin = server.base.clone();
        let answer = post(&mut server, &mut app, &path, &body, Some(&origin));
        assert_eq!(location(&answer), path, "{answer}");
        assert_eq!(app.history_last_position(), before + 1);
        let sheet = get(&mut server, &mut app, &path);
        assert!(sheet.contains("recorded value 24.5 on q-0012"), "{sheet}");
        // The gauge and the day stay chosen for the next reading.
        assert!(sheet.contains(&format!("value=\"{gauge}\" selected")));
        assert!(sheet.contains("value=\"2026-12-14\""));
        // So does the part, which the list of values names.
        assert!(sheet.contains("value=\"LOT 7/26\""), "{sheet}");
        assert!(sheet.contains("<td>LOT 7/26</td>"), "{sheet}");

        // The measurement reports come as files, of a characteristic or of a part.
        let before_report = app.history_last_position();
        for (button, chosen, file) in [
            ("report-record", "q-0012", "measurement-q-0012.pdf"),
            ("report-batch", "LOT+7%2F26", "batch-LOT-7-26.pdf"),
        ] {
            let form = format!("/{token}/now/f/spc/q-0012/{button}");
            let asked = get(&mut server, &mut app, &form);
            assert!(asked.contains("<button>Make the PDF</button>"), "{asked}");
            let answer = post(
                &mut server,
                &mut app,
                &form,
                &format!("f0={chosen}&f1=owner"),
                Some(&origin),
            );
            assert!(answer.contains(&format!("filename=\"{file}\"")), "{answer}");
        }
        assert_eq!(app.history_last_position(), before_report);

        // What is no reading records nothing and says why.
        let body = format!("f1={gauge}&f2=2026-12-14&f0=twelve");
        post(&mut server, &mut app, &path, &body, Some(&origin));
        let sheet = get(&mut server, &mut app, &path);
        assert!(sheet.contains("notice bad") && sheet.contains("is not a reading"));
        assert_eq!(app.history_last_position(), before + 1);
    }

    #[test]
    fn a_gage_study_is_measured_in_the_browser() {
        let mut app = DemoApp::new();
        for line in crate::snapshot::DATA
            .lines()
            .chain([r#"add-equipment "Calliper" --class=measuring_equipment"#])
        {
            let args = cli::split_command_line(line).unwrap();
            assert_eq!(cli::run_command(&mut app, &args).exit_code, 0, "{line}");
        }
        let gauge = app.measure_sheet("q-0012").unwrap().gauges.pop().unwrap().0;
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let origin = server.base.clone();
        let form = format!("/{token}/now/f/msa/-/measure-study");
        let study = format!("/{token}/study");
        let asked = get(&mut server, &mut app, &form);
        assert!(asked.contains("Measure a study") && asked.contains("<button>Start</button>"));
        // Title, gauge, appraisers, parts, trials; then control, date and tolerance.
        let body = format!("f0=Trial+run&f1={gauge}&f2=2&f3=2&f4=2&f5=&f6=2026-12-14&f7=");
        let answer = post(&mut server, &mut app, &form, &body, Some(&origin));
        assert_eq!(location(&answer), study, "{answer}");
        // "Measure study" now leads back to the one under way.
        let answer = get(&mut server, &mut app, &form);
        assert_eq!(location(&answer), study, "{answer}");

        let before = app.history_last_position();
        let send = |server: &mut HtmlServer, app: &mut DemoApp, body: &str| {
            let answer = post(server, app, &study, body, Some(&origin));
            location(&answer)
        };
        for value in ["10", "20", "99", "11", "21", "10", "19", "12", "20"] {
            assert_eq!(
                send(&mut server, &mut app, &format!("do=enter&reading={value}")),
                study
            );
            // A mistyped one is taken back and measured again.
            if value == "99" {
                send(&mut server, &mut app, "do=back");
            }
        }
        let page = get(&mut server, &mut app, &study);
        assert!(page.contains("Every reading is in"), "{page}");
        assert!(!page.contains("<script"));
        assert_eq!(app.history_last_position(), before);
        let after = send(&mut server, &mut app, "do=save");
        assert_eq!(after, format!("/{token}/now/p/msa/-"));
        assert_eq!(app.history_last_position(), before + 1);
        let page = get(&mut server, &mut app, &after);
        assert!(page.contains("Trial run"), "{page}");

        // Parts judged OK or not OK go the same way, without a gauge.
        let form = format!("/{token}/now/f/msa/-/measure-attribute");
        let asked = get(&mut server, &mut app, &form);
        assert!(asked.contains("Answer an attribute study"), "{asked}");
        // Title, appraisers, parts, trials; then gauge, control and date.
        let body = "f0=Looks&f1=1&f2=5&f3=2&f4=&f5=&f6=2026-12-14";
        let answer = post(&mut server, &mut app, &form, body, Some(&origin));
        assert_eq!(location(&answer), study, "{answer}");
        assert!(get(&mut server, &mut app, &study).contains(">Not OK"));
        // What the five parts are, the last one bad; then one appraiser, twice.
        for value in ["1", "1", "1", "1", "0"].repeat(3) {
            assert_eq!(
                send(&mut server, &mut app, &format!("do=enter&reading={value}")),
                study
            );
        }
        let before = app.history_last_position();
        send(&mut server, &mut app, "do=save");
        assert_eq!(app.history_last_position(), before + 1);
        let page = get(&mut server, &mut app, &after);
        assert!(page.contains("Attribute studies"), "{page}");
    }

    #[test]
    fn a_box_of_the_graph_moves_the_centre_and_the_centre_leads_to_its_record() {
        let mut app = DemoApp::new();
        for line in crate::snapshot::DATA.lines() {
            let args = cli::split_command_line(line).unwrap();
            assert_eq!(cli::run_command(&mut app, &args).exit_code, 0, "{line}");
        }
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let html = get(
            &mut server,
            &mut app,
            &format!("/{token}/now/p/graph/q-0012"),
        );
        assert!(html.contains("<svg") && !html.contains("<script"));
        assert!(html.contains(&format!("href=\"/{token}/now/p/graph/q-0006\"")));
        assert!(html.contains(&format!("href=\"/{token}/now/w/q-0012/-/-\"")));
    }

    #[test]
    fn a_row_of_a_page_picks_its_record_and_the_picked_one_has_a_card() {
        let mut app = DemoApp::new();
        for line in crate::snapshot::DATA.lines() {
            let args = cli::split_command_line(line).unwrap();
            assert_eq!(cli::run_command(&mut app, &args).exit_code, 0, "{line}");
        }
        let value = "record-value q-0012 25 --basis=measured --reference=TC-3";
        let args = cli::split_command_line(value).unwrap();
        assert_eq!(cli::run_command(&mut app, &args).exit_code, 0);
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        for id in open_eqms_demo::view_model::AVAILABLE_PAGES {
            if let Ok(page) = app.page(id, None) {
                assert_eq!(page.id, id, "a row picks on the page of the address");
            }
        }
        let rows =
            |html: &str, page: &str| html.matches(&format!("/{token}/now/p/{page}/")).count();
        let html = get(&mut server, &mut app, &format!("/{token}/now/p/spc/-"));
        assert!(
            rows(&html, "spc") > 0 && !html.contains("Picked:"),
            "{html}"
        );
        let html = get(&mut server, &mut app, &format!("/{token}/now/p/spc/q-0012"));
        assert!(html.contains("Picked:") && html.contains("Open the card of q-0012"));
        // A line of the command center leads where its "Look at" says, as a click does.
        let page = app.page("home", None).unwrap();
        let (select, to) = page.tables[0]
            .rows
            .iter()
            .find_map(|row| {
                row.cells.iter().find_map(|cell| {
                    let (to, select) = open_eqms_demo::actions::page_link(&cell.plain())?;
                    Some((select?, to))
                })
            })
            .expect("a line that says where to look");
        let html = get(&mut server, &mut app, &format!("/{token}/now/p/home/-"));
        assert!(
            html.contains(&format!("href=\"/{token}/now/p/{to}/{select}\"")),
            "{to} {select}"
        );
    }

    #[test]
    fn every_browser_page_has_the_menu_and_the_search_of_the_window() {
        let mut app = DemoApp::new();
        let args = cli::split_command_line(r#"add-record supplier "Alpha Plastics""#).unwrap();
        assert_eq!(cli::run_command(&mut app, &args).exit_code, 0);
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let html = get(&mut server, &mut app, &format!("/{token}/now/p/home/-"));
        for id in open_eqms_demo::view_model::AVAILABLE_PAGES {
            let link = format!("href=\"/{token}/now/p/{id}/-\"");
            assert!(html.contains(&link), "the menu leads to {id}");
        }
        assert!(html.contains(&format!("action=\"/{token}/search\"")));
        assert!(!html.contains("<script"));
        let found = post(
            &mut server,
            &mut app,
            &format!("/{token}/search"),
            "text=Alpha+Plastics",
            None,
        );
        assert!(found.contains("Search: Alpha Plastics"), "{found}");
        assert!(
            found.contains(&format!("/{token}/now/w/q-0001/")),
            "{found}"
        );
        let refused = post(
            &mut server,
            &mut app,
            &format!("/{token}/search"),
            "text=Alpha+Plastics",
            Some("http://elsewhere.example"),
        );
        assert!(!refused.contains("Search: Alpha"), "{refused}");
    }

    #[test]
    fn the_cartoon_panel_goes_into_pages_only() {
        let page = with_panel(b"<body>x</body></html>".to_vec(), "<aside>P</aside>");
        assert_eq!(page, b"<body>x<aside>P</aside></body></html>");
        assert_eq!(with_panel(b"plain".to_vec(), "P"), b"plain");
    }

    #[test]
    fn every_page_leads_to_its_guidelines_in_the_browser() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let page = get(&mut server, &mut app, &format!("/{token}/now/p/claims/-"));
        assert!(page.contains("Guide: how to work on this page"));
        assert!(page.contains("p/guidelines/claims"), "{page}");
        let guide = get(
            &mut server,
            &mut app,
            &format!("/{token}/now/p/guidelines/claims"),
        );
        assert!(guide.contains("Guidelines: Customer Claims"));
        assert!(guide.contains("Press New claim") && !guide.contains("<script"));
        assert!(!guide.contains("Guide: how to work on this page"));
    }

    #[test]
    fn charts_are_made_in_the_browser_as_in_the_window() {
        let mut app = app();
        for line in [
            r#"add-record nonconformity Burr --date=2026-10-01 --part=Part-1 --quantity=4"#,
            r#"add-record nonconformity Dent --date=2026-11-01 --part=Part-1 --quantity=2"#,
            r#"add-record nonconformity Scratch --date=2026-11-02 --part=Part-2 --quantity=7"#,
        ] {
            let args = cli::split_command_line(line).unwrap();
            assert_eq!(cli::run_command(&mut app, &args).exit_code, 0, "{line}");
        }
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let mut open = |path: String| {
            let html = get(&mut server, &mut app, &path);
            assert!(html.starts_with("HTTP/1.1 200"), "{path}: {html}");
            assert!(!html.contains("<script"));
            html
        };
        let base = format!("/{token}/now/p");
        // From the page to its charts, to another template, to a box of the diagram.
        assert!(open(format!("{base}/nonconformities/-"))
            .contains(&format!("{base}/charts/nonconformities\"")));
        let pareto = open(format!("{base}/charts/nonconformities"));
        assert!(pareto.contains("<svg") && pareto.contains("80 %"));
        let tree = format!("{base}/charts/nonconformities_tree");
        assert!(pareto.contains(&format!("href=\"{tree}\"")));
        let drawn = open(tree.clone());
        let at = drawn
            .find(&format!("{tree}_q-"))
            .expect("a box leads somewhere");
        let link = drawn[at..].split('"').next().unwrap().to_owned();
        assert!(open(link).contains("Open the record"));
        // The form has the columns of the page in it.
        let form = format!("/{token}/now/f/charts/nonconformities_total/add-record-chart");
        assert!(pareto.contains("New chart"));
        let form = open(
            drawn
                .split('"')
                .find(|part| part.contains("/f/charts/") && part.contains("chart"))
                .unwrap_or(&form)
                .to_owned(),
        );
        assert!(form.contains("Quantity") && form.contains("Cause and effect diagram"));
    }

    #[test]
    fn the_reports_are_pdf_downloads_in_the_browser() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        // The page offers them, without a script.
        let page = get(&mut server, &mut app, &format!("/{token}/now/p/claims/-"));
        assert!(page.contains("This page as PDF") && page.contains("Minutes of the claims team"));
        assert!(!page.contains("<script"));
        let pdf = get(
            &mut server,
            &mut app,
            &format!("/{token}/for/owner/report/page/claims/-"),
        );
        assert!(pdf.contains("Content-Type: application/pdf"), "{pdf}");
        assert!(pdf.contains("filename=\"claims.pdf\"") && pdf.contains("%PDF-1.4"));
        // A record of the page, and the minutes before any decision.
        let record = get(
            &mut server,
            &mut app,
            &format!("/{token}/for/owner/report/record/q-9999"),
        );
        assert!(record.starts_with("HTTP/1.1 404"), "{record}");
        let minutes = get(
            &mut server,
            &mut app,
            &format!("/{token}/for/owner/report/minutes/latest"),
        );
        assert!(minutes.starts_with("HTTP/1.1 404") && minutes.contains("no decision"));
        // The report for the management, with its cover and contents.
        assert!(page.contains("Report for the management as PDF"));
        let management = get(
            &mut server,
            &mut app,
            &format!("/{token}/for/owner/report/management/all"),
        );
        assert!(
            management.contains("filename=\"management-report.pdf\"")
                && management.contains("%PDF-1.4"),
            "{management}"
        );
        // The sections can be chosen, without a script.
        let choice = get(&mut server, &mut app, &format!("/{token}/choose-report"));
        assert!(
            choice.contains("name=\"section\" value=\"kpi\" checked"),
            "{choice}"
        );
        assert!(!choice.contains("<script"));
        // Everything as one HTML file, with the container inside.
        assert!(page.contains("Everything as one HTML file"));
        let ask = get(&mut server, &mut app, &format!("/{token}/export-html"));
        assert!(
            ask.contains("Who is it for?")
                && ask.contains(&format!("/{token}/for/outside/export-html"))
                && !ask.contains("<script"),
            "{ask}"
        );
        let all = get(
            &mut server,
            &mut app,
            &format!("/{token}/for/owner/export-html"),
        );
        assert!(
            all.contains("filename=\"open-eqms.html\"")
                && all.contains("Content-Type: text/html")
                && all.contains("id=\"container-download\"")
                && all.contains("id=\"p-claims\""),
            "{}",
            &all[..all.len().min(600)]
        );
        assert!(!all.contains("<script"));
        // Only a kind that exists is a route.
        let other = get(&mut server, &mut app, &format!("/{token}/report/poster/x"));
        assert!(other.starts_with("HTTP/1.1 404"));
    }

    #[test]
    fn the_container_menu_is_in_the_browser_as_downloads_and_file_uploads() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let host = format!("127.0.0.1:{}", server.port);

        // The page offers what the window's Container menu offers, without a script.
        let page = get(&mut server, &mut app, &format!("/{token}/now/"));
        for wanted in [
            "Export shared container (JSON)",
            "Save container (journal)",
            "Import shared container (JSON)",
            "Import Open FMEA container",
            "Import Open PPAP backup",
            "Import measurements (Q-DAS .dfq file)",
            "enctype=\"multipart/form-data\"",
        ] {
            assert!(page.contains(wanted), "{wanted}");
        }
        assert!(!page.contains("<script"));

        // Downloads.
        let export = get(&mut server, &mut app, &format!("/{token}/for/owner/export"));
        assert!(
            export.contains("filename=\"open-eqms-container.json\"")
                && export.contains("\"format\": \"open-eqms-container\""),
            "{export}"
        );
        let saved = get(&mut server, &mut app, &format!("/{token}/journal"));
        assert!(
            saved.contains("filename=\"open-eqms.container\""),
            "{saved}"
        );

        // An Open PPAP backup sent from the page is taken in like the window's menu does.
        let backup = r#"{"app": "open_ppap", "state": {"parts": [{"id": "p1", "part_number": "HUB-9", "part_name": "Hub"}], "subs": []}}"#;
        let boundary = "----test";
        let body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"backup.json\"\r\nContent-Type: application/json\r\n\r\n{backup}\r\n--{boundary}--\r\n"
        );
        let reply = fetch(
            &mut server,
            &mut app,
            format!(
                "POST /{token}/import/ppap HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nContent-Type: multipart/form-data; boundary={boundary}\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            ),
        );
        assert!(reply.starts_with("HTTP/1.1 303"), "{reply}");
        assert!(app
            .find_by_texts("ppap.part", &[("part_number", "HUB-9")])
            .is_some());
        let after = get(&mut server, &mut app, &format!("/{token}/now/"));
        assert!(after.contains("imported the Open PPAP backup"), "{after}");

        // So is a measurement file.
        let measured = "K1001/1 HUB-9\r\nK2002/1 Bore\r\nK2142/1 mm\r\nK0001/1 25.01\r\n";
        let body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"hub.dfq\"\r\nContent-Type: application/octet-stream\r\n\r\n{measured}\r\n--{boundary}--\r\n"
        );
        let reply = fetch(
            &mut server,
            &mut app,
            format!(
                "POST /{token}/import/aqdef HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nContent-Type: multipart/form-data; boundary={boundary}\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            ),
        );
        assert!(reply.starts_with("HTTP/1.1 303"), "{reply}");
        let after = get(&mut server, &mut app, &format!("/{token}/now/"));
        assert!(after.contains("1 values recorded"), "{after}");

        // No file, a wrong kind, and a wrong origin are refused.
        let empty = fetch(
            &mut server,
            &mut app,
            format!("POST /{token}/import/ppap HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nContent-Length: 0\r\n\r\n"),
        );
        assert!(empty.starts_with("HTTP/1.1 303"), "{empty}");
        assert!(get(&mut server, &mut app, &format!("/{token}/now/")).contains("No file was sent"));
        let wrong = fetch(
            &mut server,
            &mut app,
            format!("POST /{token}/import/other HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nContent-Length: 0\r\n\r\n"),
        );
        assert!(!wrong.starts_with("HTTP/1.1 303"), "{wrong}");
        let foreign = fetch(
            &mut server,
            &mut app,
            format!("POST /{token}/import/ppap HTTP/1.1\r\nHost: {host}\r\nOrigin: http://evil.example\r\nContent-Length: {}\r\n\r\n{body}", body.len()),
        );
        assert!(foreign.starts_with("HTTP/1.1 403"), "{foreign}");
    }

    #[test]
    fn several_messages_are_sent_at_once_and_what_is_too_large_is_refused_whole() {
        let part = |name: &str, content: &str| {
            format!("--b\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\n\r\n{content}\r\n")
        };
        let mail = |id: &str| {
            format!("From: a@b\nSubject: S {id}\nDate: Mon, 7 Dec 2026 09:15:00 +0000\nMessage-ID: <{id}>\n\ntext\n")
        };
        // Two files of one name, as two folders of a person may give.
        let body = format!(
            "{}{}--b--\r\n",
            part("m.eml", &mail("1")),
            part("m.eml", &mail("2"))
        );
        let files = multipart_files(body.as_bytes());
        assert_eq!(files.len(), 2);
        let directory = std::env::temp_dir().join(format!("open-eqms-many-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        let journal = Journal::at(directory.join("journal"));
        let mut app = DemoApp::new();
        let (said, ok) = take_in_files(&mut app, &journal, "emails", files);
        assert!(ok && said.contains("2 of 2 entries"), "{said}");
        assert!(multipart_files(part("", "").as_bytes()).is_empty());

        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let host = format!("127.0.0.1:{}", server.port);
        let address = ("127.0.0.1", server.port);
        let sender = std::thread::spawn({
            let request = format!(
                "POST /{token}/import/emails HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nContent-Length: {}\r\n\r\n",
                MOST_BODY + 1
            );
            let (name, port) = address;
            move || {
                let mut stream = TcpStream::connect((name, port)).unwrap();
                stream.write_all(request.as_bytes()).unwrap();
                stream.write_all(&vec![b'x'; MOST_BODY + 1]).unwrap();
                let mut reply = String::new();
                stream.read_to_string(&mut reply).unwrap();
                reply
            }
        });
        while !sender.is_finished() {
            server.poll(&mut app, &journal);
            std::thread::sleep(Duration::from_millis(5));
        }
        let reply = sender.join().unwrap();
        assert!(reply.starts_with("HTTP/1.1 303"), "{reply}");
        assert!(server
            .notice
            .as_ref()
            .is_some_and(|(said, ok)| !ok && said.contains("Too much")));
        std::fs::remove_dir_all(directory).ok();
    }

    #[test]
    fn an_ai_reads_the_brief_and_runs_commands_on_the_local_address() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.ai_token.clone();
        assert!(server.ai_url().ends_with(&format!("/{token}/ai")));
        assert!(server.ai_prompt().contains(&server.ai_url()));

        // Off until the person allows it: the address refuses.
        let shut = get(&mut server, &mut app, &format!("/{token}/ai"));
        assert!(
            shut.starts_with("HTTP/1.1 403") && shut.contains("tick AI leads"),
            "{shut}"
        );
        let shut = post(
            &mut server,
            &mut app,
            &format!("/{token}/ai/run"),
            "add-requirement x",
            None,
        );
        assert!(shut.starts_with("HTTP/1.1 403"), "{shut}");
        assert!(!app
            .page("requirements", None)
            .unwrap()
            .kpis
            .iter()
            .any(|kpi| kpi.label == "Requirements" && kpi.value != "0"));
        app.set_ai_lead(true);

        // The brief is plain text with the state, the proposals and the commands.
        let brief = get(&mut server, &mut app, &format!("/{token}/ai"));
        assert!(brief.starts_with("HTTP/1.1 200"), "{brief}");
        assert!(brief.contains("Content-Type: text/plain"), "{brief}");
        assert!(brief.contains("PROPOSED NEXT STEPS") && brief.contains("import-project scope"));
        assert!(brief.contains("COMMANDS"));

        // A command line as the body: answered OK or REFUSED, and journaled like any other.
        let ok = post(
            &mut server,
            &mut app,
            &format!("/{token}/ai/run"),
            "add-requirement \"Water below 30 C\" --priority=must",
            None,
        );
        assert!(
            ok.contains("Content-Type: text/plain") && ok.contains("\r\n\r\nOK\n"),
            "{ok}"
        );
        assert!(ok.contains("created project.requirement"), "{ok}");
        let refused = post(
            &mut server,
            &mut app,
            &format!("/{token}/ai/run"),
            "add-requirement \"Water below 30 C\"",
            None,
        );
        assert!(
            refused.contains("\r\n\r\nREFUSED\n") && refused.contains("already requirement"),
            "{refused}"
        );
        let page = post(
            &mut server,
            &mut app,
            &format!("/{token}/ai/run"),
            "page aipilot",
            None,
        );
        assert!(
            page.contains("AI Pilot") && page.contains("Proposed next steps"),
            "{page}"
        );
        // The same wall as the browser: a page from another origin cannot send commands.
        let foreign = post(
            &mut server,
            &mut app,
            &format!("/{token}/ai/run"),
            "add-requirement x",
            Some("https://evil.example"),
        );
        assert!(foreign.starts_with("HTTP/1.1 403"), "{foreign}");
        let wrong = post(&mut server, &mut app, "/0000/ai/run", "page home", None);
        assert!(wrong.starts_with("HTTP/1.1 404"));

        // What the AI was given opens nothing else: not the browser's pages or command box,
        // which would walk around the switch; nor does the browser's token open the AI's.
        let browser = server.token.clone();
        assert_ne!(browser, token);
        app.set_ai_lead(false);
        let around = get(&mut server, &mut app, &format!("/{token}/now/p/home/-"));
        assert!(around.starts_with("HTTP/1.1 404"), "{around}");
        let around = post(
            &mut server,
            &mut app,
            &format!("/{token}/run"),
            "line=ai-lead+on",
            None,
        );
        assert!(around.starts_with("HTTP/1.1 404"), "{around}");
        assert!(!app.ai_lead());
        let mixed = get(&mut server, &mut app, &format!("/{browser}/ai"));
        assert!(mixed.starts_with("HTTP/1.1 404"), "{mixed}");
    }

    #[test]
    fn the_browser_offers_the_settings_the_tools_and_every_import_of_the_window() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        server.panel = Some("<i>__SKEC_NEXT__ __SKEC_BACK__</i>".to_owned());
        let token = server.token.clone();
        let home = format!("/{token}/now/");

        let start = get(&mut server, &mut app, &home);
        assert!(start.contains(&format!("/{token}/now/settings\">Settings")));
        for (kind, label) in IMPORTS {
            assert!(
                start.contains(&format!("/{token}/import/{kind}\"")),
                "{kind}"
            );
            assert!(start.contains(label), "{label}");
        }
        // The panel's "Next" comes back to the page it was pressed on.
        assert!(start.contains(&format!("<i>/{token}/next-cartoon {home}</i>")));

        let settings = format!("/{token}/now/settings");
        let page = get(&mut server, &mut app, &settings);
        for level in friendliness::LOWEST..=friendliness::HIGHEST {
            assert!(page.contains(friendliness::name(level)), "{level}");
        }
        for tool in TOOLS {
            assert!(page.contains(tool.name), "{}", tool.name);
        }
        assert!(page.contains("Let an AI lead") && !page.contains("What to tell the AI"));

        // Saved settings are asked of the application, and lead to the view they stand for.
        let saved = post(
            &mut server,
            &mut app,
            &format!("/{token}/settings"),
            "level=5",
            None,
        );
        assert_eq!(location(&saved), format!("/{token}/now/e/home/-"));
        let chosen = Settings {
            level: 5,
            cartoons: false,
        };
        assert_eq!(server.asked.take(), Some(Asked::Settings(chosen)));
        for (path, body, asked) in [
            ("ai-lead", "on=1", Asked::AiLead(true)),
            ("ai-lead", "on=0", Asked::AiLead(false)),
            ("tool", "tool=0", Asked::Tool(0)),
            ("next-cartoon", "back=nowhere", Asked::NextCartoon),
        ] {
            post(
                &mut server,
                &mut app,
                &format!("/{token}/{path}"),
                body,
                None,
            );
            assert_eq!(server.asked.take(), Some(asked), "{path} {body}");
        }
        post(
            &mut server,
            &mut app,
            &format!("/{token}/tool"),
            "tool=99",
            None,
        );
        assert_eq!(server.asked, None);

        // At the friendliest level a form asks only what must be answered, and still saves.
        let button = format!("/{token}/now/ef/risks/-/0");
        let short = get(&mut server, &mut app, &button);
        server.settings.level = friendliness::DEFAULT;
        let long = get(&mut server, &mut app, &button);
        let fields = |page: &str| page.matches("<label for=\"f").count();
        assert!(fields(&short) < fields(&long), "{short}");
        server.settings.level = 5;
        // (The header's search box is required, too: count in the form only.)
        let form = short.split("<h1>").nth(1).unwrap_or_default();
        let required = form.matches(" required>").count();
        assert_eq!(required, fields(&short));
        let body = (0..fields(&short))
            .map(|index| format!("f{index}=Thing{index}"))
            .collect::<Vec<_>>()
            .join("&");
        let made = post(&mut server, &mut app, &button, &body, None);
        assert!(location(&made).contains("/now/e/risks/q-"), "{made}");
    }

    #[test]
    fn a_browser_can_do_what_the_window_does() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let origin = server.base.clone();

        // Page buttons: pages are links, changing commands open the window's own form.
        let production = get(
            &mut server,
            &mut app,
            &format!("/{token}/now/p/production/-"),
        );
        assert!(
            production.contains(&format!(
                "/{token}/now/f/production/-/add-production-order\">New order"
            )),
            "{production}"
        );
        assert!(production.contains(&format!("/{token}/now/p/operations/-\">Operations")));
        assert!(production.contains("name=\"line\""), "the command box");
        assert!(!production.contains("<script"));

        // The form has the fields of the window's form.
        let form_path = format!("/{token}/now/f/production/-/add-production-order");
        let form = get(&mut server, &mut app, &form_path);
        assert!(form.contains("New production order"), "{form}");
        for name in ["f0", "f1", "f2", "f3"] {
            assert!(form.contains(&format!("name=\"{name}\"")), "{name}");
        }

        // Sending it runs the same command, and the page shows what it said once.
        let sent = post(
            &mut server,
            &mut app,
            &form_path,
            "f0=Housing&f1=Cover+%26+lid&f2=10&f3=2026-12-31&f4=&f5=",
            Some(&origin),
        );
        assert!(sent.starts_with("HTTP/1.1 303"), "{sent}");
        let back = location(&sent);
        assert_eq!(back, format!("/{token}/now/p/production/-"));
        let shown = get(&mut server, &mut app, &back);
        assert!(
            shown.contains("created operations.production-order"),
            "{shown}"
        );
        assert!(shown.contains("Housing"));
        assert!(shown.contains("Cover &amp; lid"));
        let again = get(&mut server, &mut app, &back);
        assert!(!again.contains("class=\"notice"), "said once");

        // A refused form comes back with the reason and what was typed.
        let refused = post(
            &mut server,
            &mut app,
            &form_path,
            "f0=Housing&f1=Cover&f2=lots&f3=2026-12-31&f4=&f5=",
            Some(&origin),
        );
        assert!(refused.starts_with("HTTP/1.1 200"), "{refused}");
        assert!(refused.contains("whole number"), "{refused}");
        assert!(refused.contains("value=\"lots\""));
        let missing = post(
            &mut server,
            &mut app,
            &form_path,
            "f0=&f1=&f2=&f3=",
            Some(&origin),
        );
        assert!(missing.contains("is required"), "{missing}");

        // The command box is the window's command bar.
        let ran = post(
            &mut server,
            &mut app,
            &format!("/{token}/run"),
            &format!("line=add-subject+%22Mould%22+System&back=/{token}/now/"),
            Some(&origin),
        );
        assert!(ran.starts_with("HTTP/1.1 303"), "{ran}");
        let home = get(&mut server, &mut app, &location(&ran));
        assert!(home.contains("created quality.subject"), "{home}");
        assert!(home.contains("Mould"));
        let outside = post(
            &mut server,
            &mut app,
            &format!("/{token}/run"),
            "line=add-subject+%22X%22+System&back=https://evil.example/",
            Some(&origin),
        );
        assert_eq!(
            location(&outside),
            format!("/{token}/now/"),
            "own addresses only"
        );

        // A command to complete is offered in the box, prefilled.
        let prefill = post(
            &mut server,
            &mut app,
            &format!("/{token}/prefill"),
            &format!("line=open-8d+&back=/{token}/now/"),
            Some(&origin),
        );
        assert!(prefill.contains("value=\"open-8d \""), "{prefill}");

        // Other web pages cannot send commands, and changes are not made to a past state.
        let foreign = post(
            &mut server,
            &mut app,
            &format!("/{token}/run"),
            "line=add-subject+%22Y%22+System&back=/",
            Some("http://evil.example"),
        );
        assert!(foreign.starts_with("HTTP/1.1 403"), "{foreign}");
        let past = get(
            &mut server,
            &mut app,
            &format!("/{token}/2/f/production/-/add-production-order"),
        );
        assert!(past.contains("leave the past state first"), "{past}");
        let past_post = post(
            &mut server,
            &mut app,
            &format!("/{token}/2/f/production/-/add-production-order"),
            "f0=A&f1=B&f2=1&f3=2026-12-31",
            Some(&origin),
        );
        assert!(
            past_post.contains("leave the past state first"),
            "{past_post}"
        );
    }

    #[test]
    fn object_actions_and_start_forms_are_offered_too() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let origin = server.base.clone();
        // The start page offers what the window's context panel offers.
        let home = get(&mut server, &mut app, &format!("/{token}/now/"));
        assert!(home.contains(&format!("/{token}/now/n/0\">")), "{home}");
        let form = get(&mut server, &mut app, &format!("/{token}/now/n/0"));
        assert!(form.contains("<form method=\"post\""), "{form}");
        // The actions of the centre object are the window's.
        let workspace = get(&mut server, &mut app, &format!("/{token}/now/w/q-0001/-/-"));
        assert!(
            workspace.contains(&format!("/{token}/now/c/q-0001/0\">")),
            "{workspace}"
        );
        let action = get(&mut server, &mut app, &format!("/{token}/now/c/q-0001/0"));
        assert!(action.contains("name=\"f0\""), "{action}");
        let sent = post(
            &mut server,
            &mut app,
            &format!("/{token}/now/c/q-0001/0"),
            "f0=Mould",
            Some(&origin),
        );
        assert!(sent.starts_with("HTTP/1.1 303"), "{sent}");
        let after = get(&mut server, &mut app, &location(&sent));
        assert!(after.contains("Mould"), "{after}");
    }

    /// The buttons that make something from nothing are on the pages they belong to, not on
    /// every page.
    #[test]
    fn start_forms_are_only_on_the_pages_they_belong_to() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let mut page = |id: &str| get(&mut server, &mut app, &format!("/{token}/now/p/{id}/-"));
        let offered = |html: &str, number: usize| html.contains(&format!("/now/n/{number}\">"));
        // Level, top subject, equipment, characteristic, in this order.
        for (id, expected) in [
            ("home", [true, true, true, true]),
            ("pfmea", [false, false, false, true]),
            ("maintenance", [false, false, true, false]),
            ("systemchars", [true, true, false, true]),
            ("inventory", [false, false, false, false]),
            ("claims", [false, false, false, false]),
        ] {
            let html = page(id);
            assert_eq!([0, 1, 2, 3].map(|n| offered(&html, n)), expected, "{id}");
        }
    }

    /// The window and the browser offer the same: every action button of every page the
    /// application can build is in the browser's page too, and the command box is there.
    #[test]
    fn every_page_action_of_the_window_is_a_button_in_the_browser() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        let (mut checked, mut opened) = (0, 0);
        for id in open_eqms_demo::view_model::AVAILABLE_PAGES {
            let Ok(page) = app.page_at(id, None, None) else {
                continue;
            };
            let html = get(&mut server, &mut app, &format!("/{token}/now/p/{id}/-"));
            assert!(html.starts_with("HTTP/1.1 200"), "{id}");
            assert!(html.contains("name=\"line\""), "{id}: the command box");
            for action in &page.actions {
                let label = action.label.replace('&', "&amp;");
                assert!(
                    html.contains(&format!(">{label}</a>"))
                        || html.contains(&format!("<button>{label}</button>")),
                    "{id}: {} ({})",
                    action.label,
                    action.command
                );
                checked += 1;
                // And the button leads somewhere: a form, or why there cannot be one yet.
                let link = html
                    .split("<a class=\"btn\" href=\"")
                    .skip(1)
                    .find(|rest| {
                        rest.split_once('>')
                            .is_some_and(|(_, text)| text.starts_with(&format!("{label}</a>")))
                    })
                    .and_then(|rest| rest.split('"').next());
                if let Some(link) = link.filter(|link| link.contains("/f/")) {
                    let form = get(&mut server, &mut app, link);
                    assert!(!form.contains("has no form"), "{id}: {}", action.command);
                    opened += 1;
                }
            }
        }
        assert!(checked > 50, "{checked} actions checked");
        assert!(opened > 30, "{opened} forms opened");
    }

    #[test]
    fn the_connections_page_keeps_what_is_entered_and_never_gives_a_password_back() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        let journal_folder =
            std::env::temp_dir().join(format!("oeqms-web-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&journal_folder);
        std::fs::create_dir_all(&journal_folder).unwrap();
        let file = journal_folder.join("kept.connections");
        let _ = std::fs::remove_file(&file);
        let path = format!("/{}/connections", server.token);
        let get_page = |server: &mut HtmlServer, app: &mut DemoApp, path: &str| {
            let host = format!("127.0.0.1:{}", server.port);
            fetch(
                server,
                app,
                format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n"),
            )
        };
        // Without a place to keep them there is no page.
        assert!(get_page(&mut server, &mut app, &path).starts_with("HTTP/1.1 404"));
        server.connections_file = Some(file.clone());
        let page = get_page(&mut server, &mut app, &path);
        assert!(page.contains("type=\"password\""), "{page}");
        // An AI has its own address, which does not lead here.
        let ai = format!("/{}/connections", server.ai_token);
        assert!(get_page(&mut server, &mut app, &ai).starts_with("HTTP/1.1 404"));

        let form = "server=mail.example.test&user=quality%40example.test&password=test-only-value\
                    &folder=&tenant=&client=&site=&watched=&every=30&action=save";
        let origin = format!("http://127.0.0.1:{}", server.port);
        let answer = post(&mut server, &mut app, &path, form, Some(&origin));
        assert!(answer.starts_with("HTTP/1.1 303"), "{answer}");
        let kept = std::fs::read_to_string(&file).unwrap();
        assert!(kept.contains("mail.server=mail.example.test") && kept.contains("every=30"));
        assert!(!kept.contains("test-only-value"), "{kept}");
        let page = get_page(&mut server, &mut app, &path);
        assert!(page.contains("Connections saved.") && page.contains("a password is kept"));
        assert!(!page.contains("test-only-value"));
        // A page of elsewhere may not post into it.
        let foreign = post(
            &mut server,
            &mut app,
            &path,
            form,
            Some("http://evil.example"),
        );
        assert!(foreign.starts_with("HTTP/1.1 403"), "{foreign}");
        // Fetching is done by the application, which is asked for it.
        post(
            &mut server,
            &mut app,
            &path,
            &form
                .replace("password=test-only-value", "password=")
                .replace("action=save", "action=fetch"),
            Some(&origin),
        );
        assert_eq!(server.asked.take(), Some(Asked::Fetch));
        std::fs::remove_dir_all(journal_folder).ok();
    }

    #[test]
    fn a_lane_and_an_event_are_picked_in_the_browser_as_in_the_window() {
        let mut app = app();
        for line in [
            "add-claim Leak --customer=Customer-A --received=2026-12-10 --product=Lid",
            "add-claim Crack --customer=Customer-A --received=2026-12-12 --product=Lid",
        ] {
            let output = cli::run_command(&mut app, &cli::split_command_line(line).unwrap());
            assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
        }
        let mut server = HtmlServer::start().unwrap();
        let token = server.token.clone();
        for page in ["claimtimeline", "objecttimeline"] {
            let html = get(&mut server, &mut app, &format!("/{token}/now/p/{page}/-"));
            // The first link of a row that stands for a lane, and of one for an event.
            let link = |mark: char| {
                let prefix = format!("href=\"/{token}/now/p/{page}/");
                html.split(&prefix)
                    .skip(1)
                    .filter_map(|rest| rest.split('"').next())
                    .find(|select| select.contains(mark))
                    .unwrap_or_else(|| panic!("{page} has no link with {mark}: {html}"))
                    .to_owned()
            };
            for select in [link('~'), link('@')] {
                let picked = get(
                    &mut server,
                    &mut app,
                    &format!("/{token}/now/p/{page}/{select}"),
                );
                assert!(
                    picked.starts_with("HTTP/1.1 200"),
                    "{page} {select}: {picked}"
                );
                assert!(!picked.contains("there is no"), "{page} {select}: {picked}");
            }
        }
    }
}
