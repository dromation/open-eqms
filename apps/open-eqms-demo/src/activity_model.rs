//! Demo content for the activity graph: what happened in production, event by event, with what
//! was made and what was scrapped, after the owner's graph of traceability of activities and
//! events in production related to claims. Only the shape of that graph is kept; no figure of
//! the owner's workbook is here. Like `operations_model`, this is data a Content Package would
//! supply.
//!
//! An activity is one event on the line: a start-up, a tool change, a cleaning, a stop. It has a
//! date, the quantity made and the quantity scrapped, and may point at the order and the machine
//! it happened on and at the claim it is traced to. What the events say together (the share of
//! scrap, the events that stand out, the kinds of activity that go with scrap, where the share is
//! going) is worked out here from the events when a page is shown, never stored.

use crate::evidence_model::{choice, definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

pub const ACTIVITY_TYPE: &str = "operations.activity";

/// The kinds of activity of a line.
pub const KINDS: [&str; 8] = [
    "start_up",
    "running",
    "tool_change",
    "cleaning",
    "adjustment",
    "material_change",
    "stop",
    "inspection",
];

/// An event stands out when its share of scrap is this many times the share of all events.
pub const STAND_OUT_FACTOR: f64 = 2.0;

/// The fewest events with something made before anything is said about what stands out.
pub const LEAST_EVENTS: usize = 3;

/// How many of the latest events the direction of the share is read from.
pub const TREND_EVENTS: usize = 5;

pub fn activity_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![definition(
        ACTIVITY_TYPE,
        vec![
            // What happened, in words.
            text("title", true),
            choice("kind", &KINDS),
            text("date", true),
            prop("order", PropertyValueKind::Reference, false),
            prop("machine", PropertyValueKind::Reference, false),
            prop("claim", PropertyValueKind::Reference, false),
            prop("produced", PropertyValueKind::Number, false),
            prop("scrap", PropertyValueKind::Number, false),
            text("note", false),
        ],
    )]
}

/// One event, as the analysis needs it.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub kind: String,
    pub produced: f64,
    pub scrap: f64,
}

impl Event {
    /// Scrap as a share of everything the event made, or `None` when it made nothing.
    pub fn share(&self) -> Option<f64> {
        let all = self.produced + self.scrap;
        (all > 0.0).then(|| self.scrap / all)
    }
}

/// What a kind of activity does to the share of scrap.
#[derive(Clone, Debug, PartialEq)]
pub struct KindShare {
    pub kind: String,
    pub events: usize,
    pub produced: f64,
    pub scrap: f64,
    pub share: f64,
    /// How many times the share of all events.
    pub times: f64,
}

/// Where the share of scrap is going over the latest events.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    Rising,
    Falling,
    Steady,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Analysis {
    pub produced: f64,
    pub scrap: f64,
    /// Scrap as a share of everything made.
    pub share: f64,
    /// Indexes of the events whose share stands out.
    pub stand_out: Vec<usize>,
    /// The kinds that go with scrap, the worst first; only those that stand out.
    pub kinds: Vec<KindShare>,
    pub direction: Option<Direction>,
}

/// The share of scrap of all events together.
fn overall(events: &[Event]) -> (f64, f64, f64) {
    let produced = events.iter().map(|event| event.produced).sum::<f64>();
    let scrap = events.iter().map(|event| event.scrap).sum::<f64>();
    let all = produced + scrap;
    (produced, scrap, if all > 0.0 { scrap / all } else { 0.0 })
}

/// Which way the share goes, from the shares of the latest events that made something: the
/// slope of a straight line through them, read against the overall share so that a small
/// wobble is steady.
fn direction(shares: &[f64], overall_share: f64) -> Option<Direction> {
    let latest = &shares[shares.len().saturating_sub(TREND_EVENTS)..];
    if latest.len() < 4 {
        return None;
    }
    let n = latest.len() as f64;
    let mean_x = (n - 1.0) / 2.0;
    let mean_y = latest.iter().sum::<f64>() / n;
    let slope = latest
        .iter()
        .enumerate()
        .map(|(index, share)| (index as f64 - mean_x) * (share - mean_y))
        .sum::<f64>()
        / latest
            .iter()
            .enumerate()
            .map(|(index, _)| (index as f64 - mean_x).powi(2))
            .sum::<f64>();
    // Across the window the line moves by slope x (n - 1); it counts when that is more than
    // the overall share itself.
    let moved = slope * (n - 1.0);
    let threshold = overall_share.max(0.01);
    Some(if moved > threshold {
        Direction::Rising
    } else if moved < -threshold {
        Direction::Falling
    } else {
        Direction::Steady
    })
}

