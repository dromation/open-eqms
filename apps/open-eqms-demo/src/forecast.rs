//! Predictions as plain arithmetic on recorded values: the straight line through them, the
//! 95 % range the next values are expected in, whether there is a trend at all, when it would
//! reach a limit, and how the same reading did on values it had not seen. No model of the
//! process, no randomness, no clock; and a prediction never confirms a cause or decides
//! anything.

use crate::spc_model::Limits;

/// Fewer values than this say too little to predict from.
pub const LEAST_VALUES: usize = 8;

/// How many values are held out to see how the reading would have done.
const HELD_OUT: usize = 3;

/// How far ahead a limit is looked for.
const HORIZON: usize = 100;

/// What is expected at one place ahead, with the range it is expected in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Expected {
    pub value: f64,
    pub low: f64,
    pub high: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Outlook {
    /// The next places, the nearest first.
    pub ahead: Vec<Expected>,
    /// How much the values change from one to the next (0 without a trend).
    pub slope: f64,
    /// Whether the slope is more than the scatter of the values explains.
    pub trending: bool,
}

/// Student's t, 95 % two sided, by degrees of freedom.
fn t95(freedom: usize) -> f64 {
    const TABLE: [f64; 30] = [
        12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160,
        2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056,
        2.052, 2.048, 2.045, 2.042,
    ];
    TABLE
        .get(freedom.saturating_sub(1))
        .copied()
        .unwrap_or(1.96)
}

/// The outlook of the next `places` values; `None` with fewer than `LEAST_VALUES`.
pub fn outlook(values: &[f64], places: usize) -> Option<Outlook> {
    let n = values.len();
    if n < LEAST_VALUES {
        return None;
    }
    let count = n as f64;
    let mean_x = (count - 1.0) / 2.0;
    let mean_y = values.iter().sum::<f64>() / count;
    let spread_x = (0..n).map(|i| (i as f64 - mean_x).powi(2)).sum::<f64>();
    let slope = values
        .iter()
        .enumerate()
        .map(|(i, y)| (i as f64 - mean_x) * (y - mean_y))
        .sum::<f64>()
        / spread_x;
    let off_line = values
        .iter()
        .enumerate()
        .map(|(i, y)| (y - (mean_y + slope * (i as f64 - mean_x))).powi(2))
        .sum::<f64>();
    let scatter = (off_line / (count - 2.0)).sqrt();
    let trending = slope.abs() > t95(n - 2) * scatter / spread_x.sqrt() + 1e-12;
    // Without a trend the best that can be said is that the values keep varying as they did.
    let about_mean =
        (values.iter().map(|y| (y - mean_y).powi(2)).sum::<f64>() / (count - 1.0)).sqrt();
    let ahead = (0..places)
        .map(|step| {
            let x = (n + step) as f64;
            let (value, half) = if trending {
                let far = (x - mean_x).powi(2) / spread_x;
                (
                    mean_y + slope * (x - mean_x),
                    t95(n - 2) * scatter * (1.0 + 1.0 / count + far).sqrt(),
                )
            } else {
                (mean_y, t95(n - 1) * about_mean * (1.0 + 1.0 / count).sqrt())
            };
            Expected {
                value,
                low: value - half,
                high: value + half,
            }
        })
        .collect();
    Some(Outlook {
        ahead,
        slope: if trending { slope } else { 0.0 },
        trending,
    })
}

/// In how many more values the line of a trend passes a limit (`true`: the upper one).
pub fn reaches_limit(values: &[f64], limits: Limits) -> Option<(usize, bool)> {
    let found = outlook(values, HORIZON)?;
    if !found.trending {
        return None;
    }
    found.ahead.iter().enumerate().find_map(|(step, expected)| {
        if limits.upper.is_some_and(|upper| expected.value > upper) {
            Some((step + 1, true))
        } else if limits.lower.is_some_and(|lower| expected.value < lower) {
            Some((step + 1, false))
        } else {
            None
        }
    })
}

/// The latest values predicted from the ones before them: how many fell inside the range, of
/// how many. `None` when too few values would be left to predict from.
pub fn checked(values: &[f64]) -> Option<(usize, usize)> {
    let before = values.len().checked_sub(HELD_OUT)?;
    let found = outlook(&values[..before], HELD_OUT)?;
    let inside = found
        .ahead
        .iter()
        .zip(&values[before..])
        .filter(|(expected, value)| {
            **value >= expected.low - 1e-9 && **value <= expected.high + 1e-9
        })
        .count();
    Some((inside, HELD_OUT))
}

