//! A message as Outlook saves it (`.msg`): what is dragged out of Outlook into a folder.
//!
//! The file is a "compound file" (a small file system in one file) whose streams are named
//! after the properties of the message. Only what the timeline keeps is read: when, who to
//! whom, the subject, the text, the attached files and which message it answers.

use std::collections::BTreeMap;

use crate::compound::{long, Compound};
use crate::email_import::{Message, Parts};

pub use crate::compound::SIGNATURE;

/// The most attached files looked at in one message.
const MOST_ATTACHED: usize = 200;

/// The properties of one storage: the message, or one of its attachments.
struct Properties<'a, 'b> {
    file: &'b Compound<'a>,
    names: BTreeMap<String, usize>,
}

impl Properties<'_, '_> {
    fn stream(&self, tag: &str) -> Option<Vec<u8>> {
        self.file
            .read(*self.names.get(&format!("__substg1.0_{tag}"))?)
    }

    /// A text property: in UTF-16, else in the Windows set.
    fn text(&self, id: &str) -> String {
        if let Some(bytes) = self.stream(&format!("{id}001F")) {
            let units = bytes
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .take_while(|unit| *unit != 0)
                .collect::<Vec<_>>();
            return String::from_utf16_lossy(&units);
        }
        self.stream(&format!("{id}001E"))
            .map(|bytes| {
                crate::documents::plain_text(&bytes)
                    .trim_end_matches('\0')
                    .to_owned()
            })
            .unwrap_or_default()
    }
}

/// A time of the fixed-size properties (100 ns since 1601) as the day and time in UTC.
fn time_of(properties: &[u8], id: u16) -> Option<(String, String)> {
    // 32 bytes of counts for a message, then entries of 16 bytes: tag, flags, value.
    let value = properties.get(32..)?.chunks_exact(16).find_map(|entry| {
        let tag = long(entry, 0)?;
        (tag == u32::from(id) << 16 | 0x0040)
            .then(|| u64::from_le_bytes(entry[8..16].try_into().unwrap_or_default()))
    })?;
    let seconds = i64::try_from(value / 10_000_000).ok()? - 11_644_473_600;
    if seconds <= 0 {
        return None;
    }
    let (year, month, day) = crate::calendar::civil_from_days(seconds / 86_400);
    let of_day = seconds % 86_400;
    Some((
        format!("{year:04}-{month:02}-{day:02}"),
        format!("{:02}:{:02}", of_day / 3600, of_day % 3600 / 60),
    ))
}

/// The message of a `.msg` file; `None` when the file is not one or carries no time (a
/// draft, or a saved item of another kind).
pub fn read(data: &[u8]) -> Option<Message> {
    let file = Compound::open(data)?;
    let root = Properties {
        file: &file,
        names: file.children(0),
    };
    // The headers as they travelled, when the message did travel.
    let headers = root.text("007D");
    let fixed = root
        .names
        .get("__properties_version1.0")
        .and_then(|&entry| file.read(entry))
        .unwrap_or_default();
    let (date, time) = header_of(&headers, "date")
        .and_then(|value| crate::email_import::utc_of(&value))
        // Sent (client submit), else delivered.
        .or_else(|| time_of(&fixed, 0x0039))
        .or_else(|| time_of(&fixed, 0x0E06))?;

    let name = [root.text("0C1A"), root.text("0042")]
        .into_iter()
        .find(|name| !name.is_empty())
        .unwrap_or_default();
    // An address inside Exchange is not one that can be written to; it is left out.
    let address = [root.text("5D01"), root.text("0C1F"), root.text("0065")]
        .into_iter()
        .find(|address| address.contains('@'))
        .unwrap_or_default();
    let from = match (name.is_empty(), address.is_empty()) {
        (false, false) => format!("{name} <{address}>"),
        (false, true) => name,
        _ => address,
    };

    let mut text = root.text("1000");
    if text.trim().is_empty() {
        if let Some(html) = root.stream("10130102") {
            text = crate::email_import::strip_tags(&crate::documents::plain_text(&html));
        }
    }
    let attachments = root
        .names
        .iter()
        .filter(|(name, _)| name.starts_with("__attach_version1.0_"))
        .take(MOST_ATTACHED)
        .filter_map(|(_, &entry)| {
            let attached = Properties {
                file: &file,
                names: file.children(entry),
            };
            let name = [attached.text("3707"), attached.text("3704")]
                .into_iter()
                .find(|name| !name.is_empty())?;
            // Pictures shown inside the text have no name worth keeping either way.
            Some((name, attached.stream("37010102").unwrap_or_default()))
        })
        .collect();
    let id = [
        root.text("1035"),
        header_of(&headers, "message-id").unwrap_or_default(),
    ]
    .into_iter()
    .find(|id| !id.is_empty())
    .unwrap_or_default();
    let reply = [
        root.text("1042"),
        header_of(&headers, "in-reply-to").unwrap_or_default(),
    ]
    .into_iter()
    .find(|id| !id.is_empty())
    .unwrap_or_default();
    Some(
        Parts {
            date,
            time,
            from,
            to: root.text("0E04"),
            subject: root.text("0037"),
            text,
            attachments,
            id,
            reply_to: reply,
        }
        .message(),
    )
}

