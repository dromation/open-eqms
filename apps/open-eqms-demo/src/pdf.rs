//! A small writer of PDF files, for the reports of the application. It needs no library and no
//! font file: the text is set in the two standard fonts every PDF viewer has (Helvetica and
//! Helvetica Bold), the letters of Central European languages (č, ć, đ, š, ž) are made by
//! giving six unused codes of the Windows encoding the glyphs those fonts hold. The same
//! document always gives the same bytes: there is no date, no random number.
//!
//! A document is built top to bottom: titles, headings, paragraphs, pairs of name and value,
//! tables, signature lines. The page breaks, the wrapping of text and the numbering of the
//! pages are done here.

/// A4 in points: the short and the long side.
const SHORT: f32 = 595.0;
const LONG: f32 = 842.0;
const MARGIN: f32 = 50.0;
/// How far above the lower edge the footer stands, and where the body ends.
const FOOTER_UP: f32 = 30.0;
const BODY_UP: f32 = 42.0;

const REGULAR: usize = 0;
const BOLD: usize = 1;

/// A colour as red, green and blue, each from 0 to 1.
#[derive(Clone, Copy)]
pub struct Ink(pub f32, pub f32, pub f32);

/// The width of a letter in thousandths of the size, from the metrics of Helvetica.
fn width_regular(c: char) -> u16 {
    match c {
        ' ' | '!' | ',' | '.' | '/' | ':' | ';' | '[' | '\\' | ']' | 'f' | 't' | 'I' => 278,
        '"' => 355,
        '\'' => 191,
        '(' | ')' | '-' | '`' | 'r' => 333,
        '*' => 389,
        '+' | '<' | '=' | '>' | '~' => 584,
        '%' => 889,
        '&' | 'A' | 'B' | 'E' | 'K' | 'P' | 'S' | 'V' | 'X' | 'Y' => 667,
        '@' => 1015,
        '^' => 469,
        'C' | 'D' | 'H' | 'N' | 'R' | 'U' | 'w' => 722,
        'F' | 'T' | 'Z' => 611,
        'G' | 'O' | 'Q' => 778,
        'J' | 'c' | 'k' | 's' | 'v' | 'x' | 'y' | 'z' => 500,
        'L' => 556,
        'M' => 833,
        'W' => 944,
        'i' | 'j' | 'l' => 222,
        'm' => 833,
        '{' | '}' => 334,
        '|' => 260,
        _ => 556,
    }
}

fn width_bold(c: char) -> u16 {
    match c {
        ' ' | ',' | '.' | '/' | '\\' | 'I' | 'i' | 'j' | 'l' => 278,
        '!' | '(' | ')' | '-' | ':' | ';' | '[' | ']' | '`' => 333,
        '"' => 474,
        '\'' => 238,
        '*' => 389,
        '+' | '<' | '=' | '>' | '^' | '~' => 584,
        '%' => 889,
        '&' | 'A' | 'B' | 'C' | 'D' | 'H' | 'K' | 'N' | 'R' | 'U' => 722,
        '@' => 975,
        'E' | 'P' | 'S' | 'V' | 'X' | 'Y' => 667,
        'F' | 'L' | 'T' | 'Z' | '?' | 'b' | 'd' | 'g' | 'h' | 'n' | 'o' | 'p' | 'q' | 'u' => 611,
        'G' | 'O' | 'Q' | 'w' => 778,
        'J' | 'a' | 'c' | 'e' | 'k' | 's' | 'v' | 'x' | 'y' => 556,
        'M' => 833,
        'm' => 889,
        'W' => 944,
        'f' | 't' => 333,
        'r' => 389,
        'z' => 500,
        '{' | '}' => 389,
        '|' => 280,
        _ => 556,
    }
}

/// The plain letter a letter with a mark is measured as.
fn base(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'A',
        'č' | 'ć' | 'ç' => 'c',
        'Č' | 'Ć' | 'Ç' => 'C',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'È' | 'É' | 'Ê' | 'Ë' => 'E',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'Ì' | 'Í' | 'Î' | 'Ï' => 'I',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'š' => 's',
        'Š' => 'S',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'Ù' | 'Ú' | 'Û' | 'Ü' => 'U',
        'ý' | 'ÿ' => 'y',
        'ž' => 'z',
        'Ž' => 'Z',
        'đ' => 'd',
        'Đ' => 'D',
        other => other,
    }
}

