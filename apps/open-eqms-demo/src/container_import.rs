//! Brings a shared container (the JSON written by `export-container`, or by Open FMEA and Open
//! PPAP as `open_eqms.container`) in as the commands it stands for: one `import-object` for each
//! object, referenced objects first. The commands are journaled, so that a replay needs no file.

use std::collections::BTreeSet;

/// A JSON value; only what a container holds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// The value under a key of an object.
    pub(crate) fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn text(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The items of a list (empty for anything else).
    pub(crate) fn items(&self) -> &[Json] {
        match self {
            Json::List(items) => items,
            _ => &[],
        }
    }

    /// A text or a number under a key, as text; empty when there is none.
    pub(crate) fn string(&self, key: &str) -> String {
        self.get(key)
            .and_then(scalar)
            .unwrap_or_default()
            .trim()
            .to_owned()
    }

    /// A number under a key (a text that holds a number counts).
    pub(crate) fn number(&self, key: &str) -> Option<f64> {
        match self.get(key)? {
            Json::Number(number) => Some(*number),
            Json::Text(text) => text.trim().parse().ok(),
            _ => None,
        }
    }

    /// The texts of a list under a key.
    pub(crate) fn strings(&self, key: &str) -> Vec<String> {
        self.get(key)
            .map(|list| list.items().iter().filter_map(scalar).collect())
            .unwrap_or_default()
    }
}

