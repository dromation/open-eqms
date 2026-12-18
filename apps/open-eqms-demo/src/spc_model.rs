//! Statistical process control, as plain arithmetic: control limits of an individuals (I-MR)
//! chart and of an X-bar and R chart, the signals a chart gives, and process capability
//! (Cp, Cpk, Pp, Ppk) against the limits a requirement states.
//!
//! The formulas and the constants are the textbook ones (Shewhart; AIAG SPC manual). There
//! is no randomness and no clock: the same values give the same figures.
//!
//! Demo-level, like the history library the values come from. The Baseline puts statistics
//! in a Statistics Engine of the Runtime, and that engine has no SPEC yet (work log); this
//! module is what a Content Package would supply until then, and it moves when that SPEC
//! exists.

/// What a requirement allows: either side can be open.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limits {
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

/// The limits in the text of a requirement: `<= 30 s`, `>= 55 HRC`, `max 3`, `min 5`,
/// `20-30 C`, `20..30`, `10 +/- 0.5`, `10 +0.2 -0.1`. A decimal comma is a decimal point.
/// Anything else has no limits.
pub fn parse_requirement(text: &str) -> Limits {
    let text = with_points(text.trim());
    let text = text.as_str();
    for sign in ["+/-", "\u{b1}"] {
        if let Some((nominal, tolerance)) = text.split_once(sign) {
            if let (Some((nominal, _)), Some((tolerance, _))) =
                (number_prefix(nominal), number_prefix(tolerance))
            {
                return Limits {
                    lower: Some(nominal - tolerance.abs()),
                    upper: Some(nominal + tolerance.abs()),
                };
            }
        }
    }
    for prefix in ["<=", "≤", "<"] {
        if let Some(rest) = text.strip_prefix(prefix) {
            return Limits {
                lower: None,
                upper: number_prefix(rest).map(|(number, _)| number),
            };
        }
    }
    for prefix in [">=", "\u{2265}", ">"] {
        if let Some(rest) = text.strip_prefix(prefix) {
            return Limits {
                lower: number_prefix(rest).map(|(number, _)| number),
                upper: None,
            };
        }
    }
    let lower_case = text.to_lowercase();
    for (word, upper) in [("max", true), ("maks", true), ("min", false)] {
        let Some(rest) = lower_case.strip_prefix(word) else {
            continue;
        };
        let number = number_prefix(rest.trim_start_matches(['.', ':', ' '])).map(|(n, _)| n);
        if number.is_some() {
            return if upper {
                Limits {
                    lower: None,
                    upper: number,
                }
            } else {
                Limits {
                    lower: number,
                    upper: None,
                }
            };
        }
    }
    if let Some((first, rest)) = number_prefix(text) {
        if let Some(limits) = deviations(first, rest) {
            return limits;
        }
        let rest = rest.trim_start();
        let after = rest
            .strip_prefix("..")
            .or_else(|| rest.strip_prefix("to "))
            .or_else(|| rest.strip_prefix('-'));
        if let Some((second, _)) = after.and_then(number_prefix) {
            if second >= first {
                return Limits {
                    lower: Some(first),
                    upper: Some(second),
                };
            }
        }
    }
    Limits::default()
}

/// The text with a decimal comma (a comma between two digits) written as a point.
fn with_points(text: &str) -> String {
    let characters = text.chars().collect::<Vec<_>>();
    let digit = |at: usize| characters.get(at).is_some_and(char::is_ascii_digit);
    characters
        .iter()
        .enumerate()
        .map(|(at, &c)| match c {
            ',' if at > 0 && digit(at - 1) && digit(at + 1) => '.',
            '\u{2212}' => '-',
            c => c,
        })
        .collect()
}

