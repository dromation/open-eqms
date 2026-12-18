//! General tolerances by nominal size, from the tables an organization enters or imports
//! (no table of any standard is built in). A requirement written as a size and a table name,
//! `4,4 ISO 3302-1 E2`, is stored with the deviations of that table: `4.4 +/- 0.25 (...)`.
//! What is stored stays as it was agreed, even if the table is changed later.

use crate::spc_model::{number_prefix, parse_requirement, Limits};

/// The register the ranges are kept in.
pub const SLUG: &str = "tolerance";

/// One range of a table: sizes over `over`, up to and including `upto`.
#[derive(Clone, Debug, PartialEq)]
pub struct Range {
    pub table: String,
    pub over: f64,
    pub upto: f64,
    pub plus: f64,
    pub minus: f64,
}

/// The size and the table a requirement names, if it names one of `ranges`.
fn named<'a>(requirement: &str, ranges: &'a [Range]) -> Option<(f64, &'a str)> {
    let text = requirement.trim();
    // A decimal comma in the size.
    let size = text.split_whitespace().next()?;
    let (size, rest) = (size.replace(',', "."), text[size.len()..].trim());
    let (size, unit) = number_prefix(&size)?;
    if !unit.chars().all(char::is_alphabetic) {
        return None;
    }
    let rest = rest.strip_prefix("mm ").unwrap_or(rest).trim();
    ranges
        .iter()
        .find(|range| range.table.to_lowercase() == rest.to_lowercase())
        .map(|range| (size, range.table.as_str()))
}

/// The requirement with the limits of the table it names. A requirement that names no table
/// is returned as it is.
pub fn resolve(requirement: &str, ranges: &[Range]) -> Result<String, String> {
    let Some((size, table)) = named(requirement, ranges) else {
        return Ok(requirement.to_owned());
    };
    let range = ranges
        .iter()
        .find(|range| range.table == table && size > range.over && size <= range.upto)
        .ok_or_else(|| format!("the table {table} has no range for the size {size}"))?;
    Ok(if range.plus == range.minus {
        format!("{size} +/- {} ({table})", range.plus)
    } else {
        format!("{size} +{} -{} ({table})", range.plus, range.minus)
    })
}

/// A size and the table picked for it, as the one text `resolve` understands.
pub fn with_table(size: &str, table: &str, ranges: &[Range]) -> Result<String, String> {
    let text = format!("{} {}", size.trim(), table.trim());
    if named(&text, ranges).is_none() {
        return Err(format!(
            "with a tolerance table the required value is a size such as 4,4, and the table is one that exists; got {} and {}",
            size.trim(),
            table.trim()
        ));
    }
    Ok(text)
}

/// Whether a value is inside the limits of a requirement; `None` when it cannot be said
/// (no limits, or the value is not a number).
pub fn within(value: &str, requirement: &str) -> Option<bool> {
    let value = value.trim().replace(',', ".").parse::<f64>().ok()?;
    let limits = parse_requirement(requirement);
    if limits.lower.is_none() && limits.upper.is_none() {
        return None;
    }
    // A limit worked out from deviations is not exact in binary.
    let margin = 1e-9;
    Some(
        limits.lower.is_none_or(|lower| value >= lower - margin)
            && limits.upper.is_none_or(|upper| value <= upper + margin),
    )
}

/// What can be said of a stored requirement: its limits, or that none can be read.
pub fn limits_in_words(requirement: &str) -> String {
    let round = |value: f64| (value * 1e6).round() / 1e6;
    match parse_requirement(requirement) {
        Limits {
            lower: Some(lower),
            upper: Some(upper),
        } => format!("; limits {} to {}", round(lower), round(upper)),
        Limits {
            lower: Some(lower), ..
        } => format!("; at least {}", round(lower)),
        Limits {
            upper: Some(upper), ..
        } => format!("; at most {}", round(upper)),
        _ => "; no limits can be read from this requirement".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(over: f64, upto: f64, plus: f64, minus: f64) -> Range {
        Range {
            table: "Own A".to_owned(),
            over,
            upto,
            plus,
            minus,
        }
    }

    #[test]
    fn a_size_and_a_table_name_become_deviations() {
        let ranges = [range(0.0, 4.0, 0.2, 0.2), range(4.0, 10.0, 0.3, 0.1)];
        assert_eq!(resolve("4 own a", &ranges).unwrap(), "4 +/- 0.2 (Own A)");
        assert_eq!(
            resolve("4,4 mm Own A", &ranges).unwrap(),
            "4.4 +0.3 -0.1 (Own A)"
        );
        assert!(resolve("12 Own A", &ranges).is_err());
        assert_eq!(resolve("4.4 Other", &ranges).unwrap(), "4.4 Other");
        assert_eq!(resolve("20-30 C", &ranges).unwrap(), "20-30 C");
        assert_eq!(with_table("4,4", "own a", &ranges).unwrap(), "4,4 own a");
        assert!(with_table("20-30", "Own A", &ranges).is_err());
    }

    #[test]
    fn a_value_on_the_limit_is_inside() {
        assert_eq!(within("4,15", "4.4 +/- 0.25"), Some(true));
        assert_eq!(within("4.65", "4.4 +/- 0.25"), Some(true));
        assert_eq!(within("4.66", "4.4 +/- 0.25"), Some(false));
        assert_eq!(within("33", "20-30 C"), Some(false));
        assert_eq!(within("33", "as the drawing says"), None);
        assert_eq!(within("good", "20-30"), None);
    }

    #[test]
    fn requirements_are_read_with_commas_deviations_and_one_side() {
        let both = |text: &str| {
            let limits = parse_requirement(text);
            (
                limits.lower.map(|v| (v * 1000.0).round() / 1000.0),
                limits.upper.map(|v| (v * 1000.0).round() / 1000.0),
            )
        };
        assert_eq!(both("4,40 +/- 0,25"), (Some(4.15), Some(4.65)));
        assert_eq!(both("10 +0,2 -0,1"), (Some(9.9), Some(10.2)));
        assert_eq!(both("10 mm -0.1/+0.2"), (Some(9.9), Some(10.2)));
        assert_eq!(both("10 +0.3/0"), (Some(10.0), Some(10.3)));
        assert_eq!(both("4.4 +0.3 -0.1 (Own A)"), (Some(4.3), Some(4.7)));
        assert_eq!(both("max. 0,5 mm"), (None, Some(0.5)));
        assert_eq!(both("min 55 HRC"), (Some(55.0), None));
        assert_eq!(both("20-30 C"), (Some(20.0), Some(30.0)));
        assert_eq!(both("as the drawing says"), (None, None));
    }
}
