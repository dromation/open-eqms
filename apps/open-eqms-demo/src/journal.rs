use std::cell::Cell;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

const JOURNAL_ENV: &str = "OPEN_EQMS_DEMO_JOURNAL";
const DEFAULT_JOURNAL_FILE: &str = "open-eqms-demo.journal";

/// Append-only record of the commands that changed demo state.
///
/// The demo is deterministic (identities, clock and ordering are all scripted),
/// so replaying the same commands in the same order rebuilds the same state.
///
/// A process that stays alive (the shell) holds state in memory. If another process
/// appends to the journal meanwhile, that state is stale: identities it would hand out
/// are already taken in the file. The journal therefore remembers how many entries it
/// has seen and refuses to append, or to let a state-changing command run, once the
/// file holds a different number.
pub struct Journal {
    path: PathBuf,
    known_entries: Cell<usize>,
}

impl Journal {
    pub fn from_env() -> Self {
        let path = std::env::var_os(JOURNAL_ENV)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(DEFAULT_JOURNAL_FILE));
        Self::at(path)
    }

    pub fn at(path: PathBuf) -> Self {
        Self {
            path,
            known_entries: Cell::new(0),
        }
    }

    /// Reads every recorded command. A missing file is an empty journal.
    pub fn load(&self) -> Result<Vec<Vec<String>>, String> {
        let commands = self.read_commands()?;
        self.known_entries.set(commands.len());
        Ok(commands)
    }

    /// Fails when the file no longer holds exactly the entries this journal has seen.
    pub fn ensure_current(&self) -> Result<(), String> {
        let on_disk = self.read_commands()?.len();
        let known = self.known_entries.get();
        if on_disk == known {
            return Ok(());
        }
        Err(format!(
            "journal {} was changed by another process ({on_disk} entries on disk, {known} known); restart to reload it",
            self.path.display()
        ))
    }

    fn read_commands(&self) -> Result<Vec<Vec<String>>, String> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(format!(
                    "cannot read journal {}: {error}",
                    self.path.display()
                ))
            }
        };
        text.lines()
            .enumerate()
            .filter(|(_, line)| !line.is_empty())
            .map(|(index, line)| {
                decode_command(line).map_err(|message| {
                    format!(
                        "journal {} line {}: {message}",
                        self.path.display(),
                        index + 1
                    )
                })
            })
            .collect()
    }

    pub fn append(&self, args: &[String]) -> Result<(), String> {
        self.ensure_current()?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|error| format!("cannot open journal {}: {error}", self.path.display()))?;
        writeln!(file, "{}", encode_command(args))
            .map_err(|error| format!("cannot write journal {}: {error}", self.path.display()))?;
        self.known_entries.set(self.known_entries.get() + 1);
        Ok(())
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }
}

/// Encodes one command as a single line: arguments joined by tabs, with
/// backslash, tab, newline and carriage return escaped.
pub fn encode_command(args: &[String]) -> String {
    args.iter()
        .map(|arg| {
            let mut escaped = String::with_capacity(arg.len());
            for character in arg.chars() {
                match character {
                    '\\' => escaped.push_str("\\\\"),
                    '\t' => escaped.push_str("\\t"),
                    '\n' => escaped.push_str("\\n"),
                    '\r' => escaped.push_str("\\r"),
                    other => escaped.push(other),
                }
            }
            escaped
        })
        .collect::<Vec<_>>()
        .join("\t")
}

pub fn decode_command(line: &str) -> Result<Vec<String>, String> {
    line.split('\t')
        .map(|field| {
            let mut decoded = String::with_capacity(field.len());
            let mut characters = field.chars();
            while let Some(character) = characters.next() {
                if character != '\\' {
                    decoded.push(character);
                    continue;
                }
                match characters.next() {
                    Some('\\') => decoded.push('\\'),
                    Some('t') => decoded.push('\t'),
                    Some('n') => decoded.push('\n'),
                    Some('r') => decoded.push('\r'),
                    Some(other) => return Err(format!("unknown escape \\{other}")),
                    None => return Err("line ends inside an escape".to_owned()),
                }
            }
            Ok(decoded)
        })
        .collect()
}
