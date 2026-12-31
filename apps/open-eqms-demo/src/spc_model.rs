//! Statistical process control, as plain arithmetic: control limits of an individuals (I-MR)
//! chart, of an X-bar and R chart, of an X-bar and S chart and of a c chart of counts, the signals a chart gives, and process capability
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
    /// Means and standard deviations of subgroups of this size (2 to 25); the usual choice
    /// for subgroups larger than about 5.
    XbarS(usize),
    /// The number of defects counted on each unit (values that are whole and not negative).
    Count,
    /// The share of defective units in samples of given sizes (p chart).
    Share,
    /// The number of defective units in samples of one size (np chart).
    Defective,
    /// The defects per unit in samples of given sizes (u chart).
    Rate,
}

impl ChartKind {
    /// Whether the values of the chart are counts, from which no capability is read.
    pub fn counts(self) -> bool {
        matches!(
            self,
            ChartKind::Count | ChartKind::Share | ChartKind::Defective | ChartKind::Rate
        )
    }
}

/// The least a capability index is usually taken to rest on (AIAG SPC manual): this many
/// subgroups, or this many single values. Below it the index is preliminary.
pub const LEAST_SUBGROUPS: usize = 25;
pub const LEAST_VALUES: usize = 100;

/// A c chart reads the normal approximation of counts, which is usual when the mean count is at
/// least this; below it the limits are only rough.
pub const LEAST_MEAN_COUNT: f64 = 5.0;

/// The expected standard deviation of a sample of `n` values of a normal process, as a share of
/// the process standard deviation (the constant c4 of the control chart tables).
pub fn c4(n: usize) -> f64 {
    // c4(2) = sqrt(2 / pi); each next one follows from c4(n) * c4(n + 1) = sqrt((n - 1) / n).
    let mut value = (2.0 / std::f64::consts::PI).sqrt();
    for size in 2..n {
        value = ((size as f64 - 1.0) / size as f64).sqrt() / value;
    }
    value
}