fn char_width(c: char, font: usize) -> f32 {
    let c = base(c);
    f32::from(if font == BOLD {
        width_bold(c)
    } else {
        width_regular(c)
    }) / 1000.0
}

/// The width of a text in points at a size.
pub fn text_width(text: &str, size: f32, font: usize) -> f32 {
    text.chars().map(|c| char_width(c, font)).sum::<f32>() * size
}

/// The byte a letter has in the fonts of the document (the Windows encoding, with six letters
/// of Central European languages given codes it leaves unused); what has none is a question
/// mark, and the euro sign is written out.
fn code_of(c: char) -> Option<u8> {
    Some(match c {
        ' '..='~' => c as u8,
        '\u{a0}'..='\u{ff}' => c as u32 as u8,
        'š' => 0x9a,
        'Š' => 0x8a,
        'ž' => 0x9e,
        'Ž' => 0x8e,
        'č' => 0x81,
        'Č' => 0x8d,
        'ć' => 0x8f,
        'Ć' => 0x90,
        'đ' => 0x9d,
        'Đ' => 0x8c,
        '€' => 0x80,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        _ => return None,
    })
}

fn encode(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for c in text.chars() {
        let code = code_of(c).unwrap_or(b'?');
        if matches!(code, b'(' | b')' | b'\\') {
            bytes.push(b'\\');
        }
        bytes.push(code);
    }
    bytes
}

/// Text that goes into the information of the document: plain ASCII.
fn ascii(text: &str) -> String {
    text.chars()
        .map(|c| match base(c) {
            ' '..='~' => base(c),
            _ => '?',
        })
        .filter(|c| !matches!(c, '(' | ')' | '\\'))
        .collect()
}

/// The lines a text takes in a width, at a size: it is broken at the spaces and at the end of a
/// line of the text; a word longer than the width is broken where it must.
pub fn wrap(text: &str, size: f32, font: usize, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let mut word = word.to_owned();
            // A word too long for a line on its own is cut.
            while text_width(&word, size, font) > width {
                let mut cut = String::new();
                for c in word.chars() {
                    if text_width(&format!("{cut}{c}"), size, font) > width && !cut.is_empty() {
                        break;
                    }
                    cut.push(c);
                }
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                word = word[cut.len()..].to_owned();
                lines.push(cut);
                if word.is_empty() {
                    break;
                }
            }
            if word.is_empty() {
                continue;
            }
            let longer = if line.is_empty() {
                word.clone()
            } else {
                format!("{line} {word}")
            };
            if line.is_empty() || text_width(&longer, size, font) <= width {
                line = longer;
            } else {
                lines.push(std::mem::replace(&mut line, word));
            }
        }
        lines.push(line);
    }
    lines
}

thread_local! {
    /// What the documents made now are traced to: where they come from, and the position of
    /// the records they were made from.
    static TRACE: std::cell::RefCell<Option<(String, u64)>> = const { std::cell::RefCell::new(None) };
}

