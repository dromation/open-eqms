//! The Office files from before 2007: a workbook (`.xls`, the BIFF records of Excel 97 and
//! later, also the older Excel 5), a written document (`.doc`, Word 97 and later) and a
//! presentation (`.ppt`, PowerPoint 97 and later). All are compound files. What is taken is what the newer formats give: the text and the
//! tables, the title, the author and the last change.

use std::collections::{BTreeMap, BTreeSet};

use crate::calendar::civil_from_days;
use crate::compound::{long, word, Compound};
use crate::documents::{date_of_serial, shows_date, tidy, tidy_number, Extracted, Room, Sheet};

/// The most bytes of paragraph text taken from one document.
const MOST_TEXT: usize = 32 * 1024 * 1024;

fn stream(file: &Compound, names: &BTreeMap<String, usize>, name: &str) -> Option<Vec<u8>> {
    file.read(*names.get(name)?)
}

/// Text of 8-bit characters in the Western set of Windows.
fn western(bytes: &[u8]) -> String {
    bytes
        .iter()
        .filter_map(|&byte| crate::pdf_read::windows_1252(byte))
        .collect()
}

fn utf16(bytes: &[u8]) -> String {
    char::decode_utf16(
        bytes
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]])),
    )
    .filter_map(Result::ok)
    .collect()
}

/// Title, author and last change, from the property set Office writes beside the content.
fn describe(document: &mut Extracted, file: &Compound, names: &BTreeMap<String, usize>) {
    let Some(data) = stream(file, names, "\u{5}SummaryInformation") else {
        return;
    };
    let Some(start) = long(&data, 44).map(|at| at as usize) else {
        return;
    };
    let Some(set) = data.get(start..) else {
        return;
    };
    let count = long(set, 4).unwrap_or(0).min(100) as usize;
    let places = (0..count)
        .filter_map(|i| Some((long(set, 8 + i * 8)?, long(set, 12 + i * 8)? as usize)))
        .collect::<BTreeMap<_, _>>();
    let codepage = places
        .get(&1)
        .and_then(|&at| word(set, at + 4))
        .unwrap_or(1252);
    let text = |id: u32| -> Option<String> {
        let at = *places.get(&id)?;
        let kind = long(set, at)?;
        let length = long(set, at + 4)? as usize;
        let value = match kind {
            30 => {
                let bytes = set.get(at + 8..(at + 8).checked_add(length)?)?;
                match codepage {
                    65001 => String::from_utf8_lossy(bytes).into_owned(),
                    1250 => crate::email_import::in_charset(bytes, "windows-1250"),
                    _ => western(bytes),
                }
            }
            31 => utf16(set.get(at + 8..(at + 8).checked_add(length.checked_mul(2)?)?)?),
            _ => return None,
        };
        Some(value.trim_end_matches('\0').trim().to_owned())
    };
    document.title = text(2).unwrap_or_default();
    document.author = [text(4), text(8)]
        .into_iter()
        .flatten()
        .find(|name| !name.is_empty())
        .unwrap_or_default();
    // Last saved, else made: 100 ns since 1601.
    let when = [13, 12].into_iter().find_map(|id| {
        let at = *places.get(&id)?;
        (long(set, at)? == 64).then_some(())?;
        let low = u64::from(long(set, at + 4)?);
        let high = u64::from(long(set, at + 8)?);
        let seconds = i64::try_from((high << 32 | low) / 10_000_000).ok()? - 11_644_473_600;
        (seconds > 0).then_some(seconds)
    });
    if let Some(seconds) = when {
        let (year, month, day) = civil_from_days(seconds / 86_400);
        document.date = format!("{year:04}-{month:02}-{day:02}");
        document.time = format!("{:02}:{:02}", seconds % 86_400 / 3600, seconds % 3600 / 60);
    }
}

pub(crate) fn xls(bytes: &[u8]) -> Result<Extracted, String> {
    let file = Compound::open(bytes).ok_or("not a readable .xls file (damaged)")?;
    let names = file.children(0);
    let book = stream(&file, &names, "Workbook")
        .or_else(|| stream(&file, &names, "Book"))
        .ok_or_else(|| {
            if names.contains_key("EncryptedPackage") {
                "the workbook is protected by a password".to_owned()
            } else {
                "not an Excel workbook".to_owned()
            }
        })?;
    let mut document = Extracted::default();
    let mut room = Room::default();
    document.tables = workbook(&book, &mut room)?;
    document.warnings.extend(room.warning());
    describe(&mut document, &file, &names);
    Ok(document)
}

const BOF: u16 = 0x0809;
const EOF: u16 = 0x000A;
const CONTINUE: u16 = 0x003C;

/// The record at `at`: its kind, its content and where the next one starts.
fn record(book: &[u8], at: usize) -> Option<(u16, &[u8], usize)> {
    let kind = word(book, at)?;
    let length = usize::from(word(book, at + 2)?);
    let next = at + 4 + length;
    Some((kind, book.get(at + 4..next)?, next))
}

/// A record together with the `CONTINUE` records that carry the rest of it.
struct Pieces<'a> {
    parts: Vec<&'a [u8]>,
    part: usize,
    at: usize,
}

impl<'a> Pieces<'a> {
    fn new(book: &'a [u8], first: &'a [u8], mut next: usize) -> Self {
        let mut parts = vec![first];
        while let Some((CONTINUE, data, after)) = record(book, next) {
            parts.push(data);
            next = after;
        }
        Self {
            parts,
            part: 0,
            at: 0,
        }
    }

    fn byte(&mut self) -> Option<u8> {
        while self.at >= self.parts.get(self.part)?.len() {
            self.part += 1;
            self.at = 0;
        }
        let byte = self.parts[self.part][self.at];
        self.at += 1;
        Some(byte)
    }

    fn number(&mut self, bytes: u32) -> Option<u32> {
        (0..bytes).try_fold(0, |sum, i| Some(sum | u32::from(self.byte()?) << (8 * i)))
    }

