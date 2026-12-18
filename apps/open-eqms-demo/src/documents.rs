//! Taking the text and the tables out of documents: Office (`.docx`, `.xlsx`, `.pptx`),
//! LibreOffice (`.odt`, `.ods`, `.odp`), PDF and plain text. Everything is read from the file
//! itself; nothing is sent anywhere and no office program is needed. The files of before
//! 2007 are read in `old_office.rs`.
//!
//! What is taken is what the document holds as text. A scanned page is a picture and gives no
//! text; comments, deleted text of tracked changes, headers and footers are left out.

use crate::archive::Zip;
use crate::calendar::civil_from_days;

/// The most cells taken from the tables of one document: no list of a person has more, and a
/// small file must not claim all of the memory.
pub const MOST_CELLS: usize = 1_000_000;

/// A table as it stands in the document: a sheet, or a table of a text or a slide.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub name: String,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Default)]
pub struct Extracted {
    /// `docx`, `xlsx`, ..., `text`.
    pub format: String,
    /// What the document says of itself; empty when it says nothing.
    pub title: String,
    pub author: String,
    /// `YYYY-MM-DD` and `HH:MM` of the last change, as the document records it.
    pub date: String,
    pub time: String,
    /// The text outside tables, a paragraph each.
    pub paragraphs: Vec<String>,
    pub tables: Vec<Sheet>,
    /// What could not be read, to be told to the person.
    pub warnings: Vec<String>,
}

impl Extracted {
    /// The whole text: the paragraphs, then the tables, a row a line. The paragraphs of a
    /// PDF are all of its lines, those of its tables too.
    pub fn text(&self) -> String {
        let mut lines = self.paragraphs.clone();
        for sheet in self.tables.iter().filter(|_| self.format != "pdf") {
            lines.extend(sheet.rows.iter().map(|row| row.join("  ")));
        }
        lines.join("\n")
    }
}

/// The extensions that can be read.
pub const EXTENSIONS: [&str; 22] = [
    "docx", "docm", "dotx", "doc", "xlsx", "xlsm", "xltx", "xls", "pptx", "pptm", "ppsx", "ppt",
    "pps", "odt", "ods", "odp", "pdf", "txt", "md", "csv", "html", "htm",
];

pub fn extension_of(path: &str) -> String {
    std::path::Path::new(path)
        .extension()
        .map(|ext| ext.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

/// Reads one document.
pub fn extract(path: &str) -> Result<Extracted, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    guarded(|| extract_bytes(&extension_of(path), &bytes))
        .unwrap_or_else(|| Err("the file could not be read: it is damaged".to_owned()))
        .map_err(|problem| format!("{path}: {problem}"))
}

/// Runs a reader of a file that came from outside. Should a reader have a fault that a
/// damaged file brings out, that file is not read, and the application goes on.
pub(crate) fn guarded<T>(read: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(read)).ok()
}

/// What may still be taken from the tables of one document.
pub(crate) struct Room {
    cells: usize,
    bytes: usize,
    /// Something had to be left out.
    full: bool,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            cells: MOST_CELLS,
            bytes: 32 * 1024 * 1024,
            full: false,
        }
    }
}

impl Room {
    /// How many of `times` cells of `length` bytes there is room for.
    pub(crate) fn take(&mut self, times: usize, length: usize) -> usize {
        let fit = times
            .min(self.cells)
            .min(self.bytes.checked_div(length).unwrap_or(times));
        self.cells -= fit;
        self.bytes -= fit * length;
        self.full |= fit < times;
        fit
    }

    pub(crate) fn warning(&self) -> Option<String> {
        self.full
            .then(|| "the tables are too large: only the first part of them is read".to_owned())
    }
}

/// Reads a document given as bytes; `extension` says what it is.
pub fn extract_bytes(extension: &str, bytes: &[u8]) -> Result<Extracted, String> {
    let extension = extension.to_ascii_lowercase();
    let mut document = match extension.as_str() {
        "docx" | "docm" | "dotx" | "xlsx" | "xlsm" | "xltx" | "pptx" | "pptm" | "ppsx" | "odt"
        | "ods" | "odp" => {
            let zip = Zip::open(bytes).ok_or_else(|| {
                format!("not a readable .{extension} file (damaged, or protected by a password)")
            })?;
            match extension.as_str() {
                // With macros or as a template it is the same document.
                "docx" | "docm" | "dotx" => docx(&zip)?,
                "xlsx" | "xlsm" | "xltx" => xlsx(&zip)?,
                "pptx" | "pptm" | "ppsx" => pptx(&zip)?,
                _ => open_document(&zip)?,
            }
        }
        "xls" => crate::old_office::xls(bytes)?,
        "doc" => crate::old_office::doc(bytes)?,
        "pdf" => crate::pdf_read::read(bytes)?,
        "txt" | "md" | "csv" | "log" => Extracted {
            paragraphs: lines_of(&plain_text(bytes)),
            ..Extracted::default()
        },
        "html" | "htm" => Extracted {
            paragraphs: lines_of(&crate::email_import::strip_tags(&plain_text(bytes))),
            ..Extracted::default()
        },
        "ppt" | "pps" => crate::old_office::ppt(bytes)?,
        other => {
            return Err(format!(
                "cannot read .{other} files; readable are: {}",
                EXTENSIONS.join(", ")
            ))
        }
    };
    document.format = extension;
    Ok(document)
}