/// `+0.2 -0.1` (also with `/`, in either order, after a unit) around a nominal value.
fn deviations(nominal: f64, rest: &str) -> Option<Limits> {
    let rest = rest
        .trim_start()
        .trim_start_matches(char::is_alphabetic)
        .trim_start();
    // A deviation is written with its sign, except a plain 0.
    let one = |text: &str| -> Option<(f64, String)> {
        let text = text.trim_start();
        let (value, after) = number_prefix(text)?;
        (text.starts_with(['+', '-']) || value == 0.0).then(|| (value, after.to_owned()))
    };
    let (first, after) = one(rest)?;
    let (second, _) = one(after.trim_start().trim_start_matches('/'))?;
    let (low, high) = (first.min(second), first.max(second));
    (low <= 0.0 && high >= 0.0).then_some(Limits {
        lower: Some(nominal + low),
        upper: Some(nominal + high),
    })
}

/// A number at the start of the text, and what follows it.
pub fn number_prefix(text: &str) -> Option<(f64, &str)> {
    let text = text.trim_start();
    let mut end = 0;
    for (index, character) in text.char_indices() {
        let allowed = character.is_ascii_digit()
            || character == '.' && !text[index..].starts_with("..")
            || (character == '-' || character == '+') && index == 0;
        if !allowed {
            break;
        }
        end = index + character.len_utf8();
    }
    text[..end]
        .parse::<f64>()
        .ok()
        .map(|number| (number, &text[end..]))
}

pub fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// The sample standard deviation (n - 1); 0 for fewer than two values.
pub fn std_dev(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    let centre = mean(values);
    (values
        .iter()
        .map(|value| (value - centre).powi(2))
        .sum::<f64>()
        / (values.len() - 1) as f64)
        .sqrt()
}

/// Which chart a set of values is drawn on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChartKind {
    /// Individual values and their moving range.
    Individuals,
    /// Means and ranges of subgroups of this size (2 to 10).
    XbarR(usize),
}

/// The least a capability index is usually taken to rest on (AIAG SPC manual): this many
/// subgroups, or this many single values. Below it the index is preliminary.
pub const LEAST_SUBGROUPS: usize = 25;
pub const LEAST_VALUES: usize = 100;

/// Why a capability index from this chart is only preliminary, when it is.
pub fn preliminary(chart: &ControlChart) -> Option<String> {
    let (have, least, what) = match chart.kind {
        ChartKind::Individuals => (chart.points.len(), LEAST_VALUES, "values"),
        ChartKind::XbarR(_) => (chart.points.len(), LEAST_SUBGROUPS, "subgroups"),
    };
    (have < least).then(|| format!("{have} {what} of the usual {least}"))
}

/// A control chart: the plotted points of the main chart and of the spread chart, with
/// their limits.
#[derive(Clone, Debug, PartialEq)]
pub struct ControlChart {
    pub kind: ChartKind,
    pub points: Vec<f64>,
    pub centre: f64,
    pub upper: f64,
    pub lower: f64,
    pub spread: Vec<f64>,
    pub spread_centre: f64,
    pub spread_upper: f64,
    pub spread_lower: f64,
    /// The standard deviation within the subgroups, from the average spread.
    pub sigma_within: f64,
}

// Constants for subgroup sizes 2 to 10, indexed by size - 2.
const A2: [f64; 9] = [
    1.880, 1.023, 0.729, 0.577, 0.483, 0.419, 0.373, 0.337, 0.308,
];
const D3: [f64; 9] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.076, 0.136, 0.184, 0.223];
const D4: [f64; 9] = [
    3.267, 2.574, 2.282, 2.114, 2.004, 1.924, 1.864, 1.816, 1.777,
];
const D2: [f64; 9] = [
    1.128, 1.693, 2.059, 2.326, 2.534, 2.704, 2.847, 2.970, 3.078,
];