    /// The characters of a string. When they run on into the next record, that record says
    /// anew whether each takes one byte or two.
    fn characters(&mut self, count: usize, mut wide: bool) -> Option<String> {
        let mut units = Vec::new();
        for _ in 0..count {
            if self.at >= self.parts.get(self.part)?.len() {
                self.part += 1;
                self.at = 0;
                wide = self.byte()? & 1 != 0;
            }
            let low = self.byte()?;
            let high = if wide { self.byte()? } else { 0 };
            units.push(u16::from_le_bytes([low, high]));
        }
        Some(char::decode_utf16(units).filter_map(Result::ok).collect())
    }

    /// A string with its count, its flags, and what may stand after the characters.
    fn string(&mut self, count_bytes: u32) -> Option<String> {
        let count = self.number(count_bytes)? as usize;
        let flags = self.byte()?;
        let runs = if flags & 0x08 != 0 {
            self.number(2)?
        } else {
            0
        };
        let extra = if flags & 0x04 != 0 {
            self.number(4)?
        } else {
            0
        };
        let text = self.characters(count, flags & 1 != 0)?;
        for _ in 0..runs.saturating_mul(4).saturating_add(extra) {
            self.byte()?;
        }
        Some(text)
    }
}

/// The number packed into four bytes.
fn packed(value: u32) -> f64 {
    let number = if value & 2 != 0 {
        f64::from((value as i32) >> 2)
    } else {
        f64::from_bits(u64::from(value & !3) << 32)
    };
    if value & 1 != 0 {
        number / 100.0
    } else {
        number
    }
}

/// What the workbook says about how its cells are shown.
#[derive(Default)]
struct Book {
    since_1904: bool,
    /// Excel 5 writes text in 8-bit characters with no flags.
    old: bool,
    codes: BTreeMap<u32, String>,
    formats: Vec<u16>,
    shared: Vec<String>,
}

impl Book {
    fn number(&self, value: f64, style: usize) -> String {
        let format = self.formats.get(style).map_or(0, |&id| u32::from(id));
        // Rust writes the shortest text that reads back as the number.
        let written = format!("{value}");
        if shows_date(format, self.codes.get(&format).map(String::as_str)) {
            if let Some(date) = date_of_serial(&written, self.since_1904) {
                return date;
            }
        }
        tidy_number(&written)
    }

    /// The text of a label cell, from where the record says it.
    fn label(&self, data: &[u8]) -> Option<String> {
        let count = usize::from(word(data, 0)?);
        if self.old {
            return Some(western(data.get(2..2 + count.min(data.len() - 2))?));
        }
        let mut pieces = Pieces {
            parts: vec![data],
            part: 0,
            at: 0,
        };
        pieces.string(2)
    }
}

fn workbook(data: &[u8], room: &mut Room) -> Result<Vec<Sheet>, String> {
    let mut book = Book::default();
    let mut sheets: Vec<(String, usize)> = Vec::new();
    match record(data, 0) {
        Some((BOF, head, _)) => book.old = word(head, 0).is_some_and(|version| version < 0x0600),
        _ => return Err("not an Excel workbook of 1995 or later".to_owned()),
    }
    let mut at = 0;
    while let Some((kind, body, next)) = record(data, at) {
        at = next;
        match kind {
            EOF => break,
            0x002F => return Err("the workbook is protected by a password".to_owned()),
            0x0022 => book.since_1904 = body.first() == Some(&1),
            0x041E => {
                let code = if book.old {
                    body.get(3..).map(western)
                } else {
                    Pieces::new(data, body.get(2..).unwrap_or_default(), next).string(2)
                };
                if let (Some(id), Some(code)) = (word(body, 0), code) {
                    book.codes.insert(u32::from(id), code);
                }
            }
            0x00E0 => book.formats.push(word(body, 2).unwrap_or(0)),
            0x0085 => {
                let start = long(body, 0).unwrap_or(0) as usize;
                let count = usize::from(body.get(6).copied().unwrap_or(0));
                let name = if book.old {
                    body.get(7..7 + count).map(western)
                } else {
                    let wide = body.get(7).is_some_and(|flags| flags & 1 != 0);
                    let bytes = count * if wide { 2 } else { 1 };
                    body.get(8..8 + bytes)
                        .map(|name| if wide { utf16(name) } else { western(name) })
                };
                // Kind 0 is a sheet of cells; charts and macro sheets hold none.
                if body.get(5) == Some(&0) && sheets.len() < 1000 {
                    sheets.push((name.unwrap_or_default(), start));
                }
            }
            0x00FC => {
                let unique = long(body, 4).unwrap_or(0).min(1_000_000);
                let mut pieces = Pieces::new(data, body, next);
                pieces.at = 8;
                for _ in 0..unique {
                    let Some(text) = pieces.string(2) else { break };
                    book.shared.push(text);
                }
            }
            _ => {}
        }
    }
    let mut tables = Vec::new();
    // However the list of sheets is made up, each record of the file is read once.
    let mut seen = BTreeSet::new();
    for (name, start) in sheets {
        let mut sheet = Sheet {
            name,
            rows: cells(data, start, &book, room, &mut seen),
        };
        tidy(&mut sheet);
        if !sheet.rows.is_empty() {
            tables.push(sheet);
        }
    }
    Ok(tables)
}

