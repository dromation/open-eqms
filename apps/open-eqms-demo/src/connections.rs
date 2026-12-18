//! Connections that bring content in by themselves: a mailbox (IMAP), Microsoft 365 (mail
//! and a SharePoint site) and a folder on the disk. See ADR-0011.
//!
//! The network is never touched by this process: the transfer is done by `curl`, the program
//! Windows carries, which is given its orders (and the password) on its input, so that
//! nothing secret stands in a command line or a file. What it brings is written into a folder
//! of its own and taken in with the same `import-emails` / `import-documents` a person uses,
//! so it is journaled like any entry and a replay needs no connection.
//!
//! The settings are kept in a file of their own beside the program's settings, never in the
//! journal or a shared container; passwords and tokens in it are protected by Windows.
//! Nothing is ever changed or removed on the other side, except that a message the IMAP
//! server marked as read because it was fetched is marked unread again.

use std::path::{Path, PathBuf};

use crate::container_import::{parse as parse_json, Json};
use crate::documents::{extension_of, EXTENSIONS};

/// The most messages or files one fetch brings.
const MOST: usize = 200;
/// The largest file fetched from a SharePoint library.
const LARGEST_FILE: f64 = 10_000_000.0;
/// How far back the first fetch of a mailbox looks, in days.
const FIRST_DAYS: i64 = 30;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mailbox {
    /// `host` or `host:port`.
    pub server: String,
    pub user: String,
    /// Protected, see [`crate::secret`].
    pub password: String,
    /// The mailbox folder; empty means INBOX.
    pub folder: String,
    pub last_uid: u64,
    pub validity: u64,
    /// Read only what was received, not what was sent.
    pub skip_sent: bool,
    pub sent_last_uid: u64,
    pub sent_validity: u64,
    /// How many days the first look goes back; 0: thirty.
    pub days: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Microsoft {
    /// The directory (tenant) identity or domain of the organisation.
    pub tenant: String,
    /// The application (client) identity registered for Open-EQMS.
    pub client: String,
    /// `https://<host>/sites/<name>`; empty: no SharePoint.
    pub site: String,
    pub mail: bool,
    /// The refresh token of the signed-in person, protected.
    pub token: String,
    /// `receivedDateTime` of the newest message fetched.
    pub mail_since: String,
    /// Where the next look at the library continues.
    pub delta: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watched {
    pub path: String,
    /// The folder holds `.eml` messages rather than documents.
    pub mail: bool,
    /// The files already brought in, each as size, time of change and path.
    pub seen: std::collections::BTreeSet<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Connections {
    pub mailbox: Mailbox,
    pub microsoft: Microsoft,
    pub watched: Watched,
    /// Fetch every so many minutes while the program runs; 0: only when asked.
    pub every: u32,
}

impl Connections {
    pub fn to_text(&self) -> String {
        let pairs = [
            ("mail.server", self.mailbox.server.clone()),
            ("mail.user", self.mailbox.user.clone()),
            ("mail.password", self.mailbox.password.clone()),
            ("mail.folder", self.mailbox.folder.clone()),
            ("mail.last_uid", self.mailbox.last_uid.to_string()),
            ("mail.validity", self.mailbox.validity.to_string()),
            ("mail.skip_sent", yes(self.mailbox.skip_sent)),
            ("mail.sent_last_uid", self.mailbox.sent_last_uid.to_string()),
            ("mail.sent_validity", self.mailbox.sent_validity.to_string()),
            ("mail.days", self.mailbox.days.to_string()),
            ("ms.tenant", self.microsoft.tenant.clone()),
            ("ms.client", self.microsoft.client.clone()),
            ("ms.site", self.microsoft.site.clone()),
            ("ms.mail", yes(self.microsoft.mail)),
            ("ms.token", self.microsoft.token.clone()),
            ("ms.mail_since", self.microsoft.mail_since.clone()),
            ("ms.delta", self.microsoft.delta.clone()),
            ("folder.path", self.watched.path.clone()),
            ("folder.mail", yes(self.watched.mail)),
            ("every", self.every.to_string()),
        ];
        let seen = self
            .watched
            .seen
            .iter()
            .map(|file| ("folder.seen", file.clone()));
        pairs
            .into_iter()
            .chain(seen)
            .filter(|(_, value)| !value.is_empty())
            .map(|(key, value)| format!("{key}={}\n", value.replace(['\r', '\n'], " ")))
            .collect()
    }

    pub fn from_text(text: &str) -> Self {
        let mut all = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.to_owned();
            let number = value.parse().unwrap_or(0);
            match key {
                "mail.server" => all.mailbox.server = value,
                "mail.user" => all.mailbox.user = value,
                "mail.password" => all.mailbox.password = value,
                "mail.folder" => all.mailbox.folder = value,
                "mail.last_uid" => all.mailbox.last_uid = number,
                "mail.validity" => all.mailbox.validity = number,
                "mail.skip_sent" => all.mailbox.skip_sent = value == "yes",
                "mail.sent_last_uid" => all.mailbox.sent_last_uid = number,
                "mail.sent_validity" => all.mailbox.sent_validity = number,
                "mail.days" => all.mailbox.days = u32::try_from(number).unwrap_or(0),
                "ms.tenant" => all.microsoft.tenant = value,
                "ms.client" => all.microsoft.client = value,
                "ms.site" => all.microsoft.site = value,
                "ms.mail" => all.microsoft.mail = value == "yes",
                "ms.token" => all.microsoft.token = value,
                "ms.mail_since" => all.microsoft.mail_since = value,
                "ms.delta" => all.microsoft.delta = value,
                "folder.path" => all.watched.path = value,
                "folder.mail" => all.watched.mail = value == "yes",
                "folder.seen" => {
                    all.watched.seen.insert(value);
                }
                "every" => all.every = u32::try_from(number).unwrap_or(0),
                _ => {}
            }
        }
        all
    }

    pub fn load(file: &Path) -> Self {
        std::fs::read_to_string(file)
            .map(|text| Self::from_text(&text))
            .unwrap_or_default()
    }

    pub fn save(&self, file: &Path) -> Result<(), String> {
        std::fs::write(file, self.to_text())
            .map_err(|error| format!("cannot write {}: {error}", file.display()))
    }

    /// Whether there is anything to fetch from.
    pub fn any(&self) -> bool {
        !self.mailbox.server.is_empty()
            || !self.microsoft.token.is_empty()
            || !self.watched.path.is_empty()
    }
}

fn yes(value: bool) -> String {
    if value {
        "yes".to_owned()
    } else {
        String::new()
    }
}

/// `OPEN_EQMS_CONNECTIONS`, else a file beside the settings.
pub fn file() -> PathBuf {
    std::env::var_os("OPEN_EQMS_CONNECTIONS")
        .filter(|value| !value.is_empty())
        .map_or_else(
            || PathBuf::from("open-eqms-desktop.connections"),
            PathBuf::from,
        )
}

/// What was brought and is to be taken in with `command "path"`.
#[derive(Debug, PartialEq)]
pub struct Fetched {
    pub command: &'static str,
    pub path: PathBuf,
    /// The folder is the fetch's own and is removed after it was taken in.
    pub temporary: bool,
    /// How many more there are than one fetch takes; they come with the next.
    pub waiting: usize,
}

/// What one look at the connections brought and said.
#[derive(Debug, Default)]
pub struct Round {
    pub fetched: Vec<Fetched>,
    pub problems: Vec<String>,
    /// The connections with what was seen marked; to be kept once the content is taken in.
    pub after: Connections,
}

/// Looks at every connection that is set up. A problem of one does not stop the others.
pub fn fetch_all(connections: &Connections, curl: &mut dyn Curl, work: &Path) -> Round {
    let mut round = Round {
        after: connections.clone(),
        ..Round::default()
    };
    if !connections.watched.path.is_empty() {
        match look_at_folder(&mut round.after.watched, &work.join("folder")) {
            Ok((fetched, unread)) => {
                round.fetched.extend(fetched);
                round
                    .problems
                    .extend(unread.map(|unread| format!("Folder: {unread}")));
            }
            Err(problem) => round.problems.push(format!("Folder: {problem}")),
        }
    }
    if !connections.mailbox.server.is_empty() {
        match fetch_mailbox(&mut round.after.mailbox, curl, &work.join("mail")) {
            Ok((fetched, note)) => {
                round.fetched.extend(fetched);
                round
                    .problems
                    .extend(note.map(|note| format!("Mailbox: {note}")));
            }
            Err(problem) => round.problems.push(format!("Mailbox: {problem}")),
        }
    }
    if !connections.microsoft.token.is_empty() {
        fetch_microsoft(&mut round, curl, work);
    }
    round
}

/// The files of the watched folder that are new or changed since the last look, copied aside.
/// A file that cannot be read now (open in another program) is told and left for the next
/// look; the others are taken.
fn look_at_folder(
    watched: &mut Watched,
    work: &Path,
) -> Result<(Option<Fetched>, Option<String>), String> {
    let root = Path::new(&watched.path);
    if !root.is_dir() {
        return Err(format!("{} is not there", watched.path));
    }
    let mut folders = vec![root.to_path_buf()];
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        let entries = std::fs::read_dir(&folder)
            .map_err(|error| format!("cannot read {}: {error}", folder.display()))?;
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if name.starts_with('.') || name.starts_with("~$") {
                continue;
            }
            let kind = extension_of(&name);
            let wanted = if watched.mail {
                kind == "eml" || kind == "msg"
            } else {
                EXTENSIONS.contains(&kind.as_str())
            };
            if meta.is_dir() {
                // `.eml` files are read from the folder itself only.
                if !watched.mail {
                    folders.push(entry.path());
                }
            } else if meta.is_file() && wanted {
                let changed = meta
                    .modified()
                    .ok()
                    .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |since| since.as_secs());
                let path = entry.path();
                let shown = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
                let mark = format!("{} {changed} {}", meta.len(), shown.display());
                found.push((mark, shown));
            }
        }
    }
    found.sort_by(|a, b| a.1.cmp(&b.1));
    // Files that are gone are forgotten.
    let present = found
        .iter()
        .map(|(mark, _)| mark.clone())
        .collect::<std::collections::BTreeSet<_>>();
    watched.seen.retain(|mark| present.contains(mark));
    let mut new = found
        .into_iter()
        .filter(|(mark, _)| !watched.seen.contains(mark))
        .collect::<Vec<_>>();
    let waiting = new.len().saturating_sub(MOST);
    new.truncate(MOST);
    if new.is_empty() {
        return Ok((None, None));
    }
    fresh(work)?;
    let (mut copied, mut unread) = (0, Vec::new());
    for (mark, shown) in new {
        let target = work.join(&shown);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("cannot make {}: {error}", parent.display()))?;
        }
        // The copy keeps the time of change.
        match std::fs::copy(root.join(&shown), &target) {
            Ok(_) => {
                watched.seen.insert(mark);
                copied += 1;
            }
            Err(error) => {
                let _ = std::fs::remove_file(&target);
                unread.push(format!("cannot read {}: {error}", shown.display()));
            }
        }
    }
    let fetched = (copied > 0).then(|| Fetched {
        command: if watched.mail {
            "import-emails"
        } else {
            "import-documents"
        },
        path: work.to_path_buf(),
        temporary: true,
        waiting,
    });
    let more = unread.len().saturating_sub(3);
    unread.truncate(3);
    if more > 0 {
        unread.push(format!("and {more} more"));
    }
    Ok((fetched, (!unread.is_empty()).then(|| unread.join("; "))))
}