/// Why a capability index from this chart is only preliminary, when it is.
pub fn preliminary(chart: &ControlChart) -> Option<String> {
    let (have, least, what) = match chart.kind {
        ChartKind::Individuals => (chart.points.len(), LEAST_VALUES, "values"),
        ChartKind::XbarR(_) | ChartKind::XbarS(_) => {
            (chart.points.len(), LEAST_SUBGROUPS, "subgroups")
        }
        ChartKind::Count | ChartKind::Share | ChartKind::Defective | ChartKind::Rate => {
            (chart.points.len(), LEAST_SUBGROUPS, "samples")
        }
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
    /// Upper and lower limit of each point, when they differ from point to point (samples of
    /// different sizes); empty when `upper` and `lower` hold for all.
    pub point_limits: Vec<(f64, f64)>,
    /// The mean count of a chart of counts, 0 for a chart of measured values.
    pub mean_count: f64,
}

impl ControlChart {
    /// The upper and lower limit of a point.
    pub fn limits_of(&self, index: usize) -> (f64, f64) {
        self.point_limits
            .get(index)
            .copied()
            .unwrap_or((self.upper, self.lower))
    }
}

/// A chart of counts that were taken in samples of the sizes given (p, np or u chart).
pub fn attribute_chart(
    counts: &[f64],
    sizes: &[u32],
    kind: ChartKind,
) -> Result<ControlChart, String> {
    if counts.len() < 2 || counts.len() != sizes.len() {
        return Err("at least two counts with their sample sizes are needed".to_owned());
    }
    if counts.iter().any(|c| *c < 0.0 || c.fract() != 0.0) {
        return Err("the counts must be whole and not negative".to_owned());
    }
    let share = matches!(kind, ChartKind::Share | ChartKind::Defective);
    if share
        && counts
            .iter()
            .zip(sizes)
            .any(|(count, size)| *count > f64::from(*size))
    {
        return Err("a count of defective units cannot be above its sample size".to_owned());
    }
    if kind == ChartKind::Defective && sizes.iter().any(|size| *size != sizes[0]) {
        return Err(
            "the np chart needs samples of one size; use the p chart for differing sizes"
                .to_owned(),
        );
    }
    let total: f64 = counts.iter().sum();
    let units: f64 = sizes.iter().map(|size| f64::from(*size)).sum();
    if units <= 0.0 {
        return Err("the sample sizes must be above zero".to_owned());
    }
    let rate = total / units;
    let average_size = units / sizes.len() as f64;
    // The standard deviation of the plotted figure for a sample of `size` units.
    let sigma = |size: f64| match kind {
        ChartKind::Share => (rate * (1.0 - rate) / size).sqrt(),
        ChartKind::Defective => (size * rate * (1.0 - rate)).sqrt(),
        _ => (rate / size).sqrt(),
    };
    let (points, centre): (Vec<f64>, f64) = match kind {
        ChartKind::Defective => (counts.to_vec(), average_size * rate),
        _ => (
            counts
                .iter()
                .zip(sizes)
                .map(|(count, size)| count / f64::from(*size))
                .collect(),
            rate,
        ),
    };
    let ceiling = match kind {
        ChartKind::Share => 1.0,
        ChartKind::Defective => average_size,
        _ => f64::MAX,
    };
    let limits = |size: f64| {
        (
            (centre + 3.0 * sigma(size)).min(ceiling),
            (centre - 3.0 * sigma(size)).max(0.0),
        )
    };
    let differ = sizes.iter().any(|size| *size != sizes[0]);
    let point_limits = if differ {
        sizes.iter().map(|size| limits(f64::from(*size))).collect()
    } else {
        Vec::new()
    };
    let (upper, lower) = limits(average_size);
    let ranges = points
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .collect::<Vec<_>>();
    let spread_centre = mean(&ranges);
    Ok(ControlChart {
        kind,
        points,
        centre,
        upper,
        lower,
        spread: ranges,
        spread_centre,
        spread_upper: 3.267 * spread_centre,
        spread_lower: 0.0,
        sigma_within: 0.0,
        point_limits,
        mean_count: total / counts.len() as f64,
    })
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
                point_limits: Vec::new(),
                mean_count: 0.0,
            })
        }
        ChartKind::XbarS(size) => {
            if !(2..=25).contains(&size) || values.len() < 2 * size {
                return None;
            }
            let groups = values.chunks_exact(size).collect::<Vec<_>>();
            let means = groups.iter().map(|group| mean(group)).collect::<Vec<_>>();
            let spreads = groups
                .iter()
                .map(|group| std_dev(group))
                .collect::<Vec<_>>();
            let centre = mean(&means);
            let spread_centre = mean(&spreads);
            let unbiased = c4(size);
            let three = 3.0 * (1.0 - unbiased * unbiased).max(0.0).sqrt() / unbiased;
            let half = 3.0 / (unbiased * (size as f64).sqrt()) * spread_centre;
            Some(ControlChart {
                kind,
                points: means,
                centre,
                upper: centre + half,
                lower: centre - half,
                spread: spreads,
                spread_centre,
                spread_upper: (1.0 + three) * spread_centre,
                spread_lower: (1.0 - three).max(0.0) * spread_centre,
                sigma_within: spread_centre / unbiased,
                point_limits: Vec::new(),
                mean_count: 0.0,
            })
        }
        ChartKind::Count => {
            let counts = values
                .iter()
                .all(|value| *value >= 0.0 && value.fract() == 0.0);
            if values.len() < 2 || !counts {
                return None;
            }
            let centre = mean(values);
            let sigma = centre.sqrt();
            let ranges = values
                .windows(2)
                .map(|pair| (pair[1] - pair[0]).abs())
                .collect::<Vec<_>>();
            let spread_centre = mean(&ranges);
            Some(ControlChart {
                kind,
                points: values.to_vec(),
                centre,
                upper: centre + 3.0 * sigma,
                lower: (centre - 3.0 * sigma).max(0.0),
                spread: ranges,
                spread_centre,
                spread_upper: 3.267 * spread_centre,
                spread_lower: 0.0,
                sigma_within: sigma,
                point_limits: Vec::new(),
                mean_count: centre,
            })
        }
        // These need the sample sizes: `attribute_chart`.
        ChartKind::Share | ChartKind::Defective | ChartKind::Rate => None,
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
                point_limits: Vec::new(),
                mean_count: 0.0,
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
    signals_each(points, centre, |_| (upper, lower))
}