/// The rows of the sheet whose records start at `start`.
fn cells(
    data: &[u8],
    start: usize,
    book: &Book,
    room: &mut Room,
    seen: &mut BTreeSet<usize>,
) -> Vec<Vec<String>> {
    let mut found: BTreeMap<u16, BTreeMap<u16, String>> = BTreeMap::new();
    let mut put = |row: u16, column: u16, text: String, room: &mut Room| {
        if !text.is_empty() && room.take(1, text.len()) == 1 {
            found.entry(row).or_default().insert(column, text);
        }
    };
    let mut at = start;
    // A chart inside a sheet has its own beginning and end.
    let mut depth = 0usize;
    // The formula whose text follows in the next record.
    let mut waiting = None;
    while let Some((kind, body, next)) = record(data, at) {
        if !seen.insert(at) {
            break;
        }
        at = next;
        match kind {
            BOF => depth += 1,
            EOF => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        if depth != 1 {
            continue;
        }
        let place = word(body, 0).zip(word(body, 2));
        let style = usize::from(word(body, 4).unwrap_or(0));
        let Some((row, column)) = place else {
            continue;
        };
        match kind {
            0x00FD => {
                let text = long(body, 6)
                    .and_then(|i| book.shared.get(i as usize))
                    .filter(|text| text.len() <= MOST_TEXT)
                    .cloned();
                put(row, column, text.unwrap_or_default(), room);
            }
            0x0203 => {
                if let Some(bytes) = body.get(6..14) {
                    let value = f64::from_le_bytes(bytes.try_into().unwrap_or_default());
                    put(row, column, book.number(value, style), room);
                }
            }
            0x027E => {
                if let Some(value) = long(body, 6) {
                    put(row, column, book.number(packed(value), style), room);
                }
            }
            // Several numbers along a row: a style and a number for each.
            0x00BD => {
                let count = body.len().saturating_sub(6) / 6;
                for i in 0..count {
                    let style = usize::from(word(body, 4 + i * 6).unwrap_or(0));
                    if let Some(value) = long(body, 6 + i * 6) {
                        let column = column.saturating_add(i as u16);
                        put(row, column, book.number(packed(value), style), room);
                    }
                }
            }
            0x0204 | 0x00D6 => {
                let text = body.get(6..).and_then(|rest| book.label(rest));
                put(row, column, text.unwrap_or_default(), room);
            }
            0x0205 => {
                if let (Some(&value), Some(&0)) = (body.get(6), body.get(7)) {
                    let text = if value == 1 { "TRUE" } else { "FALSE" };
                    put(row, column, text.to_owned(), room);
                }
            }
            0x0006 => {
                let Some(result) = body.get(6..14) else {
                    continue;
                };
                if result[6] == 0xFF && result[7] == 0xFF {
                    match result[0] {
                        // The text is in the STRING record that follows.
                        0 => waiting = Some((row, column)),
                        1 => {
                            let text = if result[2] == 1 { "TRUE" } else { "FALSE" };
                            put(row, column, text.to_owned(), room);
                        }
                        _ => {}
                    }
                } else {
                    let value = f64::from_le_bytes(result.try_into().unwrap_or_default());
                    put(row, column, book.number(value, style), room);
                }
            }
            _ => {}
        }
        // STRING has no row and column of its own.
        if let Some((row, column)) = waiting {
            if let Some((0x0207, body, after)) = record(data, at) {
                let text = if book.old {
                    body.get(2..).map(western)
                } else {
                    Pieces::new(data, body, after).string(2)
                };
                put(row, column, text.unwrap_or_default(), room);
                waiting = None;
            }
        }
    }
    let mut rows = Vec::new();
    for (_, cells) in found {
        let mut row: Vec<String> = Vec::new();
        for (column, text) in cells {
            let column = usize::from(column).min(16_383);
            let before = column.saturating_sub(row.len());
            if room.take(before, 0) < before {
                break;
            }
            row.resize(row.len().max(column), String::new());
            row.push(text);
        }
        rows.push(row);
    }
    rows
}

/// Where the text of a Word document lies: runs of characters in the main stream.
struct Run {
    characters: usize,
    offset: usize,
    wide: bool,
}

pub(crate) fn doc(bytes: &[u8]) -> Result<Extracted, String> {
    let file = Compound::open(bytes).ok_or("not a readable .doc file (damaged)")?;
    let names = file.children(0);
    let main = stream(&file, &names, "WordDocument").ok_or_else(|| {
        if names.contains_key("EncryptedPackage") {
            "the document is protected by a password"
        } else {
            "not a Word document"
        }
    })?;
    if word(&main, 0) != Some(0xA5EC) || word(&main, 2).is_some_and(|version| version < 0xC1) {
        return Err("a Word format older than 1997: save it as .docx".to_owned());
    }
    let flags = word(&main, 0x0A).unwrap_or(0);
    if flags & 0x0100 != 0 {
        return Err("the document is protected by a password".to_owned());
    }
    let table_name = if flags & 0x0200 != 0 {
        "1Table"
    } else {
        "0Table"
    };
    let table = stream(&file, &names, table_name).ok_or("the .doc file is damaged")?;
    // Only the text of the document itself; footnotes and headers follow it.
    let length = long(&main, 0x4C).unwrap_or(0) as usize;
    let runs = pieces_of(&main, &table).ok_or("the .doc file is damaged")?;
    let (row_ends, in_table) = table_paragraphs(&main, &table);

    let mut text = Gatherer::default();
    let mut done = 0usize;
    'runs: for run in runs {
        for i in 0..run.characters {
            if done >= length || text.bytes > MOST_TEXT {
                break 'runs;
            }
            done += 1;
            let (character, at) = if run.wide {
                let at = run.offset + 2 * i;
                let Some(unit) = word(&main, at) else {
                    break 'runs;
                };
                (char::from_u32(u32::from(unit)), at)
            } else {
                let at = run.offset + i;
                let Some(&byte) = main.get(at) else {
                    break 'runs;
                };
                let special = byte < 0x20;
                let character = if special {
                    Some(char::from(byte))
                } else {
                    crate::pdf_read::windows_1252(byte)
                };
                (character, at)
            };
            let Some(character) = character else {
                continue;
            };
            text.take(character, inside(&in_table, at), inside(&row_ends, at));
        }
    }
    let (paragraphs, tables, full) = text.finish();
    let mut document = Extracted {
        paragraphs,
        tables,
        ..Extracted::default()
    };
    if full {
        document
            .warnings
            .push("the document is too large: only the first part of it is read".to_owned());
    }
    describe(&mut document, &file, &names);
    Ok(document)
}