/// The chart of the values, in the order they were recorded; `None` when there are too few
/// (two for an individuals chart, two whole subgroups for an X-bar and R chart).
pub fn control_chart(values: &[f64], kind: ChartKind) -> Option<ControlChart> {
    match kind {
        ChartKind::Individuals => {
            if values.len() < 2 {
                return None;
            }
            let ranges = values
                .windows(2)
                .map(|pair| (pair[1] - pair[0]).abs())
                .collect::<Vec<_>>();
            let spread_centre = mean(&ranges);
            let centre = mean(values);
            Some(ControlChart {
                kind,
                points: values.to_vec(),
                centre,
                upper: centre + 2.66 * spread_centre,
                lower: centre - 2.66 * spread_centre,
                spread: ranges,
                spread_centre,
                spread_upper: 3.267 * spread_centre,
                spread_lower: 0.0,
                sigma_within: spread_centre / D2[0],
            })
        }
        ChartKind::XbarR(size) => {
            if !(2..=10).contains(&size) || values.len() < 2 * size {
                return None;
            }
            let groups = values.chunks_exact(size).collect::<Vec<_>>();
            let means = groups.iter().map(|group| mean(group)).collect::<Vec<_>>();
            let ranges = groups
                .iter()
                .map(|group| {
                    group.iter().copied().fold(f64::MIN, f64::max)
                        - group.iter().copied().fold(f64::MAX, f64::min)
                })
                .collect::<Vec<_>>();
            let centre = mean(&means);
            let spread_centre = mean(&ranges);
            let index = size - 2;
            Some(ControlChart {
                kind,
                points: means,
                centre,
                upper: centre + A2[index] * spread_centre,
                lower: centre - A2[index] * spread_centre,
                spread: ranges,
                spread_centre,
                spread_upper: D4[index] * spread_centre,
                spread_lower: D3[index] * spread_centre,
                sigma_within: spread_centre / D2[index],
            })
        }
    }
}

/// Why a point is a signal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rule {
    BeyondLimit,
    RunOnOneSide,
    Trend,
}

impl Rule {
    pub fn text(self) -> &'static str {
        match self {
            Rule::BeyondLimit => "beyond a control limit",
            Rule::RunOnOneSide => "8 in a row on one side of the centre line",
            Rule::Trend => "6 in a row going up or down",
        }
    }
}

/// A point that breaks a rule (index from 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Signal {
    pub index: usize,
    pub rule: Rule,
}

/// The points that break a rule, in order of the points; one point shows its first rule.
pub fn signals(points: &[f64], centre: f64, upper: f64, lower: f64) -> Vec<Signal> {
    let mut found = Vec::<Signal>::new();
    let mut flag = |index: usize, rule: Rule| {
        if !found.iter().any(|signal| signal.index == index) {
            found.push(Signal { index, rule });
        }
    };
    for (index, point) in points.iter().enumerate() {
        if *point > upper || *point < lower {
            flag(index, Rule::BeyondLimit);
        }
    }
    // Eight in a row on one side: every point of the run is flagged.
    let mut run = 0usize;
    let mut side = 0i8;
    for (index, point) in points.iter().enumerate() {
        let now = match point.partial_cmp(&centre) {
            Some(std::cmp::Ordering::Greater) => 1,
            Some(std::cmp::Ordering::Less) => -1,
            _ => 0,
        };
        if now != 0 && now == side {
            run += 1;
        } else {
            run = usize::from(now != 0);
            side = now;
        }
        if run >= 8 {
            for back in 0..run {
                flag(index - back, Rule::RunOnOneSide);
            }
        }
    }
    // Six in a row, each higher than the one before (or each lower).
    let mut steps = 0usize;
    let mut direction = 0i8;
    for index in 1..points.len() {
        let now = match points[index].partial_cmp(&points[index - 1]) {
            Some(std::cmp::Ordering::Greater) => 1,
            Some(std::cmp::Ordering::Less) => -1,
            _ => 0,
        };
        if now != 0 && now == direction {
            steps += 1;
        } else {
            steps = usize::from(now != 0);
            direction = now;
        }
        if steps >= 5 {
            for back in 0..=steps {
                flag(index - back, Rule::Trend);
            }
        }
    }
    found.sort_by_key(|signal| signal.index);
    found
}

