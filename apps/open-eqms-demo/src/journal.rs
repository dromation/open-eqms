use std::cell::Cell;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, Write};
use std::path::PathBuf;

const JOURNAL_ENV: &str = "OPEN_EQMS_DEMO_JOURNAL";
const DEFAULT_JOURNAL_FILE: &str = "open-eqms-demo.journal";

/// An entry that says when the command after it was done.
pub const TIME_ENTRY: &str = "@time";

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
    /// The size of the file those entries were in, so that an unchanged file is known
    /// without reading it again before every command.
    known_bytes: Cell<u64>,
    /// The file does not end with a new line: the last writing was cut off (or somebody
    /// edited it), so the next entry must not be glued to it.
    open_line: Cell<bool>,
    /// An import is writing many entries: they go to the disk together at its end.
    gathering: Cell<bool>,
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
            known_bytes: Cell::new(0),
            open_line: Cell::new(false),
            gathering: Cell::new(false),
        }
    }

    /// Reads every recorded command. A missing file is an empty journal.
    pub fn load(&self) -> Result<Vec<Vec<String>>, String> {
        let (commands, bytes) = self.read_commands()?;
        self.known_entries.set(commands.len());
        self.known_bytes.set(bytes);
        Ok(commands)
    }

    /// Fails when the file no longer holds exactly the entries this journal has seen.
    pub fn ensure_current(&self) -> Result<(), String> {
        // Appending always makes the file longer, so the same size is the same journal.
        let size = fs::metadata(&self.path).map_or(0, |found| found.len());
        if size == self.known_bytes.get() {
            return Ok(());
        }
        let (commands, bytes) = self.read_commands()?;
        let on_disk = commands.len();
        let known = self.known_entries.get();
        if on_disk == known {
            self.known_bytes.set(bytes);
            return Ok(());
        }
        Err(format!(
            "journal {} was changed by another process ({on_disk} entries on disk, {known} known); read it again (Refresh in the window) or restart",
            self.path.display()
        ))
    }

    /// Whether another process has added entries since this journal last read or wrote.
    /// A file that lost entries (deleted, replaced by a shorter one) does not count: what
    /// is held in memory is then the better copy.
    pub fn grown(&self) -> bool {
        let size = fs::metadata(&self.path).map_or(0, |found| found.len());
        size > self.known_bytes.get()
            && self
                .read_commands()
                .is_ok_and(|(commands, _)| commands.len() > self.known_entries.get())
    }

    /// The commands in the file, and the size of the file they were read from.
    fn read_commands(&self) -> Result<(Vec<Vec<String>>, u64), String> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok((Vec::new(), 0))
            }
            Err(error) => {
                return Err(format!(
                    "cannot read journal {}: {error}",
                    self.path.display()
                ))
            }
        };
        let commands = text
            .lines()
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
            .collect::<Result<Vec<_>, String>>()?;
        self.open_line
            .set(!text.is_empty() && !text.ends_with('\n'));
        Ok((commands, text.len() as u64))
    }

    pub fn append(&self, args: &[String]) -> Result<(), String> {
        self.write_entries(&[encode_command(args)])
    }

    /// Appends the command with the time it was done, as an entry of its own before it.
    pub fn append_timed(&self, time: &str, args: &[String]) -> Result<(), String> {
        let mark = [TIME_ENTRY.to_owned(), time.to_owned()];
        self.write_entries(&[encode_command(&mark), encode_command(args)])
    }

    /// The first entry of the file, which tells one journal from another.
    pub fn first_entry(&self) -> Option<String> {
        let file = fs::File::open(&self.path).ok()?;
        std::io::BufReader::new(file)
            .lines()
            .map_while(Result::ok)
            .find(|line| !line.is_empty())
    }

    /// Many entries are being written and go to the disk together.
    pub fn is_gathering(&self) -> bool {
        self.gathering.get()
    }

    fn write_entries(&self, entries: &[String]) -> Result<(), String> {
        self.ensure_current()?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|error| format!("cannot open journal {}: {error}", self.path.display()))?;
        let start = if self.open_line.get() { "\n" } else { "" };
        let line = format!("{start}{}\n", entries.join("\n"));
        // In one piece, and on the disk before the entry counts as recorded: a power cut
        // must not take what the application has said it saved.
        file.write_all(line.as_bytes())
            .and_then(|()| {
                if self.gathering.get() {
                    Ok(())
                } else {
                    file.sync_data()
                }
            })
            .map_err(|error| format!("cannot write journal {}: {error}", self.path.display()))?;
        self.known_entries
            .set(self.known_entries.get() + entries.len());
        self.known_bytes
            .set(self.known_bytes.get() + line.len() as u64);
        self.open_line.set(false);
        Ok(())
    }

    /// Runs something that records many entries and puts them on the disk once, when it is
    /// done, instead of after each of them.
    pub fn gathered<T>(&self, record: impl FnOnce() -> T) -> (T, Result<(), String>) {
        let before = self.gathering.replace(true);
        let result = record();
        self.gathering.set(before);
        let saved = if before || self.known_entries.get() == 0 {
            Ok(())
        } else {
            OpenOptions::new()
                .append(true)
                .open(&self.path)
                .and_then(|file| file.sync_data())
                .map_err(|error| format!("cannot save journal {}: {error}", self.path.display()))
        };
        (result, saved)
    }

    /// Where the records are kept, as a person would look for it.
    pub fn full_path(&self) -> PathBuf {
        std::env::current_dir().map_or_else(|_| self.path.clone(), |here| here.join(&self.path))
    }

    /// Fails when nothing could be written: a folder that is not the user's, a file marked
    /// read only. Asked before a command runs, so that nothing is done that cannot be kept.
    pub fn check_writable(&self) -> Result<(), String> {
        let existed = self.path.exists();
        let opened = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path);
        match opened {
            Ok(_) => {
                if !existed {
                    let _ = fs::remove_file(&self.path);
                }
                Ok(())
            }
            Err(error) => Err(format!(
                "Nothing was done: your records cannot be saved to {} ({error}). Start the \
                 program from a folder of your own, or set {JOURNAL_ENV} to a file in one.",
                self.full_path().display()
            )),
        }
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