/// The piece table: which characters of the document stand where.
fn pieces_of(main: &[u8], table: &[u8]) -> Option<Vec<Run>> {
    let start = long(main, 0x01A2)? as usize;
    let size = long(main, 0x01A6)? as usize;
    let clx = table.get(start..start.checked_add(size)?)?;
    let mut at = 0;
    // Formatting comes first; the pieces follow a byte 2.
    while clx.get(at) == Some(&1) {
        at += 3 + usize::from(word(clx, at + 1)?);
    }
    if clx.get(at) != Some(&2) {
        return None;
    }
    let length = long(clx, at + 1)? as usize;
    let pieces = clx.get(at + 5..(at + 5).checked_add(length)?)?;
    let count = length.checked_sub(4)? / 12;
    (0..count)
        .map(|i| {
            let from = long(pieces, i * 4)? as usize;
            let to = long(pieces, (i + 1) * 4)? as usize;
            let place = long(pieces, (count + 1) * 4 + i * 8 + 2)?;
            let wide = place & 0x4000_0000 == 0;
            let offset = (place & 0x3FFF_FFFF) as usize;
            Some(Run {
                characters: to.checked_sub(from)?,
                offset: if wide { offset } else { offset / 2 },
                wide,
            })
        })
        .collect()
}

/// The stretches of the main stream (start to end) that hold paragraphs which end a table
/// row, and those that are inside a table.
type Stretches = BTreeMap<usize, usize>;

fn inside(stretches: &Stretches, at: usize) -> bool {
    stretches
        .range(..=at)
        .next_back()
        .is_some_and(|(_, &end)| at < end)
}

fn table_paragraphs(main: &[u8], table: &[u8]) -> (Stretches, Stretches) {
    let (mut ends, mut within) = (Stretches::new(), Stretches::new());
    let start = long(main, 0x0102).unwrap_or(0) as usize;
    let size = long(main, 0x0106).unwrap_or(0) as usize;
    let Some(bins) = table.get(start..start.saturating_add(size)) else {
        return (ends, within);
    };
    let count = bins.len().saturating_sub(4) / 8;
    let mut seen = BTreeSet::new();
    for i in 0..count {
        let Some(page) = long(bins, (count + 1) * 4 + i * 4) else {
            continue;
        };
        let page = (page & 0x003F_FFFF) as usize;
        if !seen.insert(page) {
            continue;
        }
        let Some(fkp) = main.get(page * 512..page * 512 + 512) else {
            continue;
        };
        let paragraphs = usize::from(fkp[511]);
        for p in 0..paragraphs {
            let (Some(from), Some(to)) = (long(fkp, p * 4), long(fkp, (p + 1) * 4)) else {
                break;
            };
            let entry = (paragraphs + 1) * 4 + p * 13;
            let Some(&offset) = fkp.get(entry) else {
                break;
            };
            if offset == 0 {
                continue;
            }
            let mut at = usize::from(offset) * 2;
            let Some(&first) = fkp.get(at) else {
                continue;
            };
            at += 1;
            let length = if first == 0 {
                let second = usize::from(fkp.get(at).copied().unwrap_or(0));
                at += 1;
                second * 2
            } else {
                (usize::from(first) * 2).saturating_sub(1)
            };
            // Two bytes of the style, then the changes of this paragraph.
            let Some(changes) = fkp.get(at + 2..(at + length).min(511)) else {
                continue;
            };
            let (row_end, in_table) = table_marks(changes);
            if row_end {
                ends.insert(from as usize, to as usize);
            }
            if in_table || row_end {
                within.insert(from as usize, to as usize);
            }
        }
    }
    (ends, within)
}

/// Whether the changes of a paragraph say that it ends a row, and that it is in a table.
fn table_marks(changes: &[u8]) -> (bool, bool) {
    let (mut row_end, mut in_table) = (false, false);
    let mut at = 0;
    while let Some(code) = word(changes, at) {
        at += 2;
        match code {
            0x2416 => in_table = changes.get(at) == Some(&1),
            0x2417 => row_end = changes.get(at) == Some(&1),
            _ => {}
        }
        // The kind of the change says how long its value is.
        at += match code >> 13 {
            0 | 1 => 1,
            2 | 4 | 5 => 2,
            3 => 4,
            7 => 3,
            _ if code == 0xD608 => word(changes, at).map_or(1, |n| usize::from(n) + 1),
            _ => changes.get(at).map_or(1, |&n| usize::from(n) + 1),
        };
    }
    (row_end, in_table)
}

/// Puts the characters of a document together into paragraphs and tables.
#[derive(Default)]
struct Gatherer {
    paragraphs: Vec<String>,
    tables: Vec<Sheet>,
    text: String,
    cell: String,
    row: Vec<String>,
    rows: Vec<Vec<String>>,
    /// For each open field: are we past its instruction, in what it shows?
    fields: Vec<bool>,
    bytes: usize,
    room: Room,
}

impl Gatherer {
    fn take(&mut self, character: char, in_table: bool, row_end: bool) {
        match character {
            '\u{13}' => self.fields.push(false),
            '\u{14}' => {
                if let Some(last) = self.fields.last_mut() {
                    *last = true;
                }
            }
            '\u{15}' => {
                self.fields.pop();
            }
            _ if self.fields.iter().any(|shown| !shown) => {}
            '\u{7}' => {
                self.add_to_cell();
                if row_end {
                    let mut row = std::mem::take(&mut self.row);
                    // The mark that ends a row is not a cell of it.
                    if row.last().is_some_and(String::is_empty) {
                        row.pop();
                    }
                    self.rows.push(row);
                } else {
                    let cell = std::mem::take(&mut self.cell);
                    if self.room.take(1, cell.len()) == 1 {
                        self.row.push(cell);
                    }
                }
            }
            '\r' | '\u{c}' => {
                if in_table {
                    self.add_to_cell();
                } else {
                    self.end_table();
                    let text = std::mem::take(&mut self.text);
                    if !text.trim().is_empty() {
                        self.paragraphs.push(text.trim().to_owned());
                    }
                }
            }
            '\u{b}' | '\u{a0}' => self.push(' '),
            '\u{1e}' => self.push('-'),
            '\t' => self.push('\t'),
            c if c < ' ' => {}
            c => self.push(c),
        }
    }

