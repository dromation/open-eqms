//! The window of a measured gage study: whose turn it is in large letters and one field for
//! the reading. A gauge on a USB input tool types and presses Enter; the window goes on to
//! the next turn. When every reading is in, "Save study" records the study as one command.
//! Closing before that warns once, then throws the readings away.

use crate::{label, muted, plain, set_window_icon, tone_colour};
use fltk::{
    app,
    browser::HoldBrowser,
    button::Button,
    enums::{Align, CallbackTrigger, Font, Shortcut},
    frame::Frame,
    group::Flex,
    input::Input,
    prelude::*,
    window::Window,
};
use open_eqms_demo::gage_session::GageSession;
use open_eqms_demo::view_model::Tone;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Records the study's command line: what became of it, and whether it was recorded.
pub type Save<'a> = dyn FnMut(&str) -> (String, bool) + 'a;

/// How many of the latest readings are listed.
const LISTED: usize = 30;

#[derive(Clone)]
struct View {
    prompt: Frame,
    progress: Frame,
    reading: Input,
    take_back: Button,
    save: Button,
    message: Frame,
    list: HoldBrowser,
    /// The OK and not OK buttons of a judged study.
    answers: Vec<Button>,
}

impl View {
    fn say(&mut self, text: &str, tone: Tone) {
        self.message.set_label(&plain(text));
        self.message.set_label_color(tone_colour(tone));
        self.message.redraw();
    }

    /// Whose turn it is and what has been read so far.
    fn refresh(&mut self, session: &GageSession) {
        match session.next() {
            Some(turn) => {
                self.prompt.set_label(&turn.text());
                self.reading.activate();
                for button in &mut self.answers {
                    button.activate();
                }
                self.save.deactivate();
                let _ = self.reading.take_focus();
            }
            None => {
                self.prompt
                    .set_label(&format!("Every {} is in: press Save study", session.noun()));
                self.reading.deactivate();
                for button in &mut self.answers {
                    button.deactivate();
                }
                self.save.activate();
            }
        }
        self.progress.set_label(&format!(
            "{} of {} {}s",
            session.done(),
            session.total(),
            session.noun()
        ));
        if session.done() > 0 {
            self.take_back.activate();
        } else {
            self.take_back.deactivate();
        }
        self.list.clear();
        let alone = session.reference.is_some();
        self.list.add(if alone {
            "@bNo.\t\t\t@bReading (the latest first)"
        } else if session.judged {
            "@bAppraiser\t@bPart\t@bTrial\t@bAnswer (the last)"
        } else {
            "@bAppraiser\t@bPart\t@bTrial\t@bReading (the latest first)"
        });
        for (turn, reading) in session.latest().take(session.listed(LISTED)) {
            let reading = session.shown(reading);
            self.list.add(&if alone {
                format!("{}\t\t\t@.{reading}", turn.trial)
            } else {
                format!(
                    "{}\t{}\t{}\t@.{reading}",
                    turn.appraiser, turn.part, turn.trial
                )
            });
        }
        self.prompt.redraw();
        self.progress.redraw();
    }
}

pub struct Dialog {
    pub window: Window,
    #[cfg(test)]
    pub session: Rc<RefCell<GageSession>>,
    #[cfg(test)]
    pub reading: Input,
    #[cfg(test)]
    pub take_back: Button,
    #[cfg(test)]
    pub answers: Vec<Button>,
    #[cfg(test)]
    pub save: Button,
    #[cfg(test)]
    pub close: Button,
    #[cfg(test)]
    pub prompt: Frame,
    view: View,
    state: Rc<RefCell<GageSession>>,
    wants_save: Rc<Cell<bool>>,
    saved: Rc<Cell<bool>>,
}