struct Reader<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl Reader<'_> {
    fn blanks(&mut self) {
        while self.chars.peek().is_some_and(|c| c.is_whitespace()) {
            self.chars.next();
        }
    }

    fn expect(&mut self, wanted: char) -> Result<(), String> {
        self.blanks();
        match self.chars.next() {
            Some(c) if c == wanted => Ok(()),
            other => Err(format!("expected '{wanted}' but found {other:?}")),
        }
    }

    fn word(&mut self, word: &str, value: Json) -> Result<Json, String> {
        for wanted in word.chars() {
            if self.chars.next() != Some(wanted) {
                return Err(format!("expected {word}"));
            }
        }
        Ok(value)
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > 64 {
            return Err("the JSON is nested too deeply".to_owned());
        }
        self.blanks();
        match self.chars.peek().copied() {
            Some('{') => {
                self.chars.next();
                let mut pairs = Vec::new();
                self.blanks();
                if self.chars.peek() == Some(&'}') {
                    self.chars.next();
                    return Ok(Json::Object(pairs));
                }
                loop {
                    self.blanks();
                    let key = self.string()?;
                    self.expect(':')?;
                    pairs.push((key, self.value(depth + 1)?));
                    self.blanks();
                    match self.chars.next() {
                        Some(',') => continue,
                        Some('}') => return Ok(Json::Object(pairs)),
                        other => return Err(format!("expected ',' or '}}' but found {other:?}")),
                    }
                }
            }
            Some('[') => {
                self.chars.next();
                let mut items = Vec::new();
                self.blanks();
                if self.chars.peek() == Some(&']') {
                    self.chars.next();
                    return Ok(Json::List(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.blanks();
                    match self.chars.next() {
                        Some(',') => continue,
                        Some(']') => return Ok(Json::List(items)),
                        other => return Err(format!("expected ',' or ']' but found {other:?}")),
                    }
                }
            }
            Some('"') => Ok(Json::Text(self.string()?)),
            Some('t') => self.word("true", Json::Bool(true)),
            Some('f') => self.word("false", Json::Bool(false)),
            Some('n') => self.word("null", Json::Null),
            Some(c) if c == '-' || c.is_ascii_digit() => {
                let mut number = String::new();
                while self
                    .chars
                    .peek()
                    .is_some_and(|c| c.is_ascii_digit() || "+-.eE".contains(*c))
                {
                    number.extend(self.chars.next());
                }
                number
                    .parse()
                    .map(Json::Number)
                    .map_err(|_| format!("{number} is not a number"))
            }
            other => Err(format!("unexpected {other:?}")),
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let mut code = 0;
        for _ in 0..4 {
            let digit = self
                .chars
                .next()
                .and_then(|c| c.to_digit(16))
                .ok_or("a bad \\u escape")?;
            code = code * 16 + digit;
        }
        Ok(code)
    }

    fn string(&mut self) -> Result<String, String> {
        if self.chars.next() != Some('"') {
            return Err("expected a text in quotes".to_owned());
        }
        let mut out = String::new();
        loop {
            match self.chars.next() {
                None => return Err("a text is not closed".to_owned()),
                Some('"') => return Ok(out),
                Some('\\') => match self.chars.next() {
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('b') => out.push('\u{8}'),
                    Some('f') => out.push('\u{c}'),
                    Some('u') => {
                        let mut code = self.hex4()?;
                        if (0xD800..0xDC00).contains(&code) {
                            if self.chars.next() != Some('\\') || self.chars.next() != Some('u') {
                                return Err("a broken surrogate pair".to_owned());
                            }
                            let low = self.hex4()?;
                            code = 0x10000 + ((code - 0xD800) << 10) + (low.wrapping_sub(0xDC00));
                        }
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    Some(c) => out.push(c),
                    None => return Err("a text is not closed".to_owned()),
                },
                Some(c) => out.push(c),
            }
        }
    }
}

pub(crate) fn parse(text: &str) -> Result<Json, String> {
    let mut reader = Reader {
        chars: text.trim_start_matches('\u{feff}').chars().peekable(),
    };
    let value = reader.value(0)?;
    reader.blanks();
    match reader.chars.next() {
        None => Ok(value),
        Some(extra) => Err(format!("unexpected '{extra}' after the JSON")),
    }
}

fn scalar(value: &Json) -> Option<String> {
    match value {
        Json::Text(text) => Some(text.clone()),
        Json::Number(number) if number.fract() == 0.0 && number.abs() < 1e15 => {
            Some(format!("{number:.0}"))
        }
        Json::Number(number) => Some(number.to_string()),
        Json::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

/// The `import-object` commands of a container text, referenced objects first.
pub fn commands_of_text(text: &str) -> Result<Vec<Vec<String>>, String> {
    // An HTML file made by `export-html` holds the container inside it.
    if let Some(inside) = crate::html_export::container_in_html(text) {
        return commands_of_text(&inside);
    }
    let root = parse(text)?;
    if root.text("format") != Some("open-eqms-container") {
        return Err("this is not an open-eqms-container file (its format is not named)".to_owned());
    }
    let Some(Json::List(objects)) = root.get("world").and_then(|world| world.get("objects")) else {
        return Err("the container has no world.objects".to_owned());
    };
    // (own id, type, `key=value` pairs, the ids it points to)
    let mut entries = Vec::new();
    for object in objects {
        let (Some(id), Some(type_name)) = (object.text("id"), object.text("type")) else {
            continue;
        };
        let mut pairs = Vec::new();
        if let Some(Json::Object(properties)) = object.get("properties") {
            for (key, value) in properties {
                if let Some(text) = scalar(value) {
                    pairs.push(format!("{key}={text}"));
                }
            }
        }
        let mut targets = Vec::new();
        if let Some(Json::List(relations)) = object.get("relations") {
            for relation in relations {
                if let (Some(kind), Some(to)) = (relation.text("type"), relation.text("to")) {
                    pairs.push(format!("{kind}={to}"));
                    targets.push(to.to_owned());
                }
            }
        }
        // A classification comes after the record it is of.
        if type_name == crate::scenario::MARK_TYPE {
            targets.extend(
                pairs
                    .iter()
                    .filter_map(|pair| pair.strip_prefix("name="))
                    .map(str::to_owned),
            );
        }
        entries.push((id.to_owned(), type_name.to_owned(), pairs, targets));
    }
    let in_file = entries
        .iter()
        .map(|entry| entry.0.clone())
        .collect::<BTreeSet<_>>();
    let mut placed = BTreeSet::new();
    let mut ordered = Vec::new();
    let mut pending = entries;
    while !pending.is_empty() {
        let (ready, rest): (Vec<_>, Vec<_>) = pending.into_iter().partition(|entry| {
            entry
                .3
                .iter()
                .all(|target| !in_file.contains(target) || placed.contains(target))
        });
        if ready.is_empty() {
            // A circle of references: the rest goes in file order; a reference to an object not
            // there yet is dropped by the command if it is not required.
            ordered.extend(rest);
            break;
        }
        for entry in ready {
            placed.insert(entry.0.clone());
            ordered.push(entry);
        }
        pending = rest;
    }
    Ok(ordered
        .into_iter()
        .map(|(id, type_name, pairs, _)| {
            let mut command = vec!["import-object".to_owned(), type_name, id];
            command.extend(pairs);
            command
        })
        .collect())
}

/// The `import-object` commands of a container file.
pub fn commands_of(path: &str) -> Result<Vec<Vec<String>>, String> {
    let text =
        std::fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    commands_of_text(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_container_becomes_commands_with_referenced_objects_first() {
        let text = r#"{"format": "open-eqms-container", "formatVersion": 1,
            "world": {"objects": [
              {"id": "q-0002", "type": "t.child", "properties": {"n": 2, "ok": true, "s": "a\"bé"}, "relations": [{"type": "parent", "to": "q-0001"}]},
              {"id": "q-0001", "type": "t.parent", "properties": {"s": "x"}, "relations": []}
            ]}}"#;
        let commands = commands_of_text(text).expect("commands");
        assert_eq!(commands[0][..3], ["import-object", "t.parent", "q-0001"]);
        assert_eq!(
            commands[1],
            [
                "import-object",
                "t.child",
                "q-0002",
                "n=2",
                "ok=true",
                "s=a\"bé",
                "parent=q-0001"
            ]
        );
        assert!(commands_of_text("{\"format\": \"other\"}").is_err());
        assert!(commands_of_text("{").is_err());
    }
}