thread_local! {
    /// A line every page of the documents made now carries, such as who they were made for.
    static NOTE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Runs `make` so that every page of every document it finishes says `note`.
pub fn noted<T>(note: &str, make: impl FnOnce() -> T) -> T {
    let before = NOTE.with(|cell| cell.replace(Some(note.to_owned())));
    let made = make();
    NOTE.with(|cell| *cell.borrow_mut() = before);
    made
}

/// Runs `make` so that every document it finishes carries a trace: `source` says what was
/// asked for (`report page claims -`), `position` the state of the records. The same records
/// give the same document, so the trace and the check that goes with it can be verified later.
pub fn traced<T>(source: &str, position: u64, make: impl FnOnce() -> T) -> T {
    let before = TRACE.with(|cell| cell.replace(Some((source.to_owned(), position))));
    let made = make();
    TRACE.with(|cell| *cell.borrow_mut() = before);
    made
}

/// The check of a document: 64 bits of FNV-1a over what its pages hold, in 16 hex digits.
fn fingerprint(pages: &[Vec<u8>]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for page in pages {
        for byte in page.iter().copied().chain(std::iter::once(0x0c)) {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{hash:016x}")
}

/// What a file says of where it was made from: its source and the position of the records, as
/// the information of the document holds them.
pub fn trace_in(bytes: &[u8]) -> Option<(String, u64)> {
    let marker = b"/Subject (Trace: ";
    let start = bytes.windows(marker.len()).position(|w| w == marker)? + marker.len();
    let end = start + bytes[start..].iter().position(|b| *b == b')')?;
    let line = String::from_utf8_lossy(&bytes[start..end]).into_owned();
    let mut parts = line.split(" | ");
    let source = parts.next()?.to_owned();
    let position = parts.next()?.strip_prefix("records ")?.parse().ok()?;
    Some((source, position))
}

/// The line of a trace, as the footer prints it: `Trace: <source> | records <n> | check <hex>`.
pub fn trace_line(source: &str, position: u64, check: &str) -> String {
    format!("Trace: {source} | records {position} | check {check}")
}

/// What a trace line says: the source, the position and the check.
pub fn read_trace(text: &str) -> Option<(String, u64, String)> {
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("Trace: "))?;
    let line = line.trim_start().trim_start_matches("Trace: ");
    let mut parts = line.split(" | ");
    let source = parts.next()?.trim().to_owned();
    let position = parts
        .next()?
        .trim()
        .strip_prefix("records ")?
        .parse()
        .ok()?;
    let check = parts
        .next()?
        .trim()
        .strip_prefix("check ")?
        .trim()
        .to_owned();
    Some((source, position, check))
}

/// A document being built.
pub struct Document {
    title: String,
    /// The content of each page.
    pages: Vec<Vec<u8>>,
    /// The line the next thing is put at, from the top of the page.
    y: f32,
    /// The paper, upright or on its side.
    width: f32,
    height: f32,
}

impl Document {
    pub fn new(title: &str) -> Self {
        Document {
            title: title.to_owned(),
            pages: vec![Vec::new()],
            y: MARGIN,
            width: SHORT,
            height: LONG,
        }
    }

    /// A document on its side, for tables with many columns. Say so before anything is put.
    pub fn landscape(title: &str) -> Self {
        Document {
            width: LONG,
            height: SHORT,
            ..Document::new(title)
        }
    }

    fn content(&mut self) -> &mut Vec<u8> {
        self.pages.last_mut().expect("a document has a page")
    }

    fn new_page(&mut self) {
        self.pages.push(Vec::new());
        self.y = MARGIN;
    }

    /// What follows starts on a page of its own (nothing is done on a page that is still empty).
    pub fn page_break(&mut self) {
        if self.y > MARGIN {
            self.new_page();
        }
    }

    /// The number of the page being written, from 1.
    pub fn page_number(&self) -> usize {
        self.pages.len()
    }

    /// Makes room for `height` more points, on a new page when the page is full.
    fn room(&mut self, height: f32) {
        if self.y + height > self.height - BODY_UP && self.y > MARGIN {
            self.new_page();
        }
    }

    /// One line of text with its left edge at `x`, its top at the current line.
    fn put(&mut self, x: f32, top: f32, text: &str, size: f32, font: usize, grey: f32) {
        let baseline = self.height - top - size * 0.8;
        let content = self.content();
        content.extend_from_slice(
            format!(
                "BT {grey:.2} g /F{} {size:.1} Tf {x:.1} {baseline:.1} Td (",
                font + 1
            )
            .as_bytes(),
        );
        content.extend_from_slice(&encode(text));
        content.extend_from_slice(b") Tj ET\n");
    }

    fn rule(&mut self, x1: f32, x2: f32, at: f32, grey: f32) {
        let y = self.height - at;
        self.content().extend_from_slice(
            format!("{grey:.2} G 0.5 w {x1:.1} {y:.1} m {x2:.1} {y:.1} l S\n").as_bytes(),
        );
    }

    fn fill(&mut self, x: f32, top: f32, width: f32, height: f32, grey: f32) {
        let y = self.height - top - height;
        self.content().extend_from_slice(
            format!("{grey:.2} g {x:.1} {y:.1} {width:.1} {height:.1} re f\n").as_bytes(),
        );
    }

    /// The left edge and the width of the body.
    pub fn body(&self) -> (f32, f32) {
        (MARGIN, self.width - 2.0 * MARGIN)
    }

    /// Goes to a new page unless `height` more points still fit, so that what follows stays
    /// together.
    pub fn keep(&mut self, height: f32) {
        self.room(height);
    }

    /// Room for a drawing `height` points high; its top, measured from the top of the page.
    pub fn canvas(&mut self, height: f32) -> f32 {
        self.room(height);
        let top = self.y;
        self.y += height + 4.0;
        top
    }

    /// A line through the points (from the left and from the top of the page).
    pub fn stroke(&mut self, points: &[(f32, f32)], ink: Ink, width: f32, dashed: bool) {
        let Some((first, rest)) = points.split_first() else {
            return;
        };
        let dash = if dashed { "[4 3] 0 d" } else { "[] 0 d" };
        let mut path = format!(
            "{:.2} {:.2} {:.2} RG {width:.1} w {dash} {:.1} {:.1} m",
            ink.0,
            ink.1,
            ink.2,
            first.0,
            self.height - first.1
        );
        for point in rest {
            path.push_str(&format!(" {:.1} {:.1} l", point.0, self.height - point.1));
        }
        path.push_str(" S [] 0 d\n");
        self.content().extend_from_slice(path.as_bytes());
    }

    /// The area inside the points, filled.
    pub fn area(&mut self, points: &[(f32, f32)], ink: Ink) {
        let Some((first, rest)) = points.split_first() else {
            return;
        };
        let mut path = format!(
            "{:.2} {:.2} {:.2} rg {:.1} {:.1} m",
            ink.0,
            ink.1,
            ink.2,
            first.0,
            self.height - first.1
        );
        for point in rest {
            path.push_str(&format!(" {:.1} {:.1} l", point.0, self.height - point.1));
        }
        path.push_str(" f\n");
        self.content().extend_from_slice(path.as_bytes());
    }

    /// The edge of a box.
    pub fn frame(&mut self, x: f32, top: f32, width: f32, height: f32, ink: Ink, thick: f32) {
        self.stroke(
            &[
                (x, top),
                (x + width, top),
                (x + width, top + height),
                (x, top + height),
                (x, top),
            ],
            ink,
            thick,
            false,
        );
    }

    /// One line of text in a colour, with its top left corner at a place.
    pub fn label(&mut self, x: f32, top: f32, text: &str, size: f32, bold: bool, ink: Ink) {
        let baseline = self.height - top - size * 0.8;
        let font = if bold { BOLD } else { REGULAR };
        let content = self.content();
        content.extend_from_slice(
            format!(
                "BT {:.2} {:.2} {:.2} rg /F{} {size:.1} Tf {x:.1} {baseline:.1} Td (",
                ink.0,
                ink.1,
                ink.2,
                font + 1
            )
            .as_bytes(),
        );
        content.extend_from_slice(&encode(text));
        content.extend_from_slice(b") Tj ET\n");
    }

    pub fn space(&mut self, points: f32) {
        self.y += points;
    }

    pub fn title(&mut self, text: &str) {
        let lines = wrap(text, 17.0, BOLD, self.width - 2.0 * MARGIN);
        self.room(lines.len() as f32 * 22.0 + 8.0);
        for line in lines {
            let top = self.y;
            self.put(MARGIN, top, &line, 17.0, BOLD, 0.0);
            self.y += 22.0;
        }
        let at = self.y + 2.0;
        self.rule(MARGIN, self.width - MARGIN, at, 0.4);
        self.y += 10.0;
    }

    pub fn heading(&mut self, text: &str) {
        self.room(40.0);
        self.y += 8.0;
        for line in wrap(text, 12.0, BOLD, self.width - 2.0 * MARGIN) {
            let top = self.y;
            self.put(MARGIN, top, &line, 12.0, BOLD, 0.0);
            self.y += 16.0;
        }
        self.y += 2.0;
    }

    pub fn paragraph(&mut self, text: &str) {
        self.text_block(text, 10.0, REGULAR, 0.0, MARGIN, self.width - 2.0 * MARGIN);
        self.y += 4.0;
    }

    /// A line of small grey type, for what is not the body: the source, a note.
    pub fn note(&mut self, text: &str) {
        self.text_block(text, 8.0, REGULAR, 0.4, MARGIN, self.width - 2.0 * MARGIN);
        self.y += 2.0;
    }

    fn text_block(&mut self, text: &str, size: f32, font: usize, grey: f32, x: f32, width: f32) {
        let leading = size * 1.3;
        for line in wrap(text, size, font, width) {
            self.room(leading);
            let top = self.y;
            self.put(x, top, &line, size, font, grey);
            self.y += leading;
        }
    }

    /// Pairs of a name and its value: the names in bold at the left, the values beside them.
    pub fn pairs(&mut self, pairs: &[(String, String)]) {
        const NAME: f32 = 140.0;
        let value_width = self.width - 2.0 * MARGIN - NAME;
        for (name, value) in pairs {
            let lines = wrap(value, 10.0, REGULAR, value_width);
            self.room(lines.len() as f32 * 13.0);
            let top = self.y;
            for line in wrap(name, 10.0, BOLD, NAME - 6.0).into_iter().take(1) {
                self.put(MARGIN, top, &line, 10.0, BOLD, 0.0);
            }
            for (index, line) in lines.iter().enumerate() {
                self.put(
                    MARGIN + NAME,
                    top + index as f32 * 13.0,
                    line,
                    10.0,
                    REGULAR,
                    0.0,
                );
            }
            self.y += lines.len() as f32 * 13.0 + 1.0;
        }
        self.y += 4.0;
    }

    /// A table: the columns share the width by how long their text is; the head is repeated
    /// when the table goes on over a page.
    pub fn table(&mut self, columns: &[String], rows: &[Vec<String>]) {
        const SIZE: f32 = 8.0;
        const LEADING: f32 = 10.0;
        const PAD: f32 = 3.0;
        const MOST_LINES: usize = 40;
        if columns.is_empty() {
            return;
        }
        let total = self.width - 2.0 * MARGIN;
        let weights = (0..columns.len())
            .map(|index| {
                let longest = rows
                    .iter()
                    .filter_map(|row| row.get(index))
                    .map(|cell| cell.chars().count())
                    .chain([columns[index].chars().count()])
                    .max()
                    .unwrap_or(1);
                longest.clamp(5, 40) as f32
            })
            .collect::<Vec<_>>();
        // Every column first gets what its longest word needs (a head or an id stays whole),
        // what is left is shared by the length of the text.
        let needs = (0..columns.len())
            .map(|index| {
                let head = columns[index]
                    .split_whitespace()
                    .map(|word| text_width(word, SIZE, BOLD));
                let cells = rows
                    .iter()
                    .filter_map(|row| row.get(index))
                    .flat_map(|cell| cell.split_whitespace())
                    .filter(|word| word.chars().count() <= 12)
                    .map(|word| text_width(word, SIZE, REGULAR));
                head.chain(cells).fold(0.0, f32::max) + 2.0 * PAD + 1.0
            })
            .collect::<Vec<_>>();
        let needed = needs.iter().sum::<f32>();
        let sum = weights.iter().sum::<f32>();
        let widths = needs
            .iter()
            .zip(&weights)
            .map(|(need, weight)| {
                if needed < total {
                    need + (total - needed) * weight / sum
                } else {
                    total * need / needed
                }
            })
            .collect::<Vec<_>>();
        let heads = columns
            .iter()
            .zip(&widths)
            .map(|(column, width)| {
                let mut lines = wrap(column, SIZE, BOLD, width - 2.0 * PAD);
                lines.truncate(3);
                lines
            })
            .collect::<Vec<_>>();
        let head_height =
            heads.iter().map(Vec::len).max().unwrap_or(1) as f32 * LEADING + 2.0 * PAD;
        let head = |doc: &mut Document| {
            doc.room(head_height + LEADING * 2.0 + 2.0 * PAD);
            let top = doc.y;
            doc.fill(MARGIN, top, total, head_height, 0.9);
            let mut x = MARGIN;
            for (lines, width) in heads.iter().zip(&widths) {
                for (index, line) in lines.iter().enumerate() {
                    doc.put(
                        x + PAD,
                        top + PAD + index as f32 * LEADING,
                        line,
                        SIZE,
                        BOLD,
                        0.0,
                    );
                }
                x += width;
            }
            doc.y += head_height;
        };
        head(self);
        for row in rows {
            let cells = widths
                .iter()
                .enumerate()
                .map(|(index, width)| {
                    let mut lines = wrap(
                        row.get(index).map_or("", String::as_str),
                        SIZE,
                        REGULAR,
                        width - 2.0 * PAD,
                    );
                    lines.truncate(MOST_LINES);
                    lines
                })
                .collect::<Vec<_>>();
            let height = cells.iter().map(Vec::len).max().unwrap_or(1) as f32 * LEADING + 2.0 * PAD;
            if self.y + height > self.height - BODY_UP {
                self.new_page();
                head(self);
            }
            let top = self.y;
            let mut x = MARGIN;
            for (lines, width) in cells.iter().zip(&widths) {
                for (index, line) in lines.iter().enumerate() {
                    self.put(
                        x + PAD,
                        top + PAD + index as f32 * LEADING,
                        line,
                        SIZE,
                        REGULAR,
                        0.0,
                    );
                }
                x += width;
            }
            self.y += height;
            let at = self.y;
            self.rule(MARGIN, self.width - MARGIN, at, 0.7);
        }
        self.y += 8.0;
    }

    /// Lines to sign on, each with the name of who signs under it, side by side.
    pub fn signatures(&mut self, names: &[String]) {
        if names.is_empty() {
            return;
        }
        self.room(60.0);
        self.y += 30.0;
        let total = self.width - 2.0 * MARGIN;
        let each = total / names.len() as f32;
        let top = self.y;
        for (index, name) in names.iter().enumerate() {
            let x = MARGIN + each * index as f32;
            self.rule(x, x + each - 14.0, top, 0.0);
            let line = wrap(name, 8.0, REGULAR, each - 14.0)
                .into_iter()
                .next()
                .unwrap_or_default();
            self.put(x, top + 3.0, &line, 8.0, REGULAR, 0.3);
        }
        self.y += 20.0;
    }

    /// The bytes of the file.
    pub fn finish(mut self) -> Vec<u8> {
        let count = self.pages.len();
        let (width, height) = (self.width, self.height);
        let footer_at = height - FOOTER_UP;
        let trace = TRACE
            .with(|cell| cell.borrow().clone())
            .map(|(source, position)| trace_line(&source, position, &fingerprint(&self.pages)));
        for number in 0..count {
            let title = self.title.clone();
            let mut footer = Document {
                title: String::new(),
                pages: vec![Vec::new()],
                y: 0.0,
                width,
                height,
            };
            footer.put(
                MARGIN,
                footer_at,
                &format!("Open-EQMS - {title}"),
                8.0,
                REGULAR,
                0.4,
            );
            let label = format!("Page {} of {count}", number + 1);
            let x = width - MARGIN - text_width(&label, 8.0, REGULAR);
            footer.put(x, footer_at, &label, 8.0, REGULAR, 0.4);
            footer.rule(MARGIN, width - MARGIN, footer_at - 6.0, 0.7);
            if let Some(trace) = &trace {
                footer.put(MARGIN, footer_at + 10.0, trace, 6.5, REGULAR, 0.5);
            }
            if let Some(note) = NOTE.with(|cell| cell.borrow().clone()) {
                footer.put(MARGIN, footer_at + 18.0, &note, 6.5, REGULAR, 0.3);
            }
            let drawn = footer.pages.remove(0);
            self.pages[number].extend_from_slice(&drawn);
        }

        let mut out = Vec::<u8>::new();
        let mut offsets = Vec::<usize>::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n");
        let object = |out: &mut Vec<u8>, offsets: &mut Vec<usize>, body: &[u8]| {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n", offsets.len()).as_bytes());
            out.extend_from_slice(body);
            out.extend_from_slice(b"\nendobj\n");
        };
        object(&mut out, &mut offsets, b"<< /Type /Catalog /Pages 2 0 R >>");
        let kids = (0..count)
            .map(|index| format!("{} 0 R", 7 + 2 * index))
            .collect::<Vec<_>>()
            .join(" ");
        object(
            &mut out,
            &mut offsets,
            format!("<< /Type /Pages /Kids [{kids}] /Count {count} >>").as_bytes(),
        );
        for font in ["Helvetica", "Helvetica-Bold"] {
            object(
                &mut out,
                &mut offsets,
                format!("<< /Type /Font /Subtype /Type1 /BaseFont /{font} /Encoding 5 0 R >>")
                    .as_bytes(),
            );
        }
        object(
            &mut out,
            &mut offsets,
            b"<< /Type /Encoding /BaseEncoding /WinAnsiEncoding /Differences [129 /ccaron 140 /Dcroat 141 /Ccaron 143 /cacute 144 /Cacute 157 /dcroat] >>",
        );
        object(
            &mut out,
            &mut offsets,
            format!(
                "<< /Title ({}) /Producer (Open-EQMS){} >>",
                ascii(&self.title),
                trace.as_ref().map_or(String::new(), |trace| format!(
                    " /Subject ({})",
                    ascii(trace)
                ))
            )
            .as_bytes(),
        );
        for (index, content) in self.pages.iter().enumerate() {
            let content_object = 8 + 2 * index;
            object(
                &mut out,
                &mut offsets,
                format!(
                    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_object} 0 R >>"
                )
                .as_bytes(),
            );
            let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
            stream.extend_from_slice(content);
            stream.extend_from_slice(b"endstream");
            object(&mut out, &mut offsets, &stream);
        }
        let xref = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n", offsets.len() + 1).as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for offset in &offsets {
            out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R /Info 6 0 R >>\nstartxref\n{xref}\n%%EOF\n",
                offsets.len() + 1
            )
            .as_bytes(),
        );
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
        haystack
            .windows(needle.len())
            .position(|window| window == needle)
    }

    #[test]
    fn a_document_is_a_well_formed_pdf_with_the_same_bytes_every_time() {
        let make = || {
            let mut doc = Document::new("Claim report");
            doc.title("Claim report q-0001");
            doc.heading("Facts");
            doc.pairs(&[("Customer".to_owned(), "Acme (Ltd) \\ č š ž".to_owned())]);
            doc.paragraph("Hello");
            doc.finish()
        };
        let bytes = make();
        assert_eq!(bytes, make(), "no date, no random number");
        assert!(bytes.starts_with(b"%PDF-1.4"));
        assert!(bytes.ends_with(b"%%EOF\n"));
        // The table of offsets points at the objects it names.
        let start = find(&bytes, b"xref\n").unwrap();
        let table = String::from_utf8_lossy(&bytes[start..]).into_owned();
        let offsets = table
            .lines()
            .filter(|line| line.ends_with(" 00000 n "))
            .map(|line| line[..10].parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(offsets.len(), 8);
        for (index, offset) in offsets.iter().enumerate() {
            let expected = format!("{} 0 obj", index + 1);
            assert!(
                bytes[*offset..].starts_with(expected.as_bytes()),
                "{expected}"
            );
        }
        // Brackets and backslashes are escaped; č is the code 0x81, š 0x9a, ž 0x9e.
        assert!(find(&bytes, b"Acme \\(Ltd\\) \\\\ \x81 \x9a \x9e").is_some());
    }

    #[test]
    fn text_is_wrapped_inside_its_width_and_a_long_table_goes_over_pages() {
        for line in wrap(
            "A long sentence that has to be broken at the spaces and a Wordthatistoolongtofitonanylineofthispage and more",
            10.0,
            REGULAR,
            120.0,
        ) {
            assert!(text_width(&line, 10.0, REGULAR) <= 120.5, "{line}");
        }
        assert_eq!(wrap("a\nb", 10.0, REGULAR, 100.0), ["a", "b"]);
        let mut doc = Document::new("Long");
        doc.table(
            &["ID".to_owned(), "Text".to_owned()],
            &(0..120)
                .map(|n| vec![format!("q-{n:04}"), "some words in a cell".to_owned()])
                .collect::<Vec<_>>(),
        );
        let bytes = doc.finish();
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            text.contains("/Count 3 ") || text.contains("/Count 4 "),
            "pages"
        );
        assert!(text.contains("Page 1 of") && text.contains("Page 2 of"));
        // The head of the table is repeated on the second page.
        assert!(text.matches("(ID)").count() >= 2);
    }
}
