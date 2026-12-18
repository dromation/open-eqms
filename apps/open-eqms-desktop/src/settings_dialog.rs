//! The Settings dialog: one slider from 0 (a terminal) and 1 (everything shown and typed) to 5 (many pictures,
//! little typing), with what the level means written below it as the slider moves.

use crate::friendliness::{describe, name, Settings, DEFAULT, HIGHEST, LOWEST};
use crate::{label, set_window_icon};
use fltk::{
    app,
    button::{Button, CheckButton, ReturnButton},
    enums::{Align, Font},
    frame::Frame,
    group::Flex,
    prelude::*,
    valuator::HorNiceSlider,
    window::Window,
};
use std::cell::Cell;
use std::rc::Rc;

/// The dialog, not yet shown, and where the confirmed level will be.
pub fn build(current: Settings, records: &str) -> (Window, Rc<Cell<Option<Settings>>>) {
    let level_now = current.level;
    fltk::group::Group::set_current(None::<&fltk::group::Group>);
    let mut dialog = Window::default().with_size(560, 360).with_label("Settings");
    set_window_icon(&mut dialog);
    dialog.make_modal(true);
    let mut column = Flex::default_fill().column();
    column.set_margin(14);
    column.set_pad(8);
    let heading = label("How friendly should the window be?", 16, true);
    column.fixed(&heading, 26);
    let ends = Flex::default().row();
    let detailed = label("0  Terminal    1  Detailed, typed", 12, false);
    let mut friendly = label("Friendly, pictures  5", 12, false);
    friendly.set_align(Align::Right | Align::Inside | Align::Clip);
    ends.end();
    column.fixed(&ends, 18);
    let mut slider = HorNiceSlider::default();
    slider.set_range(f64::from(LOWEST), f64::from(HIGHEST));
    slider.set_step(1.0, 1);
    slider.set_value(f64::from(level_now));
    column.fixed(&slider, 28);
    let mut chosen_name = label(name(level_now), 15, true);
    chosen_name.set_label_font(Font::HelveticaBold);
    column.fixed(&chosen_name, 24);
    let mut meaning = label(describe(level_now), 13, false);
    meaning.set_align(Align::Left | Align::Top | Align::Inside | Align::Wrap | Align::Clip);
    let cartoons = CheckButton::default().with_label("Show the cartoon panel at the bottom");
    cartoons.set_checked(current.cartoons);
    column.fixed(&cartoons, 26);
    let mut kept = label(&format!("Your records are kept in:\n{records}"), 12, false);
    kept.set_align(Align::Left | Align::Top | Align::Inside | Align::Wrap | Align::Clip);
    kept.set_tooltip(records);
    column.fixed(&kept, 44);
    let mut buttons = Flex::default().row();
    Frame::default();
    let mut reset = Button::default().with_label("Default");
    buttons.fixed(&reset, 100);
    let mut cancel = Button::default().with_label("Cancel");
    buttons.fixed(&cancel, 100);
    let mut save = ReturnButton::default().with_label("OK");
    buttons.fixed(&save, 100);
    buttons.end();
    column.fixed(&buttons, 30);
    column.end();
    dialog.end();
    // The labels at the two ends are only drawn.
    let _ = (detailed, friendly);

    let mut show = {
        let (mut chosen_name, mut meaning) = (chosen_name.clone(), meaning.clone());
        move |level: u8| {
            chosen_name.set_label(name(level));
            meaning.set_label(describe(level));
            chosen_name.redraw();
            meaning.redraw();
        }
    };
    let level_of = |slider: &HorNiceSlider| slider.value().round() as u8;
    {
        let mut show = show.clone();
        slider.set_callback(move |slider| show(level_of(slider)));
    }
    let mut slider_for_reset = slider.clone();
    reset.set_callback(move |_| {
        slider_for_reset.set_value(f64::from(DEFAULT));
        show(DEFAULT);
    });
    let result = Rc::new(Cell::new(None::<Settings>));
    let (chosen, mut closing) = (result.clone(), dialog.clone());
    save.set_callback(move |_| {
        chosen.set(Some(Settings {
            level: level_of(&slider),
            cartoons: cartoons.is_checked(),
        }));
        closing.hide();
    });
    let mut cancelled = dialog.clone();
    cancel.set_callback(move |_| cancelled.hide());
    (dialog, result)
}

/// Shows the dialog until the settings are confirmed (`Some`) or it is closed.
pub fn ask(current: Settings, records: &str) -> Option<Settings> {
    let (mut dialog, result) = build(current, records);
    dialog.show();
    while dialog.shown() {
        if app::wait_for(0.05).is_err() {
            break;
        }
    }
    result.get()
}