/// What a person enters in the connections window.
#[derive(Clone, Debug, Default)]
pub struct Entered {
    pub server: String,
    pub user: String,
    /// A new password; empty keeps the one there is.
    pub password: String,
    pub folder: String,
    /// Read what was sent, too.
    pub sent: bool,
    /// How many days the first look goes back, as typed.
    pub days: String,
    pub tenant: String,
    pub client: String,
    pub site: String,
    pub mail: bool,
    pub watched: String,
    pub watched_mail: bool,
    pub every: String,
}

impl Entered {
    /// The fields as they are shown: everything but the password, which is never given back.
    pub fn of(connections: &Connections) -> Self {
        Self {
            server: connections.mailbox.server.clone(),
            user: connections.mailbox.user.clone(),
            password: String::new(),
            folder: connections.mailbox.folder.clone(),
            sent: !connections.mailbox.skip_sent,
            days: match connections.mailbox.days {
                0 => FIRST_DAYS.to_string(),
                days => days.to_string(),
            },
            tenant: connections.microsoft.tenant.clone(),
            client: connections.microsoft.client.clone(),
            site: connections.microsoft.site.clone(),
            mail: connections.microsoft.mail,
            watched: connections.watched.path.clone(),
            watched_mail: connections.watched.mail,
            every: connections.every.to_string(),
        }
    }
}

impl Connections {
    /// These connections with what was entered. What was seen of a source that is now another
    /// one is forgotten, and so is a password or a sign-in that belonged to another account.
    pub fn with(&self, entered: &Entered) -> Result<Self, String> {
        let mut all = self.clone();
        let (server, user) = (entered.server.trim(), entered.user.trim());
        if !server.is_empty() {
            address(server)?;
        }
        if server != self.mailbox.server || user != self.mailbox.user {
            all.mailbox = Mailbox {
                folder: self.mailbox.folder.clone(),
                ..Mailbox::default()
            };
        }
        all.mailbox.server = server.to_owned();
        all.mailbox.user = user.to_owned();
        if entered.folder.trim() != self.mailbox.folder {
            all.mailbox.folder = entered.folder.trim().to_owned();
            all.mailbox.last_uid = 0;
            all.mailbox.validity = 0;
        }
        all.mailbox.skip_sent = !entered.sent;
        let days = match entered.days.trim() {
            "" => 0,
            text => text
                .parse::<u32>()
                .ok()
                .filter(|days| *days <= 3650)
                .ok_or("the days are written as a whole number, at most 3650")?,
        };
        let days = if i64::from(days) == FIRST_DAYS {
            0
        } else {
            days
        };
        // A longer look back starts the reading anew; what is there already is not doubled.
        if days != all.mailbox.days {
            all.mailbox.days = days;
            all.mailbox.last_uid = 0;
            all.mailbox.sent_last_uid = 0;
        }
        if !entered.password.is_empty() {
            all.mailbox.password = crate::secret::protect(&entered.password)?;
        }
        let (tenant, client) = (entered.tenant.trim(), entered.client.trim());
        if tenant != self.microsoft.tenant || client != self.microsoft.client {
            all.microsoft = Microsoft {
                site: self.microsoft.site.clone(),
                ..Microsoft::default()
            };
        }
        all.microsoft.tenant = tenant.to_owned();
        all.microsoft.client = client.to_owned();
        let site = entered.site.trim();
        if !site.is_empty() {
            site_name(site)?;
        }
        if site != all.microsoft.site {
            all.microsoft.site = site.to_owned();
            all.microsoft.delta.clear();
        }
        all.microsoft.mail = entered.mail;
        let watched = entered.watched.trim().trim_matches('"');
        if watched != self.watched.path || entered.watched_mail != self.watched.mail {
            all.watched = Watched {
                path: watched.to_owned(),
                mail: entered.watched_mail,
                ..Watched::default()
            };
        }
        all.every = match entered.every.trim() {
            "" => 0,
            text => text
                .parse()
                .map_err(|_| "the minutes are written as a whole number".to_owned())?,
        };
        Ok(all)
    }