    fn push(&mut self, character: char) {
        self.bytes += character.len_utf8();
        self.text.push(character);
    }

    fn add_to_cell(&mut self) {
        let text = std::mem::take(&mut self.text);
        let text = text.trim();
        if !text.is_empty() {
            if !self.cell.is_empty() {
                self.cell.push(' ');
            }
            self.cell.push_str(text);
        }
    }

    fn end_table(&mut self) {
        if !self.row.is_empty() {
            self.rows.push(std::mem::take(&mut self.row));
        }
        if self.rows.is_empty() {
            return;
        }
        let mut sheet = Sheet {
            name: String::new(),
            rows: std::mem::take(&mut self.rows),
        };
        tidy(&mut sheet);
        if !sheet.rows.is_empty() {
            self.tables.push(sheet);
        }
    }

    fn finish(mut self) -> (Vec<String>, Vec<Sheet>, bool) {
        self.add_to_cell();
        if !self.cell.is_empty() {
            // Text after the last mark: a paragraph that was never ended.
            let rest = std::mem::take(&mut self.cell);
            self.paragraphs.push(rest);
        }
        self.end_table();
        let full = self.bytes > MOST_TEXT || self.room.warning().is_some();
        (self.paragraphs, self.tables, full)
    }
}

/// One record of a presentation: its first word (version and instance), its kind, what it
/// holds and where the next record begins.
fn atom(data: &[u8], at: usize) -> Option<(u16, u16, &[u8], usize)> {
    let head = word(data, at)?;
    let kind = word(data, at.checked_add(2)?)?;
    let length = long(data, at.checked_add(4)?)? as usize;
    let start = at.checked_add(8)?;
    let end = start.checked_add(length)?;
    Some((head, kind, data.get(start..end)?, end))
}

/// The records a container holds, one after another.
fn atoms(body: &[u8]) -> impl Iterator<Item = (u16, u16, &[u8])> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let (head, kind, inner, next) = atom(body, at)?;
        at = next;
        Some((head, kind, inner))
    })
}

const TEXT_OF_CHARS: u16 = 0x0FA0;
const TEXT_OF_BYTES: u16 = 0x0FA8;
const MAIN_MASTER: u16 = 0x03F8;
const NOTES: u16 = 0x03F0;
const HANDOUT: u16 = 0x0FC9;

/// The lines of a text record: a paragraph ends with a return, a line with a vertical tab.
fn lines_of_atom(kind: u16, body: &[u8], out: &mut Vec<String>, room: &mut usize) {
    let text = match kind {
        TEXT_OF_CHARS => utf16(body),
        // One byte a character: the lower half of what two would say.
        TEXT_OF_BYTES => body.iter().map(|&byte| char::from(byte)).collect(),
        _ => return,
    };
    for line in text.split(['\r', '\n', '\u{b}']) {
        let line = line
            .chars()
            .filter(|c| !c.is_control() || *c == '\t')
            .collect::<String>()
            .trim()
            .to_owned();
        if !line.is_empty() && line.len() <= *room {
            *room -= line.len();
            out.push(line);
        }
    }
}

/// All text inside a container, but for the masters, the notes and the handouts.
fn texts_in(body: &[u8], depth: usize, out: &mut Vec<String>, room: &mut usize) {
    for (head, kind, inner) in atoms(body) {
        if head & 0xF != 0xF {
            lines_of_atom(kind, inner, out, room);
        } else if depth < 32 && !matches!(kind, MAIN_MASTER | NOTES | HANDOUT) {
            texts_in(inner, depth + 1, out, room);
        }
    }
}

/// Where each part of the presentation stands now. A saved change is added at the end of the
/// file, so the newest place of a part is the one that counts.
fn places_of(main: &[u8], current: &[u8]) -> Option<(BTreeMap<u32, u32>, u32)> {
    let mut at = long(current, 16)? as usize;
    let mut places = BTreeMap::new();
    let mut document = None;
    let mut seen = BTreeSet::new();
    let mut entries = 0usize;
    while at != 0 && seen.len() < 4096 && seen.insert(at) {
        let (_, kind, edit, _) = atom(main, at)?;
        if kind != 0x0FF5 {
            break;
        }
        document = document.or_else(|| long(edit, 16));
        let (_, kind, list, _) = atom(main, long(edit, 12)? as usize)?;
        if kind == 0x1772 {
            let mut i = 0;
            while let Some(head) = long(list, i) {
                i += 4;
                let (first, count) = (head & 0x000F_FFFF, head >> 20);
                for n in 0..count {
                    let Some(place) = long(list, i) else { break };
                    i += 4;
                    places.entry(first + n).or_insert(place);
                    entries += 1;
                }
            }
        }
        if entries > 1_000_000 {
            break;
        }
        at = long(edit, 8)? as usize;
    }
    Some((places, document?))
}

