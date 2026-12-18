//! Reads a measurement file in the Q-DAS ASCII transfer format (AQDEF), the `.dfq` kind that
//! holds the description and the values together (PRS-000 Section 44, ADR-0012). Only what a
//! measured value needs is read: the part, the characteristic with its unit and limits, and
//! the value with its day. It reads; nothing is recorded here.
//!
//! The rules follow the behaviour of published open-source readers of the format, not the
//! Q-DAS manual itself. A value whose attribute is not empty or 0 is left out and counted, and
//! characteristics that judge by attributes are not read.

use std::collections::BTreeMap;

/// Between the characteristics of one line of values.
const BETWEEN_CHARACTERISTICS: char = '\u{0f}';
/// Between the fields of one value.
const BETWEEN_FIELDS: char = '\u{14}';
/// The fields of a value in a line of values, as far as they are read.
const VALUE_KEYS: [u16; 5] = [1, 2, 4, 5, 6];
/// A line of a variable characteristic has at most these fields.
const VARIABLE_FIELDS: usize = 10;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    /// The value, with a decimal point.
    pub value: String,
    /// The day of the measurement as `YYYY-MM-DD`, when the file says one.
    pub date: Option<String>,
    /// Day and time as the file writes them.
    pub measured_at: String,
    /// The part (K0014) or else the batch (K0006) the value was measured on.
    pub sample: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feature {
    pub part_number: String,
    pub part_name: String,
    pub number: String,
    pub name: String,
    pub unit: String,
    /// The limits as text, such as `9.8..10.2 mm`; empty when the file gives none.
    pub requirement: String,
    pub readings: Vec<Reading>,
}

#[derive(Debug, Default, PartialEq)]
pub struct File {
    pub features: Vec<Feature>,
    /// What was not read, one line each.
    pub notes: Vec<String>,
}

#[derive(Default)]
struct Raw {
    part: u32,
    fields: BTreeMap<u16, String>,
    values: Vec<BTreeMap<u16, String>>,
}

pub fn read(text: &str) -> Result<File, String> {
    let mut parts = BTreeMap::<u32, BTreeMap<u16, String>>::new();
    let mut characteristics = BTreeMap::<u32, Raw>::new();
    let mut current_part = 1;
    // Lines that are neither a field nor values.
    let mut unread = 0;
    for line in text.lines() {
        // The separators are not white space, so trimming keeps them.
        let line = line.trim_matches([' ', '\t', '\r']);
        if line.is_empty() {
            continue;
        }
        if let Some((key, index, value)) = field_line(line) {
            match key {
                1000..=1999 => {
                    if index > 0 {
                        current_part = index;
                    }
                    if !value.is_empty() {
                        parts.entry(index).or_default().insert(key, value);
                    }
                }
                2000..=2999 => {
                    let raw = characteristics.entry(index).or_default();
                    if raw.part == 0 {
                        raw.part = current_part;
                    }
                    if !value.is_empty() {
                        raw.fields.insert(key, value);
                    }
                }
                1..=99 => {
                    let Some(raw) = characteristics.get_mut(&index) else {
                        unread += 1;
                        continue;
                    };
                    if key == 1 {
                        raw.values.push(BTreeMap::from([(1, value)]));
                    } else if let Some(last) = raw.values.last_mut() {
                        last.insert(key, value);
                    }
                }
                _ => {}
            }
        } else if line.contains([BETWEEN_FIELDS, BETWEEN_CHARACTERISTICS]) || number(line).is_some()
        {
            for (at, portion) in line.split(BETWEEN_CHARACTERISTICS).enumerate() {
                if portion.is_empty() {
                    continue;
                }
                let index = u32::try_from(at + 1).unwrap_or(u32::MAX);
                let Some(raw) = characteristics.get_mut(&index) else {
                    unread += 1;
                    continue;
                };
                let fields = portion.split(BETWEEN_FIELDS).collect::<Vec<_>>();
                // With more fields than a measured value has, it is judged by attributes.
                if fields.len() > VARIABLE_FIELDS && !raw.fields.contains_key(&2004) {
                    raw.fields.insert(2004, "1".to_owned());
                }
                raw.values.push(
                    VALUE_KEYS
                        .iter()
                        .enumerate()
                        .filter_map(|(at, key)| Some((*key, fields.get(at)?.trim().to_owned())))
                        .collect(),
                );
            }
        } else {
            unread += 1;
        }
    }

    // What is written for index 0 holds for every one.
    let for_all = characteristics.remove(&0).unwrap_or_default().fields;
    let part_for_all = parts.remove(&0).unwrap_or_default();
    if characteristics.is_empty() {
        return Err(
            "no characteristic is described in the file: it is not a Q-DAS (.dfq) file".to_owned(),
        );
    }
    let mut file = File::default();
    for (index, raw) in characteristics {
        let of = |key: u16| {
            raw.fields
                .get(&key)
                .or_else(|| for_all.get(&key))
                .map(|value| value.trim().to_owned())
                .unwrap_or_default()
        };
        let part_of = |key: u16| {
            parts
                .get(&raw.part)
                .and_then(|part| part.get(&key))
                .or_else(|| part_for_all.get(&key))
                .map(|value| value.trim().to_owned())
                .unwrap_or_default()
        };
        let name = [of(2002), of(2001)]
            .into_iter()
            .find(|name| !name.is_empty())
            .unwrap_or_else(|| format!("Characteristic {index}"));
        if matches!(of(2004).as_str(), "1" | "5" | "6") {
            file.notes.push(format!(
                "{name}: judged by attributes, not taken in ({} values)",
                raw.values.len()
            ));
            continue;
        }
        let (mut readings, mut marked, mut unreadable) = (Vec::new(), 0, 0);
        for value in &raw.values {
            let field = |key: u16| value.get(&key).map_or("", |value| value.trim());
            if field(1).is_empty() {
                continue;
            }
            if !matches!(field(2), "" | "0") {
                marked += 1;
                continue;
            }
            let Some(measured) = number(field(1)) else {
                unreadable += 1;
                continue;
            };
            readings.push(Reading {
                value: measured,
                date: day(field(4)),
                measured_at: field(4).to_owned(),
                sample: [field(14), field(6)]
                    .into_iter()
                    .find(|text| !text.is_empty() && *text != "0")
                    .unwrap_or_default()
                    .to_owned(),
            });
        }
        if marked > 0 {
            file.notes.push(format!(
                "{name}: {marked} values with an attribute other than 0 left out"
            ));
        }
        if unreadable > 0 {
            file.notes
                .push(format!("{name}: {unreadable} values are not numbers"));
        }
        let unit = of(2142);
        file.features.push(Feature {
            part_number: part_of(1001),
            part_name: part_of(1002),
            number: of(2001),
            requirement: requirement(&of(2101), &of(2110), &of(2111), &of(2112), &of(2113), &unit),
            name,
            unit,
            readings,
        });
    }
    if unread > 0 {
        file.notes
            .push(format!("{unread} lines were not understood"));
    }
    Ok(file)
}