    /// Forgets every password and sign-in kept.
    pub fn forget_secrets(&mut self) {
        self.mailbox.password.clear();
        self.microsoft.token.clear();
    }
}

/// A folder to fetch into, of this process.
pub fn work_folder() -> PathBuf {
    std::env::temp_dir().join(format!("open-eqms-fetch-{}", std::process::id()))
}

/// Takes in what a round fetched, keeps how far it got and tells it in one text. What was
/// seen is kept only when the journal could be written, so that nothing is lost.
pub fn take_in(
    app: &mut crate::scenario::DemoApp,
    journal: &crate::journal::Journal,
    file: &Path,
    round: Round,
) -> (String, bool) {
    let mut told = Vec::new();
    let mut kept = true;
    for fetched in &round.fetched {
        let args = vec![
            fetched.command.to_owned(),
            fetched.path.display().to_string(),
        ];
        let recorded = crate::session::run_recorded(app, journal, &args);
        if let Some(problem) = &recorded.journal_error {
            told.push(problem.clone());
            kept = false;
        }
        let said = format!("{}\n{}", recorded.output.stdout, recorded.output.stderr);
        if let Some(line) = said.lines().find(|line| line.contains(" entries")) {
            told.push(format!("{}: {}", fetched.command, line.trim()));
        } else if recorded.output.exit_code != 0 {
            told.push(said.trim().to_owned());
        }
        if fetched.waiting > 0 {
            told.push(format!(
                "{} more wait: one fetch takes {MOST}, the next brings them",
                fetched.waiting
            ));
        }
        if fetched.temporary {
            let _ = std::fs::remove_dir_all(&fetched.path);
        }
    }
    if round.fetched.is_empty() && round.problems.is_empty() {
        told.push("Nothing new.".to_owned());
    }
    if kept {
        // The settings may have been changed while the fetch ran: only what was seen is
        // taken over, and only for a source that is still the same.
        let mut now = Connections::load(file);
        let after = round.after;
        if now.mailbox.server == after.mailbox.server
            && now.mailbox.user == after.mailbox.user
            && now.mailbox.folder == after.mailbox.folder
            && now.mailbox.days == after.mailbox.days
        {
            now.mailbox.last_uid = after.mailbox.last_uid;
            now.mailbox.validity = after.mailbox.validity;
            now.mailbox.sent_last_uid = after.mailbox.sent_last_uid;
            now.mailbox.sent_validity = after.mailbox.sent_validity;
        }
        if now.microsoft.client == after.microsoft.client && !now.microsoft.token.is_empty() {
            now.microsoft.token = after.microsoft.token;
            now.microsoft.mail_since = after.microsoft.mail_since;
            now.microsoft.delta = after.microsoft.delta;
        }
        if now.watched.path == after.watched.path && now.watched.mail == after.watched.mail {
            now.watched.seen = after.watched.seen;
        }
        if let Err(problem) = now.save(file) {
            told.push(problem);
        }
    }
    let ok = kept && round.problems.is_empty();
    told.extend(round.problems);
    (told.join("\n"), ok)
}

/// Runs a transfer: the configuration holds everything, the result is what arrived.
pub trait Curl {
    fn run(&mut self, config: &str) -> Result<Vec<u8>, String>;
}

/// The `curl` of the system.
pub struct SystemCurl;

impl Curl for SystemCurl {
    fn run(&mut self, config: &str) -> Result<Vec<u8>, String> {
        use std::io::Write;
        use std::process::{Command, Stdio};
        // The one Windows carries, not whichever a search path finds first.
        let program = std::env::var_os("SystemRoot")
            .map(|root| Path::new(&root).join("System32").join("curl.exe"))
            .filter(|path| path.is_file())
            .unwrap_or_else(|| PathBuf::from("curl"));
        let mut command = Command::new(program);
        // -q first: no configuration of the account is read.
        command
            .args(["-q", "--config", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // No console window flashes up.
            command.creation_flags(0x0800_0000);
        }
        let mut child = command
            .spawn()
            .map_err(|error| format!("curl cannot be started: {error}"))?;
        child
            .stdin
            .take()
            .ok_or("curl takes no input")?
            .write_all(config.as_bytes())
            .map_err(|error| format!("curl did not take its orders: {error}"))?;
        let output = child
            .wait_with_output()
            .map_err(|error| format!("curl failed: {error}"))?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            Err(match output.status.code() {
                Some(6) => "the server name is not known".to_owned(),
                Some(7) => "the server does not answer".to_owned(),
                Some(28) => "the server took too long".to_owned(),
                Some(35 | 60) => "no secure connection could be made".to_owned(),
                Some(67) => "the user name or password was not accepted".to_owned(),
                _ => String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            })
        }
    }
}

/// A value inside quotes of a curl configuration.
fn quoted(value: &str) -> Result<String, String> {
    if value.chars().any(char::is_control) {
        return Err("a value holds a line break or another control character".to_owned());
    }
    Ok(format!(
        "\"{}\"",
        value.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

fn percent(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// The start of the address of a server and whether it must be encrypted: a plain connection
/// is allowed to this computer only.
fn address(server: &str) -> Result<(String, bool), String> {
    let server = server.trim();
    let (host, port) = server.split_once(':').unwrap_or((server, ""));
    let named = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    if !named || !port.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!(
            "the server is written as name or name:port, not \"{server}\""
        ));
    }
    let local = host == "127.0.0.1" || host == "localhost";
    let scheme = if local || port == "143" {
        "imap"
    } else {
        "imaps"
    };
    Ok((format!("{scheme}://{server}/"), !local))
}

/// The numbers of an `* SEARCH 4 7 9` answer.
fn search_answer(answer: &[u8]) -> Vec<u64> {
    String::from_utf8_lossy(answer)
        .lines()
        .filter_map(|line| line.trim().strip_prefix("* SEARCH"))
        .flat_map(str::split_whitespace)
        .filter_map(|number| number.parse().ok())
        .collect()
}

fn today_days() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64 / 86_400)
}

/// The day as IMAP writes it: `13-Dec-2026`.
fn imap_day(days: i64) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (year, month, day) = crate::calendar::civil_from_days(days);
    let month = MONTHS
        .get(usize::try_from(month - 1).unwrap_or(0))
        .copied()
        .unwrap_or("Jan");
    format!("{day}-{month}-{year}")
}

/// Makes the folder new and empty.
fn fresh(folder: &Path) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(folder);
    std::fs::create_dir_all(folder)
        .map_err(|error| format!("cannot make {}: {error}", folder.display()))
}