/// The window, not yet shown.
pub fn build(session: GageSession) -> Dialog {
    fltk::group::Group::set_current(None::<&fltk::group::Group>);
    let mut window = Window::default()
        .with_size(640, 520)
        .with_label("Measure a study");
    set_window_icon(&mut window);
    window.make_modal(true);
    let mut column = Flex::default_fill().column();
    column.set_margin(12);
    column.set_pad(6);
    let mut heading = label(&session.title, 16, true);
    heading.set_tooltip(&session.title);
    column.fixed(&heading, 24);
    let mut about = if session.gauge.is_empty() {
        "No gauge".to_owned()
    } else {
        format!("Gauge {} {}", session.gauge, session.gauge_label)
    };
    if let Some(reference) = &session.reference {
        about.push_str(&format!("   |   Reference {reference} {}", session.unit));
    }
    if let Some(tolerance) = &session.tolerance {
        about.push_str(&format!("   |   Tolerance {tolerance} {}", session.unit));
    } else if !session.unit.is_empty() {
        about.push_str(&format!("   |   In {}", session.unit));
    }
    let about = label(&about, 13, false);
    column.fixed(&about, 20);
    let prompt = label("", 22, true);
    column.fixed(&prompt, 34);
    let mut progress = label("", 13, false);
    progress.set_label_color(muted());
    column.fixed(&progress, 18);

    let judged = session.judged;
    let mut row = Flex::default().row();
    let name = label(if judged { "Answer" } else { "Reading" }, 14, false);
    row.fixed(&name, 70);
    let mut reading = Input::default();
    reading.set_text_size(30);
    reading.set_text_font(Font::HelveticaBold);
    reading.set_tooltip("Press the data button of the gauge, or type the value and press Enter");
    reading.set_trigger(CallbackTrigger::EnterKeyAlways);
    // Judged parts are answered with two large buttons (or the keys O and N) instead.
    let mut answers = Vec::new();
    if judged {
        reading.hide();
        for (text, value, key) in [("OK  (O)", "1", 'o'), ("Not OK  (N)", "0", 'n')] {
            let mut button = Button::default().with_label(text);
            button.set_label_size(22);
            button.set_shortcut(Shortcut::from_char(key));
            answers.push((button, value));
        }
    }
    let mut take_back = Button::default().with_label("Take back");
    take_back.set_tooltip("Takes the last reading back, to measure it again");
    row.fixed(&take_back, 100);
    row.end();
    column.fixed(&row, 46);

    let mut message = label("", 14, true);
    message.set_align(Align::Left | Align::Inside | Align::Wrap | Align::Clip);
    column.fixed(&message, 40);
    let mut list = HoldBrowser::default();
    list.set_column_widths(&[90, 60, 60]);
    list.set_column_char('\t');

    let mut buttons = Flex::default().row();
    let mut hint = label("Nothing is recorded before Save study.", 12, false);
    hint.set_label_color(muted());
    let save = Button::default().with_label("Save study");
    buttons.fixed(&save, 130);
    let mut close = Button::default().with_label("Close");
    buttons.fixed(&close, 100);
    buttons.end();
    column.fixed(&buttons, 30);
    column.end();
    window.end();

    let state = Rc::new(RefCell::new(session));
    let wants_save = Rc::new(Cell::new(false));
    let saved = Rc::new(Cell::new(false));
    // Set by the first attempt to close with readings that would be lost.
    let warned = Rc::new(Cell::new(false));
    let mut view = View {
        prompt,
        progress,
        reading,
        take_back,
        save,
        message,
        list,
        answers: Vec::new(),
    };
    view.refresh(&state.borrow());

    for (button, value) in &mut answers {
        let value = *value;
        let mut reading = view.reading.clone();
        button.set_callback(move |_| {
            reading.set_value(value);
            reading.do_callback();
        });
    }
    let answers = answers
        .into_iter()
        .map(|(button, _)| button)
        .collect::<Vec<_>>();
    view.answers = answers;

    view.reading.set_callback({
        let (state, warned, mut view) = (state.clone(), warned.clone(), view.clone());
        move |input| {
            let typed = input.value();
            // Emptied at once, so that the next reading starts in an empty field.
            input.set_value("");
            if typed.trim().is_empty() {
                return;
            }
            warned.set(false);
            let entered = state.borrow_mut().enter(&typed);
            match entered {
                Ok((turn, value)) => {
                    let said = {
                        let session = state.borrow();
                        format!(
                            "{}: {} {}",
                            turn.text(),
                            session.shown(&value),
                            session.unit
                        )
                    };
                    view.say(&said, Tone::Green);
                    view.refresh(&state.borrow());
                }
                Err(refusal) => view.say(&refusal, Tone::Red),
            }
        }
    });
    view.take_back.set_callback({
        let (state, warned, mut view) = (state.clone(), warned.clone(), view.clone());
        move |_| {
            warned.set(false);
            let taken = state.borrow_mut().take_back();
            if let Some((turn, value)) = taken {
                let value = state.borrow().shown(&value);
                view.say(
                    &format!("taken back {value}: {} again", turn.text()),
                    Tone::Orange,
                );
                view.refresh(&state.borrow());
            }
        }
    });
    view.save.set_callback({
        let wants_save = wants_save.clone();
        move |_| wants_save.set(true)
    });
    let leave = {
        let (state, saved, mut view) = (state.clone(), saved.clone(), view.clone());
        move |window: &mut Window| {
            let readings = state.borrow().done();
            if saved.get() || readings == 0 || warned.get() {
                window.hide();
                return;
            }
            warned.set(true);
            view.say(
                &format!(
                    "{readings} readings are not recorded: press Close again to throw them away"
                ),
                Tone::Red,
            );
        }
    };
    // The window's own close button and Escape ask the same way.
    window.set_callback({
        let mut leave = leave.clone();
        move |window| leave(window)
    });
    close.set_callback({
        let mut leave = leave;
        let mut window = window.clone();
        move |_| leave(&mut window)
    });
    Dialog {
        window,
        #[cfg(test)]
        session: state.clone(),
        #[cfg(test)]
        reading: view.reading.clone(),
        #[cfg(test)]
        take_back: view.take_back.clone(),
        #[cfg(test)]
        answers: view.answers.clone(),
        #[cfg(test)]
        save: view.save.clone(),
        #[cfg(test)]
        close,
        #[cfg(test)]
        prompt: view.prompt.clone(),
        view,
        state,
        wants_save,
        saved,
    }
}

impl Dialog {
    /// Records the study when "Save study" was pressed.
    pub fn take_save(&mut self, save: &mut Save) {
        if !self.wants_save.replace(false) {
            return;
        }
        let line = self.state.borrow().command_line();
        let (text, recorded) = match line {
            Ok(line) => save(&line),
            Err(refusal) => (refusal, false),
        };
        if recorded {
            self.saved.set(true);
            self.view.prompt.set_label("The study is recorded");
            self.view.reading.deactivate();
            self.view.take_back.deactivate();
            self.view.save.deactivate();
            self.view.say(&text, Tone::Green);
            self.view.prompt.redraw();
        } else {
            self.view.say(&text, Tone::Red);
        }
    }

    #[cfg(test)]
    pub fn message(&self) -> String {
        self.view.message.label()
    }
}

/// Shows the window until it is closed.
pub fn run(session: GageSession, save: &mut Save) {
    let mut dialog = build(session);
    dialog.window.show();
    let _ = dialog.view.reading.take_focus();
    while dialog.window.shown() {
        if app::wait_for(0.05).is_err() {
            break;
        }
        dialog.take_save(save);
    }
}
