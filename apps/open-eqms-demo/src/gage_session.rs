//! A gage study while it is being measured (PRS-000 Sections 44.1 and 44.3): whose turn it
//! is, the readings so far, and at the end the one command that records the study. Nothing is
//! recorded before the last reading; a study is a whole or it is not there.
//!
//! The order of measuring is the usual one: every appraiser measures every part, and then the
//! whole round again for the next trial, so that nobody repeats a part from memory.

use crate::attribute_model::judgement;
use crate::gauge_input::gauge_reading;

/// Whose turn it is, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn {
    /// Appraiser 0 is nobody: the turn says what a part really is, before anyone judges it.
    pub appraiser: usize,
    pub part: usize,
    pub trial: usize,
    /// One gauge on one reference part (a type 1 study): only the readings are counted.
    pub single: bool,
}

impl Turn {
    pub fn text(&self) -> String {
        if self.appraiser == 0 {
            return format!("Part {}  -  what it really is", self.part);
        }
        if self.single {
            return format!("Reading {}  -  the reference part", self.trial);
        }
        format!(
            "Appraiser {}  -  Part {}  -  Trial {}",
            self.appraiser, self.part, self.trial
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GageSession {
    pub title: String,
    pub appraisers: usize,
    pub parts: usize,
    pub trials: usize,
    /// YYYY-MM-DD
    pub date: String,
    /// The identity of the gauge and what people call it.
    pub gauge: String,
    pub gauge_label: String,
    /// The control whose gauge is studied.
    pub control: Option<String>,
    /// What the part may vary by, when known.
    pub tolerance: Option<String>,
    /// The unit of what is measured, when known.
    pub unit: String,
    /// The value of the reference part, when this is a type 1 study of the gauge alone.
    pub reference: Option<String>,
    /// The smallest step the gauge shows, when said (type 1).
    pub resolution: Option<String>,
    /// Answered OK or not OK (an attribute study): first what each part really is, then what
    /// the appraisers say of it.
    pub judged: bool,
    /// In the order they were measured.
    readings: Vec<String>,
}

/// What a study is of; the readings come afterwards.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Setup {
    pub title: String,
    pub appraisers: usize,
    pub parts: usize,
    pub trials: usize,
    pub date: String,
    pub gauge: String,
    pub gauge_label: String,
    pub control: Option<String>,
    pub tolerance: Option<String>,
    pub unit: String,
    pub reference: Option<String>,
    pub resolution: Option<String>,
    pub judged: bool,
}

fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

impl GageSession {
    pub fn new(setup: Setup) -> Self {
        Self {
            title: setup.title,
            appraisers: setup.appraisers,
            parts: setup.parts,
            trials: setup.trials,
            date: setup.date,
            gauge: setup.gauge,
            gauge_label: setup.gauge_label,
            control: setup.control,
            tolerance: setup.tolerance,
            unit: setup.unit,
            reference: setup.reference,
            resolution: setup.resolution,
            judged: setup.judged,
            readings: Vec::new(),
        }
    }

    pub fn total(&self) -> usize {
        self.reference_turns() + self.appraisers * self.parts * self.trials
    }

    /// The turns that come before anyone judges.
    fn reference_turns(&self) -> usize {
        if self.judged {
            self.parts
        } else {
            0
        }
    }

    /// What one turn gives: a reading, or for judged parts an answer.
    pub fn noun(&self) -> &'static str {
        if self.judged {
            "answer"
        } else {
            "reading"
        }
    }

    /// An answer as people read it.
    pub fn shown(&self, reading: &str) -> String {
        match reading {
            "1" if self.judged => "OK".to_owned(),
            "0" if self.judged => "not OK".to_owned(),
            _ => reading.to_owned(),
        }
    }

    /// How many of the latest answers may be listed: while appraisers judge, only the last,
    /// so that nobody reads what was said of a part before.
    pub fn listed(&self, most: usize) -> usize {
        if self.judged && self.done() > self.reference_turns() {
            1
        } else {
            most
        }
    }

    pub fn done(&self) -> usize {
        self.readings.len()
    }

    pub fn complete(&self) -> bool {
        self.done() == self.total()
    }

    fn turn(&self, index: usize) -> Turn {
        if index < self.reference_turns() {
            return Turn {
                appraiser: 0,
                part: index + 1,
                trial: 0,
                single: false,
            };
        }
        let index = index - self.reference_turns();
        Turn {
            appraiser: index / self.parts % self.appraisers + 1,
            part: index % self.parts + 1,
            trial: index / (self.parts * self.appraisers) + 1,
            single: self.reference.is_some(),
        }
    }

    /// Who measures what now; nobody when every reading is in.
    pub fn next(&self) -> Option<Turn> {
        (!self.complete()).then(|| self.turn(self.done()))
    }

    /// Takes the reading of the turn that is next.
    pub fn enter(&mut self, typed: &str) -> Result<(Turn, String), String> {
        let turn = self
            .next()
            .ok_or_else(|| "every reading is in: save the study".to_owned())?;
        let reading = if self.judged {
            let ok = if judgement(typed)? { "1" } else { "0" };
            // Found out now, not after everyone has judged every part.
            if self.done() + 1 == self.parts && self.readings.iter().all(|other| other == ok) {
                return Err(
                    "the parts must include both good and bad ones: take some back".to_owned(),
                );
            }
            ok.to_owned()
        } else {
            gauge_reading(typed, &self.unit)?
        };
        self.readings.push(reading.clone());
        Ok((turn, reading))
    }

    /// Takes the last reading back, so that it can be measured again.
    pub fn take_back(&mut self) -> Option<(Turn, String)> {
        let reading = self.readings.pop()?;
        Some((self.turn(self.done()), reading))
    }

    /// The readings, the latest first.
    pub fn latest(&self) -> impl Iterator<Item = (Turn, &str)> {
        self.readings
            .iter()
            .enumerate()
            .rev()
            .map(|(index, reading)| (self.turn(index), reading.as_str()))
    }

    /// The command that records the study, its values appraiser by appraiser, part by part,
    /// trial by trial.
    pub fn command_line(&self) -> Result<String, String> {
        if !self.complete() {
            return Err(format!(
                "{} of {} readings: the study is not complete",
                self.done(),
                self.total()
            ));
        }
        let (reference_answers, readings) = self.readings.split_at(self.reference_turns());
        if let Some(reference) = &self.reference {
            let mut line = format!(
                "add-type1-study {} --gauge={} --reference={reference} --tolerance={} \
                 --values={} --date={}",
                quoted(&self.title),
                self.gauge,
                self.tolerance.as_deref().unwrap_or_default(),
                self.readings.join(","),
                self.date
            );
            if let Some(control) = &self.control {
                line.push_str(&format!(" --control={control}"));
            }
            if let Some(resolution) = &self.resolution {
                line.push_str(&format!(" --resolution={resolution}"));
            }
            return Ok(line);
        }
        let round = self.appraisers * self.parts;
        let mut values = Vec::with_capacity(self.total());
        for appraiser in 0..self.appraisers {
            for part in 0..self.parts {
                for trial in 0..self.trials {
                    values.push(readings[trial * round + appraiser * self.parts + part].as_str());
                }
            }
        }
        if self.judged {
            let mut line = format!(
                "add-attribute-study {} --appraisers={} --parts={} --trials={} --reference={} \
                 --values={} --date={}",
                quoted(&self.title),
                self.appraisers,
                self.parts,
                self.trials,
                reference_answers.join(","),
                values.join(","),
                self.date
            );
            if !self.gauge.is_empty() {
                line.push_str(&format!(" --gauge={}", self.gauge));
            }
            if let Some(control) = &self.control {
                line.push_str(&format!(" --control={control}"));
            }
            return Ok(line);
        }
        let mut line = format!(
            "add-msa-study {} --appraisers={} --parts={} --trials={} --values={} --date={} \
             --gauge={}",
            quoted(&self.title),
            self.appraisers,
            self.parts,
            self.trials,
            values.join(","),
            self.date,
            self.gauge
        );
        if let Some(control) = &self.control {
            line.push_str(&format!(" --control={control}"));
        }
        if let Some(tolerance) = &self.tolerance {
            line.push_str(&format!(" --tolerance={tolerance}"));
        }
        Ok(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> GageSession {
        GageSession::new(Setup {
            title: "Calliper \"A\"".to_owned(),
            appraisers: 2,
            parts: 3,
            trials: 2,
            date: "2026-12-14".to_owned(),
            gauge: "asset-0001".to_owned(),
            unit: "mm".to_owned(),
            ..Setup::default()
        })
    }

    #[test]
    fn everyone_measures_every_part_and_then_again() {
        let mut session = session();
        let mut turns = Vec::new();
        // The value says whose turn it was: appraiser, part, trial.
        while let Some(turn) = session.next() {
            let typed = format!("{}{}{}", turn.appraiser, turn.part, turn.trial);
            turns.push(typed.clone());
            session.enter(&typed).unwrap();
        }
        assert_eq!(turns[..4], ["111", "121", "131", "211"]);
        assert_eq!(turns[6], "112");
        assert!(session.enter("1").is_err());
        // Recorded appraiser by appraiser, part by part, trial by trial.
        assert_eq!(
            session.command_line().unwrap(),
            "add-msa-study \"Calliper \\\"A\\\"\" --appraisers=2 --parts=3 --trials=2 \
             --values=111,112,121,122,131,132,211,212,221,222,231,232 --date=2026-12-14 \
             --gauge=asset-0001"
        );
    }

    #[test]
    fn a_gauge_alone_is_read_again_and_again() {
        let mut session = GageSession::new(Setup {
            title: "Caliper".to_owned(),
            appraisers: 1,
            parts: 1,
            trials: 3,
            date: "2026-12-14".to_owned(),
            gauge: "asset-0001".to_owned(),
            tolerance: Some("0.2".to_owned()),
            reference: Some("10.000".to_owned()),
            ..Setup::default()
        });
        assert_eq!(
            session.next().map(|turn| turn.text()),
            Some("Reading 1  -  the reference part".to_owned())
        );
        for typed in ["10,001", "10.002", "9.999"] {
            session.enter(typed).unwrap();
        }
        assert_eq!(
            session.command_line().unwrap(),
            "add-type1-study \"Caliper\" --gauge=asset-0001 --reference=10.000 --tolerance=0.2 \
             --values=10.001,10.002,9.999 --date=2026-12-14"
        );
    }

    #[test]
    fn parts_are_judged_after_saying_what_they_are() {
        let mut session = GageSession::new(Setup {
            title: "Scratches".to_owned(),
            appraisers: 2,
            parts: 2,
            trials: 2,
            date: "2026-12-14".to_owned(),
            judged: true,
            ..Setup::default()
        });
        assert_eq!(session.total(), 10);
        assert_eq!(
            session.next().map(|turn| turn.text()),
            Some("Part 1  -  what it really is".to_owned())
        );
        session.enter("ok").unwrap();
        // Two good parts could count no misses.
        assert!(session
            .enter("o")
            .unwrap_err()
            .contains("both good and bad"));
        session.enter("nok").unwrap();
        assert_eq!(session.listed(30), 30);
        assert_eq!(
            session.next().map(|turn| turn.text()),
            Some("Appraiser 1  -  Part 1  -  Trial 1".to_owned())
        );
        for typed in ["1", "0", "1", "1", "1", "0", "0", "0"] {
            session.enter(typed).unwrap();
        }
        assert_eq!(session.listed(30), 1);
        assert_eq!(session.shown("0"), "not OK");
        // Trial 1 of everyone was answered before trial 2; recorded appraiser by appraiser.
        assert_eq!(
            session.command_line().unwrap(),
            "add-attribute-study \"Scratches\" --appraisers=2 --parts=2 --trials=2 \
             --reference=1,0 --values=1,1,0,0,1,0,1,0 --date=2026-12-14"
        );
    }

    #[test]
    fn a_reading_can_be_taken_back_and_a_part_study_is_not_recorded() {
        let mut session = session();
        assert!(session.take_back().is_none());
        session.enter("12,5 mm").unwrap();
        assert!(session.enter("12.5 in").is_err());
        assert!(session.enter("x").is_err());
        assert_eq!(session.done(), 1);
        assert!(session.command_line().unwrap_err().contains("1 of 12"));
        let (turn, value) = session.take_back().unwrap();
        assert_eq!((turn.part, value.as_str()), (1, "12.5"));
        assert_eq!(session.done(), 0);
    }
}