/// `K2110/1 9.8` as the number of the field, the index (1 when none is written) and the value.
fn field_line(line: &str) -> Option<(u16, u32, String)> {
    let rest = line.strip_prefix('K')?;
    let (head, value) = rest.split_once(' ').unwrap_or((rest, ""));
    let (key, index) = head.split_once('/').unwrap_or((head, "1"));
    if key.len() != 4 {
        return None;
    }
    // `K0001/2/3` names a value of characteristic 2: the first number is the characteristic.
    let index = index.split('/').next()?.parse().ok()?;
    Some((key.parse().ok()?, index, value.trim().to_owned()))
}

/// The number as it is written, with a decimal point.
fn number(text: &str) -> Option<String> {
    let text = text.trim().replace(',', ".");
    text.parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
        .map(|_| text)
}

/// The day of `31.12.2025/13:45:00`, `12/31/2025 13:45` or `2025-12-31` as `2025-12-31`.
fn day(text: &str) -> Option<String> {
    let at = text.find(|c: char| !c.is_ascii_digit())?;
    let separator = text[at..].chars().next()?;
    let mut numbers = text
        .splitn(3, separator)
        .map(|part| {
            let digits = part
                .find(|c: char| !c.is_ascii_digit())
                .map_or(part, |end| &part[..end]);
            digits.parse::<u32>().ok().map(|n| (n, digits.len()))
        })
        .collect::<Option<Vec<_>>>()?
        .into_iter();
    let (first, second, third) = (numbers.next()?, numbers.next()?, numbers.next()?);
    let (year, month, day) = match separator {
        '.' => (third, second.0, first.0),
        '/' => (third, first.0, second.0),
        '-' => (first, second.0, third.0),
        _ => return None,
    };
    let year = if year.1 <= 2 { 2000 + year.0 } else { year.0 };
    ((1..=12).contains(&month) && (1..=31).contains(&day))
        .then(|| format!("{year:04}-{month:02}-{day:02}"))
}

