//! The measuring window: a gauge, the day and one large field that keeps the cursor. A gauge
//! on a USB input tool types its reading and presses Enter, and so can a person; each Enter
//! records one value and leaves the field empty for the next. What a reading means and how it
//! is recorded is the application's business, not this window's.

use crate::{label, muted, plain, set_window_icon, tone_colour};
use fltk::{
    app,
    browser::HoldBrowser,
    button::Button,
    enums::{Align, CallbackTrigger, Font},
    frame::Frame,
    group::Flex,
    input::Input,
    menu::Choice,
    prelude::*,
    window::Window,
};
use open_eqms_demo::view_model::{MeasureSheet, Tone};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// One reading as it came: what was typed, from which gauge, on which day, of which part.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub typed: String,
    pub gauge: String,
    pub day: String,
    pub sample: String,
}

/// What became of a reading: the sheet as it is now, and what to say about it.
pub struct Turn {
    pub sheet: MeasureSheet,
    pub message: String,
    pub tone: Tone,
}

/// Records a reading and says what became of it.
pub type Record<'a> = dyn FnMut(&Entry) -> Turn + 'a;

#[cfg_attr(not(test), allow(dead_code))] // Some are there for the tests to use.
pub struct Dialog {
    pub window: Window,
    /// The readings entered and not yet recorded.
    pub pending: Rc<RefCell<VecDeque<Entry>>>,
    pub reading: Input,
    pub sample: Input,
    pub record: Button,
    gauge: Choice,
    gauges: Rc<Vec<String>>,
    pub message: Frame,
    pub list: HoldBrowser,
}

fn menu_label(text: &str) -> String {
    plain(text).replace('&', "&&").replace('/', "\\/")
}

fn fill_list(list: &mut HoldBrowser, sheet: &MeasureSheet) {
    list.clear();
    list.add("@bNo.\t@bValue\t@bMeets it\t@bGauge\t@bDay\t@bPart / batch");
    for line in &sheet.lines {
        let (verdict, _) = line.verdict();
        let colour = match (&line.wrong, line.within) {
            (None, Some(true)) => "@C60",
            (None, Some(false)) => "@C88",
            _ => "",
        };
        // "@." ends the formatting: what was typed is shown as it is.
        list.add(&format!(
            "{}\t@.{}\t{colour}@.{}\t@.{}\t@.{}\t@.{}",
            line.number, line.value, verdict, line.gauge, line.date, line.sample
        ));
    }
}

