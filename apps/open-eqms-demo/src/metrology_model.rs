//! Two calculations of PRS-000 Section 44.4, from their formulas only: the uncertainty of a
//! measurement as the GUM (ISO/IEC Guide 98) combines it, and what a single sampling plan lets
//! through. No table of a standard is used.

/// How the value of one component of an uncertainty budget is stated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stated {
    /// Already a standard uncertainty.
    Standard,
    /// An expanded uncertainty of a certificate, with its coverage factor.
    Certificate(f64),
    /// Half the width of limits, equally likely anywhere inside.
    Rectangular,
    /// Half the width of limits, the middle more likely.
    Triangular,
    /// Half the width of limits, the ends more likely.
    UShaped,
    /// The step of a display or a scale: the whole step.
    Resolution,
    /// The standard deviation of repeated readings, and how many are averaged in a result.
    Repeatability(f64),
}

/// The standard uncertainty of a component stated as `value`.
pub fn standard_uncertainty(value: f64, stated: Stated) -> f64 {
    value
        / match stated {
            Stated::Standard => 1.0,
            Stated::Certificate(k) => k,
            Stated::Rectangular => 3f64.sqrt(),
            Stated::Triangular => 6f64.sqrt(),
            Stated::UShaped => 2f64.sqrt(),
            Stated::Resolution => 12f64.sqrt(),
            Stated::Repeatability(readings) => readings.sqrt(),
        }
}

/// The combined standard uncertainty of independent contributions: the root of the sum of
/// their squares.
pub fn combined(contributions: &[f64]) -> f64 {
    contributions.iter().map(|u| u * u).sum::<f64>().sqrt()
}

/// The most pieces a plan is counted for, and the largest lot.
pub const MOST_SAMPLE: u64 = 100_000;
pub const MOST_LOT: u64 = 10_000_000;

/// The chance that a single sampling plan accepts: `sample` pieces are taken and the lot is
/// accepted with at most `accept` defective ones, when the share `p` is defective. With a lot
/// size the pieces are taken from that lot without putting them back (hypergeometric, the
/// defectives of the lot rounded to whole pieces); without, from a running process (binomial).
pub fn acceptance(lot: Option<u64>, sample: u64, accept: u64, p: f64) -> f64 {
    let p = p.clamp(0.0, 1.0);
    if accept >= sample {
        return 1.0;
    }
    // The chances of 0, 1, 2 ... defectives in the sample, each from the one before it, kept as
    // logarithms so that large samples do not vanish.
    let (first, mut log, step): (u64, f64, Box<dyn Fn(u64) -> f64>) = match lot {
        Some(lot) => {
            let lot = lot.max(sample);
            let bad = ((p * lot as f64).round() as u64).min(lot);
            let good = lot - bad;
            // A sample larger than the good pieces holds at least the rest defective.
            let first = sample.saturating_sub(good);
            if first > accept {
                return 0.0;
            }
            let log = if first == 0 {
                (0..sample)
                    .map(|i| ((good - i) as f64 / (lot - i) as f64).ln())
                    .sum()
            } else {
                // All the good pieces are in the sample: the chance that the pieces left out
                // are all defective ones.
                (0..lot - sample)
                    .map(|i| ((bad - i) as f64 / (lot - i) as f64).ln())
                    .sum()
            };
            let step = move |d: u64| {
                if d >= bad {
                    return f64::NEG_INFINITY;
                }
                ((bad - d) as f64 * (sample - d) as f64
                    / ((d + 1) as f64 * (good + d + 1 - sample) as f64))
                    .ln()
            };
            (first, log, Box::new(step))
        }
        None => {
            if p <= 0.0 {
                return 1.0;
            }
            if p >= 1.0 {
                return 0.0;
            }
            let odds = (p / (1.0 - p)).ln();
            let step = move |d: u64| ((sample - d) as f64 / (d + 1) as f64).ln() + odds;
            (0, sample as f64 * (1.0 - p).ln(), Box::new(step))
        }
    };
    let mut total = 0.0;
    for d in first..=accept {
        total += log.exp();
        log += step(d);
    }
    total.min(1.0)
}

