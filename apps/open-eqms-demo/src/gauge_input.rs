//! What a measuring instrument types. A calliper or a micrometer on a USB input tool (such as
//! Mitutoyo Digimatic with USB-ITN, and the tools like it) is a keyboard to the computer: it
//! types the reading and presses Enter (PRS-000 Section 44.1). So the application needs no
//! driver for it, only a field that takes the reading as it comes: with a sign, leading
//! zeros, a decimal comma or the unit after it.

/// Units an instrument may type after the number, with what they are.
const UNITS: [(&str, &str); 6] = [
    ("mm", "mm"),
    ("in", "in"),
    ("inch", "in"),
    ("\"", "in"),
    ("um", "um"),
    ("\u{b5}m", "um"),
];

fn unit_of(text: &str) -> Option<&'static str> {
    let text = text.trim().to_lowercase();
    UNITS
        .iter()
        .find(|(typed, _)| *typed == text)
        .map(|(_, unit)| *unit)
}

/// The number of a typed reading: the point for a comma, no plus sign, no leading zeros, the
/// decimals as they came (they say how finely the instrument reads). A unit after the number
/// must be the unit of the characteristic, when it has one: a gauge set to inches must not
/// write inches into a characteristic in millimetres.
pub fn gauge_reading(typed: &str, unit: &str) -> Result<String, String> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Err("no reading".to_owned());
    }
    let end = typed
        .find(|c: char| !(c.is_ascii_digit() || " +-.,".contains(c)))
        .unwrap_or(typed.len());
    let (number, after) = typed.split_at(end);
    let after = after.trim();
    if !after.is_empty() {
        let Some(sent) = unit_of(after) else {
            return Err(format!("{typed} is not a reading"));
        };
        let wanted = unit.trim();
        if !wanted.is_empty() && unit_of(wanted) != Some(sent) {
            return Err(format!(
                "the gauge sends {after}, the characteristic is in {wanted}: set the gauge to {wanted}"
            ));
        }
    }
    let number = number.replace(' ', "").replace(',', ".");
    let (sign, digits) = match number.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", number.strip_prefix('+').unwrap_or(&number)),
    };
    let mut parts = digits.split('.');
    let whole = parts.next().unwrap_or_default();
    let decimals = parts.next();
    let digit_only = |text: &str| text.chars().all(|c| c.is_ascii_digit());
    if parts.next().is_some()
        || !digit_only(whole)
        || !decimals.is_none_or(digit_only)
        || whole.is_empty() && decimals.is_none_or(str::is_empty)
    {
        return Err(format!("{typed} is not a reading"));
    }
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    let reading = match decimals.filter(|decimals| !decimals.is_empty()) {
        Some(decimals) => format!("{whole}.{decimals}"),
        None => whole.to_owned(),
    };
    // No "-0.00": nothing is nothing.
    let zero = reading.chars().all(|c| c == '0' || c == '.');
    Ok(if zero {
        reading
    } else {
        format!("{sign}{reading}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_is_taken_as_the_instrument_types_it() {
        let read = |typed: &str| gauge_reading(typed, "mm");
        assert_eq!(read("+012.340").unwrap(), "12.340");
        assert_eq!(read(" 12,34 mm ").unwrap(), "12.34");
        assert_eq!(read("-000.05").unwrap(), "-0.05");
        assert_eq!(read("- 1.5mm").unwrap(), "-1.5");
        assert_eq!(read("-0.00").unwrap(), "0.00");
        assert_eq!(read("7").unwrap(), "7");
        assert_eq!(read(".5").unwrap(), "0.5");
        assert_eq!(read("5.").unwrap(), "5");
        for nothing in ["", "   ", "abc", "1.2.3", "1-2", ".", "+", "12 cm", "1e5"] {
            assert!(read(nothing).is_err(), "{nothing}");
        }
    }

    #[test]
    fn a_unit_that_is_not_the_characteristics_is_refused() {
        let refusal = gauge_reading("0.4921 in", "mm").unwrap_err();
        assert!(refusal.contains("set the gauge to mm"), "{refusal}");
        assert_eq!(gauge_reading("0.4921\"", "in").unwrap(), "0.4921");
        assert!(gauge_reading("12.3 mm", "HRC").is_err());
        // Without a unit on the characteristic there is nothing to disagree with.
        assert_eq!(gauge_reading("12.3 mm", "").unwrap(), "12.3");
        // Without a unit typed there is nothing to check.
        assert_eq!(gauge_reading("12.3", "HRC").unwrap(), "12.3");
    }
}