/// Fetches the messages of a mailbox that came since the last look: what was received (the
/// folder named) and, unless switched off, what was sent. The second part of the answer is
/// what could not be done although something else was.
pub fn fetch_mailbox(
    mailbox: &mut Mailbox,
    curl: &mut dyn Curl,
    work: &Path,
) -> Result<(Option<Fetched>, Option<String>), String> {
    let (base, secure) = address(&mailbox.server)?;
    if mailbox.user.is_empty() || mailbox.password.is_empty() {
        return Err("enter the user name and the password".to_owned());
    }
    let password = crate::secret::reveal(&mailbox.password)?;
    let mut login = format!(
        "silent\nshow-error\nmax-time = 120\nuser = {}\n",
        quoted(&format!("{}:{password}", mailbox.user))?
    );
    if secure {
        login.push_str("ssl-reqd\n");
    }
    let server = Server {
        base,
        login,
        since: imap_day(
            today_days()
                - if mailbox.days == 0 {
                    FIRST_DAYS
                } else {
                    i64::from(mailbox.days)
                },
        ),
    };
    let folder = match mailbox.folder.trim() {
        "" => "INBOX".to_owned(),
        named => modified_utf7(named),
    };
    fresh(work)?;
    let mut note = None;
    let (mut last, mut validity) = (mailbox.last_uid, mailbox.validity);
    let (mut count, mut waiting) =
        fetch_folder(&server, curl, &folder, &mut last, &mut validity, work, "in")?;
    (mailbox.last_uid, mailbox.validity) = (last, validity);
    if !mailbox.skip_sent {
        // What was received is kept even when the sent folder fails.
        let sent = server
            .ask(curl, &server.base, "LIST \"\" \"*\"")
            .and_then(|list| {
                let Some(name) = sent_folder(&list) else {
                    return Err(
                        "the server marks no folder as the one for sent mail: only received mail is read"
                            .to_owned(),
                    );
                };
                let (mut last, mut validity) = (mailbox.sent_last_uid, mailbox.sent_validity);
                let count =
                    fetch_folder(&server, curl, &name, &mut last, &mut validity, work, "sent")?;
                (mailbox.sent_last_uid, mailbox.sent_validity) = (last, validity);
                Ok(count)
            });
        match sent {
            Ok((sent, more)) => {
                count += sent;
                waiting += more;
            }
            Err(problem) => {
                // A transfer that broke off leaves a message cut short: none of them is
                // taken now, and all are fetched again next time.
                remove_starting_with(work, "sent-");
                note = Some(format!("sent mail: {problem}"));
            }
        }
    }
    let fetched = (count > 0).then(|| Fetched {
        command: "import-emails",
        path: work.to_path_buf(),
        temporary: true,
        waiting,
    });
    Ok((fetched, note))
}

fn remove_starting_with(folder: &Path, start: &str) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().starts_with(start) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// What every request to a mailbox needs.
struct Server {
    base: String,
    login: String,
    /// The day the first look goes back to.
    since: String,
}

impl Server {
    fn ask(&self, curl: &mut dyn Curl, url: &str, request: &str) -> Result<Vec<u8>, String> {
        curl.run(&format!(
            "{}url = {}\nrequest = {}\n",
            self.login,
            quoted(url)?,
            quoted(request)?
        ))
    }
}

/// The name of the folder the server marks as the one for sent mail (RFC 6154).
fn sent_folder(list: &[u8]) -> Option<String> {
    String::from_utf8_lossy(list).lines().find_map(|line| {
        let line = line.trim();
        let (flags, rest) = line.strip_prefix("* LIST (")?.split_once(')')?;
        if !flags
            .split_whitespace()
            .any(|flag| flag.eq_ignore_ascii_case("\\Sent"))
        {
            return None;
        }
        // After the flags: the separator of the hierarchy, then the name.
        let name = match rest.trim_end().strip_suffix('"') {
            Some(quoted) => quoted.rsplit_once('"')?.1,
            None => rest.split_whitespace().last()?,
        };
        (!name.is_empty()).then(|| name.to_owned())
    })
}

/// A folder name as IMAP writes letters outside ASCII (RFC 3501, "modified UTF-7").
fn modified_utf7(name: &str) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+,";
    let mut out = String::new();
    let mut held: Vec<u16> = Vec::new();
    let flush = |held: &mut Vec<u16>, out: &mut String| {
        if held.is_empty() {
            return;
        }
        out.push('&');
        let (mut bits, mut count) = (0u32, 0);
        for byte in held.drain(..).flat_map(u16::to_be_bytes) {
            bits = (bits << 8) | u32::from(byte);
            count += 8;
            while count >= 6 {
                count -= 6;
                out.push(char::from(DIGITS[((bits >> count) & 63) as usize]));
            }
            bits &= (1 << count) - 1;
        }
        if count > 0 {
            out.push(char::from(DIGITS[((bits << (6 - count)) & 63) as usize]));
        }
        out.push('-');
    };
    for character in name.chars() {
        if (' '..='~').contains(&character) {
            flush(&mut held, &mut out);
            out.push(character);
            if character == '&' {
                out.push('-');
            }
        } else {
            held.extend_from_slice(character.encode_utf16(&mut [0; 2]));
        }
    }
    flush(&mut held, &mut out);
    out
}

/// Fetches into `work` the messages of one folder that are newer than `last`; how many.
fn fetch_folder(
    server: &Server,
    curl: &mut dyn Curl,
    folder: &str,
    last: &mut u64,
    validity: &mut u64,
    work: &Path,
    prefix: &str,
) -> Result<(usize, usize), String> {
    let inside = format!("{}{}", server.base, percent(folder));
    // When the server numbers the folder anew, what was seen no longer counts.
    let status = server.ask(
        curl,
        &server.base,
        &format!(
            "STATUS \"{}\" (UIDVALIDITY)",
            folder.replace(['"', '\\'], "")
        ),
    )?;
    let numbered = String::from_utf8_lossy(&status)
        .split("UIDVALIDITY")
        .nth(1)
        .map(|rest| {
            rest.trim_start()
                .chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
        })
        .and_then(|digits| digits.parse::<u64>().ok())
        .unwrap_or(0);
    if numbered != *validity {
        *validity = numbered;
        *last = 0;
    }
    let search = if *last == 0 {
        format!("UID SEARCH SINCE {}", server.since)
    } else {
        format!("UID SEARCH UID {}:*", *last + 1)
    };
    let mut new = search_answer(&server.ask(curl, &inside, &search)?);
    // `n:*` answers with the last message even when it is older than n.
    new.retain(|uid| *uid > *last);
    new.sort_unstable();
    let waiting = new.len().saturating_sub(MOST);
    new.truncate(MOST);
    let Some(&newest) = new.last() else {
        return Ok((0, 0));
    };
    let list = |uids: &[u64]| {
        uids.iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(",")
    };
    let unseen = search_answer(&server.ask(
        curl,
        &inside,
        &format!("UID SEARCH UNSEEN UID {}", list(&new)),
    )?);
    let mut order = server.login.clone();
    for uid in &new {
        let target = work.join(format!("{prefix}-{uid:012}.eml"));
        order.push_str(&format!(
            "url = {}\noutput = {}\n",
            quoted(&format!("{inside};UID={uid}"))?,
            quoted(&target.display().to_string())?
        ));
    }
    let fetched = curl.run(&order);
    // Fetching marks a message as read: what was unread is made unread again, also when the
    // fetch broke off half way.
    if !unseen.is_empty() {
        let restored = server.ask(
            curl,
            &inside,
            &format!("UID STORE {} -FLAGS.SILENT (\\Seen)", list(&unseen)),
        );
        if let Err(problem) = restored {
            if fetched.is_ok() {
                return Err(format!(
                    "the messages were fetched but could not be marked unread again: {problem}"
                ));
            }
        }
    }
    fetched?;
    *last = newest;
    Ok((new.len(), waiting))
}

fn form_field(name: &str, value: &str) -> Result<String, String> {
    Ok(format!(
        "data-urlencode = {}\n",
        quoted(&format!("{name}={value}"))?
    ))
}

fn login_url(microsoft: &Microsoft, step: &str) -> Result<String, String> {
    let plain = |text: &str| {
        !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
    };
    if !plain(microsoft.tenant.trim()) || !plain(microsoft.client.trim()) {
        return Err(
            "enter the directory (tenant) and application (client) identity of your organisation"
                .to_owned(),
        );
    }
    Ok(format!(
        "https://login.microsoftonline.com/{}/oauth2/v2.0/{step}",
        microsoft.tenant.trim()
    ))
}

/// The rights asked for: reading only, and only for what is switched on.
fn scopes(microsoft: &Microsoft) -> String {
    let mut scopes = "offline_access".to_owned();
    if microsoft.mail {
        scopes.push_str(" Mail.Read");
    }
    if !microsoft.site.trim().is_empty() {
        scopes.push_str(" Sites.Read.All");
    }
    scopes
}

