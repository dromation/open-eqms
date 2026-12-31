//! Overall equipment effectiveness: availability, performance and quality of a machine, from
//! its planned time. Planned time is the length of the shifts less the breaks and the planned
//! stops (preventive maintenance among them).

/// The minutes of one day of a machine, or of many days added up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Time {
    /// Shifts less breaks and planned stops.
    pub planned: f64,
    /// Planned time less the stops that were not planned.
    pub run: f64,
    /// Every piece made, at the ideal cycle time.
    pub made: f64,
    /// The pieces that were not scrapped, at the ideal cycle time.
    pub good: f64,
}

fn share(part: f64, whole: f64) -> Option<f64> {
    (whole > 0.0).then(|| part / whole)
}

impl Time {
    pub fn add(&mut self, other: &Time) {
        self.planned += other.planned;
        self.run += other.run;
        self.made += other.made;
        self.good += other.good;
    }

    pub fn availability(&self) -> Option<f64> {
        share(self.run, self.planned)
    }

    /// Above 1 when pieces were made faster than the ideal cycle time: it is not cut to 1,
    /// because it says that the cycle time or the count is wrong.
    pub fn performance(&self) -> Option<f64> {
        share(self.made, self.run)
    }

    pub fn quality(&self) -> Option<f64> {
        share(self.good, self.made)
    }

    /// The product of the three, which is the good pieces at the ideal cycle time against the
    /// planned time.
    pub fn oee(&self) -> Option<f64> {
        share(self.good, self.planned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_factors_multiply_to_the_whole() {
        // 420 minutes planned, 47 stopped, 19 271 pieces of one second, 423 scrapped.
        let day = Time {
            planned: 420.0,
            run: 373.0,
            made: 19_271.0 / 60.0,
            good: (19_271.0 - 423.0) / 60.0,
        };
        let product =
            day.availability().unwrap() * day.performance().unwrap() * day.quality().unwrap();
        assert!((product - day.oee().unwrap()).abs() < 1e-12);
        assert!((day.availability().unwrap() - 0.8881).abs() < 1e-4);
        assert!((day.performance().unwrap() - 0.8611).abs() < 1e-4);
        assert!((day.quality().unwrap() - 0.9780).abs() < 1e-4);
        assert!((day.oee().unwrap() - 0.7479).abs() < 1e-4);
    }

    #[test]
    fn days_add_up_by_their_minutes_and_nothing_made_has_no_quality() {
        let mut both = Time {
            planned: 100.0,
            run: 100.0,
            made: 100.0,
            good: 100.0,
        };
        both.add(&Time {
            planned: 300.0,
            run: 150.0,
            made: 0.0,
            good: 0.0,
        });
        assert_eq!(both.oee(), Some(0.25));
        assert_eq!(both.availability(), Some(0.625));
        assert_eq!(Time::default().oee(), None);
        let idle = Time {
            planned: 60.0,
            run: 60.0,
            ..Time::default()
        };
        assert_eq!(idle.performance(), Some(0.0));
        assert_eq!(idle.quality(), None);
        assert_eq!(idle.oee(), Some(0.0));
    }
}