/// How capable the process is against the limits of a requirement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capability {
    pub mean: f64,
    pub sigma_within: f64,
    pub sigma_overall: f64,
    /// Needs both limits.
    pub cp: Option<f64>,
    pub cpk: Option<f64>,
    pub pp: Option<f64>,
    pub ppk: Option<f64>,
}

/// Capability of the values. Cp and Cpk use the standard deviation within subgroups, Pp and
/// Ppk the overall one. `None` for fewer than two values.
pub fn capability(values: &[f64], sigma_within: f64, limits: Limits) -> Option<Capability> {
    if values.len() < 2 {
        return None;
    }
    let centre = mean(values);
    let sigma_overall = std_dev(values);
    let index = |sigma: f64| -> (Option<f64>, Option<f64>) {
        if sigma <= 0.0 {
            return (None, None);
        }
        let spread = match (limits.lower, limits.upper) {
            (Some(lower), Some(upper)) => Some((upper - lower) / (6.0 * sigma)),
            _ => None,
        };
        let side = [
            limits.upper.map(|upper| (upper - centre) / (3.0 * sigma)),
            limits.lower.map(|lower| (centre - lower) / (3.0 * sigma)),
        ]
        .into_iter()
        .flatten()
        .fold(None, |least: Option<f64>, value| {
            Some(least.map_or(value, |least| least.min(value)))
        });
        (spread, side)
    };
    let (cp, cpk) = index(sigma_within);
    let (pp, ppk) = index(sigma_overall);
    Some(Capability {
        mean: centre,
        sigma_within,
        sigma_overall,
        cp,
        cpk,
        pp,
        ppk,
    })
}

/// How many values a window of the running Ppk holds.
pub const PPK_WINDOW: usize = 10;

/// The Ppk that is capable, below which the trend is a warning.
pub const CAPABLE_PPK: f64 = 1.33;

/// The most windows the trend is read from.
const TREND_WINDOWS: usize = 20;

/// Where the Ppk is going: the Ppk of each window of `PPK_WINDOW` values, sliding by one value
/// (the running Ppk), and the straight line through the latest of them.
#[derive(Clone, Debug, PartialEq)]
pub struct PpkTrend {
    /// The Ppk of each window, the oldest first.
    pub windows: Vec<f64>,
    pub latest: f64,
    /// The change of the Ppk for each new value.
    pub slope: f64,
    /// How many more values until the Ppk is below `CAPABLE_PPK` at this pace; `None` when it
    /// is not falling, or is below already.
    pub values_until_below: Option<usize>,
}

impl PpkTrend {
    /// The change of the line over the windows it was read from.
    pub fn change(&self) -> f64 {
        self.slope * (self.windows.len().min(TREND_WINDOWS).saturating_sub(1)) as f64
    }

    pub fn falling(&self) -> bool {
        self.change() < -0.1
    }

    /// Falling, and heading below `CAPABLE_PPK` within `PPK_WINDOW` x 5 values (or below already
    /// while falling).
    pub fn at_risk(&self) -> bool {
        self.falling()
            && self
                .values_until_below
                .is_none_or(|values| values <= PPK_WINDOW * 5)
    }
}

/// The running Ppk of the values against the limits and where it is going. `None` without a
/// limit, with fewer than `PPK_WINDOW` + 4 values (five windows), or when a window has no spread.
pub fn ppk_trend(values: &[f64], limits: Limits) -> Option<PpkTrend> {
    if limits.lower.is_none() && limits.upper.is_none() || values.len() < PPK_WINDOW + 4 {
        return None;
    }
    let windows = values
        .windows(PPK_WINDOW)
        .map(|window| capability(window, std_dev(window), limits).and_then(|found| found.ppk))
        .collect::<Option<Vec<_>>>()?;
    let latest_windows = &windows[windows.len().saturating_sub(TREND_WINDOWS)..];
    let n = latest_windows.len() as f64;
    let mean_x = (n - 1.0) / 2.0;
    let mean_y = latest_windows.iter().sum::<f64>() / n;
    let slope = latest_windows
        .iter()
        .enumerate()
        .map(|(index, ppk)| (index as f64 - mean_x) * (ppk - mean_y))
        .sum::<f64>()
        / latest_windows
            .iter()
            .enumerate()
            .map(|(index, _)| (index as f64 - mean_x).powi(2))
            .sum::<f64>();
    let latest = *windows.last()?;
    let values_until_below = (slope < 0.0 && latest > CAPABLE_PPK)
        .then(|| ((latest - CAPABLE_PPK) / -slope).ceil() as usize);
    Some(PpkTrend {
        windows,
        latest,
        slope,
        values_until_below,
    })
}

