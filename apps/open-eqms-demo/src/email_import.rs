//! Bringing e-mail in from files: one `.eml` message, a folder of them, or an `.mbox` file
//! (what a mail program exports, and what a folder that SharePoint or OneDrive keeps on the
//! disk holds). Nothing is fetched from a network and no account is needed.
//!
//! Each message is turned into the command a person would type, `add-record communication ...`
//! with the day and time (in UTC, so that messages from other time zones fall in the right
//! order), who wrote to whom, the subject, the files attached, a short excerpt of the text and
//! the records the message names (`q-0018`, `asset-0001`). The session runs and journals those
//! commands, so a replay of the journal needs no file. What a message says about a record is
//! never guessed: only an identity written in it counts.

use std::collections::BTreeSet;

use crate::calendar::{civil_from_days, days_from_civil};

/// How many characters of the text are kept.
const EXCERPT: usize = 240;

/// A message as far as the application keeps it.
#[derive(Debug, PartialEq)]
pub struct Message {
    /// `YYYY-MM-DD`, in UTC.
    pub date: String,
    /// `HH:MM`, in UTC.
    pub time: String,
    pub from: String,
    pub to: String,
    pub subject: String,
    pub excerpt: String,
    pub attachments: Vec<String>,
    /// Identities of records named in the subject or the text, in order, each once.
    pub about: Vec<String>,
    /// The Message-ID the sender's program gave it, without the angle brackets.
    pub id: String,
    /// The Message-ID of the message it answers.
    pub reply_to: String,
}

/// The commands the messages of a file or a folder stand for, oldest first.
pub fn commands(path: &str) -> Result<Vec<Vec<String>>, String> {
    let location = std::path::Path::new(path);
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    if location.is_dir() {
        for file in messages_under(location)? {
            blocks.push(
                std::fs::read(&file)
                    .map_err(|error| format!("cannot read {}: {error}", file.display()))?,
            );
        }
        if blocks.is_empty() {
            return Err(format!("{path} holds no .eml or .msg file"));
        }
    } else {
        let bytes = std::fs::read(path).map_err(|error| format!("cannot read {path}: {error}"))?;
        if bytes.iter().all(u8::is_ascii_whitespace) {
            return Err(format!("{path} is empty"));
        }
        blocks = if bytes.starts_with(&crate::msg_read::SIGNATURE) {
            vec![bytes]
        } else {
            split_mbox(&bytes)
        };
    }
    let mut messages = blocks
        .iter()
        .filter_map(|block| {
            crate::documents::guarded(|| {
                if block.starts_with(&crate::msg_read::SIGNATURE) {
                    crate::msg_read::read(block)
                } else {
                    parse(block)
                }
            })?
        })
        .collect::<Vec<_>>();
    if messages.is_empty() {
        return Err(format!(
            "{path} holds no message with a date: is it an .eml, .msg or .mbox file?"
        ));
    }
    messages.sort_by(|a, b| (&a.date, &a.time).cmp(&(&b.date, &b.time)));
    Ok(messages.iter().map(command_of).collect())
}

/// The most messages one folder, with the folders in it, is read for at once.
const MOST_MESSAGES: usize = 20_000;

/// The `.eml` and `.msg` files of a folder and of the folders in it, as a mail program or a
/// shared library sorts them; hidden ones are left out.
fn messages_under(root: &std::path::Path) -> Result<Vec<std::path::PathBuf>, String> {
    let mut folders = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(folder) = folders.pop() {
        let entries = std::fs::read_dir(&folder)
            .map_err(|error| format!("cannot read {}: {error}", folder.display()))?;
        for entry in entries.filter_map(Result::ok) {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let file = entry.path();
            // A link to a folder is not followed: it may lead back to where it starts.
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                folders.push(file);
            } else if file.extension().is_some_and(|ext| {
                ext.eq_ignore_ascii_case("eml") || ext.eq_ignore_ascii_case("msg")
            }) {
                files.push(file);
            }
        }
        if files.len() > MOST_MESSAGES {
            return Err(format!(
                "{} holds more than {MOST_MESSAGES} messages: choose a smaller folder",
                root.display()
            ));
        }
    }
    files.sort();
    Ok(files)
}

