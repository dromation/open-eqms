//! The figures of the validation of an analytical method (PRS-000 Section 40.3: specificity
//! aside, the figures ICH Q2 asks for) and of cleaning (40.4: the largest carryover allowed).
//! Pure arithmetic over values; like `metrology_model` it stores nothing.

/// A straight line through points by least squares.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub slope: f64,
    pub intercept: f64,
    pub r_squared: f64,
    /// The standard deviation of the points about the line.
    pub residual: f64,
}

impl Line {
    /// The least amount that is seen: 3.3 times the residual spread over the slope.
    pub fn detection_limit(&self) -> Option<f64> {
        (self.slope != 0.0).then(|| 3.3 * self.residual / self.slope.abs())
    }

    /// The least amount that is measured: 10 times the residual spread over the slope.
    pub fn quantitation_limit(&self) -> Option<f64> {
        (self.slope != 0.0).then(|| 10.0 * self.residual / self.slope.abs())
    }
}

/// The line through `(amount, response)`; none with fewer than three points, or when all of the
/// amounts or all of the responses are the same.
pub fn line(points: &[(f64, f64)]) -> Option<Line> {
    if points.len() < 3 {
        return None;
    }
    let count = points.len() as f64;
    let mean_x = points.iter().map(|point| point.0).sum::<f64>() / count;
    let mean_y = points.iter().map(|point| point.1).sum::<f64>() / count;
    let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);
    for (x, y) in points {
        xx += (x - mean_x) * (x - mean_x);
        xy += (x - mean_x) * (y - mean_y);
        yy += (y - mean_y) * (y - mean_y);
    }
    if xx <= 0.0 || yy <= 0.0 {
        return None;
    }
    let slope = xy / xx;
    let intercept = mean_y - slope * mean_x;
    let off = points
        .iter()
        .map(|(x, y)| (y - intercept - slope * x).powi(2))
        .sum::<f64>();
    Some(Line {
        slope,
        intercept,
        r_squared: 1.0 - off / yy,
        residual: (off / (count - 2.0)).sqrt(),
    })
}

/// The mean; none of nothing.
pub fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

/// The relative standard deviation in per cent; none with fewer than two values or a mean of 0.
pub fn relative_spread(values: &[f64]) -> Option<f64> {
    let mean = mean(values)?;
    if values.len() < 2 || mean == 0.0 {
        return None;
    }
    let squares = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>();
    Some((squares / (values.len() - 1) as f64).sqrt() / mean.abs() * 100.0)
}

/// What a changeover from one product to the next on the same equipment is judged by.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Changeover {
    /// The permitted daily exposure to the product cleaned away, mg a day.
    pub exposure: Option<f64>,
    /// The smallest daily dose of the product cleaned away, mg.
    pub previous_dose: Option<f64>,
    /// The smallest batch of the next product, kg.
    pub batch: f64,
    /// The largest daily dose of the next product, g.
    pub dose: f64,
}

/// The largest carryover into a batch of the next product, mg, by each of the three ways it is
/// worked out; none where what it needs is not said.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carryover {
    /// From the permitted daily exposure: exposure x batch / daily dose.
    pub health: Option<f64>,
    /// A thousandth of the smallest dose of the one in the largest daily dose of the next.
    pub dose: Option<f64>,
    /// Ten parts per million of the batch.
    pub ten_ppm: Option<f64>,
}

impl Carryover {
    /// The lowest of those that could be worked out.
    pub fn limit(&self) -> Option<f64> {
        [self.health, self.dose, self.ten_ppm]
            .into_iter()
            .flatten()
            .min_by(f64::total_cmp)
    }
}

pub fn carryover(change: Changeover) -> Carryover {
    let positive = |value: f64| value.is_finite() && value > 0.0;
    if !positive(change.batch) {
        return Carryover::default();
    }
    // How many largest daily doses of the next product are in its smallest batch.
    let doses = positive(change.dose).then(|| change.batch * 1000.0 / change.dose);
    Carryover {
        health: change
            .exposure
            .filter(|value| positive(*value))
            .zip(doses)
            .map(|(exposure, doses)| exposure * doses),
        dose: change
            .previous_dose
            .filter(|value| positive(*value))
            .zip(doses)
            .map(|(previous, doses)| previous / 1000.0 * doses),
        ten_ppm: Some(10.0 * change.batch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(found: f64, wanted: f64) {
        assert!((found - wanted).abs() < 1e-5, "{found} != {wanted}");
    }

    #[test]
    fn a_line_gives_its_fit_and_the_limits_of_detection() {
        let found = line(&[(1.0, 2.1), (2.0, 3.9), (3.0, 6.0), (4.0, 8.1), (5.0, 9.9)]).unwrap();
        near(found.slope, 1.98);
        near(found.intercept, 0.06);
        near(found.residual, 0.012_f64.sqrt());
        near(found.r_squared, 1.0 - 0.036 / 39.24);
        near(
            found.detection_limit().unwrap(),
            3.3 * 0.012_f64.sqrt() / 1.98,
        );
        near(
            found.quantitation_limit().unwrap(),
            10.0 * 0.012_f64.sqrt() / 1.98,
        );
        assert!(line(&[(1.0, 2.0), (2.0, 3.0)]).is_none());
        assert!(line(&[(1.0, 2.0), (1.0, 3.0), (1.0, 4.0)]).is_none());
    }

    #[test]
    fn the_spread_is_relative_to_the_mean() {
        near(mean(&[98.0, 100.0, 102.0]).unwrap(), 100.0);
        near(relative_spread(&[98.0, 100.0, 102.0]).unwrap(), 2.0);
        assert!(relative_spread(&[5.0]).is_none() && mean(&[]).is_none());
    }

    #[test]
    fn the_carryover_allowed_is_the_lowest_of_the_three_ways() {
        let change = Changeover {
            exposure: Some(0.5),
            previous_dose: Some(10.0),
            batch: 100.0,
            dose: 2.0,
        };
        let found = carryover(change);
        near(found.health.unwrap(), 25_000.0);
        near(found.dose.unwrap(), 500.0);
        near(found.ten_ppm.unwrap(), 1000.0);
        near(found.limit().unwrap(), 500.0);
        let bare = carryover(Changeover {
            exposure: None,
            previous_dose: None,
            ..change
        });
        assert!(bare.health.is_none() && bare.dose.is_none());
        near(bare.limit().unwrap(), 1000.0);
        assert!(carryover(Changeover {
            batch: 0.0,
            ..change
        })
        .limit()
        .is_none());
    }
}
