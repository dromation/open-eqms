//! The text of a PDF file: the pages in their order, each as the lines a reader sees.
//!
//! The characters come from the map each font carries to Unicode (`ToUnicode`), or from the
//! standard Windows set and the glyph names when it carries none. Where the pieces of text
//! stand on the page says where the words, columns (a tab) and lines end. A page that is a
//! scanned picture has no text and is said to have none; a protected file is refused.

use std::collections::BTreeMap;

use crate::documents::Extracted;
use crate::pdf_tables::Piece;

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Number(f64),
    Name(String),
    Text(Vec<u8>),
    Array(Vec<Value>),
    Dict(BTreeMap<String, Value>),
    Ref(u32),
    Word(String),
}

struct Lexer<'a> {
    data: &'a [u8],
    at: usize,
}

fn is_space(byte: u8) -> bool {
    matches!(byte, 0 | 9 | 10 | 12 | 13 | 32)
}

fn is_delimiter(byte: u8) -> bool {
    is_space(byte) || b"()<>[]{}/%".contains(&byte)
}

impl Lexer<'_> {
    fn skip(&mut self) {
        while let Some(&byte) = self.data.get(self.at) {
            if byte == b'%' {
                while self.data.get(self.at).is_some_and(|b| !b"\r\n".contains(b)) {
                    self.at += 1;
                }
            } else if is_space(byte) {
                self.at += 1;
            } else {
                break;
            }
        }
    }

    fn word(&mut self) -> String {
        let start = self.at;
        while self.data.get(self.at).is_some_and(|b| !is_delimiter(*b)) {
            self.at += 1;
        }
        String::from_utf8_lossy(&self.data[start..self.at]).into_owned()
    }

    /// The next value; `None` at the end or at a closing bracket (which is passed).
    fn value(&mut self, depth: usize) -> Option<Value> {
        self.skip();
        let byte = *self.data.get(self.at)?;
        let next = self.data.get(self.at + 1).copied();
        if depth > 40 {
            return None;
        }
        match byte {
            b'/' => {
                self.at += 1;
                Some(Value::Name(name_of(&self.word())))
            }
            b'(' => {
                self.at += 1;
                Some(Value::Text(self.literal()))
            }
            b'<' if next == Some(b'<') => {
                self.at += 2;
                let mut dict = BTreeMap::new();
                while let Some(key) = self.value(depth + 1) {
                    let Value::Name(key) = key else { continue };
                    let Some(value) = self.value(depth + 1) else {
                        break;
                    };
                    let value = self.reference(value);
                    dict.insert(key, value);
                }
                Some(Value::Dict(dict))
            }
            b'<' => {
                self.at += 1;
                let mut digits = Vec::new();
                while let Some(&byte) = self.data.get(self.at) {
                    self.at += 1;
                    if byte == b'>' {
                        break;
                    }
                    if let Some(digit) = char::from(byte).to_digit(16) {
                        digits.push(digit as u8);
                    }
                }
                Some(Value::Text(
                    digits
                        .chunks(2)
                        .map(|pair| pair[0] << 4 | pair.get(1).copied().unwrap_or(0))
                        .collect(),
                ))
            }
            b'[' => {
                self.at += 1;
                let mut array = Vec::new();
                while let Some(value) = self.value(depth + 1) {
                    let value = self.reference(value);
                    array.push(value);
                }
                Some(Value::Array(array))
            }
            b'>' => {
                self.at += if next == Some(b'>') { 2 } else { 1 };
                None
            }
            b']' | b')' | b'{' | b'}' => {
                self.at += 1;
                None
            }
            _ => {
                let word = self.word();
                Some(match word.parse::<f64>() {
                    Ok(number) => Value::Number(number),
                    Err(_) => Value::Word(word),
                })
            }
        }
    }

    /// `12 0 R` is a reference: a number followed by a number and `R`.
    fn reference(&mut self, value: Value) -> Value {
        let Value::Number(number) = value else {
            return value;
        };
        let back = self.at;
        self.skip();
        let generation = self.word();
        self.skip();
        if generation.parse::<u32>().is_ok() && self.word() == "R" {
            return Value::Ref(number as u32);
        }
        self.at = back;
        value
    }

    /// The bytes of a `(...)` string, after the opening bracket.
    fn literal(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut open = 1;
        while let Some(&byte) = self.data.get(self.at) {
            self.at += 1;
            match byte {
                b'(' => open += 1,
                b')' => {
                    open -= 1;
                    if open == 0 {
                        break;
                    }
                }
                b'\\' => {
                    let Some(&escaped) = self.data.get(self.at) else {
                        break;
                    };
                    self.at += 1;
                    match escaped {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'\r' => {
                            if self.data.get(self.at) == Some(&b'\n') {
                                self.at += 1;
                            }
                        }
                        b'\n' => {}
                        b'0'..=b'7' => {
                            let mut code = u32::from(escaped - b'0');
                            for _ in 0..2 {
                                match self.data.get(self.at) {
                                    Some(&d @ b'0'..=b'7') => {
                                        code = code * 8 + u32::from(d - b'0');
                                        self.at += 1;
                                    }
                                    _ => break,
                                }
                            }
                            out.push(code as u8);
                        }
                        other => out.push(other),
                    }
                    continue;
                }
                _ => {}
            }
            out.push(byte);
        }
        out
    }
}