/// The command of one message.
pub fn command_of(message: &Message) -> Vec<String> {
    let who = display_name(&message.from);
    let subject = if message.subject.is_empty() {
        "(no subject)"
    } else {
        &message.subject
    };
    let mut args = vec![
        "add-record".to_owned(),
        "communication".to_owned(),
        format!("{} {} {who}: {subject}", message.date, message.time),
        "--kind=email".to_owned(),
        format!("--date={}", message.date),
        format!("--time={}", message.time),
    ];
    for (name, value) in [
        ("from", message.from.clone()),
        ("to", message.to.clone()),
        ("about", message.about.join(" ")),
        ("msgid", message.id.clone()),
        ("inreply", message.reply_to.clone()),
        ("attachments", message.attachments.join(", ")),
        ("excerpt", message.excerpt.clone()),
    ] {
        if !value.is_empty() {
            args.push(format!("--{name}={value}"));
        }
    }
    args
}

/// The name of a sender: `Ana Novak <ana@x.si>` gives Ana Novak, `ana@x.si` gives ana.
fn display_name(from: &str) -> String {
    let name = from.split_once('<').map_or("", |(name, _)| name);
    let name = name.trim().trim_matches('"').trim();
    if !name.is_empty() {
        return name.to_owned();
    }
    let address = from.trim().trim_matches(['<', '>']);
    address.split('@').next().unwrap_or(address).to_owned()
}

/// The messages of an mbox file: they begin at a line that starts with `From `. A file that is
/// not one is a single message.
fn split_mbox(bytes: &[u8]) -> Vec<Vec<u8>> {
    if !bytes.starts_with(b"From ") {
        return vec![bytes.to_vec()];
    }
    let mut blocks = Vec::new();
    let mut current = Vec::new();
    let mut first = true;
    for line in bytes.split_inclusive(|byte| *byte == b'\n') {
        if line.starts_with(b"From ") {
            if !first {
                blocks.push(std::mem::take(&mut current));
            }
            first = false;
            // The line itself is the envelope, not a header.
            continue;
        }
        // An mbox writes ">From " for a line of the text that begins with From.
        current.extend_from_slice(
            line.strip_prefix(b">")
                .filter(|rest| rest.starts_with(b"From "))
                .unwrap_or(line),
        );
    }
    blocks.push(current);
    blocks
}

/// Splits at the first empty line: the headers (unfolded, names in lower case) and the body.
fn split_head(bytes: &[u8]) -> (Vec<(String, String)>, &[u8]) {
    let mut at = bytes.len();
    let mut body_at = bytes.len();
    for (index, window) in bytes.windows(2).enumerate() {
        if window == b"\n\n" {
            at = index;
            body_at = index + 2;
            break;
        }
        if bytes[index..].starts_with(b"\r\n\r\n") {
            at = index;
            body_at = index + 4;
            break;
        }
    }
    let head = String::from_utf8_lossy(&bytes[..at]).replace("\r\n", "\n");
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in head.lines() {
        if line.starts_with([' ', '\t']) {
            if let Some((_, value)) = headers.last_mut() {
                value.push(' ');
                value.push_str(line.trim());
            }
        } else if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
        }
    }
    (headers, &bytes[body_at.min(bytes.len())..])
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> &'a str {
    headers
        .iter()
        .find(|(known, _)| known == name)
        .map_or("", |(_, value)| value.as_str())
}

/// One message as the application keeps it; `None` when it has no date it can read.
pub fn parse(bytes: &[u8]) -> Option<Message> {
    let (headers, body) = split_head(bytes);
    let (date, time) = utc_of(header(&headers, "date"))?;
    let mut text = String::new();
    let mut attachments = Vec::new();
    read_body(&headers, body, &mut text, &mut attachments, 0);
    let parts = Parts {
        date,
        time,
        from: decode_words(header(&headers, "from")),
        to: decode_words(header(&headers, "to")),
        subject: decode_words(header(&headers, "subject")),
        text,
        attachments,
        id: message_ids(header(&headers, "message-id"))
            .into_iter()
            .next()
            .unwrap_or_default(),
        // In-Reply-To names the message answered; References ends with it.
        reply_to: message_ids(header(&headers, "in-reply-to"))
            .into_iter()
            .next()
            .or_else(|| message_ids(header(&headers, "references")).pop())
            .unwrap_or_default(),
    };
    Some(parts.message())
}