/// Counted events (claims in a month) ahead: the running total, if they keep coming at the
/// rate of the latest `months`, with the range of a count that varies by chance.
pub fn accumulating(counts: &[usize], places: usize) -> Option<Vec<Expected>> {
    const LEAST_MONTHS: usize = 6;
    const RATE_OVER: usize = 12;
    if counts.len() < LEAST_MONTHS {
        return None;
    }
    let latest = &counts[counts.len().saturating_sub(RATE_OVER)..];
    let rate = latest.iter().sum::<usize>() as f64 / latest.len() as f64;
    let total = counts.iter().sum::<usize>() as f64;
    Some(
        (1..=places)
            .map(|step| {
                let more = rate * step as f64;
                let half = 1.96 * more.sqrt();
                Expected {
                    value: total + more,
                    low: total + (more - half).max(0.0),
                    high: total + more + half,
                }
            })
            .collect(),
    )
}

/// When something that has happened on these days is to be expected again: after the average
/// time between, at the earliest after the shortest seen and at the latest after the longest.
/// All are day numbers; `None` with fewer than three different days.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recurrence {
    pub times: usize,
    pub every: f64,
    pub last: i64,
    pub expected: i64,
    pub earliest: i64,
    pub latest: i64,
}

pub fn recurrence(days: &[i64]) -> Option<Recurrence> {
    const LEAST_DAYS: usize = 3;
    let mut days = days.to_vec();
    days.sort_unstable();
    days.dedup();
    if days.len() < LEAST_DAYS {
        return None;
    }
    let (first, last) = (days[0], days[days.len() - 1]);
    let every = (last - first) as f64 / (days.len() - 1) as f64;
    let between = days.windows(2).map(|pair| pair[1] - pair[0]);
    Some(Recurrence {
        times: days.len(),
        every,
        last,
        expected: last + every.round() as i64,
        earliest: last + between.clone().min()?,
        latest: last + between.max()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_steady_rise_is_followed_to_its_limit() {
        let values = (0..12).map(|i| 20.0 + i as f64 * 0.5).collect::<Vec<_>>();
        let found = outlook(&values, 3).unwrap();
        assert!(found.trending);
        assert!((found.slope - 0.5).abs() < 1e-9);
        assert!((found.ahead[0].value - 26.0).abs() < 1e-9);
        let limits = Limits {
            lower: Some(0.0),
            upper: Some(30.0),
        };
        // 26.0, 26.5 ... 30.0 is still inside; the tenth is beyond.
        assert_eq!(reaches_limit(&values, limits), Some((10, true)));
        assert_eq!(checked(&values), Some((3, 3)));
    }

    #[test]
    fn scatter_without_a_direction_is_not_called_a_trend() {
        let values = [10.0, 10.4, 9.7, 10.2, 9.8, 10.3, 9.9, 10.1, 9.6, 10.2];
        let found = outlook(&values, 2).unwrap();
        assert!(!found.trending);
        assert_eq!(found.slope, 0.0);
        assert!(found.ahead[0].low < 9.7 && found.ahead[0].high > 10.3);
        let limits = Limits {
            lower: Some(0.0),
            upper: Some(11.0),
        };
        assert_eq!(reaches_limit(&values, limits), None);
    }

    #[test]
    fn what_keeps_happening_is_expected_after_the_usual_time() {
        // Two stops on one day count once.
        let found = recurrence(&[30, 10, 18, 18]).unwrap();
        assert_eq!((found.times, found.last, found.expected), (3, 30, 40));
        assert_eq!((found.earliest, found.latest), (38, 42));
        assert!(recurrence(&[10, 20, 20]).is_none());
    }

    #[test]
    fn too_few_values_predict_nothing() {
        assert!(outlook(&[1.0; LEAST_VALUES - 1], 1).is_none());
        assert!(checked(&[1.0; LEAST_VALUES + 2]).is_none());
        assert!(accumulating(&[1, 1, 1, 1, 1], 3).is_none());
        let found = accumulating(&[2, 1, 0, 3, 2, 4], 2).unwrap();
        assert!((found[1].value - 16.0).abs() < 1e-9);
        assert!(found[1].low >= 12.0 && found[1].high > 16.0);
    }
}