/// The text of the slides in their order: what the outline holds of each, then its boxes.
fn slides_in_order(main: &[u8], current: &[u8], room: &mut usize) -> Option<Vec<String>> {
    let (places, document) = places_of(main, current)?;
    let part = |id: u32, wanted: u16| -> Option<&[u8]> {
        let (_, kind, body, _) = atom(main, *places.get(&id)? as usize)?;
        (kind == wanted).then_some(body)
    };
    let list = atoms(part(document, 0x03E8)?)
        // The list of the slides; the other lists are of the masters and the notes.
        .find(|(head, kind, _)| *kind == 0x0FF0 && head >> 4 == 0)?
        .2;
    let mut slides: Vec<(u32, Vec<String>)> = Vec::new();
    for (_, kind, body) in atoms(list) {
        if kind == 0x03F3 {
            slides.push((long(body, 0)?, Vec::new()));
        } else if let Some((_, outline)) = slides.last_mut() {
            lines_of_atom(kind, body, outline, room);
        }
    }
    let mut lines = Vec::new();
    let mut shown = BTreeSet::new();
    for (id, outline) in slides {
        lines.extend(outline);
        if shown.insert(id) {
            if let Some(body) = part(id, 0x03EE) {
                texts_in(body, 0, &mut lines, room);
            }
        }
    }
    Some(lines)
}

/// A presentation of PowerPoint 97 and later. A table on a slide is drawn of boxes, so it
/// comes as lines of text.
pub(crate) fn ppt(bytes: &[u8]) -> Result<Extracted, String> {
    let file = Compound::open(bytes).ok_or("not a readable .ppt file (damaged)")?;
    let names = file.children(0);
    if names.contains_key("EncryptedPackage") || names.contains_key("EncryptedSummary") {
        return Err("the presentation is protected by a password".to_owned());
    }
    let main = stream(&file, &names, "PowerPoint Document").ok_or_else(|| {
        "not a .ppt presentation, or of before PowerPoint 97: open it and save it as .pptx"
            .to_owned()
    })?;
    let current = stream(&file, &names, "Current User").unwrap_or_default();
    if long(&current, 12) == Some(0xF3D1_C4DF) {
        return Err("the presentation is protected by a password".to_owned());
    }
    let mut document = Extracted::default();
    let mut room = MOST_TEXT;
    document.paragraphs = match slides_in_order(&main, &current, &mut room) {
        Some(lines) => lines,
        None => {
            // Without the list of the parts, all text of the file is taken as it stands.
            document.warnings.push(
                "the order of the slides could not be read: the text is as it lies in the file"
                    .to_owned(),
            );
            let mut lines = Vec::new();
            room = MOST_TEXT;
            texts_in(&main, 0, &mut lines, &mut room);
            lines
        }
    };
    describe(&mut document, &file, &names);
    Ok(document)
}

/// Small old files put together for tests.
#[cfg(test)]
pub(crate) mod samples {
    use crate::compound::compound_of;

    fn record(kind: u16, body: &[u8]) -> Vec<u8> {
        let mut out = kind.to_le_bytes().to_vec();
        out.extend_from_slice(&(body.len() as u16).to_le_bytes());
        out.extend_from_slice(body);
        out
    }

    fn cell(row: u16, column: u16, style: u16, rest: &[u8]) -> Vec<u8> {
        let mut body = Vec::new();
        for number in [row, column, style] {
            body.extend_from_slice(&number.to_le_bytes());
        }
        body.extend_from_slice(rest);
        body
    }

    fn atom(head: u16, kind: u16, body: &[u8]) -> Vec<u8> {
        let mut out = head.to_le_bytes().to_vec();
        out.extend_from_slice(&kind.to_le_bytes());
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(body);
        out
    }