/// A message as it came out of a file, before anything is left out of it.
pub(crate) struct Parts {
    pub date: String,
    pub time: String,
    pub from: String,
    pub to: String,
    pub subject: String,
    /// The whole text, quoted lines and all.
    pub text: String,
    /// Each attached file: its name and its bytes.
    pub attachments: Vec<(String, Vec<u8>)>,
    pub id: String,
    pub reply_to: String,
}

impl Parts {
    pub(crate) fn message(self) -> Message {
        let subject = one_line(&self.subject);
        // The lines quoted from an earlier message say nothing new.
        let words = one_line(
            &self
                .text
                .lines()
                .filter(|line| !line.trim_start().starts_with('>'))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        // A record named in an attached document is named by the message too.
        let attached = self
            .attachments
            .iter()
            // Each takes time to read; a message with very many is not a letter.
            .take(20)
            .filter_map(|(name, bytes)| {
                let extension = crate::documents::extension_of(name);
                crate::documents::guarded(|| {
                    crate::documents::extract_bytes(&extension, bytes).ok()
                })?
            })
            .map(|document| document.text())
            .collect::<Vec<_>>()
            .join(" ");
        let bare = |id: &str| id.trim().trim_matches(['<', '>']).to_owned();
        Message {
            date: self.date,
            time: self.time,
            from: one_line(&self.from),
            to: one_line(&self.to),
            about: mentions(&format!("{subject} {words} {attached}")),
            subject,
            excerpt: words.chars().take(EXCERPT).collect(),
            attachments: self
                .attachments
                .into_iter()
                .map(|(name, _)| one_line(&name))
                .collect(),
            id: bare(&self.id),
            reply_to: bare(&self.reply_to),
        }
    }
}

/// The identities between angle brackets in a header.
fn message_ids(value: &str) -> Vec<String> {
    value
        .split('<')
        .skip(1)
        .filter_map(|part| part.split_once('>'))
        .map(|(id, _)| id.trim().to_owned())
        .filter(|id| !id.is_empty())
        .collect()
}

/// Text on one line: runs of white space become one space.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The identities written in a text: `q-` or `asset-` and digits, each once, in order.
pub fn mentions(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    let characters = text.char_indices().collect::<Vec<_>>();
    let mut at = 0;
    while at < characters.len() {
        let (start, _) = characters[at];
        let rest = &text[start..];
        let before_ok = at == 0 || !characters[at - 1].1.is_alphanumeric();
        let prefix = ["q-", "asset-"].into_iter().find(|p| rest.starts_with(p));
        if let (true, Some(prefix)) = (before_ok, prefix) {
            let digits = rest[prefix.len()..]
                .chars()
                .take_while(char::is_ascii_digit)
                .count();
            if digits > 0 {
                let id = rest[..prefix.len() + digits].to_owned();
                if seen.insert(id.clone()) {
                    found.push(id);
                }
                at += prefix.len() + digits;
                continue;
            }
        }
        at += 1;
    }
    found
}

/// The parameter of a header value: `boundary="x"` gives x.
fn parameter(value: &str, name: &str) -> Option<String> {
    let lower = value.to_ascii_lowercase();
    let mut from = 0;
    while let Some(found) = lower[from..].find(name) {
        let start = from + found;
        let before_ok = start == 0 || !lower.as_bytes()[start - 1].is_ascii_alphanumeric();
        let rest = value[start + name.len()..].trim_start();
        if before_ok {
            if let Some(rest) = rest.strip_prefix('=') {
                let rest = rest.trim_start();
                return Some(match rest.strip_prefix('"') {
                    Some(quoted) => quoted.split('"').next().unwrap_or_default().to_owned(),
                    None => rest
                        .split([';', ' ', '\t'])
                        .next()
                        .unwrap_or_default()
                        .to_owned(),
                });
            }
        }
        from = start + name.len();
    }
    None
}

/// The bytes of a part with its transfer encoding undone.
fn transferred(headers: &[(String, String)], body: &[u8]) -> Vec<u8> {
    match header(headers, "content-transfer-encoding")
        .to_ascii_lowercase()
        .as_str()
    {
        "base64" => base64(&String::from_utf8_lossy(body)),
        "quoted-printable" => quoted_printable(body),
        _ => body.to_vec(),
    }
}

/// Reads the body of a part into `text` (the first plain text, else the text of the first
/// HTML) and the names of attached files into `attachments`.
fn read_body(
    headers: &[(String, String)],
    body: &[u8],
    text: &mut String,
    attachments: &mut Vec<(String, Vec<u8>)>,
    depth: usize,
) {
    let kind = header(headers, "content-type").to_ascii_lowercase();
    let disposition = header(headers, "content-disposition");
    let file = parameter(disposition, "filename")
        .or_else(|| parameter(header(headers, "content-type"), "name"))
        .map(|name| one_line(&decode_words(&name)));
    if let Some(file) = file.filter(|name| !name.is_empty()) {
        if disposition.to_ascii_lowercase().starts_with("attachment") || !kind.starts_with("text/")
        {
            attachments.push((file, transferred(headers, body)));
            return;
        }
    }
    if kind.starts_with("multipart/") && depth < 6 {
        let Some(boundary) = parameter(header(headers, "content-type"), "boundary") else {
            return;
        };
        let marker = format!("--{boundary}");
        // The parts are cut from the bytes, so that their encodings are not damaged.
        let mut cuts = Vec::new();
        let mut offset = 0;
        for line in body.split_inclusive(|byte| *byte == b'\n') {
            let shown = String::from_utf8_lossy(line);
            if shown.trim_end().starts_with(&marker) {
                cuts.push((
                    offset,
                    offset + line.len(),
                    shown.trim_end() == format!("{marker}--"),
                ));
            }
            offset += line.len();
        }
        for window in cuts.windows(2) {
            let (_, part_start, _) = window[0];
            let (part_end, _, _) = window[1];
            let part = &body[part_start..part_end.max(part_start)];
            let (part_headers, part_body) = split_head(part);
            read_body(&part_headers, part_body, text, attachments, depth + 1);
        }
        return;
    }
    let is_html = kind.starts_with("text/html");
    let is_text = kind.is_empty() || kind.starts_with("text/plain") || is_html;
    // The first text is the one that counts: a plain text before its HTML twin.
    if !is_text || !text.is_empty() {
        return;
    }
    let charset = parameter(header(headers, "content-type"), "charset").unwrap_or_default();
    let mut plain = in_charset(&transferred(headers, body), &charset);
    if is_html {
        plain = strip_tags(&plain);
    }
    *text = plain;
}

pub(crate) fn strip_tags(html: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for character in html.chars() {
        match character {
            '<' => inside = true,
            '>' if inside => {
                inside = false;
                out.push(' ');
            }
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out.replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

/// Bytes as text in the character set the message names. UTF-8 is read as it is; the two
/// sets of Central Europe get their own letters (č, š, ž and the rest of them); other
/// sets are read as Latin-1, which is right for the letters of ASCII.
pub(crate) fn in_charset(bytes: &[u8], charset: &str) -> String {
    let set = charset.to_ascii_lowercase();
    if set.is_empty() || set.contains("utf-8") || set.contains("utf8") || set.contains("ascii") {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let central = if set.contains("8859-2") || set.contains("latin2") {
        Some(false)
    } else if set.contains("1250") {
        Some(true)
    } else {
        None
    };
    bytes
        .iter()
        .map(|byte| match (central, *byte) {
            (_, b) if b < 0x80 => char::from(b),
            (Some(true), 0x8A) => 'Š',
            (Some(true), 0x8E) => 'Ž',
            (Some(true), 0x9A) => 'š',
            (Some(true), 0x9E) => 'ž',
            (Some(false), 0xA9) => 'Š',
            (Some(false), 0xAE) => 'Ž',
            (Some(false), 0xB9) => 'š',
            (Some(false), 0xBE) => 'ž',
            (Some(_), 0xC8) => 'Č',
            (Some(_), 0xE8) => 'č',
            (Some(_), 0xC6) => 'Ć',
            (Some(_), 0xE6) => 'ć',
            (Some(_), 0xD0) => 'Đ',
            (Some(_), 0xF0) => 'đ',
            (_, b) => char::from(b),
        })
        .collect()
}

pub(crate) fn base64(text: &str) -> Vec<u8> {
    let value = |c: u8| -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some(u32::from(c - b'A')),
            b'a'..=b'z' => Some(u32::from(c - b'a') + 26),
            b'0'..=b'9' => Some(u32::from(c - b'0') + 52),
            b'+' | b'-' => Some(62),
            b'/' | b'_' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::new();
    let (mut bits, mut count) = (0u32, 0);
    for byte in text.bytes() {
        let Some(v) = value(byte) else { continue };
        bits = (bits << 6) | v;
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
            bits &= (1 << count) - 1;
        }
    }
    out
}

fn quoted_printable(bytes: &[u8]) -> Vec<u8> {
    let hex = |c: u8| char::from(c).to_digit(16).map(|d| d as u8);
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'=' {
            // A soft line break.
            if bytes[at + 1..].starts_with(b"\r\n") {
                at += 3;
                continue;
            }
            if bytes[at + 1..].starts_with(b"\n") {
                at += 2;
                continue;
            }
            if let (Some(high), Some(low)) = (
                bytes.get(at + 1).and_then(|c| hex(*c)),
                bytes.get(at + 2).and_then(|c| hex(*c)),
            ) {
                out.push(high * 16 + low);
                at += 3;
                continue;
            }
        }
        out.push(bytes[at]);
        at += 1;
    }
    out
}

/// A header value with its encoded words (`=?utf-8?B?...?=`, `=?iso-8859-2?Q?...?=`) read.
pub fn decode_words(value: &str) -> String {
    // No header of a letter is this long, and looking for the ends of words in one that
    // never ends them takes ever longer.
    let end = (0..=value.len().min(100_000))
        .rev()
        .find(|&at| value.is_char_boundary(at))
        .unwrap_or(0);
    let value = &value[..end];
    let mut out = String::new();
    let mut rest = value;
    let mut after_word = false;
    while let Some(start) = rest.find("=?") {
        let (before, tail) = rest.split_at(start);
        let decoded = (|| {
            let inner = &tail[2..];
            let (charset, inner) = inner.split_once('?')?;
            let (encoding, inner) = inner.split_once('?')?;
            let (data, remainder) = inner.split_once("?=")?;
            let bytes = match encoding {
                "B" | "b" => base64(data),
                "Q" | "q" => quoted_printable(data.replace('_', " ").as_bytes()),
                _ => return None,
            };
            Some((in_charset(&bytes, charset), remainder))
        })();
        match decoded {
            Some((text, remainder)) => {
                // Words that follow each other are one text: the space between is not kept.
                if !(after_word && before.trim().is_empty()) {
                    out.push_str(before);
                }
                out.push_str(&text);
                rest = remainder;
                after_word = true;
            }
            None => {
                out.push_str(before);
                out.push_str("=?");
                rest = &tail[2..];
                after_word = false;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The day and the time of a date header, in UTC: `Mon, 7 Dec 2026 09:15:00 +0100` gives
/// 2026-12-07 and 08:15.
pub fn utc_of(value: &str) -> Option<(String, String)> {
    let value = value.split('(').next().unwrap_or(value).trim();
    let value = value.split_once(',').map_or(value, |(_, rest)| rest).trim();
    let mut words = value.split_whitespace();
    let day = words.next()?.parse::<i64>().ok()?;
    let month = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ]
    .iter()
    .position(|name| {
        words
            .clone()
            .next()
            .is_some_and(|w| w.to_ascii_lowercase().starts_with(name))
    })? as i64
        + 1;
    words.next();
    let mut year = words.next()?.parse::<i64>().ok()?;
    if year < 100 {
        year += if year < 70 { 2000 } else { 1900 };
    }
    let clock = words.next()?;
    let mut parts = clock.split(':');
    let hour = parts.next()?.parse::<i64>().ok()?;
    let minute = parts.next()?.parse::<i64>().ok()?;
    if !(1..=31).contains(&day)
        || !(0..24).contains(&hour)
        || !(0..60).contains(&minute)
        || !(1900..10_000).contains(&year)
    {
        return None;
    }
    let zone = words.next().unwrap_or("+0000");
    let offset = match zone {
        "GMT" | "UT" | "UTC" | "Z" => 0,
        zone if zone.len() == 5 && zone.starts_with(['+', '-']) => {
            let number = zone[1..].parse::<i64>().ok()?;
            let minutes = (number / 100) * 60 + number % 100;
            if zone.starts_with('-') {
                -minutes
            } else {
                minutes
            }
        }
        _ => 0,
    };
    let total = days_from_civil(year, month, day) * 1440 + hour * 60 + minute - offset;
    let days = total.div_euclid(1440);
    let of_day = total.rem_euclid(1440);
    let (y, m, d) = civil_from_days(days);
    Some((
        format!("{y:04}-{m:02}-{d:02}"),
        format!("{:02}:{:02}", of_day / 60, of_day % 60),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: &str = "From: =?UTF-8?B?QW5hIE5vdmFrIOKAkyBCdXllcg==?= <ana@example.com>\r\n\
To: owner@example.org\r\n\
Subject: =?iso-8859-2?Q?Claim_q-0018_=E8as?=\r\n\
Date: Mon, 7 Dec 2026 09:15:00 +0100\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
Pozdravljeni,\r\n\
> quoted old text with q-0099\r\n\
poslali smo kos, glej asset-0001 in q-0018 in q-0018.\r\n";

    #[test]
    fn a_message_is_read_with_its_words_decoded_and_its_time_in_utc() {
        let message = parse(PLAIN.as_bytes()).expect("a message");
        assert_eq!(message.date, "2026-12-07");
        assert_eq!(message.time, "08:15");
        assert_eq!(message.from, "Ana Novak – Buyer <ana@example.com>");
        assert_eq!(message.subject, "Claim q-0018 čas");
        // The quoted line is not new, and an identity counts once.
        assert_eq!(message.about, vec!["q-0018", "asset-0001"]);
        assert!(!message.excerpt.contains("q-0099"));
        let command = command_of(&message);
        assert_eq!(command[..2], ["add-record", "communication"]);
        assert_eq!(
            command[2],
            "2026-12-07 08:15 Ana Novak – Buyer: Claim q-0018 čas"
        );
        assert!(command.contains(&"--about=q-0018 asset-0001".to_owned()));
    }

    #[test]
    fn what_a_message_answers_is_read_from_its_headers() {
        let raw =
            "Date: Wed, 02 Dec 2026 10:00:00 +0000\nMessage-ID: <b@x>\nIn-Reply-To: <a@x>\n\nyes";
        let message = parse(raw.as_bytes()).expect("a message");
        assert_eq!(
            (message.id.as_str(), message.reply_to.as_str()),
            ("b@x", "a@x")
        );
        assert!(command_of(&message).contains(&"--inreply=a@x".to_owned()));
        // Without In-Reply-To the last of References is the one answered.
        let raw = "Date: Wed, 02 Dec 2026 10:00:00 +0000\nReferences: <a@x> <b@x>\n\nyes";
        assert_eq!(parse(raw.as_bytes()).unwrap().reply_to, "b@x");
    }

    #[test]
    fn a_message_with_parts_gives_its_text_and_its_attachments() {
        let raw = "Date: Tue, 01 Dec 2026 23:30:00 -0200\n\
Subject: Offer\n\
Content-Type: multipart/mixed; boundary=\"XX\"\n\
\n\
--XX\n\
Content-Type: multipart/alternative; boundary=\"YY\"\n\
\n\
--YY\n\
Content-Type: text/plain; charset=windows-1250\n\
Content-Transfer-Encoding: quoted-printable\n\
\n\
Cena je =9A=E8e dobra =3D ok\n\
--YY\n\
Content-Type: text/html\n\
\n\
<p>html that is not used</p>\n\
--YY--\n\
--XX\n\
Content-Type: application/pdf; name=\"ponudba.pdf\"\n\
Content-Disposition: attachment; filename=\"ponudba.pdf\"\n\
Content-Transfer-Encoding: base64\n\
\n\
JVBERi0=\n\
--XX--\n";
        let message = parse(raw.as_bytes()).expect("a message");
        // 23:30 at UTC-2 is the next day, 01:30 UTC.
        assert_eq!(
            (message.date.as_str(), message.time.as_str()),
            ("2026-12-02", "01:30")
        );
        assert_eq!(message.attachments, vec!["ponudba.pdf"]);
        assert!(
            message.excerpt.starts_with("Cena je šče dobra = ok"),
            "{}",
            message.excerpt
        );
        assert!(!message.excerpt.contains("html that"));
    }

    #[test]
    fn a_text_in_html_only_is_read_without_its_tags() {
        let raw = "Date: Wed, 02 Dec 2026 10:00:00 +0000\nContent-Type: text/html\n\n<b>Hello</b>&nbsp;there";
        let message = parse(raw.as_bytes()).expect("a message");
        assert_eq!(message.excerpt, "Hello there");
        assert!(message.subject.is_empty());
        assert!(command_of(&message)[2].ends_with("(no subject)"));
    }

    #[test]
    fn dates_in_other_forms_and_the_calendar_are_right() {
        assert_eq!(
            utc_of("1 Jan 2027 00:30 +0100"),
            Some(("2026-12-31".into(), "23:30".into()))
        );
        assert_eq!(
            utc_of("Sat, 29 Feb 2028 12:00:00 GMT"),
            Some(("2028-02-29".into(), "12:00".into()))
        );
        assert_eq!(utc_of("not a date"), None);
        assert_eq!(utc_of("Mon, 40 Dec 2026 09:15:00 +0100"), None);
        assert_eq!(civil_from_days(days_from_civil(2026, 12, 7)), (2026, 12, 7));
    }

    #[test]
    fn identities_are_found_only_where_they_stand_alone() {
        assert_eq!(
            mentions("see q-12, (asset-0003) and xq-5 and q-"),
            vec!["q-12", "asset-0003"]
        );
        assert!(mentions("nothing here").is_empty());
    }

    #[test]
    fn an_mbox_gives_its_messages_oldest_first() {
        let directory = std::env::temp_dir().join("open-eqms-email-test");
        std::fs::create_dir_all(&directory).unwrap();
        let file = directory.join("box.mbox");
        std::fs::write(
            &file,
            "From a@b Mon Dec  7 09:15:00 2026\nDate: Tue, 8 Dec 2026 10:00:00 +0000\nSubject: Second\n\nb\n\
From c@d Mon Dec  7 09:15:00 2026\nDate: Mon, 7 Dec 2026 10:00:00 +0000\nSubject: First\n\n>From here\n",
        )
        .unwrap();
        let commands = commands(file.to_str().unwrap()).unwrap();
        assert_eq!(commands.len(), 2);
        assert!(commands[0][2].ends_with("First") && commands[1][2].ends_with("Second"));
        // A folder of .eml files is read in the same way.
        let folder = directory.join("eml");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("one.EML"), PLAIN).unwrap();
        std::fs::write(folder.join("ignored.txt"), "x").unwrap();
        assert_eq!(super::commands(folder.to_str().unwrap()).unwrap().len(), 1);
        // What is sorted into folders inside is read too.
        std::fs::create_dir_all(folder.join("2026")).unwrap();
        std::fs::write(folder.join("2026").join("two.eml"), PLAIN).unwrap();
        assert_eq!(super::commands(folder.to_str().unwrap()).unwrap().len(), 2);
        assert!(super::commands(directory.join("nothing").to_str().unwrap()).is_err());
        std::fs::remove_dir_all(&directory).ok();
    }
}