/// How a capability index reads: 1.33 and more is capable, 1.00 to 1.33 marginal, less is
/// not capable (the usual automotive reading).
pub fn reading(index: f64) -> &'static str {
    if index >= 1.33 {
        "capable"
    } else if index >= 1.0 {
        "marginal"
    } else {
        "not capable"
    }
}

/// At most three decimals, without trailing zeros, so the same input always prints the same.
pub fn figure(value: f64) -> String {
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" || text.is_empty() {
        "0".to_owned()
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-9
    }

    #[test]
    fn requirements_in_text_give_limits() {
        let parse = |text: &str| {
            let limits = parse_requirement(text);
            (limits.lower, limits.upper)
        };
        assert_eq!(parse("<= 30 s"), (None, Some(30.0)));
        assert_eq!(parse(">= 55 HRC"), (Some(55.0), None));
        assert_eq!(parse("20-30 C"), (Some(20.0), Some(30.0)));
        assert_eq!(parse("20 .. 30"), (Some(20.0), Some(30.0)));
        assert_eq!(parse("10 +/- 0.5 mm"), (Some(9.5), Some(10.5)));
        assert_eq!(parse("-5..5"), (Some(-5.0), Some(5.0)));
        assert_eq!(parse("clean"), (None, None));
        assert_eq!(parse(""), (None, None));
    }

    #[test]
    fn individuals_chart_limits_follow_the_moving_range() {
        let chart = control_chart(&[10.0, 12.0, 11.0, 13.0, 12.0], ChartKind::Individuals).unwrap();
        // Moving ranges 2, 1, 2, 1: average 1.5.
        assert!(close(chart.centre, 11.6));
        assert!(close(chart.spread_centre, 1.5));
        assert!(close(chart.upper, 11.6 + 2.66 * 1.5));
        assert!(close(chart.lower, 11.6 - 2.66 * 1.5));
        assert!(close(chart.spread_upper, 3.267 * 1.5));
        assert!(close(chart.sigma_within, 1.5 / 1.128));
        assert!(control_chart(&[1.0], ChartKind::Individuals).is_none());
    }

    #[test]
    fn xbar_r_chart_uses_whole_subgroups_only() {
        let values = [
            10.0, 12.0, 11.0, // mean 11, range 2
            13.0, 12.0, 14.0, // mean 13, range 2
            9.0, 10.0, 11.0, // mean 10, range 2
            8.0,  // not a whole group
        ];
        let chart = control_chart(&values, ChartKind::XbarR(3)).unwrap();
        assert_eq!(chart.points, vec![11.0, 13.0, 10.0]);
        assert!(close(chart.centre, 34.0 / 3.0));
        assert!(close(chart.spread_centre, 2.0));
        assert!(close(chart.upper, 34.0 / 3.0 + 1.023 * 2.0));
        assert!(close(chart.spread_upper, 2.574 * 2.0));
        assert!(close(chart.spread_lower, 0.0));
        assert!(close(chart.sigma_within, 2.0 / 1.693));
        assert!(control_chart(&values[..5], ChartKind::XbarR(3)).is_none());
        assert!(control_chart(&values, ChartKind::XbarR(11)).is_none());
    }

    #[test]
    fn signals_are_a_point_beyond_a_limit_a_run_and_a_trend() {
        let flat = [5.0; 6];
        assert!(signals(&flat, 5.0, 6.0, 4.0).is_empty());
        let beyond = signals(&[5.0, 7.0, 5.0, 3.0], 5.0, 6.0, 4.0);
        assert_eq!(
            beyond.iter().map(|s| (s.index, s.rule)).collect::<Vec<_>>(),
            vec![(1, Rule::BeyondLimit), (3, Rule::BeyondLimit)]
        );
        let run = signals(
            &[5.5, 5.4, 5.6, 5.3, 5.2, 5.7, 5.1, 5.5, 4.0],
            5.0,
            9.0,
            1.0,
        );
        assert_eq!(run.len(), 8);
        assert!(run.iter().all(|s| s.rule == Rule::RunOnOneSide));
        let trend = signals(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 5.0], 3.5, 99.0, -99.0);
        assert_eq!(
            trend.iter().map(|s| s.index).collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 4, 5]
        );
        // Five rising points are not yet a trend.
        assert!(signals(&[1.0, 2.0, 3.0, 4.0, 5.0], 3.0, 99.0, -99.0).is_empty());
    }

    #[test]
    fn capability_compares_the_spread_with_the_limits() {
        let values = [9.0, 11.0, 10.0, 10.0, 9.0, 11.0];
        let limits = Limits {
            lower: Some(7.0),
            upper: Some(13.0),
        };
        let found = capability(&values, 1.0, limits).unwrap();
        assert!(close(found.mean, 10.0));
        assert!(close(found.cp.unwrap(), 1.0));
        assert!(close(found.cpk.unwrap(), 1.0));
        // Off centre: Cpk is smaller than Cp.
        let off = capability(&[11.0, 12.0, 11.5, 11.5], 0.5, limits).unwrap();
        assert!(off.cpk.unwrap() < off.cp.unwrap());
        // One limit only: no Cp, a Cpk.
        let one = capability(
            &values,
            1.0,
            Limits {
                lower: None,
                upper: Some(13.0),
            },
        )
        .unwrap();
        assert!(one.cp.is_none() && close(one.cpk.unwrap(), 1.0));
        // No spread, no index.
        assert!(capability(&[1.0, 1.0], 0.0, limits).unwrap().cpk.is_none());
        assert!(capability(&[1.0], 1.0, limits).is_none());
        assert_eq!(reading(1.5), "capable");
        assert_eq!(reading(1.2), "marginal");
        assert_eq!(reading(0.8), "not capable");
        assert_eq!(figure(1.0), "1");
        assert_eq!(figure(1.23456), "1.235");
        assert_eq!(figure(-0.0001), "0");
    }

    #[test]
    fn the_running_ppk_says_where_the_capability_is_going() {
        let limits = parse_requirement("<= 30");
        let alternating = |drift: f64, count: usize| {
            (0..count)
                .map(|i| 25.0 + drift * i as f64 + if i % 2 == 0 { 0.4 } else { -0.4 })
                .collect::<Vec<_>>()
        };
        // A mean that drifts toward the limit lowers the Ppk, and the pace says how soon.
        let drifting = ppk_trend(&alternating(0.05, 40), limits).unwrap();
        assert!(drifting.falling() && drifting.at_risk());
        assert!(drifting.latest < drifting.windows[0]);
        assert!(drifting.latest > CAPABLE_PPK && drifting.values_until_below.is_some());
        // Already below while still falling: at risk, and no pace to give.
        let below = ppk_trend(&alternating(0.1, 40), limits).unwrap();
        assert!(below.at_risk() && below.values_until_below.is_none());
        // A steady process is not a warning.
        let steady = ppk_trend(&alternating(0.0, 40), limits).unwrap();
        assert!(!steady.falling() && !steady.at_risk());
        assert!(steady.values_until_below.is_none());
        // Too few values, or no limit, say nothing.
        assert!(ppk_trend(&alternating(0.1, PPK_WINDOW + 3), limits).is_none());
        assert!(ppk_trend(&alternating(0.1, 40), parse_requirement("clean")).is_none());
    }
}
