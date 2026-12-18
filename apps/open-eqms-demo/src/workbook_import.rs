//! Lists out of the owner's workbooks, saved as CSV: the customers with their codes, the
//! log of the daily production meeting and the events of the weekly quality meeting. A file is
//! turned into the same commands a person would type (the session runs and journals each of
//! them, so a replay needs no file). Only the shape is known here: the names of the columns,
//! in English; nothing of any workbook's content is built in.

use crate::calendar::{civil_from_days, days_in};
use crate::project_import::split_csv;

/// A date as the workbooks write it, as `YYYY-MM-DD`: already so, `7.1.2024` (or with `/`), or
/// the number of days Excel keeps a date as (45294 is 2024-01-07).
pub fn iso_date(text: &str) -> Option<String> {
    let text = text.trim();
    let shown = |year: i64, month: i64, day: i64| {
        ((1900..=2200).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in(year, month)).contains(&day))
        .then(|| format!("{year:04}-{month:02}-{day:02}"))
    };
    if let Ok(serial) = text.parse::<f64>() {
        if !(20_000.0..=80_000.0).contains(&serial) {
            return None;
        }
        // Excel counts days from 1899-12-30; 25569 of them are before 1970-01-01.
        let (year, month, day) = civil_from_days(serial as i64 - 25_569);
        return shown(year, month, day);
    }
    let numbers = |separator: char| {
        text.trim_end_matches('.')
            .split(separator)
            .map(|part| part.trim().parse::<i64>().ok())
            .collect::<Option<Vec<_>>>()
    };
    if let Some(&[year, month, day]) = numbers('-').as_deref() {
        return shown(year, month, day);
    }
    if let Some(&[day, month, year]) = numbers('.').as_deref().or(numbers('/').as_deref()) {
        return shown(year, month, day);
    }
    None
}

/// How a work order went, from the words of the daily log.
pub fn status_of(text: &str) -> Option<&'static str> {
    let text = text.to_lowercase();
    if text.contains("not reali") || text.contains("not done") {
        Some("not_realised")
    } else if text.contains("partial") || text.contains("partly") {
        Some("partial")
    } else if text.contains("continu") || text.contains("next shift") {
        Some("continues")
    } else if text.contains("realis") || text.contains("realiz") || text.contains("done") {
        Some("realised")
    } else {
        None
    }
}

/// The minutes of standstill a note names: the first number written with a minute sign (`480'`).
pub fn minutes_in(text: &str) -> Option<u64> {
    let chars = text.chars().collect::<Vec<_>>();
    let at = chars
        .iter()
        .position(|c| matches!(*c, '\'' | '\u{2019}' | '\u{b4}'))?;
    let digits = chars[..at]
        .iter()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>();
    digits
        .chars()
        .rev()
        .collect::<String>()
        .parse::<u64>()
        .ok()
        .filter(|minutes| *minutes > 0)
}

fn separator_of(header: &str) -> char {
    if header.contains(';') && header.matches(';').count() >= header.matches(',').count() {
        ';'
    } else {
        ','
    }
}

/// The index of the first column whose name contains one of the words, ignoring case.
fn find(header: &[String], words: &[&str]) -> Option<usize> {
    header.iter().position(|cell| {
        let cell = cell.to_lowercase();
        words.iter().any(|word| cell.contains(word))
    })
}

struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}