/// A request that answers with JSON, whatever the status.
fn json(curl: &mut dyn Curl, order: &str) -> Result<Json, String> {
    let answer = curl.run(&format!("silent\nshow-error\nmax-time = 120\n{order}"))?;
    let value = parse_json(&String::from_utf8_lossy(&answer))
        .map_err(|_| "the answer of the server is not understood".to_owned())?;
    if let Some(error) = value.get("error") {
        let why = match error {
            Json::Text(code) => {
                let told = value.string("error_description");
                let told = told.lines().next().unwrap_or_default();
                if told.is_empty() {
                    code.clone()
                } else {
                    told.to_owned()
                }
            }
            other => other.string("message"),
        };
        return Err(why);
    }
    Ok(value)
}

/// What the person has to do to sign in.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceCode {
    /// The code to type on the page.
    pub user_code: String,
    /// The page of Microsoft to open.
    pub page: String,
    device_code: String,
}

/// Starts signing in: the person opens the page and types the code; the password is typed to
/// Microsoft only and never to this program.
pub fn sign_in_start(microsoft: &Microsoft, curl: &mut dyn Curl) -> Result<DeviceCode, String> {
    if !microsoft.mail && microsoft.site.trim().is_empty() {
        return Err("switch on mail or enter the address of a SharePoint site".to_owned());
    }
    let order = format!(
        "url = {}\n{}{}",
        quoted(&login_url(microsoft, "devicecode")?)?,
        form_field("client_id", microsoft.client.trim())?,
        form_field("scope", &scopes(microsoft))?,
    );
    let answer = json(curl, &order)?;
    let code = DeviceCode {
        user_code: answer.string("user_code"),
        page: answer.string("verification_uri"),
        device_code: answer.string("device_code"),
    };
    if code.user_code.is_empty() || !code.page.starts_with("https://") {
        return Err("the answer of the server is not understood".to_owned());
    }
    Ok(code)
}

fn token(microsoft: &mut Microsoft, curl: &mut dyn Curl, fields: &str) -> Result<String, String> {
    let order = format!(
        "url = {}\n{}{fields}",
        quoted(&login_url(microsoft, "token")?)?,
        form_field("client_id", microsoft.client.trim())?,
    );
    let answer = json(curl, &order)?;
    let (access, refresh) = (
        answer.string("access_token"),
        answer.string("refresh_token"),
    );
    if access.is_empty() {
        return Err("no access was given".to_owned());
    }
    if !refresh.is_empty() {
        microsoft.token = crate::secret::protect(&refresh)?;
    }
    Ok(access)
}

/// Finishes signing in after the person has done their part; keeps the token.
pub fn sign_in_finish(
    microsoft: &mut Microsoft,
    code: &DeviceCode,
    curl: &mut dyn Curl,
) -> Result<(), String> {
    let fields = format!(
        "{}{}",
        form_field("grant_type", "urn:ietf:params:oauth:grant-type:device_code")?,
        form_field("device_code", &code.device_code)?,
    );
    token(microsoft, curl, &fields)?;
    if microsoft.token.is_empty() {
        return Err("no lasting access was given (offline_access)".to_owned());
    }
    Ok(())
}

const GRAPH: &str = "https://graph.microsoft.com/v1.0";

fn get(access: &str, url: &str) -> Result<String, String> {
    Ok(format!(
        "header = {}\nurl = {}\n",
        quoted(&format!("Authorization: Bearer {access}"))?,
        quoted(url)?
    ))
}

/// A download: the bytes go to a file, a redirect is followed (curl sends the token to the
/// first server only).
fn download(access: &str, url: &str, target: &Path) -> Result<String, String> {
    Ok(format!(
        "silent\nshow-error\nfail\nlocation\nmax-time = 120\n{}output = {}\n",
        get(access, url)?,
        quoted(&target.display().to_string())?
    ))
}

/// Only an address of Graph itself is followed with the token.
fn next_page(answer: &Json, key: &str) -> String {
    let next = answer.string(key);
    if next.starts_with("https://graph.microsoft.com/") {
        next
    } else {
        String::new()
    }
}

fn fetch_microsoft(round: &mut Round, curl: &mut dyn Curl, work: &Path) {
    let fields = (|| {
        let kept = crate::secret::reveal(&round.after.microsoft.token)?;
        Ok::<_, String>(format!(
            "{}{}",
            form_field("grant_type", "refresh_token")?,
            form_field("refresh_token", &kept)?
        ))
    })();
    let access = fields.and_then(|fields| token(&mut round.after.microsoft, curl, &fields));
    let access = match access {
        Ok(access) => access,
        Err(problem) => {
            round
                .problems
                .push(format!("Microsoft 365: {problem} (sign in again)"));
            return;
        }
    };
    if round.after.microsoft.mail {
        match fetch_graph_mail(&mut round.after.microsoft, &access, curl, &work.join("365")) {
            Ok(Some(fetched)) => round.fetched.push(fetched),
            Ok(None) => {}
            Err(problem) => round
                .problems
                .push(format!("Microsoft 365 mail: {problem}")),
        }
    }
    if !round.after.microsoft.site.trim().is_empty() {
        match fetch_library(
            &mut round.after.microsoft,
            &access,
            curl,
            &work.join("site"),
        ) {
            Ok(Some(fetched)) => round.fetched.push(fetched),
            Ok(None) => {}
            Err(problem) => round.problems.push(format!("SharePoint: {problem}")),
        }
    }
}

fn fetch_graph_mail(
    microsoft: &mut Microsoft,
    access: &str,
    curl: &mut dyn Curl,
    work: &Path,
) -> Result<Option<Fetched>, String> {
    let since = if microsoft.mail_since.is_empty() {
        let (year, month, day) = crate::calendar::civil_from_days(today_days() - FIRST_DAYS);
        format!("{year:04}-{month:02}-{day:02}T00:00:00Z")
    } else {
        microsoft.mail_since.clone()
    };
    let url = format!(
        "{GRAPH}/me/messages?$filter={}&$orderby=receivedDateTime&$select=id,receivedDateTime&$top={MOST}",
        // Drafts are not yet something that happened.
        percent(&format!("receivedDateTime gt {since} and isDraft eq false"))
    );
    let list = json(curl, &get(access, &url)?)?;
    let messages = list.get("value").map(Json::items).unwrap_or_default();
    if messages.is_empty() {
        return Ok(None);
    }
    fresh(work)?;
    let mut newest = since;
    for (number, message) in messages.iter().enumerate() {
        let id = message.string("id");
        curl.run(&download(
            access,
            &format!("{GRAPH}/me/messages/{}/$value", percent(&id)),
            &work.join(format!("{number:06}.eml")),
        )?)?;
        let received = message.string("receivedDateTime");
        if received > newest {
            newest = received;
        }
    }
    microsoft.mail_since = newest;
    Ok(Some(Fetched {
        command: "import-emails",
        path: work.to_path_buf(),
        temporary: true,
        waiting: 0,
    }))
}

/// `https://host/sites/name` as Graph names a site: `host:/sites/name`.
fn site_name(site: &str) -> Result<String, String> {
    let wrong =
        || "the site is written as https://<organisation>.sharepoint.com/sites/<name>".to_owned();
    let rest = site
        .trim()
        .trim_end_matches('/')
        .strip_prefix("https://")
        .ok_or_else(wrong)?;
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if !host.ends_with(".sharepoint.com") || path.contains(['?', '#']) {
        return Err(wrong());
    }
    Ok(if path.is_empty() {
        host.to_owned()
    } else {
        format!("{host}:/{}", percent(&path.replace("%20", " ")))
    })
}