/// As `signals`, with the upper and lower limit of each point given by `limits`.
pub fn signals_each(
    points: &[f64],
    centre: f64,
    limits: impl Fn(usize) -> (f64, f64),
) -> Vec<Signal> {
    let mut found = Vec::<Signal>::new();
    let mut flag = |index: usize, rule: Rule| {
        if !found.iter().any(|signal| signal.index == index) {
            found.push(Signal { index, rule });
        }
    };
    for (index, point) in points.iter().enumerate() {
        let (upper, lower) = limits(index);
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
    fn c4_and_the_xbar_s_limits_are_those_of_the_tables() {
        for (n, table) in [
            (2, 0.7979),
            (3, 0.8862),
            (5, 0.9400),
            (10, 0.9727),
            (25, 0.9896),
        ] {
            assert!((c4(n) - table).abs() < 0.0001, "c4({n}) = {}", c4(n));
        }
        // Ten values in two subgroups of five, each with standard deviation s = 1.5811.
        let values = [1.0, 2.0, 3.0, 4.0, 5.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let chart = control_chart(&values, ChartKind::XbarS(5)).unwrap();
        assert_eq!(chart.points, vec![3.0, 4.0]);
        assert!((chart.spread_centre - 1.5811).abs() < 0.0001);
        // A3 = 1.427, B3 = 0, B4 = 2.089 for subgroups of 5.
        assert!((chart.upper - chart.centre - 1.427 * chart.spread_centre).abs() < 0.001);
        assert_eq!(chart.spread_lower, 0.0);
        assert!((chart.spread_upper - 2.089 * chart.spread_centre).abs() < 0.001);
        assert!(control_chart(&values, ChartKind::XbarS(6)).is_none());
        // Subgroups of ten have a lower limit of the spread (B3 = 0.284).
        let many: Vec<f64> = (0..20).map(|at| (at % 7) as f64).collect();
        let large = control_chart(&many, ChartKind::XbarS(10)).unwrap();
        assert!((large.spread_lower - 0.284 * large.spread_centre).abs() < 0.001);
    }

    #[test]
    fn attribute_charts_have_the_limits_of_the_binomial_and_poisson_counts() {
        // 20 defective in 4 samples of 100: share 0.05, sigma sqrt(0.05 * 0.95 / 100).
        let p = attribute_chart(&[4.0, 6.0, 5.0, 5.0], &[100; 4], ChartKind::Share).unwrap();
        assert!((p.centre - 0.05).abs() < 1e-12);
        assert!((p.upper - (0.05 + 3.0 * (0.05_f64 * 0.95 / 100.0).sqrt())).abs() < 1e-12);
        assert!(p.lower == 0.0 && p.point_limits.is_empty());
        let np = attribute_chart(&[4.0, 6.0, 5.0, 5.0], &[100; 4], ChartKind::Defective).unwrap();
        assert!((np.centre - 5.0).abs() < 1e-12);
        assert!((np.upper - (5.0 + 3.0 * (5.0_f64 * 0.95).sqrt())).abs() < 1e-12);
        // u chart with samples of different sizes: limits for each point.
        let u = attribute_chart(&[10.0, 40.0], &[10, 40], ChartKind::Rate).unwrap();
        assert_eq!(u.centre, 1.0);
        assert_eq!(u.limits_of(0).0, 1.0 + 3.0 * 0.1_f64.sqrt());
        assert!(u.limits_of(1).0 < u.limits_of(0).0);
        assert!(attribute_chart(&[11.0, 1.0], &[10, 10], ChartKind::Share).is_err());
        assert!(attribute_chart(&[1.0, 1.0], &[10, 20], ChartKind::Defective).is_err());
        assert!(attribute_chart(&[1.0], &[10], ChartKind::Rate).is_err());
    }

    #[test]
    fn a_c_chart_takes_counts_only() {
        let chart = control_chart(&[2.0, 4.0, 6.0, 4.0], ChartKind::Count).unwrap();
        assert_eq!(chart.centre, 4.0);
        assert_eq!(chart.upper, 10.0);
        assert_eq!(chart.lower, 0.0);
        assert!(control_chart(&[2.0, 4.5], ChartKind::Count).is_none());
        assert!(control_chart(&[-1.0, 3.0], ChartKind::Count).is_none());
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