/// The table in a CSV text: the header is the first of the first twenty lines that has all the
/// columns named (workbooks often have a few lines of rules above it).
fn table_of(text: &str, needs: &[&[&str]]) -> Result<Table, String> {
    let text = text.trim_start_matches('\u{feff}');
    let lines = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect::<Vec<_>>();
    for (at, line) in lines.iter().take(20).enumerate() {
        let separator = separator_of(line);
        let header = split_csv(line, separator);
        if needs.iter().all(|words| find(&header, words).is_some()) {
            let rows = lines[at + 1..]
                .iter()
                .map(|line| split_csv(line, separator))
                .collect();
            return Ok(Table { header, rows });
        }
    }
    Err(format!(
        "no line of the file names the columns {} (looked in the first 20 lines)",
        needs
            .iter()
            .map(|words| words[0])
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

fn cell(row: &[String], index: Option<usize>) -> String {
    index
        .and_then(|index| row.get(index))
        .map_or_else(String::new, |text| text.trim().to_owned())
}

/// The commands a list of customers stands for: a column with the name and one with the code.
fn customers(text: &str) -> Result<Vec<Vec<String>>, String> {
    let table = table_of(text, &[&["customer", "name"], &["code"]])?;
    let name = find(&table.header, &["customer", "name"]);
    let code = find(&table.header, &["code"]);
    let country = find(&table.header, &["country"]);
    let contact = find(&table.header, &["contact"]);
    Ok(table
        .rows
        .iter()
        .filter(|row| !cell(row, name).is_empty() && !cell(row, code).is_empty())
        .map(|row| {
            let mut args = vec![
                "add-customer".to_owned(),
                cell(row, name),
                format!("--code={}", cell(row, code)),
            ];
            for (option, index) in [("country", country), ("contact", contact)] {
                let value = cell(row, index);
                if !value.is_empty() {
                    args.push(format!("--{option}={value}"));
                }
            }
            args
        })
        .collect())
}

/// The commands a tolerance table stands for: one line of the file for each size range.
fn tolerances(text: &str) -> Result<Vec<Vec<String>>, String> {
    let names: &[&str] = &["table", "class", "standard"];
    let over_words: &[&str] = &["over"];
    let upto_words: &[&str] = &["up to", "upto", "to and incl"];
    let plus_words: &[&str] = &["plus", "+/-", "\u{b1}", "toleranc"];
    let table = table_of(text, &[names, over_words, upto_words, plus_words])?;
    let h = &table.header;
    let columns = [
        ("over", find(h, over_words)),
        ("upto", find(h, upto_words)),
        ("plus", find(h, plus_words)),
        ("minus", find(h, &["minus"])),
    ];
    let name = find(h, names);
    Ok(table
        .rows
        .iter()
        .filter(|row| !cell(row, name).is_empty())
        .map(|row| {
            let mut args = vec![
                "add-record".to_owned(),
                "tolerance".to_owned(),
                cell(row, name),
            ];
            for (option, index) in columns {
                let value = cell(row, index);
                if !value.is_empty() {
                    args.push(format!("--{option}={value}"));
                }
            }
            args
        })
        .collect())
}

/// The commands for the daily production log (`events` false) or the weekly quality events.
fn meeting_items(text: &str, events: bool) -> Result<Vec<Vec<String>>, String> {
    let topic_words: &[&str] = if events {
        &["topic", "subject"]
    } else {
        &["activity", "nonconformity", "topic"]
    };
    let raised_words: &[&str] = &["raised"];
    let table = table_of(text, &[topic_words, raised_words])?;
    let h = &table.header;
    let topic = find(h, topic_words);
    let raised = find(h, raised_words);
    let discussed = find(h, &["discussed"]);
    let kind = find(h, &["kind"]);
    let line = find(h, &["line"]);
    let product = find(h, &["product"]);
    let shift = find(h, &["shift"]);
    let status = find(h, &["status"]);
    let responsible = find(h, &["responsible", "owner"]);
    let department = find(h, &["department"]);
    let plan = find(h, &["plan", "due"]);
    let done = if events {
        None
    } else {
        find(h, &["completed"])
    };
    let comment = find(h, &["comment", "action taken"]);
    let customer = find(h, &["customer"]);
    let work_order = find(h, &["work order"]);
    let mut commands = Vec::new();
    for row in &table.rows {
        let title = cell(row, topic);
        let Some(date) = iso_date(&cell(row, raised)) else {
            continue;
        };
        if title.is_empty() {
            continue;
        }
        let mut args = vec![
            "log-meeting-item".to_owned(),
            title.clone(),
            format!(
                "--meeting={}",
                if events { "quality" } else { "production" }
            ),
            format!("--date={date}"),
        ];
        let mut option = |name: &str, value: String| {
            if !value.is_empty() {
                args.push(format!("--{name}={value}"));
            }
        };
        for (name, index) in [("discussed", discussed), ("plan", plan), ("done", done)] {
            option(name, iso_date(&cell(row, index)).unwrap_or_default());
        }
        let kind_text = cell(row, kind).to_lowercase();
        option(
            "kind",
            if events {
                "event".to_owned()
            } else if kind_text.contains("line") {
                "line".to_owned()
            } else if kind_text.contains("profile") {
                "profile".to_owned()
            } else {
                String::new()
            },
        );
        option("line", cell(row, line));
        option("product", cell(row, product));
        option("shift", cell(row, shift));
        option(
            "status",
            status_of(&cell(row, status)).unwrap_or_default().to_owned(),
        );
        option("responsible", cell(row, responsible));
        option("department", cell(row, department));
        option("comment", cell(row, comment));
        option("customer", cell(row, customer));
        option("work-order", cell(row, work_order));
        option(
            "downtime",
            minutes_in(&title)
                .map(|minutes| minutes.to_string())
                .unwrap_or_default(),
        );
        commands.push(args);
    }
    Ok(commands)
}

/// The commands a CSV file of `kind` (`customers`, `meetings`, `events`) stands for.
pub fn commands_of(kind: &str, text: &str) -> Result<Vec<Vec<String>>, String> {
    match kind {
        "customers" => customers(text),
        "meetings" => meeting_items(text, false),
        "events" => meeting_items(text, true),
        "tolerances" => tolerances(text),
        other => Err(format!("{other} is not a list of this kind")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_come_as_iso_dotted_or_an_excel_day_number() {
        assert_eq!(iso_date("2024-01-07").as_deref(), Some("2024-01-07"));
        assert_eq!(iso_date("7.1.2024").as_deref(), Some("2024-01-07"));
        assert_eq!(iso_date("07. 01. 2024.").as_deref(), Some("2024-01-07"));
        assert_eq!(iso_date("45298").as_deref(), Some("2024-01-07"));
        assert_eq!(iso_date("43873").as_deref(), Some("2020-02-12"));
        assert_eq!(iso_date("31.2.2024"), None);
        assert_eq!(iso_date("35"), None);
        assert_eq!(iso_date("soon"), None);
    }

    #[test]
    fn the_words_of_the_log_say_how_a_work_order_went_and_how_long_the_line_stood() {
        assert_eq!(status_of("WO not realised"), Some("not_realised"));
        assert_eq!(status_of("WO partly realised"), Some("partial"));
        assert_eq!(
            status_of("moulding continues in the next shift"),
            Some("continues")
        );
        assert_eq!(status_of("WO realized"), Some("realised"));
        assert_eq!(status_of(""), None);
        assert_eq!(minutes_in("Shower failure; 480' standstill."), Some(480));
        assert_eq!(minutes_in("no standstill"), None);
    }
}