/// Text of a plain file: UTF-8, or else the Central-European set of Windows.
pub(crate) fn plain_text(bytes: &[u8]) -> String {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => crate::email_import::in_charset(bytes, "windows-1250"),
    };
    text.trim_start_matches('\u{feff}').to_owned()
}

fn lines_of(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim_end)
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

/// A piece of an XML file.
enum Piece<'a> {
    /// A start tag: its name, the rest of the tag, and whether it closes itself.
    Open(&'a str, &'a str, bool),
    Close(&'a str),
    Text(String),
}

fn pieces(xml: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut rest = xml;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix("<!--") {
            rest = tail.split_once("-->").map_or("", |(_, after)| after);
        } else if let Some(tail) = rest.strip_prefix("<![CDATA[") {
            let (text, after) = tail.split_once("]]>").unwrap_or((tail, ""));
            out.push(Piece::Text(text.to_owned()));
            rest = after;
        } else if let Some(tail) = rest.strip_prefix('<') {
            // A `>` inside a quoted value does not end the tag.
            let mut quote = None;
            let end = tail.char_indices().find(|&(_, c)| match quote {
                Some(open) => {
                    if c == open {
                        quote = None;
                    }
                    false
                }
                None => {
                    if c == '"' || c == '\'' {
                        quote = Some(c);
                    }
                    c == '>'
                }
            });
            let Some((end, _)) = end else { break };
            let tag = &tail[..end];
            rest = &tail[end + 1..];
            if tag.starts_with(['?', '!']) {
                continue;
            }
            if let Some(name) = tag.strip_prefix('/') {
                out.push(Piece::Close(name.trim()));
            } else {
                let empty = tag.ends_with('/');
                let tag = tag.strip_suffix('/').unwrap_or(tag);
                let (name, attributes) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
                out.push(Piece::Open(name, attributes, empty));
            }
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            out.push(Piece::Text(entities(&rest[..end])));
            rest = &rest[end..];
        }
    }
    out
}