/// A part of a path that stays inside the folder it is put in.
fn safe_part(name: &str) -> String {
    let name = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect::<String>();
    match name.trim_matches([' ', '.']) {
        "" => "_".to_owned(),
        kept => kept.to_owned(),
    }
}

/// Fetches what changed in the document library of the site since the last look.
fn fetch_library(
    microsoft: &mut Microsoft,
    access: &str,
    curl: &mut dyn Curl,
    work: &Path,
) -> Result<Option<Fetched>, String> {
    let site = json(
        curl,
        &get(
            access,
            &format!("{GRAPH}/sites/{}", site_name(&microsoft.site)?),
        )?,
    )?;
    let site = percent(&site.string("id"));
    if site.is_empty() {
        return Err("the site was not found".to_owned());
    }
    let mut url = if microsoft.delta.is_empty() {
        format!("{GRAPH}/sites/{site}/drive/root/delta")
    } else {
        microsoft.delta.clone()
    };
    fresh(work)?;
    let mut fetched = 0usize;
    // Page after page; a last page says where to continue next time.
    for _ in 0..50 {
        let page = json(curl, &get(access, &url)?)?;
        for item in page.get("value").map(Json::items).unwrap_or_default() {
            let name = item.string("name");
            let wanted = item.get("file").is_some()
                && item.get("deleted").is_none()
                && EXTENSIONS.contains(&extension_of(&name).as_str())
                && !name.starts_with("~$")
                && item.number("size").is_some_and(|size| size <= LARGEST_FILE);
            if !wanted {
                continue;
            }
            // `/drives/<id>/root:/folder/sub` says where in the library it stands.
            let parent = item
                .get("parentReference")
                .map(|reference| reference.string("path"))
                .unwrap_or_default();
            let under = parent.split_once("root:").map_or("", |(_, path)| path);
            let mut target = work.to_path_buf();
            for part in under.split('/').filter(|part| !part.is_empty()) {
                target.push(safe_part(&part.replace("%20", " ")));
            }
            std::fs::create_dir_all(&target)
                .map_err(|error| format!("cannot make {}: {error}", target.display()))?;
            target.push(safe_part(&name));
            curl.run(&download(
                access,
                &format!(
                    "{GRAPH}/sites/{site}/drive/items/{}/content",
                    percent(&item.string("id"))
                ),
                &target,
            )?)?;
            set_changed(&target, &item.string("lastModifiedDateTime"));
            fetched += 1;
        }
        let next = next_page(&page, "@odata.nextLink");
        if next.is_empty() || fetched >= MOST {
            // Stopping before the end continues at the next page next time.
            let last = next_page(&page, "@odata.deltaLink");
            microsoft.delta = if next.is_empty() { last } else { next };
            break;
        }
        url = next;
    }
    Ok((fetched > 0).then(|| Fetched {
        command: "import-documents",
        path: work.to_path_buf(),
        temporary: true,
        waiting: 0,
    }))
}