    fn wide(text: &str) -> Vec<u8> {
        text.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    fn numbers(values: &[u32]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    }

    /// A presentation of two slides, saved twice: the second slide was changed, and its old
    /// words are still in the file.
    pub(crate) fn ppt() -> Vec<u8> {
        // A slide: a drawing with one box of text.
        let slide = |text: &[u8]| {
            let words = atom(0, 0x0FA8, text);
            let textbox = atom(0x000F, 0xF00D, &words);
            atom(0x000F, 0x03EE, &atom(0x000F, 0x040C, &textbox))
        };
        let list = [
            atom(0, 0x03F3, &numbers(&[2, 0, 0, 256, 0])),
            atom(
                0,
                0x0FA0,
                &wide("Quality in numbers č š ž\rSecond paragraph"),
            ),
            atom(0, 0x03F3, &numbers(&[3, 0, 0, 257, 0])),
        ]
        .concat();
        let mut main = atom(0x000F, 0x03E8, &atom(0x000F, 0x0FF0, &list));
        let first = main.len() as u32;
        main.extend(slide(b"Box of the first"));
        let old = main.len() as u32;
        main.extend(slide(b"Old words"));
        let directory = main.len() as u32;
        // Parts 1, 2 and 3: the document and the two slides.
        main.extend(atom(0, 0x1772, &numbers(&[1 | 3 << 20, 0, first, old])));
        let edit = main.len() as u32;
        main.extend(atom(0, 0x0FF5, &numbers(&[0, 0, 0, directory, 1, 4, 0])));
        let changed = main.len() as u32;
        main.extend(slide(b"New words\x0Bof the second"));
        let directory = main.len() as u32;
        main.extend(atom(0, 0x1772, &numbers(&[3 | 1 << 20, changed])));
        let last = main.len() as u32;
        main.extend(atom(0, 0x0FF5, &numbers(&[0, 0, edit, directory, 1, 4, 0])));
        let current = atom(0, 0x0FF6, &numbers(&[20, 0xE391_C05F, last]));
        compound_of(&[("PowerPoint Document", main), ("Current User", current)])
    }

    /// A workbook of one sheet: shared texts (one running over into a second record), a
    /// number, a packed number, a date, a formula with a text and one with a number.
    pub(crate) fn xls() -> Vec<u8> {
        let mut strings = Vec::new();
        strings.extend_from_slice(&3u32.to_le_bytes());
        strings.extend_from_slice(&3u32.to_le_bytes());
        strings.extend_from_slice(&[4, 0, 0]);
        strings.extend_from_slice(b"Name");
        strings.extend_from_slice(&[4, 0, 0]);
        strings.extend_from_slice(b"When");
        // "Ana Čeh": the first three letters here, the rest in two bytes each after.
        strings.extend_from_slice(&[7, 0, 0]);
        strings.extend_from_slice(b"Ana");
        let mut rest = vec![1u8];
        rest.extend(" Čeh".encode_utf16().flat_map(u16::to_le_bytes));

        let sheet = [
            record(0x0809, &[0x00, 0x06, 0x10, 0x00]),
            record(0x00FD, &cell(0, 0, 0, &0u32.to_le_bytes())),
            record(0x00FD, &cell(0, 2, 0, &1u32.to_le_bytes())),
            record(0x00FD, &cell(1, 0, 0, &2u32.to_le_bytes())),
            record(0x0203, &cell(1, 1, 0, &12.5f64.to_le_bytes())),
            // 46000.5 with the date style.
            record(0x0203, &cell(1, 2, 1, &46_000.5f64.to_le_bytes())),
            // The whole number 250, divided by 100.
            record(0x027E, &cell(2, 0, 0, &(250u32 << 2 | 3).to_le_bytes())),
            record(
                0x0006,
                &cell(2, 1, 0, &[0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0, 0]),
            ),
            record(0x0207, &[2, 0, 0, b'O', b'K']),
            record(0x0006, &cell(2, 2, 0, &7.0f64.to_le_bytes())),
            record(0x000A, &[]),
        ]
        .concat();

        let bound = |start: u32| {
            let mut body = start.to_le_bytes().to_vec();
            body.extend_from_slice(&[0, 0, 4, 0]);
            body.extend_from_slice(b"List");
            record(0x0085, &body)
        };
        let globals = |start: u32, sheet_record: Vec<u8>| {
            [
                record(0x0809, &[0x00, 0x06, 0x05, 0x00]),
                record(0x00E0, &[0, 0, 0, 0]),
                record(0x00E0, &[0, 0, 14, 0]),
                sheet_record,
                record(0x00FC, &strings),
                record(0x003C, &rest),
                record(0x000A, &[]),
            ]
            .concat()
            .into_iter()
            .take(start as usize)
            .collect::<Vec<u8>>()
        };
        let length = globals(u32::MAX, bound(0)).len() as u32;
        let mut book = globals(u32::MAX, bound(length));
        book.extend(sheet);
        compound_of(&[("Workbook", book)])
    }

    /// A document with a paragraph, a table of two rows and a paragraph after it.
    pub(crate) fn doc() -> Vec<u8> {
        const TEXT_AT: usize = 1024;
        // The first paragraph in 8-bit characters, the rest in two bytes each.
        let first = b"Report \x13 PAGE \x147\x15\r";
        let rest: Vec<u8> = "Što\u{7}Kdaj\u{7}\u{7}Peč\u{7}\u{7}\u{7}Konec\r"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let rest_at = TEXT_AT + first.len() + first.len() % 2;
        let count = first.len() as u32 + rest.len() as u32 / 2;

        // Which paragraphs are in the table, and which end a row.
        let chars = |from: usize, to: usize| (rest_at + 2 * from, rest_at + 2 * to);
        let paragraphs = [
            (TEXT_AT, TEXT_AT + first.len(), false, false),
            (chars(0, 4).0, chars(0, 4).1, true, false),
            (chars(4, 9).0, chars(4, 9).1, true, false),
            (chars(9, 10).0, chars(9, 10).1, true, true),
            (chars(10, 14).0, chars(10, 14).1, true, false),
            (chars(14, 15).0, chars(14, 15).1, true, false),
            (chars(15, 16).0, chars(15, 16).1, true, true),
            (chars(16, 22).0, chars(16, 22).1, false, false),
        ];
        let mut fkp = [0u8; 512];
        let n = paragraphs.len();
        for (i, p) in paragraphs.iter().enumerate() {
            fkp[i * 4..i * 4 + 4].copy_from_slice(&(p.0 as u32).to_le_bytes());
        }
        fkp[n * 4..n * 4 + 4].copy_from_slice(&(paragraphs[n - 1].1 as u32).to_le_bytes());
        let mut free = 510;
        for (i, &(_, _, within, end)) in paragraphs.iter().enumerate() {
            if !within {
                continue;
            }
            let mut changes = vec![0, 0, 0x16, 0x24, 1];
            if end {
                changes.extend_from_slice(&[0x17, 0x24, 1]);
            }
            // cb = (len + 1) / 2 for an odd length, else 0 and len / 2.
            let mut papx = if changes.len() % 2 == 1 {
                vec![changes.len().div_ceil(2) as u8]
            } else {
                vec![0, (changes.len() / 2) as u8]
            };
            papx.extend_from_slice(&changes);
            free -= papx.len() + papx.len() % 2;
            fkp[free..free + papx.len()].copy_from_slice(&papx);
            fkp[(n + 1) * 4 + i * 13] = (free / 2) as u8;
        }
        fkp[511] = n as u8;

        // The pieces, then the list of formatting pages.
        let mut table = vec![2u8];
        table.extend_from_slice(&(4 * 3 + 8 * 2u32).to_le_bytes());
        for cp in [0, first.len() as u32, count] {
            table.extend_from_slice(&cp.to_le_bytes());
        }
        for place in [(TEXT_AT as u32 * 2) | 0x4000_0000, rest_at as u32] {
            table.extend_from_slice(&[0, 0]);
            table.extend_from_slice(&place.to_le_bytes());
            table.extend_from_slice(&[0, 0]);
        }
        let clx_size = table.len() as u32;
        let bins_at = table.len() as u32;
        table.extend_from_slice(&(TEXT_AT as u32).to_le_bytes());
        table.extend_from_slice(&4000u32.to_le_bytes());
        table.extend_from_slice(&4u32.to_le_bytes());

        let mut main = vec![0u8; 2560];
        let mut put = |at: usize, value: u32, size: usize| {
            main[at..at + size].copy_from_slice(&value.to_le_bytes()[..size]);
        };
        put(0, 0xA5EC, 2);
        put(2, 0xC1, 2);
        put(0x0A, 0x0200, 2);
        put(0x4C, count, 4);
        put(0x01A2, 0, 4);
        put(0x01A6, clx_size, 4);
        put(0x0102, bins_at, 4);
        put(0x0106, 12, 4);
        main[TEXT_AT..TEXT_AT + first.len()].copy_from_slice(first);
        main[rest_at..rest_at + rest.len()].copy_from_slice(&rest);
        main[2048..2560].copy_from_slice(&fkp);

        let mut summary = vec![0u8; 48];
        summary[0..2].copy_from_slice(&0xFFFEu16.to_le_bytes());
        summary[44..48].copy_from_slice(&48u32.to_le_bytes());
        let mut set = Vec::new();
        for number in [0u32, 2, 2, 24, 13, 40] {
            set.extend_from_slice(&number.to_le_bytes());
        }
        // The title, then the time of the last save (2026-12-07 08:15 UTC).
        set.extend_from_slice(&30u32.to_le_bytes());
        set.extend_from_slice(&8u32.to_le_bytes());
        set.extend_from_slice(b"Meetings");
        set.extend_from_slice(&64u32.to_le_bytes());
        set.extend_from_slice(&((1_796_631_300u64 + 11_644_473_600) * 10_000_000).to_le_bytes());
        summary.extend(set);

        compound_of(&[
            ("WordDocument", main),
            ("1Table", table),
            ("\u{5}SummaryInformation", summary),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_workbook_gives_its_cells_as_they_are_shown() {
        let read = xls(&samples::xls()).expect("read");
        assert_eq!(read.tables.len(), 1);
        assert_eq!(read.tables[0].name, "List");
        assert_eq!(
            read.tables[0].rows,
            [
                vec!["Name", "", "When"],
                vec!["Ana Čeh", "12.5", "2025-12-09 12:00"],
                vec!["2.5", "OK", "7"],
            ]
        );
    }

    #[test]
    fn an_old_document_gives_its_paragraphs_and_its_table() {
        let read = doc(&samples::doc()).expect("read");
        // The instruction of a field is not text; what it shows is.
        assert_eq!(read.paragraphs, ["Report 7", "Konec"]);
        assert_eq!(read.tables.len(), 1);
        assert_eq!(read.tables[0].rows, [vec!["Što", "Kdaj"], vec!["Peč"]]);
        assert_eq!(read.title, "Meetings");
        assert_eq!(
            (read.date.as_str(), read.time.as_str()),
            ("2026-12-07", "08:15")
        );
    }

    #[test]
    fn what_is_not_an_old_office_file_is_said() {
        assert!(xls(b"text").is_err());
        assert!(doc(b"text").is_err());
        assert!(xls(&crate::compound::compound_of(&[("Other", vec![1])])).is_err());
    }
}

#[cfg(test)]
mod look {
    /// Signs that the old files of a folder of the person's are read wrongly; only counts:
    /// `OPEN_EQMS_DOCS=<folder> cargo test -p open-eqms-demo reads_old_office -- --ignored --nocapture`.
    #[test]
    #[ignore = "reads files outside the repository"]
    fn reads_old_office_files_sensibly() {
        let root = std::env::var("OPEN_EQMS_DOCS").expect("OPEN_EQMS_DOCS");
        let mut folders = vec![std::path::PathBuf::from(root)];
        let mut counts = std::collections::BTreeMap::<(String, &str), usize>::new();
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                let kind = crate::documents::extension_of(&path.display().to_string());
                if !matches!(kind.as_str(), "xls" | "doc" | "pdf") {
                    continue;
                }
                let mut add =
                    |what, how_many| *counts.entry((kind.clone(), what)).or_default() += how_many;
                add("files", 1);
                let document = match crate::documents::extract(&path.display().to_string()) {
                    Ok(document) => document,
                    Err(problem) => {
                        let why = problem.rsplit(": ").next().unwrap_or_default();
                        println!("not read ({kind}): {why}");
                        add("not read", 1);
                        continue;
                    }
                };
                let text = document.text();
                let characters = text.chars().count();
                add("characters", characters);
                add(
                    "control or replacement characters",
                    text.chars()
                        .filter(|c| *c == '\u{fffd}' || (c.is_control() && !c.is_whitespace()))
                        .count(),
                );
                // Far-eastern letters in the documents of this part of the world are a
                // sign of bytes read as the wrong thing.
                add(
                    "characters of far scripts",
                    text.chars()
                        .filter(|c| ('\u{2e80}'..'\u{d7ff}').contains(c))
                        .count(),
                );
                add(
                    "letters č š ž",
                    text.chars().filter(|c| "čšžČŠŽ".contains(*c)).count(),
                );
                add("tables", document.tables.len());
                add("rows", document.tables.iter().map(|t| t.rows.len()).sum());
                add(
                    "cells filled",
                    document
                        .tables
                        .iter()
                        .flat_map(|t| &t.rows)
                        .flatten()
                        .filter(|cell| !cell.is_empty())
                        .count(),
                );
                add("with title", usize::from(!document.title.is_empty()));
                add("with author", usize::from(!document.author.is_empty()));
                add("with date", usize::from(!document.date.is_empty()));
                add("warnings", document.warnings.len());
                add("empty", usize::from(characters == 0));
            }
        }
        for ((kind, what), how_many) in counts {
            println!("count {kind} {what}: {how_many}");
        }
    }

    #[test]
    fn a_presentation_gives_the_words_of_its_slides_in_their_order_as_last_saved() {
        let read = crate::documents::extract_bytes("ppt", &crate::old_office::samples::ppt())
            .expect("read");
        assert_eq!(
            read.paragraphs,
            [
                "Quality in numbers č š ž",
                "Second paragraph",
                "Box of the first",
                "New words",
                "of the second"
            ]
        );
        assert!(read.warnings.is_empty(), "{:?}", read.warnings);
    }
}