fn entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.find(';').filter(|&end| end <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..end];
        let character = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => name
                .strip_prefix("#x")
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| {
                    name.strip_prefix('#')
                        .and_then(|number| number.parse().ok())
                })
                .and_then(char::from_u32),
        };
        match character {
            Some(character) => out.push(character),
            None => out.push_str(&rest[..=end]),
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

/// The value of an attribute in the rest of a tag.
fn attribute(attributes: &str, name: &str) -> Option<String> {
    let mut rest = attributes;
    loop {
        let (key, after) = rest.split_once('=')?;
        let after = after.trim_start();
        let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let (value, after) = after[1..].split_once(quote)?;
        if key.trim() == name {
            return Some(entities(value));
        }
        rest = after;
    }
}

fn part(zip: &Zip, name: &str) -> Option<String> {
    zip.read(name)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

/// The names of the elements of one kind of document.
struct Names {
    paragraph: [&'static str; 2],
    /// Text counts only inside this element; `None`: anywhere in a paragraph.
    run: Option<&'static str>,
    table: &'static str,
    row: &'static str,
    cell: [&'static str; 2],
}

/// Gathers paragraphs and tables as the elements come.
#[derive(Default)]
struct Gather {
    paragraphs: Vec<String>,
    tables: Vec<Sheet>,
    /// The tables that are open; a table may stand in a cell of another.
    open: Vec<Sheet>,
    cells: Vec<String>,
    text: String,
    room: Room,
}

impl Gather {
    fn end_paragraph(&mut self) {
        let text = std::mem::take(&mut self.text);
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        match self.cells.last_mut() {
            Some(cell) => {
                if !cell.is_empty() {
                    cell.push(' ');
                }
                cell.push_str(text);
            }
            None => self.paragraphs.push(text.to_owned()),
        }
    }
}

/// The text and the tables of a written document or of slides.
fn walk(xml: &str, names: &Names, gather: &mut Gather) {
    let (mut in_run, mut in_paragraph, mut skipped) = (0usize, 0usize, 0usize);
    // How often the open cells and rows of an OpenDocument table repeat.
    let mut repeats: Vec<usize> = Vec::new();
    let skip = |name: &str| matches!(name, "office:annotation" | "text:tracked-changes");
    for piece in pieces(xml) {
        match piece {
            Piece::Open(name, attributes, empty) => {
                if skip(name) && !empty {
                    skipped += 1;
                }
                if skipped > 0 {
                    continue;
                }
                if names.paragraph.contains(&name) {
                    if !empty {
                        in_paragraph += 1;
                    }
                } else if names.run == Some(name) {
                    if !empty {
                        in_run += 1;
                    }
                } else if name == names.table {
                    if !empty {
                        gather.end_paragraph();
                        gather.open.push(Sheet {
                            name: attribute(attributes, "table:name").unwrap_or_default(),
                            rows: Vec::new(),
                        });
                    }
                } else if name == names.row {
                    if let Some(sheet) = gather.open.last_mut() {
                        sheet.rows.push(Vec::new());
                    }
                } else if names.cell.contains(&name) {
                    let times = attribute(attributes, "table:number-columns-repeated")
                        .and_then(|n| n.parse::<usize>().ok())
                        .unwrap_or(1);
                    // A date of a sheet is told by its value, not by how it is shown.
                    let value = attribute(attributes, "office:date-value").unwrap_or_default();
                    gather.cells.push(value.clone());
                    repeats.push(times);
                    if empty || !value.is_empty() {
                        if empty {
                            close_cell(gather, &mut repeats);
                        } else {
                            skipped = 1;
                            // The shown text of a date cell is passed over up to its end.
                        }
                    }
                } else if in_paragraph > 0 {
                    match name {
                        "w:tab" | "a:tab" | "text:tab" => gather.text.push('\t'),
                        "w:br" | "w:cr" | "a:br" | "text:line-break" => gather.text.push(' '),
                        "text:s" => {
                            let count = attribute(attributes, "text:c")
                                .and_then(|n| n.parse::<usize>().ok())
                                .unwrap_or(1);
                            gather.text.push_str(&" ".repeat(count.min(100)));
                        }
                        _ => {}
                    }
                }
            }
            Piece::Close(name) => {
                if skipped > 0 {
                    if skip(name) {
                        skipped -= 1;
                        continue;
                    }
                    if !names.cell.contains(&name) {
                        continue;
                    }
                    // The end of a date cell.
                    skipped = 0;
                }
                if names.paragraph.contains(&name) {
                    in_paragraph = in_paragraph.saturating_sub(1);
                    gather.end_paragraph();
                } else if names.run == Some(name) {
                    in_run = in_run.saturating_sub(1);
                } else if names.cell.contains(&name) {
                    gather.end_paragraph();
                    close_cell(gather, &mut repeats);
                } else if name == names.table {
                    if let Some(mut sheet) = gather.open.pop() {
                        tidy(&mut sheet);
                        if !sheet.rows.is_empty() {
                            gather.tables.push(sheet);
                        }
                    }
                }
            }
            Piece::Text(text) => {
                let counts = match names.run {
                    Some(_) => in_run > 0,
                    None => in_paragraph > 0,
                };
                if counts && skipped == 0 {
                    gather.text.push_str(&text);
                }
            }
        }
    }
    gather.end_paragraph();
}

/// Puts the open cell in the open row, as often as it says it repeats.
fn close_cell(gather: &mut Gather, repeats: &mut Vec<usize>) {
    let Some(cell) = gather.cells.pop() else {
        return;
    };
    let times = repeats.pop().unwrap_or(1);
    let cell = match cell.split_once('T') {
        // 2026-12-07T08:15:00 is shown as the day and the time.
        Some((day, time)) if day.len() == 10 && time.get(..5).is_some() => {
            format!("{day} {}", time.get(..5).unwrap_or_default())
        }
        _ => cell,
    };
    if let Some(row) = gather.open.last_mut().and_then(|s| s.rows.last_mut()) {
        // A sheet ends with thousands of empty cells said as one: they are not rows of data.
        let times = if cell.is_empty() {
            times.min(64)
        } else {
            times.min(1024)
        };
        let times = gather.room.take(times, cell.len());
        row.extend(std::iter::repeat_n(cell, times));
    }
}

/// Drops the empty cells at the end of rows and the empty rows.
pub(crate) fn tidy(sheet: &mut Sheet) {
    for row in &mut sheet.rows {
        while row.last().is_some_and(String::is_empty) {
            row.pop();
        }
    }
    sheet.rows.retain(|row| !row.is_empty());
}

/// Title, author and last change from the part that describes the document.
fn describe(document: &mut Extracted, xml: &str) {
    let mut current = "";
    let (mut creator, mut editor, mut changed, mut created) =
        (String::new(), String::new(), String::new(), String::new());
    for piece in pieces(xml) {
        match piece {
            Piece::Open(name, _, false) => current = name,
            Piece::Open(..) | Piece::Close(_) => current = "",
            Piece::Text(text) => match current {
                "dc:title" => document.title = text.trim().to_owned(),
                "dc:creator" => creator = text.trim().to_owned(),
                "cp:lastModifiedBy" | "meta:initial-creator" => editor = text.trim().to_owned(),
                "dcterms:modified" | "dc:date" => changed = text.trim().to_owned(),
                "dcterms:created" | "meta:creation-date" => created = text.trim().to_owned(),
                _ => {}
            },
        }
    }
    document.author = if creator.is_empty() { editor } else { creator };
    let when = if changed.is_empty() { created } else { changed };
    if let Some((date, time)) = when.split_once('T') {
        if date.len() == 10 && time.len() >= 5 {
            document.date = date.to_owned();
            document.time = time.get(..5).unwrap_or_default().to_owned();
        }
    }
}

fn written(zip: &Zip, parts: &[String], names: &Names, meta: &str) -> Extracted {
    let mut gather = Gather::default();
    for name in parts {
        if let Some(xml) = part(zip, name) {
            walk(&xml, names, &mut gather);
        }
    }
    let mut document = Extracted {
        warnings: gather.room.warning().into_iter().collect(),
        paragraphs: gather.paragraphs,
        tables: gather.tables,
        ..Extracted::default()
    };
    if let Some(xml) = part(zip, meta) {
        describe(&mut document, &xml);
    }
    document
}

fn docx(zip: &Zip) -> Result<Extracted, String> {
    if zip.read("word/document.xml").is_none() {
        return Err("not a Word document".to_owned());
    }
    let names = Names {
        paragraph: ["w:p", "w:p"],
        run: Some("w:t"),
        table: "w:tbl",
        row: "w:tr",
        cell: ["w:tc", "w:tc"],
    };
    Ok(written(
        zip,
        &["word/document.xml".to_owned()],
        &names,
        "docProps/core.xml",
    ))
}

fn pptx(zip: &Zip) -> Result<Extracted, String> {
    let mut slides = zip
        .names()
        .filter_map(|name| {
            let number = name
                .strip_prefix("ppt/slides/slide")?
                .strip_suffix(".xml")?
                .parse::<u32>()
                .ok()?;
            Some((number, name.to_owned()))
        })
        .collect::<Vec<_>>();
    if slides.is_empty() {
        return Err("no slides in the presentation".to_owned());
    }
    slides.sort();
    let names = Names {
        paragraph: ["a:p", "a:p"],
        run: Some("a:t"),
        table: "a:tbl",
        row: "a:tr",
        cell: ["a:tc", "a:tc"],
    };
    let parts = slides.into_iter().map(|(_, name)| name).collect::<Vec<_>>();
    Ok(written(zip, &parts, &names, "docProps/core.xml"))
}

fn open_document(zip: &Zip) -> Result<Extracted, String> {
    if zip.read("content.xml").is_none() {
        return Err("not an OpenDocument file, or protected by a password".to_owned());
    }
    let names = Names {
        paragraph: ["text:p", "text:h"],
        run: None,
        table: "table:table",
        row: "table:table-row",
        cell: ["table:table-cell", "table:covered-table-cell"],
    };
    Ok(written(
        zip,
        &["content.xml".to_owned()],
        &names,
        "meta.xml",
    ))
}

/// The column of a cell reference: `B7` is column 1.
fn column_of(reference: &str) -> Option<usize> {
    let letters = reference
        .bytes()
        .take_while(u8::is_ascii_uppercase)
        .collect::<Vec<_>>();
    if letters.is_empty() || letters.len() > 3 {
        return None;
    }
    Some(
        letters
            .iter()
            .fold(0, |sum, b| sum * 26 + usize::from(b - b'A' + 1))
            - 1,
    )
}

/// Whether a number format shows a date.
pub(crate) fn shows_date(id: u32, code: Option<&str>) -> bool {
    if (14..=22).contains(&id) || (45..=47).contains(&id) {
        return true;
    }
    let Some(code) = code else { return false };
    let (mut quoted, mut bracketed) = (false, false);
    code.chars().any(|c| {
        match c {
            '"' => quoted = !quoted,
            '[' => bracketed = true,
            ']' => bracketed = false,
            'y' | 'Y' | 'd' | 'D' => return !quoted && !bracketed,
            _ => {}
        }
        false
    })
}

/// For each cell style: does it show a date?
fn date_styles(styles: &str) -> Vec<bool> {
    let mut codes = std::collections::BTreeMap::new();
    let mut out = Vec::new();
    let mut in_formats = false;
    for piece in pieces(styles) {
        match piece {
            Piece::Open("numFmt", attributes, _) => {
                if let Some(id) =
                    attribute(attributes, "numFmtId").and_then(|n| n.parse::<u32>().ok())
                {
                    codes.insert(id, attribute(attributes, "formatCode").unwrap_or_default());
                }
            }
            Piece::Open("cellXfs", _, empty) => in_formats = !empty,
            Piece::Close("cellXfs") => in_formats = false,
            Piece::Open("xf", attributes, _) if in_formats => {
                let id = attribute(attributes, "numFmtId")
                    .and_then(|n| n.parse::<u32>().ok())
                    .unwrap_or(0);
                out.push(shows_date(id, codes.get(&id).map(String::as_str)));
            }
            _ => {}
        }
    }
    out
}

/// The number Excel keeps a date as, as `YYYY-MM-DD`, with `HH:MM` when it has a time of day.
pub(crate) fn date_of_serial(number: &str, since_1904: bool) -> Option<String> {
    let serial = number.parse::<f64>().ok()?;
    let serial = if since_1904 { serial + 1462.0 } else { serial };
    if !(1.0..=2_958_465.0).contains(&serial) {
        return None;
    }
    let mut days = serial.floor() as i64;
    let mut minutes = ((serial - serial.floor()) * 1440.0).round() as i64;
    if minutes >= 1440 {
        days += 1;
        minutes = 0;
    }
    // Excel counts from 1899-12-30; 25569 of those days are before 1970-01-01.
    let (year, month, day) = civil_from_days(days - 25_569);
    let date = format!("{year:04}-{month:02}-{day:02}");
    Some(if minutes == 0 {
        date
    } else {
        format!("{date} {:02}:{:02}", minutes / 60, minutes % 60)
    })
}

/// The texts the cells of a workbook share.
fn shared_strings(xml: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let (mut in_text, mut phonetic) = (false, false);
    for piece in pieces(xml) {
        match piece {
            Piece::Open("si", _, _) => out.push(String::new()),
            Piece::Open("t", _, false) => in_text = true,
            Piece::Close("t") => in_text = false,
            // How a word is pronounced is not part of it.
            Piece::Open("rPh", _, false) => phonetic = true,
            Piece::Close("rPh") => phonetic = false,
            Piece::Text(text) if in_text && !phonetic => {
                if let Some(last) = out.last_mut() {
                    last.push_str(&text);
                }
            }
            _ => {}
        }
    }
    out
}

fn worksheet(
    xml: &str,
    shared: &[String],
    dates: &[bool],
    since_1904: bool,
    room: &mut Room,
) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let (mut kind, mut style, mut column, mut value) =
        (String::new(), 0usize, 0usize, String::new());
    let mut in_value = false;
    for piece in pieces(xml) {
        match piece {
            Piece::Open("row", _, _) => rows.push(Vec::new()),
            Piece::Open("c", attributes, empty) => {
                kind = attribute(attributes, "t").unwrap_or_default();
                style = attribute(attributes, "s")
                    .and_then(|n| n.parse().ok())
                    .unwrap_or(0);
                column = attribute(attributes, "r")
                    .and_then(|r| column_of(&r))
                    .unwrap_or_else(|| rows.last().map_or(0, Vec::len));
                value.clear();
                if empty {
                    continue;
                }
            }
            Piece::Open("v" | "t", _, false) => in_value = true,
            Piece::Close("v" | "t") => in_value = false,
            Piece::Text(text) if in_value => value.push_str(&text),
            Piece::Close("c") => {
                let shown: std::borrow::Cow<str> = match kind.as_str() {
                    "s" => value
                        .trim()
                        .parse::<usize>()
                        .ok()
                        .and_then(|at| shared.get(at))
                        .map_or("", String::as_str)
                        .into(),
                    "b" => if value.trim() == "1" { "TRUE" } else { "FALSE" }.into(),
                    "" | "n" if dates.get(style).copied().unwrap_or(false) => {
                        date_of_serial(value.trim(), since_1904)
                            .map_or_else(|| value.as_str().into(), Into::into)
                    }
                    "" | "n" => tidy_number(value.trim()).into(),
                    _ => value.as_str().into(),
                };
                if let Some(row) = rows.last_mut() {
                    if !shown.is_empty() && column < 16_384 {
                        let before = column.saturating_sub(row.len());
                        if room.take(before, 0) == before && room.take(1, shown.len()) == 1 {
                            row.resize(row.len().max(column), String::new());
                            row.push(shown.into_owned());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    rows
}

/// `0.30000000000000004` is shown as `0.3`, as the workbook shows it.
pub(crate) fn tidy_number(text: &str) -> String {
    let long = text
        .split_once('.')
        .is_some_and(|(_, part)| part.len() > 10);
    match text.parse::<f64>() {
        Ok(number) if long && !text.contains(['e', 'E']) => {
            let rounded = format!("{number:.10}");
            rounded
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned()
        }
        _ => text.to_owned(),
    }
}

fn xlsx(zip: &Zip) -> Result<Extracted, String> {
    let workbook = part(zip, "xl/workbook.xml").ok_or("not an Excel workbook")?;
    let relations = part(zip, "xl/_rels/workbook.xml.rels").unwrap_or_default();
    let targets = pieces(&relations)
        .iter()
        .filter_map(|piece| match piece {
            Piece::Open("Relationship", attributes, _) => Some((
                attribute(attributes, "Id")?,
                attribute(attributes, "Target")?,
            )),
            _ => None,
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    let shared = part(zip, "xl/sharedStrings.xml")
        .map(|xml| shared_strings(&xml))
        .unwrap_or_default();
    let dates = part(zip, "xl/styles.xml")
        .map(|xml| date_styles(&xml))
        .unwrap_or_default();
    let mut since_1904 = false;
    let mut tables = Vec::new();
    let mut room = Room::default();
    for piece in pieces(&workbook) {
        match piece {
            Piece::Open("workbookPr", attributes, _) => {
                since_1904 = attribute(attributes, "date1904")
                    .is_some_and(|value| value == "1" || value == "true");
            }
            Piece::Open("sheet", attributes, _) => {
                let name = attribute(attributes, "name").unwrap_or_default();
                let Some(target) = attribute(attributes, "r:id").and_then(|id| targets.get(&id))
                else {
                    continue;
                };
                let target = target.trim_start_matches('/');
                let path = if target.starts_with("xl/") {
                    target.to_owned()
                } else {
                    format!("xl/{target}")
                };
                if let Some(xml) = part(zip, &path) {
                    let mut sheet = Sheet {
                        name,
                        rows: worksheet(&xml, &shared, &dates, since_1904, &mut room),
                    };
                    tidy(&mut sheet);
                    if !sheet.rows.is_empty() {
                        tables.push(sheet);
                    }
                }
            }
            _ => {}
        }
    }
    let mut document = Extracted {
        tables,
        warnings: room.warning().into_iter().collect(),
        ..Extracted::default()
    };
    if let Some(xml) = part(zip, "docProps/core.xml") {
        describe(&mut document, &xml);
    }
    Ok(document)
}

/// A table as CSV with `;` between the cells, for the importers that read lists.
pub fn csv_of(sheet: &Sheet) -> String {
    let cell = |text: &String| {
        let text = text.replace(['\r', '\n'], " ");
        if text.contains([';', '"']) {
            format!("\"{}\"", text.replace('"', "\"\""))
        } else {
            text
        }
    };
    let mut out = String::new();
    for row in &sheet.rows {
        out.push_str(&row.iter().map(cell).collect::<Vec<_>>().join(";"));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::zip_of;

    const CORE: &str = "<?xml version=\"1.0\"?><cp:coreProperties><dc:title>Plan &amp; report</dc:title><dc:creator>Ana Čeh</dc:creator><dcterms:modified xsi:type=\"dcterms:W3CDTF\">2026-12-07T08:15:00Z</dcterms:modified></cp:coreProperties>";

    #[test]
    fn a_word_document_gives_its_paragraphs_tables_and_description() {
        let body = "<w:document><w:body>\
            <w:p><w:pPr><w:pStyle w:val=\"Title\"/></w:pPr><w:r><w:t>Quality </w:t></w:r><w:r><w:t xml:space=\"preserve\">q-0001</w:t></w:r></w:p>\
            <w:p><w:del><w:r><w:delText>removed</w:delText></w:r></w:del><w:r><w:t>A&lt;B</w:t><w:tab/><w:t>C</w:t></w:r></w:p>\
            <w:p/>\
            <w:tbl><w:tr><w:tc><w:p><w:r><w:t>Name</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Code</w:t></w:r></w:p></w:tc></w:tr>\
            <w:tr><w:tc><w:p><w:r><w:t>Acme</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>K-1</w:t></w:r></w:p></w:tc></w:tr></w:tbl>\
            </w:body></w:document>";
        let file = zip_of(&[("word/document.xml", body), ("docProps/core.xml", CORE)]);
        let document = extract_bytes("DOCX", &file).expect("read");
        assert_eq!(document.paragraphs, ["Quality q-0001", "A<B\tC"]);
        assert_eq!(document.tables[0].rows, [["Name", "Code"], ["Acme", "K-1"]]);
        assert_eq!(document.title, "Plan & report");
        assert_eq!(document.author, "Ana Čeh");
        assert_eq!(
            (document.date.as_str(), document.time.as_str()),
            ("2026-12-07", "08:15")
        );
        assert!(!document.text().contains("removed"));
    }

    #[test]
    fn a_workbook_gives_each_sheet_with_shared_texts_dates_and_gaps() {
        let file = zip_of(&[
            ("xl/workbook.xml", "<workbook><sheets><sheet name=\"List\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>"),
            ("xl/_rels/workbook.xml.rels", "<Relationships><Relationship Id=\"rId1\" Target=\"worksheets/sheet1.xml\"/></Relationships>"),
            ("xl/sharedStrings.xml", "<sst><si><t>Name</t></si><si><r><t>Ac</t></r><r><t>me</t></r></si></sst>"),
            ("xl/styles.xml", "<styleSheet><numFmts><numFmt numFmtId=\"164\" formatCode=\"d\\.m\\.yyyy\"/></numFmts><cellXfs><xf numFmtId=\"0\"/><xf numFmtId=\"164\"/><xf numFmtId=\"14\"/></cellXfs></styleSheet>"),
            ("xl/worksheets/sheet1.xml", "<worksheet><sheetData>\
                <row r=\"1\"><c r=\"A1\" t=\"s\"><v>0</v></c><c r=\"C1\" t=\"inlineStr\"><is><t>Day</t></is></c></row>\
                <row r=\"2\"><c r=\"A2\" t=\"s\"><v>1</v></c><c r=\"B2\"><v>0.30000000000000004</v></c><c r=\"C2\" s=\"1\"><v>45298</v></c><c r=\"D2\" s=\"2\"><v>45298.5</v></c><c r=\"E2\" t=\"b\"><v>1</v></c></row>\
                <row r=\"3\"><c r=\"A3\" s=\"1\"/></row>\
                </sheetData></worksheet>"),
        ]);
        let document = extract_bytes("xlsx", &file).expect("read");
        assert_eq!(document.tables.len(), 1);
        assert_eq!(document.tables[0].name, "List");
        assert_eq!(
            document.tables[0].rows,
            [
                vec!["Name", "", "Day"],
                vec!["Acme", "0.3", "2024-01-07", "2024-01-07 12:00", "TRUE"],
            ]
        );
    }

    #[test]
    fn slides_are_read_in_their_order() {
        let slide = |text: &str| format!("<p:sld><a:p><a:r><a:t>{text}</a:t></a:r></a:p></p:sld>");
        let (two, ten) = (slide("second"), slide("tenth"));
        let file = zip_of(&[
            ("ppt/slides/slide10.xml", &ten),
            ("ppt/slides/slide2.xml", &two),
        ]);
        assert_eq!(
            extract_bytes("pptx", &file).unwrap().paragraphs,
            ["second", "tenth"]
        );
    }

    #[test]
    fn a_libreoffice_sheet_and_text_are_read_without_comments() {
        let content = "<office:document-content><office:body>\
            <text:h>Heading</text:h>\
            <text:p>one<text:s text:c=\"2\"/><text:span>two</text:span><office:annotation><text:p>note</text:p></office:annotation></text:p>\
            <table:table table:name=\"Plan\">\
            <table:table-row><table:table-cell><text:p>Name</text:p></table:table-cell><table:table-cell table:number-columns-repeated=\"2\"/><table:table-cell><text:p>Day</text:p></table:table-cell></table:table-row>\
            <table:table-row><table:table-cell><text:p>Acme</text:p></table:table-cell><table:table-cell table:number-columns-repeated=\"2\"><text:p>x</text:p></table:table-cell><table:table-cell office:value-type=\"date\" office:date-value=\"2026-12-07\"><text:p>7. 12. 26</text:p></table:table-cell><table:table-cell table:number-columns-repeated=\"16000\"/></table:table-row>\
            <table:table-row table:number-rows-repeated=\"1000000\"><table:table-cell table:number-columns-repeated=\"16384\"/></table:table-row>\
            </table:table></office:body></office:document-content>";
        let meta = "<office:document-meta><dc:title>Sheet</dc:title><meta:initial-creator>Kos</meta:initial-creator><dc:date>2026-12-08T10:00:00.5</dc:date></office:document-meta>";
        let file = zip_of(&[("content.xml", content), ("meta.xml", meta)]);
        let document = extract_bytes("ods", &file).expect("read");
        assert_eq!(document.paragraphs, ["Heading", "one  two"]);
        assert_eq!(
            document.tables[0].rows,
            [
                vec!["Name", "", "", "Day"],
                vec!["Acme", "x", "x", "2026-12-07"],
            ]
        );
        assert_eq!(
            (document.author.as_str(), document.date.as_str()),
            ("Kos", "2026-12-08")
        );
    }

    #[test]
    fn what_cannot_be_read_is_told() {
        assert!(extract_bytes("ppt", b"x").unwrap_err().contains("damaged"));
        assert!(extract_bytes("docx", b"x")
            .unwrap_err()
            .contains("password"));
        assert!(extract_bytes("jpg", b"x").unwrap_err().contains("readable"));
        let text = extract_bytes("txt", b"\x9a\xe8e\n\nnext").unwrap();
        assert_eq!(text.paragraphs, ["šče", "next"]);
    }

    #[test]
    fn a_table_becomes_a_list_the_importers_read() {
        let sheet = Sheet {
            name: "s".into(),
            rows: vec![vec!["a;b".into(), "say \"x\"".into(), "two\nlines".into()]],
        };
        assert_eq!(csv_of(&sheet), "\"a;b\";\"say \"\"x\"\"\";two lines\n");
    }
}

#[cfg(test)]
mod look {
    /// Reads the documents under a folder of the person's and says only how much was read:
    /// `OPEN_EQMS_DOCS=<folder> cargo test -p open-eqms-demo reads_a_folder -- --ignored --nocapture`.
    #[test]
    #[ignore = "reads files outside the repository"]
    fn reads_a_folder_of_real_documents() {
        let root = std::env::var("OPEN_EQMS_DOCS").expect("OPEN_EQMS_DOCS");
        let mut folders = vec![std::path::PathBuf::from(root)];
        let mut seen = std::collections::BTreeMap::<String, (usize, usize, usize, usize)>::new();
        let mut problems = std::collections::BTreeMap::<String, usize>::new();
        let mut slowest = std::time::Duration::ZERO;
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                let shown = path.display().to_string();
                let extension = super::extension_of(&shown);
                if !super::EXTENSIONS.contains(&extension.as_str()) {
                    continue;
                }
                let count = seen.entry(extension.clone()).or_default();
                if count.0 >= 40 || entry.metadata().is_ok_and(|m| m.len() > 8_000_000) {
                    continue;
                }
                count.0 += 1;
                let started = std::time::Instant::now();
                match super::extract(&shown) {
                    Ok(document) => {
                        let text = document.text();
                        if text.trim().is_empty() {
                            count.2 += 1;
                        } else {
                            count.1 += 1;
                        }
                        count.3 += text.chars().count();
                        let words = text
                            .split_whitespace()
                            .filter(|w| w.chars().all(char::is_alphabetic))
                            .collect::<Vec<_>>();
                        if extension == "pdf" && words.len() > 200 {
                            let single = words.iter().filter(|w| w.chars().count() == 1).count()
                                * 100
                                / words.len();
                            let long = words.iter().filter(|w| w.chars().count() > 20).count()
                                * 1000
                                / words.len();
                            println!("quality: words {}, one letter {single}%, over 20 letters {long}/1000", words.len());
                        }
                        let odd = text
                            .chars()
                            .filter(|c| *c == '\u{fffd}' || (c.is_control() && !c.is_whitespace()))
                            .count();
                        if odd * 50 > text.chars().count().max(1) {
                            *problems
                                .entry(format!("{extension}: garbled text"))
                                .or_default() += 1;
                        }
                        for warning in document.warnings {
                            let kind = warning.split(' ').skip(1).collect::<Vec<_>>().join(" ");
                            *problems.entry(format!("{extension}: {kind}")).or_default() += 1;
                        }
                    }
                    Err(problem) => {
                        let kind = problem.rsplit(": ").next().unwrap_or_default().to_owned();
                        *problems.entry(format!("{extension}: {kind}")).or_default() += 1;
                    }
                }
                slowest = slowest.max(started.elapsed());
            }
        }
        for (extension, (tried, with_text, empty, characters)) in seen {
            println!("{extension}: tried {tried}, with text {with_text}, without {empty}, characters {characters}");
        }
        for (problem, count) in problems {
            println!("{count} x {problem}");
        }
        println!("slowest {slowest:?}");
    }
}