/// Gives a fetched file the time it was changed on the server, so that a document which does
/// not record its own time is not taken for a new one.
fn set_changed(file: &Path, when: &str) {
    let number = |from: usize, to: usize| when.get(from..to)?.parse::<i64>().ok();
    let seconds = (|| {
        let days = crate::calendar::days_from_civil(number(0, 4)?, number(5, 7)?, number(8, 10)?);
        Some(days * 86_400 + number(11, 13)? * 3600 + number(14, 16)? * 60)
    })();
    let Some(seconds) = seconds.and_then(|s| u64::try_from(s).ok()) else {
        return;
    };
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
    if let Ok(handle) = std::fs::OpenOptions::new().write(true).open(file) {
        let _ = handle.set_modified(time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("oeqms-conn-{name}-{}", std::process::id()))
    }

    #[test]
    fn the_settings_are_kept_in_text_and_read_back() {
        let all = Connections {
            mailbox: Mailbox {
                server: "mail.example.test".into(),
                user: "quality@example.test".into(),
                password: "abcd".into(),
                folder: "Quality".into(),
                last_uid: 7,
                validity: 3,
                skip_sent: true,
                sent_last_uid: 2,
                sent_validity: 4,
                days: 90,
            },
            microsoft: Microsoft {
                tenant: "example.test".into(),
                client: "1234".into(),
                site: "https://x.sharepoint.com/sites/q".into(),
                mail: true,
                delta: "https://graph.microsoft.com/v1.0/x?token=a=b".into(),
                ..Microsoft::default()
            },
            watched: Watched {
                path: "D:\\shared".into(),
                mail: false,
                seen: ["3 17 a b.txt".to_owned()].into(),
            },
            every: 15,
        };
        assert_eq!(Connections::from_text(&all.to_text()), all);
        assert!(all.any());
        assert!(!Connections::default().any());
    }

    #[test]
    fn a_server_is_a_name_and_is_encrypted_unless_it_is_this_computer() {
        assert_eq!(
            address("imap.example.test").unwrap(),
            ("imaps://imap.example.test/".into(), true)
        );
        assert_eq!(
            address("mail.example.test:143").unwrap(),
            ("imap://mail.example.test:143/".into(), true)
        );
        assert_eq!(
            address("127.0.0.1:2000").unwrap(),
            ("imap://127.0.0.1:2000/".into(), false)
        );
        for wrong in ["", "a b", "host/path", "host:x", "a@b", "x\ny"] {
            assert!(address(wrong).is_err(), "{wrong:?}");
        }
        // Nothing typed into a form can add an order of its own.
        assert!(quoted("a\nurl = x").is_err());
        assert_eq!(quoted("a\"b\\c").unwrap(), "\"a\\\"b\\\\c\"");
        assert_eq!(imap_day(20_800), "13-Dec-2026");
    }

    /// A mailbox on this computer that answers as an IMAP server does. It notes what it was
    /// asked.
    #[cfg(windows)]
    fn mail_server(connections: usize) -> (u16, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let log = asked.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(connections).flatten() {
                let mut sent = false;
                let mut out = stream.try_clone().unwrap();
                out.write_all(b"* OK ready\r\n").unwrap();
                for line in BufReader::new(stream).lines() {
                    let Ok(line) = line else { break };
                    log.lock().unwrap().push(line.clone());
                    let (tag, rest) = line.split_once(' ').unwrap_or((&line, ""));
                    let upper = rest.to_ascii_uppercase();
                    if upper.starts_with("SELECT") {
                        sent = upper.contains("SENT");
                    }
                    let body = |uid: &str| {
                        let kind = if sent { "Reply" } else { "Message" };
                        format!(
                            "Subject: {kind} {uid}\r\nDate: Mon, 7 Dec 2026 09:0{uid}:00 +0000\r\nFrom: ana@example.test\r\n\r\nSee q-000{uid}.\r\n"
                        )
                    };
                    let answer = if upper.starts_with("CAPABILITY") {
                        "* CAPABILITY IMAP4rev1\r\n".to_owned()
                    } else if upper.starts_with("LIST") {
                        "* LIST (\\HasNoChildren) \"/\" \"INBOX\"\r\n* LIST (\\HasNoChildren \\Sent) \"/\" \"Sent Items\"\r\n".to_owned()
                    } else if upper.starts_with("STATUS") {
                        "* STATUS \"INBOX\" (UIDVALIDITY 9)\r\n".to_owned()
                    } else if upper.starts_with("SELECT") {
                        "* 2 EXISTS\r\n* OK [UIDVALIDITY 9] ok\r\n".to_owned()
                    } else if upper.starts_with("UID SEARCH UNSEEN") {
                        "* SEARCH 2\r\n".to_owned()
                    } else if upper.starts_with("UID SEARCH") {
                        "* SEARCH 1 2\r\n".to_owned()
                    } else if upper.starts_with("UID FETCH") {
                        let uid = rest.split_whitespace().nth(2).unwrap_or("1");
                        let text = body(uid);
                        format!(
                            "* {uid} FETCH (UID {uid} BODY[] {{{}}}\r\n{text})\r\n",
                            text.len()
                        )
                    } else {
                        String::new()
                    };
                    let done = format!("{answer}{tag} OK done\r\n");
                    if out.write_all(done.as_bytes()).is_err() || upper.starts_with("LOGOUT") {
                        break;
                    }
                }
            }
        });
        (port, asked)
    }

    /// The whole way with the real `curl` of Windows against a mailbox on this computer.
    #[cfg(windows)]
    #[test]
    fn new_messages_of_a_mailbox_are_fetched_and_left_unread() {
        let (port, asked) = mail_server(32);
        let mut mailbox = Mailbox {
            server: format!("127.0.0.1:{port}"),
            user: "tester".into(),
            password: crate::secret::protect("test-only").unwrap(),
            ..Mailbox::default()
        };
        let folder = work("imap");
        let fetched = fetch_mailbox(&mut mailbox, &mut SystemCurl, &folder)
            .expect("fetched")
            .0
            .expect("something new");
        assert_eq!(fetched.command, "import-emails");
        assert_eq!((mailbox.last_uid, mailbox.validity), (2, 9));
        assert_eq!((mailbox.sent_last_uid, mailbox.sent_validity), (2, 9));
        let commands = crate::email_import::commands(&folder.display().to_string()).unwrap();
        // What was received and what was sent, in the order of their times.
        let names = commands.iter().map(|c| c[2].as_str()).collect::<Vec<_>>();
        assert_eq!(names.len(), 4, "{names:?}");
        assert!(names.iter().any(|n| n.ends_with("09:02 ana: Message 2")));
        assert!(names.iter().any(|n| n.ends_with("09:01 ana: Reply 1")));
        let log = asked.lock().unwrap().join("\n");
        // Only the message that was unread is made unread again.
        assert!(log.contains("UID STORE 2 -FLAGS.SILENT (\\Seen)"), "{log}");
        assert!(log.contains("LOGIN"), "{log}");
        // The next look asks only for what came after.
        drop(asked);
        let again = fetch_mailbox(&mut mailbox, &mut SystemCurl, &folder).expect("asked");
        assert_eq!(again, (None, None));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn folders_are_named_as_imap_names_them() {
        assert_eq!(modified_utf7("INBOX"), "INBOX");
        assert_eq!(modified_utf7("R&D"), "R&-D");
        // The examples of RFC 3501 and a Slovene name.
        assert_eq!(
            modified_utf7("~peter/mail/台北/日本語"),
            "~peter/mail/&U,BTFw-/&ZeVnLIqe-"
        );
        assert_eq!(modified_utf7("pošta"), "po&AWE-ta");
        let list = b"* LIST (\\HasNoChildren) \"/\" \"INBOX\"\r\n* LIST (\\Sent) \"/\" \"[Gmail]/Sent Mail\"\r\n";
        assert_eq!(sent_folder(list).as_deref(), Some("[Gmail]/Sent Mail"));
        assert_eq!(
            sent_folder(b"* LIST (\\Sent) \".\" Sent\r\n").as_deref(),
            Some("Sent")
        );
        assert_eq!(sent_folder(b"* LIST () \"/\" \"INBOX\"\r\n"), None);
    }

    /// Answers by what the order asks for, and keeps the orders.
    #[cfg(windows)]
    struct Answers(Vec<(&'static str, String)>, Vec<String>);

    #[cfg(windows)]
    impl Curl for Answers {
        fn run(&mut self, config: &str) -> Result<Vec<u8>, String> {
            self.1.push(config.to_owned());
            let url = config
                .lines()
                .find_map(|line| line.strip_prefix("url = "))
                .unwrap_or_default();
            let answer = self
                .0
                .iter()
                .find(|(part, _)| url.contains(part))
                .map(|(_, answer)| answer.clone())
                .ok_or_else(|| format!("unexpected {url}"))?;
            match config
                .lines()
                .find_map(|line| line.strip_prefix("output = "))
            {
                Some(target) => {
                    let target = target.trim_matches('"').replace("\\\\", "\\");
                    std::fs::write(target, answer).map_err(|error| error.to_string())?;
                    Ok(Vec::new())
                }
                None => Ok(answer.into_bytes()),
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn signing_in_gives_a_code_and_the_token_is_kept_protected() {
        let mut microsoft = Microsoft {
            tenant: "example.test".into(),
            client: "app-1".into(),
            mail: true,
            ..Microsoft::default()
        };
        let mut curl = Answers(
            vec![
                ("/devicecode", r#"{"user_code":"ABCD","verification_uri":"https://microsoft.com/devicelogin","device_code":"dev-1"}"#.into()),
                ("/token", r#"{"access_token":"at","refresh_token":"test-refresh"}"#.into()),
            ],
            Vec::new(),
        );
        let code = sign_in_start(&microsoft, &mut curl).unwrap();
        assert_eq!(code.user_code, "ABCD");
        assert!(
            curl.1[0].contains("scope=offline_access Mail.Read\""),
            "{}",
            curl.1[0]
        );
        sign_in_finish(&mut microsoft, &code, &mut curl).unwrap();
        assert_eq!(
            crate::secret::reveal(&microsoft.token).unwrap(),
            "test-refresh"
        );
        assert!(!microsoft.token.contains("refresh"));
        // What the server refuses is said in its words.
        let mut refusing = Answers(
            vec![(
                "/devicecode",
                r#"{"error":"unauthorized_client","error_description":"Not allowed.\r\nTrace"}"#
                    .into(),
            )],
            Vec::new(),
        );
        assert_eq!(
            sign_in_start(&microsoft, &mut refusing),
            Err("Not allowed.".into())
        );
    }

    #[cfg(windows)]
    #[test]
    fn new_mail_and_changed_files_of_microsoft_365_are_fetched() {
        let connections = Connections {
            microsoft: Microsoft {
                tenant: "example.test".into(),
                client: "app-1".into(),
                site: "https://org.sharepoint.com/sites/Quality".into(),
                mail: true,
                token: crate::secret::protect("test-refresh").unwrap(),
                ..Microsoft::default()
            },
            ..Connections::default()
        };
        let mut curl = Answers(
            vec![
                ("/token", r#"{"access_token":"at","refresh_token":"test-refresh-2"}"#.into()),
                ("/$value", "Subject: From 365\r\nDate: Mon, 7 Dec 2026 09:00:00 +0000\r\n\r\nq-0001\r\n".into()),
                ("/me/messages?", r#"{"value":[{"id":"m1","receivedDateTime":"2026-12-07T09:00:05Z"}]}"#.into()),
                ("/items/f1/content", "Plan for q-0002".into()),
                ("/drive/root/delta", r#"{"value":[
                    {"id":"d1","name":"Reports","folder":{}},
                    {"id":"f1","name":"plan.txt","file":{},"size":15,"lastModifiedDateTime":"2026-12-01T10:30:00Z","parentReference":{"path":"/drives/x/root:/Reports/..%20"}},
                    {"id":"f2","name":"film.mp4","file":{},"size":10},
                    {"id":"f3","name":"gone.txt","file":{},"deleted":{},"size":1}
                ],"@odata.deltaLink":"https://graph.microsoft.com/v1.0/next?t=1"}"#.into()),
                ("/sites/org.sharepoint.com:/sites/Quality", r#"{"id":"org,1,2"}"#.into()),
            ],
            Vec::new(),
        );
        let folder = work("graph");
        let round = fetch_all(&connections, &mut curl, &folder);
        assert!(round.problems.is_empty(), "{:?}", round.problems);
        assert_eq!(round.fetched.len(), 2);
        assert_eq!(round.after.microsoft.mail_since, "2026-12-07T09:00:05Z");
        assert_eq!(
            round.after.microsoft.delta,
            "https://graph.microsoft.com/v1.0/next?t=1"
        );
        assert_eq!(
            crate::secret::reveal(&round.after.microsoft.token).unwrap(),
            "test-refresh-2"
        );
        let mail =
            crate::email_import::commands(&round.fetched[0].path.display().to_string()).unwrap();
        assert!(mail[0][2].ends_with("From 365"));
        // A folder name of the server cannot lead out of the fetch's own folder.
        let kept = round.fetched[1]
            .path
            .join("Reports")
            .join("_")
            .join("plan.txt");
        assert!(kept.is_file(), "{kept:?}");
        let documents =
            crate::document_import::commands(&round.fetched[1].path.display().to_string()).unwrap();
        assert!(
            documents[0][2].starts_with("2026-12-01 10:30 document: Reports"),
            "{:?}",
            documents[0]
        );
        // The token goes only to Microsoft.
        assert!(curl
            .1
            .iter()
            .filter(|o| o.contains("Bearer"))
            .all(|o| o.contains("url = \"https://graph.microsoft.com/")));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_watched_folder_is_taken_in_once_and_again_when_a_file_changes() {
        let folder = work("watched");
        let _ = std::fs::remove_dir_all(&folder);
        let source = folder.join("shared");
        std::fs::create_dir_all(source.join("sub")).unwrap();
        std::fs::write(source.join("sub/a.txt"), "About q-0001").unwrap();
        let file = folder.join("kept.connections");
        let connections = Connections::default()
            .with(&Entered {
                watched: source.display().to_string(),
                every: "15".into(),
                ..Entered::default()
            })
            .unwrap();
        connections.save(&file).unwrap();
        let mut app = crate::scenario::DemoApp::new();
        let journal = crate::journal::Journal::at(folder.join("state.journal"));
        let mut look = |connections: &Connections| {
            let round = fetch_all(connections, &mut SystemCurl, &folder.join("work"));
            take_in(&mut app, &journal, &file, round)
        };
        let (said, ok) = look(&connections);
        assert!(ok && said.contains("1 of 1 entries"), "{said}");
        let connections = Connections::load(&file);
        assert_eq!(connections.watched.seen.len(), 1);
        assert_eq!(connections.every, 15);
        assert_eq!(look(&connections).0, "Nothing new.");
        std::fs::write(source.join("sub/a.txt"), "About q-0001 and more").unwrap();
        std::fs::write(source.join("b.txt"), "new").unwrap();
        let round = fetch_all(&connections, &mut SystemCurl, &folder.join("work"));
        assert_eq!(round.after.watched.seen.len(), 2);
        std::fs::remove_dir_all(folder).ok();
    }

    #[test]
    fn what_one_fetch_does_not_take_is_said_and_comes_with_the_next() {
        let folder = work("many");
        let _ = std::fs::remove_dir_all(&folder);
        let source = folder.join("shared");
        std::fs::create_dir_all(&source).unwrap();
        for number in 0..MOST + 3 {
            std::fs::write(source.join(format!("{number:04}.txt")), "x").unwrap();
        }
        let mut watched = Watched {
            path: source.display().to_string(),
            ..Watched::default()
        };
        let (fetched, unread) = look_at_folder(&mut watched, &folder.join("work")).unwrap();
        assert_eq!((fetched.unwrap().waiting, unread), (3, None));
        let (fetched, _) = look_at_folder(&mut watched, &folder.join("work")).unwrap();
        assert_eq!(fetched.unwrap().waiting, 0);
        assert_eq!(watched.seen.len(), MOST + 3);
        std::fs::remove_dir_all(folder).ok();
    }

    /// Windows lets a program hold a file so that no other may read it.
    #[cfg(windows)]
    #[test]
    fn a_file_held_by_another_program_is_left_for_later_and_the_rest_taken() {
        use std::os::windows::fs::OpenOptionsExt;
        let folder = work("held");
        let _ = std::fs::remove_dir_all(&folder);
        let source = folder.join("shared");
        std::fs::create_dir_all(&source).unwrap();
        for name in ["a.txt", "b.txt", "c.txt"] {
            std::fs::write(source.join(name), name).unwrap();
        }
        let file = folder.join("kept.connections");
        let connections = Connections::default()
            .with(&Entered {
                watched: source.display().to_string(),
                ..Entered::default()
            })
            .unwrap();
        connections.save(&file).unwrap();
        let mut app = crate::scenario::DemoApp::new();
        let journal = crate::journal::Journal::at(folder.join("state.journal"));
        let mut look = |connections: &Connections| {
            let round = fetch_all(connections, &mut SystemCurl, &folder.join("work"));
            take_in(&mut app, &journal, &file, round)
        };
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(source.join("b.txt"))
            .unwrap();
        let (said, ok) = look(&connections);
        assert!(!ok && said.contains("2 of 2 entries"), "{said}");
        assert!(said.contains("cannot read b.txt"), "{said}");
        drop(held);
        let (said, ok) = look(&Connections::load(&file));
        assert!(ok && said.contains("1 of 1 entries"), "{said}");
        std::fs::remove_dir_all(folder).ok();
    }

    #[test]
    fn what_is_entered_forgets_what_belonged_to_another_source() {
        let before = Connections {
            mailbox: Mailbox {
                server: "mail.example.test".into(),
                user: "a@example.test".into(),
                password: "ab".into(),
                last_uid: 5,
                ..Mailbox::default()
            },
            microsoft: Microsoft {
                tenant: "t".into(),
                client: "c".into(),
                token: "cd".into(),
                ..Microsoft::default()
            },
            ..Connections::default()
        };
        assert_eq!(before.with(&Entered::of(&before)).unwrap(), before);
        let mut entered = Entered::of(&before);
        entered.user = "b@example.test".into();
        entered.client = "other".into();
        let after = before.with(&entered).unwrap();
        assert_eq!(
            (after.mailbox.password.as_str(), after.mailbox.last_uid),
            ("", 0)
        );
        assert!(after.microsoft.token.is_empty());
        // A longer look back starts the reading anew; thirty days is what is meant by none.
        let mut entered = Entered::of(&before);
        assert_eq!((entered.days.as_str(), entered.sent), ("30", true));
        entered.days = "90".into();
        entered.sent = false;
        let longer = before.with(&entered).unwrap();
        assert_eq!(
            (
                longer.mailbox.days,
                longer.mailbox.last_uid,
                longer.mailbox.skip_sent
            ),
            (90, 0, true)
        );
        for (server, site, every) in [
            ("bad server", "", "0"),
            ("mail.example.test", "http://elsewhere", "0"),
            ("mail.example.test", "", "often"),
        ] {
            let mut entered = Entered::of(&before);
            entered.server = server.into();
            entered.site = site.into();
            entered.every = every.into();
            assert!(before.with(&entered).is_err(), "{server} {site} {every}");
        }
    }

    #[test]
    fn a_site_is_named_from_its_address_and_nothing_else() {
        assert_eq!(
            site_name("https://org.sharepoint.com/sites/Quality%20Team/").unwrap(),
            "org.sharepoint.com:/sites/Quality%20Team"
        );
        assert_eq!(
            site_name("https://org.sharepoint.com").unwrap(),
            "org.sharepoint.com"
        );
        for wrong in [
            "http://org.sharepoint.com",
            "https://evil.test/sites/x",
            "org.sharepoint.com",
        ] {
            assert!(site_name(wrong).is_err(), "{wrong}");
        }
        assert_eq!(safe_part(".."), "_");
        assert_eq!(safe_part("a/b"), "a_b");
    }
}