/// The worst average share of defective pieces that leaves the inspection when rejected lots
/// are sorted and their defectives replaced (AOQL), as a share.
pub fn outgoing_limit(lot: Option<u64>, sample: u64, accept: u64) -> f64 {
    let left = lot.map_or(1.0, |lot| {
        lot.saturating_sub(sample) as f64 / lot.max(1) as f64
    });
    (1..=1000)
        .map(|step| {
            let p = f64::from(step) / 2000.0;
            p * acceptance(lot, sample, accept, p) * left
        })
        .fold(0.0, f64::max)
}

/// The smallest plan that accepts a share `good` at least 95 times in 100 and a share `poor`
/// at most 10 times in 100, counted as from a running process.
pub fn smallest_plan(good: f64, poor: f64) -> Option<(u64, u64)> {
    if !(0.0..1.0).contains(&good) || poor <= good || poor >= 1.0 {
        return None;
    }
    for accept in 0..=50 {
        // The chance of acceptance falls as the sample grows.
        let (mut low, mut high) = (accept + 1, MOST_SAMPLE);
        if acceptance(None, high, accept, poor) > 0.10 {
            return None;
        }
        while low < high {
            let middle = (low + high) / 2;
            if acceptance(None, middle, accept, poor) <= 0.10 {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        if acceptance(None, low, accept, good) >= 0.95 {
            return Some((low, accept));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 5e-5, "{a} is not {b}");
    }

    #[test]
    fn components_become_standard_uncertainties_and_add_by_squares() {
        near(standard_uncertainty(0.004, Stated::Certificate(2.0)), 0.002);
        near(standard_uncertainty(0.01, Stated::Resolution), 0.002_887);
        near(standard_uncertainty(0.003, Stated::Rectangular), 0.001_732);
        near(
            standard_uncertainty(0.006, Stated::Repeatability(4.0)),
            0.003,
        );
        near(combined(&[3.0, 4.0]), 5.0);
    }

    #[test]
    fn plans_accept_with_the_chances_of_the_formulas() {
        // Binomial, 50 pieces, accept at most 1: 0.99^50 + 50 * 0.01 * 0.99^49.
        near(acceptance(None, 50, 1, 0.01), 0.910_565);
        near(acceptance(None, 50, 0, 0.02), 0.364_170);
        // Lot of 10 with 2 defective, 3 taken, none may be: C(8,3) / C(10,3) = 56 / 120.
        near(acceptance(Some(10), 3, 0, 0.2), 56.0 / 120.0);
        near(acceptance(Some(10), 3, 1, 0.2), (56.0 + 56.0) / 120.0);
        // The whole lot taken: accepted only when the defectives are few enough.
        near(acceptance(Some(10), 10, 1, 0.2), 0.0);
        near(acceptance(Some(10), 10, 2, 0.2), 1.0);
        // Fewer good pieces than the sample: 8 of 10 defective, 5 taken, at most 3.
        near(acceptance(Some(10), 5, 3, 0.8), (1.0 * 56.0) / 252.0);
        near(acceptance(None, 100_000, 0, 0.5), 0.0);
        near(acceptance(Some(1000), 50, 1, 0.0), 1.0);
    }

    #[test]
    fn the_smallest_plan_meets_both_points_and_nothing_smaller_does() {
        let (sample, accept) = smallest_plan(0.01, 0.05).expect("a plan");
        assert!(acceptance(None, sample, accept, 0.05) <= 0.10);
        assert!(acceptance(None, sample, accept, 0.01) >= 0.95);
        assert!(acceptance(None, sample - 1, accept, 0.05) > 0.10);
        assert_eq!(smallest_plan(0.05, 0.01), None);
        let limit = outgoing_limit(None, 50, 1);
        assert!((0.016..0.018).contains(&limit), "{limit}");
    }
}
