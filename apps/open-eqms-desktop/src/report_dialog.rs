//! Which sections go into the report for the management, or into its slides.

use std::cell::RefCell;
use std::rc::Rc;

use fltk::{
    app,
    button::{Button, CheckButton, ReturnButton},
    frame::Frame,
    group::Flex,
    prelude::*,
    window::Window,
};

use crate::set_window_icon;

/// The kind of report (`management` or `slides`) and the sections, as the report takes them.
pub type Answer = Option<(&'static str, String)>;

/// The window, not yet shown, and where what was asked for will be.
pub fn build(sections: &'static [(&'static str, &'static str)]) -> (Window, Rc<RefCell<Answer>>) {
    fltk::group::Group::set_current(None::<&fltk::group::Group>);
    let height = 90 + 26 * sections.len() as i32;
    let mut dialog = Window::default()
        .with_size(420, height)
        .with_label("Report: choose the sections");
    set_window_icon(&mut dialog);
    dialog.make_modal(true);
    let mut column = Flex::default_fill().column();
    column.set_margin(14);
    column.set_pad(4);
    let boxes = sections
        .iter()
        .map(|(name, id)| {
            let check = CheckButton::default().with_label(name);
            check.set_checked(true);
            column.fixed(&check, 22);
            (*id, check)
        })
        .collect::<Vec<_>>();
    Frame::default();
    let mut buttons = Flex::default().row();
    Frame::default();
    let mut close = Button::default().with_label("Close");
    buttons.fixed(&close, 90);
    let mut slides = Button::default().with_label("Slides");
    buttons.fixed(&slides, 90);
    let mut report = ReturnButton::default().with_label("Report");
    buttons.fixed(&report, 110);
    buttons.end();
    column.fixed(&buttons, 30);
    column.end();
    dialog.end();

    let result: Rc<RefCell<Answer>> = Rc::new(RefCell::new(None));
    let boxes = Rc::new(boxes);
    let asked = |kind: &'static str| {
        let (boxes, result, mut closing) = (boxes.clone(), result.clone(), dialog.clone());
        move || {
            let chosen = boxes
                .iter()
                .filter(|(_, check)| check.is_checked())
                .map(|(id, _)| *id)
                .collect::<Vec<_>>();
            // With nothing ticked there is nothing to make: the window stays.
            if !chosen.is_empty() {
                *result.borrow_mut() = Some((kind, chosen.join(",")));
                closing.hide();
            }
        }
    };
    let mut make = asked("slides");
    slides.set_callback(move |_| make());
    let mut make = asked("management");
    report.set_callback(move |_| make());
    let mut cancelled = dialog.clone();
    close.set_callback(move |_| cancelled.hide());
    (dialog, result)
}

/// Shows the window until a report is asked for (`Some`) or it is closed.
pub fn ask(sections: &'static [(&'static str, &'static str)]) -> Answer {
    let (mut dialog, result) = build(sections);
    dialog.show();
    while dialog.shown() {
        if app::wait_for(0.05).is_err() {
            break;
        }
    }
    result.take()
}