/// `Font#20Name` is `Font Name`.
fn name_of(raw: &str) -> String {
    if !raw.contains('#') {
        return raw.to_owned();
    }
    let mut out = String::new();
    let mut rest = raw;
    while let Some(at) = rest.find('#') {
        out.push_str(&rest[..at]);
        match rest
            .get(at + 1..at + 3)
            .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            Some(byte) => {
                out.push(char::from(byte));
                rest = &rest[at + 3..];
            }
            None => {
                out.push('#');
                rest = &rest[at + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

struct Object {
    value: Value,
    stream: Option<Vec<u8>>,
}

#[derive(Default)]
struct File {
    objects: BTreeMap<u32, Object>,
    /// The dictionaries of the trailers and cross-reference streams.
    trailer: BTreeMap<String, Value>,
    /// How much work may still be done on this file; see [`MOST_WORK`].
    left: std::cell::Cell<usize>,
    /// Fonts already read, by the number of their object.
    fonts: std::cell::RefCell<BTreeMap<u32, std::rc::Rc<Font>>>,
}

/// The work one file may ask for, counted as bytes unpacked and drawn and as entries of
/// its fonts. A file can ask for the same thing endlessly often; real ones stay far below.
const MOST_WORK: usize = 200_000_000;
/// What one entry of a font's tables counts as.
const AN_ENTRY: usize = 64;

fn find(data: &[u8], what: &[u8], from: usize) -> Option<usize> {
    data.get(from..)?
        .windows(what.len())
        .position(|window| window == what)
        .map(|at| at + from)
}

impl File {
    /// Reads every object by looking for them, so that a damaged table of references does
    /// not matter. A later definition of a number replaces an earlier one.
    fn read(data: &[u8]) -> Self {
        let mut file = Self::default();
        file.left.set(MOST_WORK);
        // Where no `endstream` follows, it need not be looked for again.
        let mut no_end_after = usize::MAX;
        let mut at = 0;
        while let Some(found) = find(data, b"obj", at) {
            at = found + 3;
            let Some(number) = number_before(data, found) else {
                continue;
            };
            let mut lexer = Lexer {
                data,
                at: found + 3,
            };
            let Some(value) = lexer.value(0) else {
                at = lexer.at.max(at);
                continue;
            };
            let value = lexer.reference(value);
            lexer.skip();
            let mut stream = None;
            if data[lexer.at..].starts_with(b"stream") {
                let mut start = lexer.at + 6;
                if data.get(start) == Some(&b'\r') {
                    start += 1;
                }
                if data.get(start) == Some(&b'\n') {
                    start += 1;
                }
                // The length the dictionary gives, when the stream does end there.
                let length = match &value {
                    Value::Dict(dict) => match dict.get("Length") {
                        Some(Value::Number(n)) => Some(*n as usize),
                        _ => None,
                    },
                    _ => None,
                };
                let ends_there = |end: usize| {
                    data.get(end..).is_some_and(|tail| {
                        let skip = tail.iter().take_while(|b| is_space(**b)).count();
                        tail[skip..].starts_with(b"endstream")
                    })
                };
                let end = length
                    .and_then(|length| start.checked_add(length))
                    .filter(|&end| end <= data.len() && ends_there(end))
                    .or_else(|| {
                        if start >= no_end_after {
                            return None;
                        }
                        let Some(mut end) = find(data, b"endstream", start) else {
                            no_end_after = start;
                            return None;
                        };
                        while end > start && b"\r\n".contains(&data[end - 1]) {
                            end -= 1;
                        }
                        Some(end)
                    });
                if let Some(end) = end {
                    stream = Some(data[start..end].to_vec());
                    at = end;
                }
            } else {
                at = lexer.at.max(at);
            }
            if let Value::Dict(dict) = &value {
                if dict.get("Type") == Some(&Value::Name("XRef".to_owned())) {
                    file.trailer.extend(dict.clone());
                }
            }
            file.objects.insert(number, Object { value, stream });
        }
        let mut at = 0;
        while let Some(found) = find(data, b"trailer", at) {
            at = found + 7;
            let mut lexer = Lexer { data, at };
            if let Some(Value::Dict(dict)) = lexer.value(0) {
                file.trailer.extend(dict);
            }
            at = lexer.at.max(at);
        }
        file.open_object_streams();
        file
    }

    /// Objects packed together in one stream (PDF 1.5 and later).
    fn open_object_streams(&mut self) {
        let mut found = Vec::new();
        for object in self.objects.values() {
            let Value::Dict(dict) = &object.value else {
                continue;
            };
            if dict.get("Type") != Some(&Value::Name("ObjStm".to_owned())) {
                continue;
            }
            let (Some(data), Some(Value::Number(count)), Some(Value::Number(first))) =
                (self.decoded(object), dict.get("N"), dict.get("First"))
            else {
                continue;
            };
            let (count, first) = (*count as usize, *first as usize);
            let mut head = Lexer { data: &data, at: 0 };
            for _ in 0..count.min(100_000) {
                let (Some(Value::Number(number)), Some(Value::Number(offset))) =
                    (head.value(0), head.value(0))
                else {
                    break;
                };
                let start = first.saturating_add(offset as usize);
                let mut body = Lexer {
                    data: &data,
                    at: start,
                };
                if let Some(value) = body.value(0) {
                    let value = body.reference(value);
                    found.push((number as u32, value));
                }
                if !self.spend(body.at.saturating_sub(start)) {
                    break;
                }
            }
        }
        for (number, value) in found {
            self.objects.entry(number).or_insert(Object {
                value,
                stream: None,
            });
        }
    }

    /// Counts work done; `false` when the file has had all it may.
    fn spend(&self, amount: usize) -> bool {
        match self.left.get().checked_sub(amount) {
            Some(left) => {
                self.left.set(left);
                true
            }
            None => {
                self.left.set(0);
                false
            }
        }
    }

    /// A font of the resources; one that is an object of its own is read once.
    fn font(&self, value: &Value) -> Option<std::rc::Rc<Font>> {
        if let Value::Ref(number) = value {
            if let Some(font) = self.fonts.borrow().get(number) {
                return Some(font.clone());
            }
        }
        if !self.spend(AN_ENTRY) {
            return None;
        }
        let font = std::rc::Rc::new(read_font(self, self.dict(value)?));
        if let Value::Ref(number) = value {
            self.fonts.borrow_mut().insert(*number, font.clone());
        }
        Some(font)
    }

    fn resolve<'a>(&'a self, value: &'a Value) -> &'a Value {
        let mut value = value;
        for _ in 0..16 {
            match value {
                Value::Ref(number) => match self.objects.get(number) {
                    Some(object) => value = &object.value,
                    None => break,
                },
                _ => break,
            }
        }
        value
    }

    fn entry<'a>(&'a self, dict: &'a BTreeMap<String, Value>, key: &str) -> Option<&'a Value> {
        dict.get(key).map(|value| self.resolve(value))
    }

    fn dict<'a>(&'a self, value: &'a Value) -> Option<&'a BTreeMap<String, Value>> {
        match self.resolve(value) {
            Value::Dict(dict) => Some(dict),
            _ => None,
        }
    }

    /// A stream with its filters undone; `None` for a filter that is not read (pictures).
    fn decoded(&self, object: &Object) -> Option<Vec<u8>> {
        if self.left.get() == 0 {
            return None;
        }
        let mut data = object.stream.clone()?;
        let Value::Dict(dict) = &object.value else {
            return Some(data);
        };
        let filters = match self.entry(dict, "Filter") {
            Some(Value::Name(name)) => vec![name.clone()],
            Some(Value::Array(array)) => array
                .iter()
                .filter_map(|value| match self.resolve(value) {
                    Value::Name(name) => Some(name.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        for filter in filters.into_iter().take(4) {
            data = match filter.as_str() {
                "FlateDecode" | "Fl" => crate::archive::unzlib(&data)?,
                "ASCII85Decode" | "A85" => ascii85(&data),
                "ASCIIHexDecode" | "AHx" => {
                    let mut lexer = Lexer { data: &data, at: 0 };
                    let mut wrapped = vec![b'<'];
                    wrapped.extend_from_slice(lexer.data);
                    lexer = Lexer {
                        data: &wrapped,
                        at: 0,
                    };
                    match lexer.value(0) {
                        Some(Value::Text(bytes)) => bytes,
                        _ => return None,
                    }
                }
                _ => return None,
            };
        }
        self.spend(data.len()).then_some(data)
    }

    fn stream_of(&self, value: &Value) -> Option<Vec<u8>> {
        match value {
            Value::Ref(number) => self.decoded(self.objects.get(number)?),
            _ => None,
        }
    }

    /// The page objects, in the order of the document.
    fn pages(&self) -> Vec<u32> {
        let mut pages = Vec::new();
        let root = self
            .trailer
            .get("Root")
            .and_then(|root| self.dict(root))
            .or_else(|| {
                self.objects
                    .values()
                    .find_map(|object| match &object.value {
                        Value::Dict(dict)
                            if dict.get("Type") == Some(&Value::Name("Catalog".to_owned())) =>
                        {
                            Some(dict)
                        }
                        _ => None,
                    })
            });
        if let Some(Value::Ref(top)) = root.and_then(|root| root.get("Pages")) {
            let mut stack = vec![*top];
            let mut seen = std::collections::BTreeSet::new();
            while let Some(number) = stack.pop() {
                if !seen.insert(number) || pages.len() >= 5000 {
                    continue;
                }
                let Some(dict) = self.objects.get(&number).and_then(|o| self.dict(&o.value)) else {
                    continue;
                };
                match self.entry(dict, "Kids") {
                    Some(Value::Array(kids)) => {
                        stack.extend(kids.iter().rev().filter_map(|kid| match kid {
                            Value::Ref(number) => Some(*number),
                            _ => None,
                        }));
                    }
                    _ => pages.push(number),
                }
            }
        }
        pages
    }

    /// What a page inherits from the tree above it.
    fn inherited<'a>(&'a self, page: u32, key: &str) -> Option<&'a Value> {
        let mut number = page;
        for _ in 0..32 {
            let dict = self.dict(&self.objects.get(&number)?.value)?;
            if let Some(value) = self.entry(dict, key) {
                return Some(value);
            }
            match dict.get("Parent") {
                Some(Value::Ref(parent)) => number = *parent,
                _ => break,
            }
        }
        None
    }
}

/// The object number in front of the `obj` that starts at `at`: `12 0 obj`.
fn number_before(data: &[u8], at: usize) -> Option<u32> {
    if data.get(at + 3).is_some_and(|b| !is_delimiter(*b)) {
        return None;
    }
    let mut end = at;
    let back = |end: &mut usize, test: fn(u8) -> bool| {
        let start = *end;
        while *end > 0 && test(data[*end - 1]) {
            *end -= 1;
        }
        start - *end
    };
    if back(&mut end, is_space) == 0 || back(&mut end, |b| b.is_ascii_digit()) == 0 {
        return None;
    }
    if back(&mut end, is_space) == 0 {
        return None;
    }
    let stop = end;
    if back(&mut end, |b| b.is_ascii_digit()) == 0 {
        return None;
    }
    std::str::from_utf8(&data[end..stop]).ok()?.parse().ok()
}

fn ascii85(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut group = [0u32; 5];
    let mut count = 0;
    for &byte in data {
        match byte {
            b'~' => break,
            b'z' if count == 0 => out.extend_from_slice(&[0; 4]),
            b'!'..=b'u' => {
                group[count] = u32::from(byte - b'!');
                count += 1;
                if count == 5 {
                    let value = group
                        .iter()
                        .fold(0u32, |sum, d| sum.wrapping_mul(85).wrapping_add(*d));
                    out.extend_from_slice(&value.to_be_bytes());
                    count = 0;
                }
            }
            _ => {}
        }
    }
    if count > 1 {
        group[count..].fill(84);
        let value = group
            .iter()
            .fold(0u32, |sum, d| sum.wrapping_mul(85).wrapping_add(*d));
        out.extend_from_slice(&value.to_be_bytes()[..count - 1]);
    }
    out
}

/// How the bytes of a font become characters, and how wide they are.
#[derive(Default)]
struct Font {
    /// Two bytes make a character (composite fonts).
    wide: bool,
    map: BTreeMap<u32, String>,
    /// Widths in thousandths of the size.
    widths: BTreeMap<u32, f64>,
    other_width: f64,
}

impl Font {
    fn character(&self, code: u32) -> Option<String> {
        if let Some(text) = self.map.get(&code) {
            return Some(text.clone());
        }
        if self.wide {
            return None;
        }
        windows_1252(code as u8).map(String::from)
    }
}

pub(crate) fn windows_1252(byte: u8) -> Option<char> {
    const HIGH: [u32; 32] = [
        0x20AC, 0, 0x201A, 0x192, 0x201E, 0x2026, 0x2020, 0x2021, 0x2C6, 0x2030, 0x160, 0x2039,
        0x152, 0, 0x17D, 0, 0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x2DC,
        0x2122, 0x161, 0x203A, 0x153, 0, 0x17E, 0x178,
    ];
    match byte {
        0x80..=0x9F => {
            char::from_u32(HIGH[usize::from(byte - 0x80)]).filter(|c| u32::from(*c) != 0)
        }
        9 | 10 | 13 => Some(' '),
        0..=0x1F => None,
        _ => Some(char::from(byte)),
    }
}

/// The character a glyph name stands for, for the names a text of this part of Europe uses.
fn glyph(name: &str) -> Option<char> {
    if name.chars().count() == 1 {
        return name.chars().next();
    }
    if let Some(hex) = name.strip_prefix("uni").filter(|hex| hex.len() == 4) {
        return u32::from_str_radix(hex, 16).ok().and_then(char::from_u32);
    }
    const NAMES: [(&str, char); 46] = [
        ("space", ' '),
        ("exclam", '!'),
        ("quotedbl", '"'),
        ("numbersign", '#'),
        ("percent", '%'),
        ("ampersand", '&'),
        ("quotesingle", '\''),
        ("parenleft", '('),
        ("parenright", ')'),
        ("asterisk", '*'),
        ("plus", '+'),
        ("comma", ','),
        ("hyphen", '-'),
        ("period", '.'),
        ("slash", '/'),
        ("zero", '0'),
        ("one", '1'),
        ("two", '2'),
        ("three", '3'),
        ("four", '4'),
        ("five", '5'),
        ("six", '6'),
        ("seven", '7'),
        ("eight", '8'),
        ("nine", '9'),
        ("colon", ':'),
        ("semicolon", ';'),
        ("equal", '='),
        ("question", '?'),
        ("at", '@'),
        ("underscore", '_'),
        ("endash", '–'),
        ("emdash", '—'),
        ("bullet", '•'),
        ("ccaron", 'č'),
        ("Ccaron", 'Č'),
        ("cacute", 'ć'),
        ("Cacute", 'Ć'),
        ("scaron", 'š'),
        ("Scaron", 'Š'),
        ("zcaron", 'ž'),
        ("Zcaron", 'Ž'),
        ("dcroat", 'đ'),
        ("Dcroat", 'Đ'),
        ("fi", 'ﬁ'),
        ("fl", 'ﬂ'),
    ];
    NAMES
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, c)| *c)
}

fn code_of(bytes: &[u8]) -> u32 {
    bytes
        .iter()
        .take(4)
        .fold(0, |sum, b| sum << 8 | u32::from(*b))
}

fn utf16(bytes: &[u8]) -> String {
    let units = bytes
        .chunks(2)
        .map(|pair| u16::from_be_bytes([pair[0], pair.get(1).copied().unwrap_or(0)]));
    char::decode_utf16(units).filter_map(Result::ok).collect()
}

/// One code of a font stands for a few letters at most.
const MOST_OF_A_CHARACTER: usize = 32;

fn short(bytes: &[u8]) -> String {
    utf16(&bytes[..bytes.len().min(MOST_OF_A_CHARACTER)])
}

/// The map of a font to Unicode.
fn read_map(file: &File, data: &[u8], font: &mut Font) {
    let mut lexer = Lexer { data, at: 0 };
    let mut held: Vec<Value> = Vec::new();
    loop {
        lexer.skip();
        if lexer.at >= data.len() {
            break;
        }
        let Some(value) = lexer.value(0) else {
            continue;
        };
        match value {
            Value::Word(word) => {
                match word.as_str() {
                    "endbfchar" => {
                        for pair in held.chunks(2) {
                            if let [Value::Text(code), Value::Text(text)] = pair {
                                if !file.spend(AN_ENTRY) {
                                    return;
                                }
                                font.map.insert(code_of(code), short(text));
                            }
                        }
                    }
                    "endbfrange" => {
                        for triple in held.chunks(3) {
                            let [Value::Text(low), Value::Text(high), to] = triple else {
                                continue;
                            };
                            let (low, high) = (code_of(low), code_of(high));
                            if high < low || high - low > 0xFFFF {
                                continue;
                            }
                            match to {
                                Value::Text(start) => {
                                    let mut units = start.clone();
                                    units.truncate(MOST_OF_A_CHARACTER);
                                    for code in low..=high {
                                        if !file.spend(AN_ENTRY) {
                                            return;
                                        }
                                        font.map.insert(code, utf16(&units));
                                        if let Some(last) = units.last_mut() {
                                            *last = last.wrapping_add(1);
                                        }
                                    }
                                }
                                Value::Array(list) => {
                                    for (code, item) in (low..=high).zip(list) {
                                        if let Value::Text(text) = item {
                                            if !file.spend(AN_ENTRY) {
                                                return;
                                            }
                                            font.map.insert(code, short(text));
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
                held.clear();
            }
            other => held.push(other),
        }
    }
}

fn number(value: &Value) -> f64 {
    match value {
        Value::Number(n) => *n,
        _ => 0.0,
    }
}

fn read_font(file: &File, dict: &BTreeMap<String, Value>) -> Font {
    let mut font = Font {
        wide: file.entry(dict, "Subtype") == Some(&Value::Name("Type0".to_owned())),
        other_width: 500.0,
        ..Font::default()
    };
    if font.wide {
        let child = match file.entry(dict, "DescendantFonts") {
            Some(Value::Array(list)) => list.first().and_then(|first| file.dict(first)),
            _ => None,
        };
        if let Some(child) = child {
            font.other_width = file.entry(child, "DW").map_or(1000.0, number);
            if let Some(Value::Array(list)) = file.entry(child, "W") {
                let mut at = 0;
                while at + 1 < list.len() {
                    let first = number(&list[at]) as u32;
                    match file.resolve(&list[at + 1]) {
                        Value::Array(widths) => {
                            for (offset, width) in widths.iter().enumerate() {
                                if !file.spend(AN_ENTRY) {
                                    break;
                                }
                                font.widths
                                    .insert(first.saturating_add(offset as u32), number(width));
                            }
                            at += 2;
                        }
                        Value::Number(last) => {
                            let width = list.get(at + 2).map_or(0.0, number);
                            for code in first..=(*last as u32).min(first.saturating_add(0xFFFF)) {
                                if !file.spend(AN_ENTRY) {
                                    break;
                                }
                                font.widths.insert(code, width);
                            }
                            at += 3;
                        }
                        _ => break,
                    }
                }
            }
        }
    } else {
        if let Some(Value::Array(widths)) = file.entry(dict, "Widths") {
            let first = file.entry(dict, "FirstChar").map_or(0.0, number) as u32;
            for (offset, width) in widths.iter().enumerate() {
                if !file.spend(AN_ENTRY) {
                    break;
                }
                font.widths.insert(
                    first.saturating_add(offset as u32),
                    number(file.resolve(width)),
                );
            }
        }
        if let Some(Value::Dict(encoding)) = file.entry(dict, "Encoding") {
            if let Some(Value::Array(differences)) = file.entry(encoding, "Differences") {
                let mut code = 0u32;
                for item in differences {
                    match item {
                        Value::Number(n) => code = *n as u32,
                        Value::Name(name) => {
                            if !file.spend(AN_ENTRY) {
                                break;
                            }
                            if let Some(character) = glyph(name) {
                                font.map.insert(code, character.to_string());
                            }
                            code = code.saturating_add(1);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    if let Some(map) = dict.get("ToUnicode").and_then(|map| file.stream_of(map)) {
        read_map(file, &map, &mut font);
    }
    font
}

/// `a b c d e f`, as PDF writes a transformation.
type Matrix = [f64; 6];

const SAME: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `first` and then `after`.
fn times(first: Matrix, after: Matrix) -> Matrix {
    [
        first[0] * after[0] + first[1] * after[2],
        first[0] * after[1] + first[1] * after[3],
        first[2] * after[0] + first[3] * after[2],
        first[2] * after[1] + first[3] * after[3],
        first[4] * after[0] + first[5] * after[2] + after[4],
        first[4] * after[1] + first[5] * after[3] + after[5],
    ]
}

/// The text of a page as it is being put together.
#[derive(Default)]
struct Sheet {
    lines: Vec<String>,
    line: String,
    /// Where the last character ended.
    end: Option<(f64, f64)>,
    unreadable: usize,
    /// The same text by where it stands, for the tables.
    pieces: Vec<Piece>,
}

impl Sheet {
    /// A piece of text that starts at `from` and ends at `to`, `size` high, running in the
    /// direction `along`.
    fn put(&mut self, text: &str, from: (f64, f64), to: (f64, f64), size: f64, along: (f64, f64)) {
        // For the tables a narrower gap already parts two pieces than for the reading of
        // lines: cells may stand close, and pieces that are no columns come together again
        // when they do not line up.
        let (mut apart, mut spaced) = (self.end.is_none(), false);
        if let Some((x, y)) = self.end {
            let (dx, dy) = (from.0 - x, from.1 - y);
            let forward = dx * along.0 + dy * along.1;
            let across = (dy * along.0 - dx * along.1).abs();
            if across > 0.5 * size {
                self.finish_line();
                apart = true;
            } else if forward > 1.2 * size {
                self.separate('\t');
                apart = true;
            } else if forward > 0.17 * size || forward < -size {
                self.separate(' ');
                spaced = true;
                apart = forward < -size || forward > crate::pdf_tables::GAP * size;
            }
        }
        let on_line = |point: (f64, f64)| point.0 * along.0 + point.1 * along.1;
        let room = self.pieces.len() < crate::pdf_tables::MOST_PIECES;
        match self.pieces.last_mut() {
            Some(last) if !apart => {
                if spaced && !last.text.ends_with(' ') {
                    last.text.push(' ');
                }
                last.text.push_str(text);
                last.to = last.to.max(on_line(to));
            }
            _ if room => self.pieces.push(Piece {
                from: on_line(from),
                to: on_line(to),
                up: from.1 * along.0 - from.0 * along.1,
                size,
                text: text.to_owned(),
            }),
            _ => {}
        }
        self.line.push_str(text);
        self.end = Some(to);
    }

    fn separate(&mut self, with: char) {
        if !self.line.is_empty() && !self.line.ends_with([' ', '\t']) {
            self.line.push(with);
        }
    }

    fn finish_line(&mut self) {
        let line = std::mem::take(&mut self.line);
        let line = line.trim();
        if !line.is_empty() {
            self.lines.push(line.to_owned());
        }
    }
}

#[derive(Clone, Copy)]
struct State<'a> {
    base: Matrix,
    font: Option<&'a Font>,
    size: f64,
    char_space: f64,
    word_space: f64,
    scale: f64,
    leading: f64,
}

/// Draws the text of a content stream on the sheet.
fn draw(
    file: &File,
    content: &[u8],
    resources: Option<&BTreeMap<String, Value>>,
    base: Matrix,
    sheet: &mut Sheet,
    depth: usize,
) {
    if !file.spend(content.len() + AN_ENTRY) {
        return;
    }
    let sub = |key: &str| {
        resources
            .and_then(|resources| file.entry(resources, key))
            .and_then(|value| file.dict(value))
    };
    let fonts = sub("Font")
        .map(|fonts| {
            fonts
                .iter()
                .take(1000)
                .filter_map(|(name, font)| Some((name.clone(), file.font(font)?)))
                .collect::<BTreeMap<_, _>>()
        })
        .unwrap_or_default();
    let mut state = State {
        base,
        font: None,
        size: 1.0,
        char_space: 0.0,
        word_space: 0.0,
        scale: 1.0,
        leading: 0.0,
    };
    let mut saved = Vec::new();
    let (mut matrix, mut line) = (SAME, SAME);
    let mut held: Vec<Value> = Vec::new();
    let mut lexer = Lexer {
        data: content,
        at: 0,
    };
    loop {
        lexer.skip();
        if lexer.at >= content.len() {
            break;
        }
        let Some(value) = lexer.value(0) else {
            continue;
        };
        let word = match value {
            Value::Word(word) => word,
            other => {
                held.push(other);
                if held.len() > 64 {
                    held.remove(0);
                }
                continue;
            }
        };
        let numbers = held.iter().map(number).collect::<Vec<_>>();
        let last = |back: usize| {
            numbers
                .len()
                .checked_sub(back)
                .map_or(0.0, |at| numbers[at])
        };
        let new_line = |line: &mut Matrix, matrix: &mut Matrix, x: f64, y: f64| {
            *line = times([1.0, 0.0, 0.0, 1.0, x, y], *line);
            *matrix = *line;
        };
        let mut show: Vec<Value> = Vec::new();
        match word.as_str() {
            "q" if saved.len() < 256 => saved.push(state),
            "Q" => state = saved.pop().unwrap_or(state),
            "cm" if numbers.len() >= 6 => {
                let m = [last(6), last(5), last(4), last(3), last(2), last(1)];
                state.base = times(m, state.base);
            }
            "BT" => {
                matrix = SAME;
                line = SAME;
            }
            "Tf" => {
                state.size = last(1);
                state.font = held
                    .iter()
                    .rev()
                    .find_map(|value| match value {
                        Value::Name(name) => Some(name),
                        _ => None,
                    })
                    .and_then(|name| fonts.get(name))
                    .map(std::rc::Rc::as_ref);
            }
            "Tc" => state.char_space = last(1),
            "Tw" => state.word_space = last(1),
            "Tz" => state.scale = last(1) / 100.0,
            "TL" => state.leading = last(1),
            "Td" => new_line(&mut line, &mut matrix, last(2), last(1)),
            "TD" => {
                state.leading = -last(1);
                new_line(&mut line, &mut matrix, last(2), last(1));
            }
            "Tm" if numbers.len() >= 6 => {
                line = [last(6), last(5), last(4), last(3), last(2), last(1)];
                matrix = line;
            }
            "T*" => new_line(&mut line, &mut matrix, 0.0, -state.leading),
            "Tj" => show = held.last().cloned().into_iter().collect(),
            "'" | "\"" => {
                new_line(&mut line, &mut matrix, 0.0, -state.leading);
                show = held.last().cloned().into_iter().collect();
            }
            "TJ" => {
                if let Some(Value::Array(array)) = held.last() {
                    show = array.clone();
                }
            }
            "Do" if depth < 4 => {
                let form = held.last().and_then(|value| match value {
                    Value::Name(name) => sub("XObject")?.get(name),
                    _ => None,
                });
                if let Some(Value::Ref(id)) = form {
                    if let Some(object) = file.objects.get(id) {
                        if let Value::Dict(dict) = &object.value {
                            if file.entry(dict, "Subtype") == Some(&Value::Name("Form".to_owned()))
                            {
                                let own = match file.entry(dict, "Matrix") {
                                    Some(Value::Array(m)) if m.len() == 6 => {
                                        std::array::from_fn(|i| number(&m[i]))
                                    }
                                    _ => SAME,
                                };
                                let inner = file
                                    .entry(dict, "Resources")
                                    .and_then(|value| file.dict(value))
                                    .or(resources);
                                if let Some(data) = file.decoded(object) {
                                    draw(
                                        file,
                                        &data,
                                        inner,
                                        times(own, state.base),
                                        sheet,
                                        depth + 1,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            // A picture written into the page itself: its bytes are not commands.
            "ID" => {
                let mut at = lexer.at;
                while let Some(found) = find(content, b"EI", at) {
                    at = found + 2;
                    if is_space(content[found.saturating_sub(1)])
                        && content.get(at).is_none_or(|b| is_delimiter(*b))
                    {
                        break;
                    }
                }
                lexer.at = at.max(lexer.at);
            }
            _ => {}
        }
        for item in &show {
            match item {
                Value::Number(shift) => {
                    let moved = -shift / 1000.0 * state.size * state.scale;
                    matrix = times([1.0, 0.0, 0.0, 1.0, moved, 0.0], matrix);
                }
                Value::Text(bytes) => {
                    let Some(font) = state.font else { continue };
                    for chunk in bytes.chunks(if font.wide { 2 } else { 1 }) {
                        let code = code_of(chunk);
                        let width = font.widths.get(&code).copied().unwrap_or(font.other_width);
                        let mut advance = width / 1000.0 * state.size + state.char_space;
                        if code == 32 && !font.wide {
                            advance += state.word_space;
                        }
                        advance *= state.scale;
                        let device = times(matrix, state.base);
                        matrix = times([1.0, 0.0, 0.0, 1.0, advance, 0.0], matrix);
                        let after = times(matrix, state.base);
                        let length = device[0].hypot(device[1]).max(1e-6);
                        let size = (state.size * length).abs().max(0.1);
                        match font.character(code) {
                            Some(text) => sheet.put(
                                &text,
                                (device[4], device[5]),
                                (after[4], after[5]),
                                size,
                                (device[0] / length, device[1] / length),
                            ),
                            None => sheet.unreadable += 1,
                        }
                    }
                }
                _ => {}
            }
        }
        held.clear();
    }
}

/// A text of the information dictionary: UTF-16 with its mark, or bytes.
fn info_text(value: &Value) -> String {
    match value {
        Value::Text(bytes) if bytes.starts_with(&[0xFE, 0xFF]) => utf16(&bytes[2..]),
        Value::Text(bytes) => bytes.iter().filter_map(|b| windows_1252(*b)).collect(),
        _ => String::new(),
    }
}

/// `D:20261207081500+01'00'` as the day and the time written there.
fn info_date(text: &str) -> Option<(String, String)> {
    let digits = text.strip_prefix("D:").unwrap_or(text);
    let field = |from: usize, to: usize| {
        digits
            .get(from..to)
            .filter(|part| part.bytes().all(|b| b.is_ascii_digit()))
    };
    let date = format!("{}-{}-{}", field(0, 4)?, field(4, 6)?, field(6, 8)?);
    let time = format!(
        "{}:{}",
        field(8, 10).unwrap_or("00"),
        field(10, 12).unwrap_or("00")
    );
    Some((date, time))
}

/// The text of a PDF file, a paragraph a line.
pub fn read(data: &[u8]) -> Result<Extracted, String> {
    if find(&data[..data.len().min(1024)], b"%PDF", 0).is_none() {
        return Err("not a PDF file".to_owned());
    }
    let file = File::read(data);
    if file.trailer.contains_key("Encrypt") {
        return Err(
            "the PDF is protected; save a copy without protection and read that one".to_owned(),
        );
    }
    let pages = file.pages();
    if pages.is_empty() {
        return Err("no pages found: the PDF is damaged or of a form that is not read".to_owned());
    }
    let mut document = Extracted::default();
    let (mut empty, mut unreadable) = (0usize, 0usize);
    let mut tables = Vec::new();
    for &page in &pages {
        let Some(dict) = file.objects.get(&page).and_then(|o| file.dict(&o.value)) else {
            continue;
        };
        let mut content = Vec::new();
        let parts = match dict.get("Contents") {
            Some(Value::Array(list)) => list.clone(),
            Some(value @ Value::Ref(id)) => match file.objects.get(id).map(|o| &o.value) {
                Some(Value::Array(list)) => list.clone(),
                _ => vec![value.clone()],
            },
            _ => Vec::new(),
        };
        if !file.spend(parts.len()) {
            break;
        }
        for part in &parts {
            if let Some(data) = file.stream_of(part) {
                content.extend(data);
                content.push(b'\n');
            }
            if file.left.get() == 0 {
                break;
            }
        }
        let resources = file
            .inherited(page, "Resources")
            .and_then(|value| file.dict(value));
        let mut sheet = Sheet::default();
        draw(&file, &content, resources, SAME, &mut sheet, 0);
        sheet.finish_line();
        unreadable += sheet.unreadable;
        if sheet.lines.is_empty() {
            empty += 1;
        }
        document.paragraphs.extend(sheet.lines);
        // Looking for tables is work too, and counts against the same budget.
        if file.spend(sheet.pieces.len() * AN_ENTRY) {
            tables.push(sheet.pieces);
        }
    }
    document.tables = crate::pdf_tables::tables(tables);
    if empty > 0 {
        document.warnings.push(format!(
            "{empty} of {} pages have no text (scanned pictures?); reading pictures (OCR) is not part of the application",
            pages.len()
        ));
    }
    if file.left.get() == 0 {
        document.warnings.push(
            "the PDF is too large, or made to seem so: only the first part is read".to_owned(),
        );
    }
    if unreadable > 0 {
        document.warnings.push(format!(
            "{unreadable} characters could not be read: their font does not say what they are"
        ));
    }
    if let Some(info) = file.trailer.get("Info").and_then(|info| file.dict(info)) {
        let text = |key: &str| file.entry(info, key).map(info_text).unwrap_or_default();
        document.title = text("Title");
        document.author = text("Author");
        let when = [text("ModDate"), text("CreationDate")]
            .into_iter()
            .find_map(|text| info_date(&text));
        if let Some((date, time)) = when {
            document.date = date;
            document.time = time;
        }
    }
    Ok(document)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PDF of one page with the given fonts and content.
    fn pdf(font: &str, content: &str, extra: &str) -> Vec<u8> {
        format!(
            "%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
             2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 /Resources << /Font << /F1 5 0 R >> >> >>\nendobj\n\
             3 0 obj\n<< /Type /Page /Parent 2 0 R /Contents 4 0 R >>\nendobj\n\
             4 0 obj\n<< /Length {} >>\nstream\n{content}\nendstream\nendobj\n\
             5 0 obj\n{font}\nendobj\n{extra}\
             trailer\n<< /Root 1 0 R /Info 9 0 R >>\n%%EOF",
            content.len()
        )
        .into_bytes()
    }

    #[test]
    fn words_columns_and_lines_are_told_apart_by_where_they_stand() {
        let font = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding << /Differences [1 /ccaron /scaron] >> >>";
        // "Hel" and "lo" touch; a kern of -300 is a space; a far Td is a column; then a line.
        let content = "BT /F1 10 Tf 50 700 Td (Hel) Tj (lo) Tj [(,) -300 (\\001a\\002)] TJ 200 0 Td (col\\(2\\)) Tj -200 -14 Td (second line) Tj ET";
        let info = "9 0 obj\n<< /Title (Plan) /Author <FEFF010D> /ModDate (D:20261207081500+01'00') >>\nendobj\n";
        let document = read(&pdf(font, content, info)).expect("read");
        assert_eq!(document.paragraphs, ["Hello, čaš\tcol(2)", "second line"]);
        assert_eq!(document.title, "Plan");
        assert_eq!(document.author, "č");
        assert_eq!(
            (document.date.as_str(), document.time.as_str()),
            ("2026-12-07", "08:15")
        );
        assert!(document.warnings.is_empty());
    }

    #[test]
    fn a_composite_font_is_read_through_its_map_to_unicode() {
        let font =
            "<< /Type /Font /Subtype /Type0 /DescendantFonts [<< /DW 500 >>] /ToUnicode 6 0 R >>";
        let map = "1 begincodespacerange <0000> <FFFF> endcodespacerange \
                   2 beginbfchar <0001> <017D> <0002> <0041> endbfchar \
                   1 beginbfrange <0010> <0012> <0061> endbfrange";
        let extra = format!(
            "6 0 obj\n<< /Length {} >>\nstream\n{map}\nendstream\nendobj\n",
            map.len()
        );
        let content = "BT /F1 10 Tf 1 0 0 1 50 700 Tm <00010002001000110012> Tj <0099> Tj ET";
        let document = read(&pdf(font, content, &extra)).expect("read");
        assert_eq!(document.paragraphs, ["ŽAabc"]);
        assert!(document.warnings[0].contains("1 characters"));
    }

    #[test]
    fn a_page_without_text_is_said_and_a_protected_file_is_refused() {
        let document = read(&pdf("<< >>", "q 10 0 0 10 0 0 cm /Im1 Do Q", "")).expect("read");
        assert!(document.paragraphs.is_empty());
        assert!(document.warnings[0].contains("OCR"));
        let mut protected = pdf("<< >>", "", "");
        protected.extend_from_slice(b"\ntrailer\n<< /Encrypt 8 0 R >>\n");
        assert!(read(&protected).unwrap_err().contains("protected"));
        assert!(read(b"PK").is_err());
    }

    /// What the application writes, it reads back.
    #[test]
    fn a_table_of_a_report_of_this_application_is_read_back_as_a_table() {
        let mut report = crate::pdf::Document::new("Customers");
        report.title("Customers");
        let head = ["Code", "Name", "Country", "Note"].map(str::to_owned);
        let long = "a note that is much too long to stand on one line of its column, so it is \
                    wrapped onto several of them, as notes are";
        let rows = (1..=60)
            .map(|i| {
                vec![
                    format!("C{i}"),
                    format!("Customer {i}"),
                    "SI".to_owned(),
                    if i % 9 == 0 { long } else { "-" }.to_owned(),
                ]
            })
            .collect::<Vec<_>>();
        report.table(&head, &rows);
        let mut document = read(&report.finish()).expect("read");
        document.format = "pdf".to_owned();
        assert_eq!(document.tables.len(), 1, "{:?}", document.tables);
        let read = &document.tables[0].rows;
        assert_eq!(read[0], head);
        assert_eq!(read.len(), 61, "{read:?}");
        assert_eq!(read[1], ["C1", "Customer 1", "SI", "-"]);
        assert_eq!(read[9][3], long);
        assert_eq!(read[60][1], "Customer 60");
        // Its text says each line once.
        assert_eq!(document.text().matches("Customer 60").count(), 1);
    }

    #[test]
    fn a_report_of_this_application_is_read_back() {
        let mut report = crate::pdf::Document::new("Quality report");
        report.title("Quality report");
        report.paragraph("The part q-0001 was measured by Čeh, Šuštar and Žagar.");
        let document = read(&report.finish()).expect("read");
        let text = document.text();
        assert!(text.contains("Quality report"), "{text}");
        assert!(
            text.contains("q-0001 was measured by Čeh, Šuštar and Žagar."),
            "{text}"
        );
    }
}