/// The value of a header among the travelled headers, unfolded.
fn header_of(headers: &str, name: &str) -> Option<String> {
    let mut value: Option<String> = None;
    for line in headers.lines() {
        match &mut value {
            Some(value) if line.starts_with([' ', '\t']) => {
                value.push(' ');
                value.push_str(line.trim());
            }
            Some(_) => break,
            None => {
                if let Some((known, rest)) = line.split_once(':') {
                    if known.eq_ignore_ascii_case(name) {
                        value = Some(rest.trim().to_owned());
                    }
                }
            }
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compound::compound_of;

    fn wide(text: &str) -> Vec<u8> {
        text.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    fn filetime_entry(id: u16, unix: i64) -> Vec<u8> {
        let mut bytes = vec![0u8; 32];
        bytes.extend_from_slice(&(u32::from(id) << 16 | 0x0040).to_le_bytes());
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(&(((unix + 11_644_473_600) as u64) * 10_000_000).to_le_bytes());
        bytes
    }

    #[test]
    fn a_message_of_outlook_is_read_with_its_attachments() {
        // 2026-12-07 08:15:00 UTC.
        let sent = 1_796_631_300;
        let file = compound_of(&[
            ("__substg1.0_0037001F", wide("Claim q-0018 čas")),
            ("__substg1.0_0C1A001F", wide("Ana Novak")),
            ("__substg1.0_5D01001F", wide("ana@example.test")),
            ("__substg1.0_0E04001F", wide("Person B")),
            (
                "__substg1.0_1000001F",
                wide("Glej prilogo.\r\n> staro q-0099"),
            ),
            ("__substg1.0_1035001F", wide("<b@x>")),
            ("__substg1.0_1042001F", wide("<a@x>")),
            ("__properties_version1.0", filetime_entry(0x0039, sent)),
            (
                "__attach_version1.0_#00000000/__substg1.0_3707001F",
                wide("note.txt"),
            ),
            (
                "__attach_version1.0_#00000000/__substg1.0_37010102",
                b"about asset-0001 ".repeat(400),
            ),
        ]);
        let message = read(&file).expect("a message");
        assert_eq!(
            (message.date.as_str(), message.time.as_str()),
            ("2026-12-07", "08:15")
        );
        assert_eq!(message.from, "Ana Novak <ana@example.test>");
        assert_eq!(message.to, "Person B");
        assert_eq!(message.subject, "Claim q-0018 čas");
        assert_eq!(message.excerpt, "Glej prilogo.");
        assert_eq!(message.attachments, ["note.txt"]);
        // The long attachment lies in whole sectors, the texts in small pieces.
        assert_eq!(message.about, ["q-0018", "asset-0001"]);
        assert_eq!(
            (message.id.as_str(), message.reply_to.as_str()),
            ("b@x", "a@x")
        );
    }

    #[test]
    fn the_travelled_headers_give_the_time_when_there_are_any() {
        let file = compound_of(&[
            (
                "__substg1.0_007D001F",
                wide("From: a@b\r\nDate: Tue, 8 Dec 2026 10:00:00 +0100\r\nMessage-ID:\r\n <c@x>\r\n"),
            ),
            ("__substg1.0_10130102", b"<p>Only HTML</p>".to_vec()),
        ]);
        let message = read(&file).expect("a message");
        assert_eq!(
            (message.date.as_str(), message.time.as_str()),
            ("2026-12-08", "09:00")
        );
        assert_eq!(message.excerpt, "Only HTML");
        assert_eq!(message.id, "c@x");
    }

    #[test]
    fn what_is_not_a_message_gives_nothing() {
        assert!(read(b"text").is_none());
        assert!(read(&compound_of(&[("__substg1.0_0037001F", wide("No time"))])).is_none());
        assert!(read(&SIGNATURE).is_none());
    }
}

#[cfg(test)]
mod look {
    /// Reads the `.msg` files under a folder of the person's and says only how much was
    /// read: `OPEN_EQMS_DOCS=<folder> cargo test -p open-eqms-demo reads_saved_outlook -- --ignored --nocapture`.
    #[test]
    #[ignore = "reads files outside the repository"]
    fn reads_saved_outlook_messages() {
        let root = std::env::var("OPEN_EQMS_DOCS").expect("OPEN_EQMS_DOCS");
        let mut folders = vec![std::path::PathBuf::from(root)];
        let mut counts = [0usize; 10];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                if !path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("msg"))
                {
                    continue;
                }
                let Ok(bytes) = std::fs::read(&path) else {
                    continue;
                };
                counts[0] += 1;
                let Some(message) = super::read(&bytes) else {
                    counts[1] += 1;
                    continue;
                };
                counts[2] += usize::from(!message.from.is_empty());
                counts[3] += usize::from(!message.subject.is_empty());
                counts[4] += usize::from(!message.excerpt.is_empty());
                counts[5] += usize::from(!message.to.is_empty());
                counts[6] += message.attachments.len();
                counts[7] += usize::from(!message.id.is_empty());
                counts[8] += usize::from(message.from.contains('@'));
                let odd = message
                    .excerpt
                    .chars()
                    .filter(|c| *c == '\u{fffd}' || c.is_control())
                    .count();
                counts[9] += usize::from(odd > 3);
            }
        }
        let names = [
            "files",
            "not read (no time or not a message)",
            "with sender",
            "with subject",
            "with text",
            "with recipient",
            "attachments",
            "with message id",
            "with sender address",
            "garbled text",
        ];
        for (name, count) in names.iter().zip(counts) {
            println!("count {name}: {count}");
        }
    }
}