/// The limits, from the specification limits or else from the nominal value and allowances.
fn requirement(
    nominal: &str,
    lower: &str,
    upper: &str,
    lower_allowance: &str,
    upper_allowance: &str,
    unit: &str,
) -> String {
    let value = |text: &str| number(text).and_then(|text| text.parse::<f64>().ok());
    let limit = |written: &str, allowance: &str| {
        value(written).or_else(|| {
            let sum = value(nominal)? + value(allowance)?;
            // Without the noise of binary fractions (10 + 0.1 - 0.3).
            Some((sum * 1e9).round() / 1e9)
        })
    };
    let text = match (limit(lower, lower_allowance), limit(upper, upper_allowance)) {
        (Some(low), Some(high)) if low <= high => format!("{low}..{high}"),
        (Some(low), None) => format!(">= {low}"),
        (None, Some(high)) => format!("<= {high}"),
        _ => return String::new(),
    };
    if unit.is_empty() {
        text
    } else {
        format!("{text} {unit}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spc_model::parse_requirement;

    #[test]
    fn a_file_with_lines_of_values_is_read() {
        let value = |v: &str, attribute: &str, at: &str| format!("{v}\u{14}{attribute}\u{14}{at}");
        let line = [
            value("10,02", "0", "3.11.2026/08:15:00"),
            value("5.1", "", "3.11.2026/08:15:00"),
        ]
        .join("\u{0f}");
        let marked = [value("99", "256", ""), value("4.9", "0", "4.11.26")].join("\u{0f}");
        let text = format!(
            "K0100 2\r\nK1001/1 4711\r\nK1002/1 Shaft\r\nK2001/1 1\r\nK2002/1 Diameter\r\n\
             K2101/1 10\r\nK2112/1 -0,1\r\nK2113/1 0,2\r\nK2001/2 2\r\nK2110/2 4.5\r\n\
             K2142/0 mm\r\n{line}\r\n{marked}\r\n"
        );
        let file = read(&text).unwrap();
        let [diameter, second] = &file.features[..] else {
            panic!("two characteristics, got {:?}", file.features);
        };
        assert_eq!(
            (diameter.part_number.as_str(), diameter.name.as_str()),
            ("4711", "Diameter")
        );
        assert_eq!(diameter.requirement, "9.9..10.2 mm");
        assert_eq!(parse_requirement(&diameter.requirement).lower, Some(9.9));
        // The second value of the first characteristic carries an attribute and is left out.
        assert_eq!(diameter.readings.len(), 1);
        assert_eq!(diameter.readings[0].value, "10.02");
        assert_eq!(diameter.readings[0].date.as_deref(), Some("2026-11-03"));
        assert_eq!(second.name, "2");
        assert_eq!(second.requirement, ">= 4.5 mm");
        assert_eq!(
            second
                .readings
                .iter()
                .map(|r| r.value.as_str())
                .collect::<Vec<_>>(),
            ["5.1", "4.9"]
        );
        assert_eq!(second.readings[1].date.as_deref(), Some("2026-11-04"));
        assert_eq!(
            file.notes,
            ["Diameter: 1 values with an attribute other than 0 left out"]
        );
    }

    #[test]
    fn a_file_with_a_field_per_line_is_read() {
        let text = "K1001 P-1\nK2002/1 Length\nK2110/1 -0.5\nK2111/1 0.5\nK2002/2 Looks\n\
                    K2004/2 1\nK0001/1 0.1\nK0004/1 2026-12-01 10:00\nK0001/1 -0.2\n\
                    K0002/1 0\nK0001/1 abc\nK0001/2 3\nnonsense\n";
        let file = read(text).unwrap();
        assert_eq!(file.features.len(), 1);
        let length = &file.features[0];
        assert_eq!(length.requirement, "-0.5..0.5");
        assert_eq!(parse_requirement(&length.requirement).upper, Some(0.5));
        assert_eq!(length.readings.len(), 2);
        assert_eq!(length.readings[0].date.as_deref(), Some("2026-12-01"));
        assert_eq!(length.readings[1].date, None);
        assert_eq!(
            file.notes,
            [
                "Length: 1 values are not numbers",
                "Looks: judged by attributes, not taken in (1 values)",
                "1 lines were not understood"
            ]
        );
    }

    #[test]
    fn what_is_no_such_file_is_refused_and_days_are_read_in_three_ways() {
        assert!(read("Part;Value\n1;2\n").is_err());
        assert_eq!(day("12/31/2025/23:59:00").as_deref(), Some("2025-12-31"));
        assert_eq!(day("31.12.2025").as_deref(), Some("2025-12-31"));
        assert_eq!(day("2025-1-2 03:04").as_deref(), Some("2025-01-02"));
        assert_eq!(day("31.13.2025"), None);
        assert_eq!(day(""), None);
    }
}