/// The window, not yet shown.
pub fn build(sheet: &MeasureSheet, day: &str) -> Dialog {
    fltk::group::Group::set_current(None::<&fltk::group::Group>);
    let mut window = Window::default()
        .with_size(640, 520)
        .with_label("Measure with a gauge");
    set_window_icon(&mut window);
    window.make_modal(true);
    let mut column = Flex::default_fill().column();
    column.set_margin(12);
    column.set_pad(6);
    let mut heading = label(&sheet.title, 16, true);
    heading.set_tooltip(&sheet.title);
    column.fixed(&heading, 24);
    let requirement = if sheet.requirement.is_empty() {
        "No requirement on record.".to_owned()
    } else {
        format!("Requirement: {}", sheet.required())
    };
    let requirement = label(&requirement, 14, false);
    column.fixed(&requirement, 20);

    let mut row = Flex::default().row();
    let name = label("Gauge", 14, false);
    row.fixed(&name, 90);
    let mut gauge = Choice::default();
    let mut gauges = Vec::new();
    if sheet.gauge.is_none() {
        gauge.add_choice("(choose)");
        gauges.push(String::new());
    }
    for (id, text) in &sheet.gauges {
        gauge.add_choice(&menu_label(&format!("{id} {text}")));
        gauges.push(id.clone());
    }
    let chosen = sheet
        .gauge
        .as_ref()
        .and_then(|id| gauges.iter().position(|known| known == id))
        .unwrap_or(0);
    gauge.set_value(chosen as i32);
    let name = label("Day", 14, false);
    row.fixed(&name, 36);
    let mut day_input = Input::default();
    day_input.set_value(day);
    day_input.set_tooltip("The day of the measurement, YYYY-MM-DD");
    row.fixed(&day_input, 110);
    row.end();
    column.fixed(&row, 28);

    // Typed or scanned: it stays for the readings that follow, until it is changed.
    let mut row = Flex::default().row();
    let name = label("Part / batch", 14, false);
    row.fixed(&name, 90);
    let mut sample = Input::default();
    sample.set_tooltip(
        "Optional: the serial number, lot or order that is measured. A barcode reader can fill it.",
    );
    sample.set_trigger(CallbackTrigger::EnterKeyAlways);
    row.end();
    column.fixed(&row, 28);

    let mut row = Flex::default().row();
    let name = label("Reading", 14, false);
    row.fixed(&name, 90);
    let mut reading = Input::default();
    reading.set_text_size(30);
    reading.set_text_font(Font::HelveticaBold);
    reading.set_tooltip("Press the data button of the gauge, or type the value and press Enter");
    // Enter records, also when the same value comes twice.
    reading.set_trigger(CallbackTrigger::EnterKeyAlways);
    let mut record = Button::default().with_label("Record");
    row.fixed(&record, 100);
    row.end();
    column.fixed(&row, 46);

    let mut message = label("", 14, true);
    message.set_align(Align::Left | Align::Inside | Align::Wrap | Align::Clip);
    column.fixed(&message, 40);
    let mut list = HoldBrowser::default();
    list.set_column_widths(&[40, 80, 90, 90, 90, 210]);
    list.set_column_char('\t');
    fill_list(&mut list, sheet);

    let mut buttons = Flex::default().row();
    let mut hint = label("Each Enter records one value.", 12, false);
    hint.set_label_color(muted());
    let mut done = Button::default().with_label("Done");
    buttons.fixed(&done, 100);
    buttons.end();
    column.fixed(&buttons, 30);
    column.end();
    window.end();

    let gauges = Rc::new(gauges);
    let pending = Rc::new(RefCell::new(VecDeque::new()));
    let take = {
        let (pending, gauges) = (pending.clone(), gauges.clone());
        let (gauge, day_input) = (gauge.clone(), day_input.clone());
        let sample = sample.clone();
        let mut reading = reading.clone();
        move || {
            let typed = reading.value();
            // Emptied at once, so that the next reading starts in an empty field.
            reading.set_value("");
            let _ = reading.take_focus();
            if typed.trim().is_empty() {
                return;
            }
            let gauge = usize::try_from(gauge.value())
                .ok()
                .and_then(|index| gauges.get(index).cloned())
                .unwrap_or_default();
            pending.borrow_mut().push_back(Entry {
                typed,
                gauge,
                day: day_input.value(),
                sample: sample.value(),
            });
        }
    };
    let mut entered = take.clone();
    reading.set_callback(move |_| entered());
    let mut pressed = take;
    record.set_callback(move |_| pressed());
    // Enter after the part, as a barcode reader sends it, goes on to the reading.
    let mut next = reading.clone();
    sample.set_callback(move |_| {
        let _ = next.take_focus();
    });
    let mut closing = window.clone();
    done.set_callback(move |_| closing.hide());
    let _ = reading.take_focus();
    if sheet.gauges.is_empty() {
        message.set_label(
            "No measuring equipment is registered yet: register it with New gauge, then measure.",
        );
        message.set_label_color(tone_colour(Tone::Red));
        record.deactivate();
        reading.deactivate();
    }
    Dialog {
        window,
        pending,
        reading,
        sample,
        record,
        gauge,
        gauges,
        message,
        list,
    }
}

impl Dialog {
    /// Records what is waiting, one reading after another, and shows what became of each.
    pub fn take_pending(&mut self, record: &mut Record) {
        loop {
            let Some(entry) = self.pending.borrow_mut().pop_front() else {
                return;
            };
            let turn = record(&entry);
            self.message.set_label(&plain(&turn.message));
            self.message.set_label_color(tone_colour(turn.tone));
            self.message.redraw();
            fill_list(&mut self.list, &turn.sheet);
        }
    }

    #[cfg(test)]
    pub fn choose_gauge(&mut self, id: &str) {
        if let Some(index) = self.gauges.iter().position(|known| known == id) {
            self.gauge.set_value(index as i32);
        }
    }
}

/// Shows the window until it is closed, recording each reading as it comes.
pub fn run(sheet: &MeasureSheet, day: &str, record: &mut Record) {
    let mut dialog = build(sheet, day);
    dialog.window.show();
    let _ = dialog.reading.take_focus();
    while dialog.window.shown() {
        if app::wait_for(0.05).is_err() {
            break;
        }
        dialog.take_pending(record);
    }
    dialog.take_pending(record);
}