/// What the events say. `events` are in the order they happened.
pub fn analyse(events: &[Event]) -> Analysis {
    let (produced, scrap, share) = overall(events);
    let with_share = events
        .iter()
        .enumerate()
        .filter_map(|(index, event)| event.share().map(|share| (index, share)))
        .collect::<Vec<_>>();
    let enough = with_share.len() >= LEAST_EVENTS && share > 0.0;
    let stand_out = if enough {
        with_share
            .iter()
            .filter(|(index, event_share)| {
                events[*index].scrap > 0.0 && *event_share > STAND_OUT_FACTOR * share
            })
            .map(|(index, _)| *index)
            .collect()
    } else {
        Vec::new()
    };
    let mut kinds = Vec::new();
    if enough {
        for kind in KINDS {
            let of_kind = events
                .iter()
                .filter(|event| event.kind == kind && event.share().is_some())
                .collect::<Vec<_>>();
            if of_kind.len() < 2 {
                continue;
            }
            let produced = of_kind.iter().map(|event| event.produced).sum::<f64>();
            let scrap = of_kind.iter().map(|event| event.scrap).sum::<f64>();
            let kind_share = scrap / (produced + scrap);
            if kind_share > STAND_OUT_FACTOR * share {
                kinds.push(KindShare {
                    kind: kind.to_owned(),
                    events: of_kind.len(),
                    produced,
                    scrap,
                    share: kind_share,
                    times: kind_share / share,
                });
            }
        }
        kinds.sort_by(|a, b| b.times.total_cmp(&a.times));
    }
    let shares = with_share
        .iter()
        .map(|(_, share)| *share)
        .collect::<Vec<_>>();
    Analysis {
        produced,
        scrap,
        share,
        stand_out,
        kinds,
        direction: if enough {
            direction(&shares, share)
        } else {
            None
        },
    }
}

/// The text of a kind of activity.
pub fn kind_name(kind: &str) -> String {
    kind.replace('_', " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(kind: &str, produced: f64, scrap: f64) -> Event {
        Event {
            kind: kind.to_owned(),
            produced,
            scrap,
        }
    }

    #[test]
    fn an_event_that_made_nothing_has_no_share() {
        assert_eq!(event("stop", 0.0, 0.0).share(), None);
        assert_eq!(event("running", 90.0, 10.0).share(), Some(0.1));
        assert_eq!(event("stop", 0.0, 5.0).share(), Some(1.0));
    }

    #[test]
    fn what_stands_out_is_compared_with_everything_made() {
        let events = [
            event("running", 300.0, 3.0),
            event("tool_change", 100.0, 40.0),
            event("running", 300.0, 3.0),
            event("running", 300.0, 3.0),
            event("tool_change", 100.0, 30.0),
            event("running", 300.0, 3.0),
        ];
        let found = analyse(&events);
        assert_eq!(found.produced, 1400.0);
        assert_eq!(found.scrap, 82.0);
        assert_eq!(found.stand_out, vec![1, 4]);
        assert_eq!(found.kinds.len(), 1);
        assert_eq!(found.kinds[0].kind, "tool_change");
        assert_eq!(found.kinds[0].events, 2);
        assert!(found.kinds[0].times > 3.0, "{}", found.kinds[0].times);
    }

    #[test]
    fn nothing_is_said_about_a_few_events_or_no_scrap() {
        assert!(analyse(&[]).stand_out.is_empty());
        let two = [event("running", 100.0, 50.0), event("running", 100.0, 1.0)];
        let found = analyse(&two);
        assert!(found.stand_out.is_empty() && found.kinds.is_empty());
        assert_eq!(found.direction, None);
        let clean = vec![event("running", 100.0, 0.0); 5];
        let found = analyse(&clean);
        assert_eq!(found.share, 0.0);
        assert!(found.stand_out.is_empty() && found.direction.is_none());
    }

    #[test]
    fn the_share_is_read_as_rising_falling_or_steady() {
        let line = |scraps: &[f64]| {
            scraps
                .iter()
                .map(|scrap| event("running", 100.0 - scrap, *scrap))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            analyse(&line(&[1.0, 2.0, 4.0, 8.0, 16.0])).direction,
            Some(Direction::Rising)
        );
        assert_eq!(
            analyse(&line(&[16.0, 8.0, 4.0, 2.0, 1.0])).direction,
            Some(Direction::Falling)
        );
        assert_eq!(
            analyse(&line(&[5.0, 5.0, 6.0, 5.0, 5.0])).direction,
            Some(Direction::Steady)
        );
    }
}
