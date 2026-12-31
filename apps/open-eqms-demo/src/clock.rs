use open_eqms_event_engine::types::EventTimestamp;
use open_eqms_transaction_engine::types::TransactionTimestamp;
use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub struct DeterministicClock {
    scripted: VecDeque<String>,
    fallback_offset_seconds: u64,
    /// When the command being run was done, as the journal recorded it (ADR-0015).
    recorded: Option<String>,
}

impl DeterministicClock {
    pub fn new(scripted: &[&str]) -> Self {
        Self {
            scripted: scripted
                .iter()
                .map(|timestamp| (*timestamp).to_owned())
                .collect(),
            fallback_offset_seconds: 0,
            recorded: None,
        }
    }

    pub fn demo() -> Self {
        Self::new(&[
            "2026-07-15T10:00:00Z",
            "2026-07-15T10:00:01Z",
            "2026-07-15T10:00:02Z",
            "2026-07-15T10:00:03Z",
            "2026-07-15T10:00:04Z",
            "2026-07-15T10:00:05Z",
            "2026-07-15T10:00:06Z",
            "2026-07-15T10:00:07Z",
            "2026-07-15T10:00:08Z",
            "2026-07-15T10:00:09Z",
        ])
    }

    /// Every time asked for from now on is this one; `None` goes back to the demo clock.
    pub fn record_time(&mut self, time: Option<String>) {
        self.recorded = time;
    }

    pub fn next_timestamp(&mut self) -> String {
        if let Some(time) = &self.recorded {
            return time.clone();
        }
        if let Some(timestamp) = self.scripted.pop_front() {
            return timestamp;
        }

        let offset = self.fallback_offset_seconds;
        self.fallback_offset_seconds += 1;
        after_start(offset)
    }

    pub fn next_event_timestamp(&mut self) -> EventTimestamp {
        EventTimestamp::new(self.next_timestamp())
    }

    pub fn next_transaction_timestamp(&mut self) -> TransactionTimestamp {
        TransactionTimestamp::new(self.next_timestamp())
    }
}

/// The time `seconds` after the demo clock starts (2026-07-15 10:00:00 UTC): seconds carry
/// into minutes, hours, days, months and years, so the clock never runs out.
fn after_start(seconds: u64) -> String {
    calendar_time(2026, 7, 15, 10 * 3600 + seconds)
}

/// The time of this machine in UTC, for what a person does now.
pub fn machine_time() -> String {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    calendar_time(1970, 1, 1, since.map_or(0, |since| since.as_secs()))
}

/// The time `total` seconds after midnight of the given day.
fn calendar_time(mut year: u64, mut month: u64, first_day: u64, total: u64) -> String {
    let mut day = first_day + total / 86_400;
    loop {
        let days = match month {
            4 | 6 | 9 | 11 => 30,
            2 if year.is_multiple_of(4)
                && (!year.is_multiple_of(100) || year.is_multiple_of(400)) =>
            {
                29
            }
            2 => 28,
            _ => 31,
        };
        if day <= days {
            break;
        }
        day -= days;
        month += 1;
        if month > 12 {
            month = 1;
            year += 1;
        }
    }
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        total % 86_400 / 3600,
        total % 3600 / 60,
        total % 60
    )
}

impl Default for DeterministicClock {
    fn default() -> Self {
        Self::demo()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_carries_into_hours_days_and_years() {
        assert_eq!(after_start(0), "2026-07-15T10:00:00Z");
        assert_eq!(after_start(3599), "2026-07-15T10:59:59Z");
        assert_eq!(after_start(3600), "2026-07-15T11:00:00Z");
        // What used to be written as the 100th minute of one hour.
        assert_eq!(after_start(6000), "2026-07-15T11:40:00Z");
        assert_eq!(after_start(14 * 3600), "2026-07-16T00:00:00Z");
        assert_eq!(after_start(14 * 3600 + 16 * 86_400), "2026-08-01T00:00:00Z");
        assert_eq!(
            after_start(14 * 3600 + 169 * 86_400),
            "2027-01-01T00:00:00Z"
        );
        let mut clock = DeterministicClock::new(&[]);
        let mut earlier = String::new();
        for _ in 0..200_000 {
            let now = clock.next_timestamp();
            assert!(now.len() == 20 && now > earlier, "{earlier} then {now}");
            earlier = now;
        }
    }
}
