//! A month to pick a day from, for the date fields of the forms. The arithmetic is in
//! `open_eqms_demo::calendar`; only here is the clock of the computer read, to open at the
//! month one is in. What is picked is written into the field, so the command holds the date.

use crate::{label, set_window_icon};
use fltk::{
    app,
    button::Button,
    enums::{Align, Color, Font},
    frame::Frame,
    group::Flex,
    prelude::*,
    window::Window,
};
use open_eqms_demo::calendar::{
    civil_from_days, days_in, iso, parts, shift_month, weekday, MONTHS, WEEKDAYS,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Today in universal time, from the clock of the computer.
fn today() -> (i64, i64, i64) {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| (since.as_secs() / 86_400) as i64);
    civil_from_days(days)
}

/// The day it is (UTC), as YYYY-MM-DD: what a date field starts at.
pub(crate) fn today_text() -> String {
    let (year, month, day) = today();
    iso(year, month, day)
}

/// The 42 cells of a month, six weeks from Monday: the day in each, or none.
fn cells(year: i64, month: i64) -> [Option<i64>; 42] {
    let lead = weekday(year, month, 1);
    let last = days_in(year, month);
    std::array::from_fn(|index| {
        let day = index as i64 - lead + 1;
        (1..=last).contains(&day).then_some(day)
    })
}

/// The calendar, not yet shown, at the month of `current` (or of today), and where the picked
/// date will be.
pub fn build(current: &str) -> (Window, Rc<RefCell<Option<String>>>) {
    let now = today();
    let start = parts(current).unwrap_or(now);
    let shown = Rc::new(Cell::new((start.0, start.1)));
    let result = Rc::new(RefCell::new(None::<String>));

    fltk::group::Group::set_current(None::<&fltk::group::Group>);
    let mut window = Window::default()
        .with_size(308, 300)
        .with_label("Pick a date");
    set_window_icon(&mut window);
    window.make_modal(true);
    let mut column = Flex::default_fill().column();
    column.set_margin(8);
    column.set_pad(4);

    let mut top = Flex::default().row();
    let mut back = Button::default().with_label("<");
    top.fixed(&back, 36);
    let mut title = Frame::default();
    title.set_label_font(Font::HelveticaBold);
    let mut forward = Button::default().with_label(">");
    top.fixed(&forward, 36);
    top.end();
    column.fixed(&top, 28);

    let mut names = Flex::default().row();
    names.set_pad(2);
    for name in WEEKDAYS {
        let mut cell = label(name, 12, true);
        cell.set_align(Align::Center | Align::Inside);
    }
    names.end();
    column.fixed(&names, 20);

    let mut days = Vec::new();
    for _ in 0..6 {
        let mut row = Flex::default().row();
        row.set_pad(2);
        for _ in 0..7 {
            let mut button = Button::default();
            button.clear_visible_focus();
            days.push(button);
        }
        row.end();
        column.fixed(&row, 30);
    }

    let mut today_button = Button::default().with_label("Today");
    column.fixed(&today_button, 28);
    column.end();
    window.end();

    let picked = parts(current);
    let draw = {
        let (mut title, mut days, shown) = (title.clone(), days.clone(), shown.clone());
        let mut window = window.clone();
        move || {
            let (year, month) = shown.get();
            title.set_label(&format!("{} {year}", MONTHS[(month - 1) as usize]));
            for (button, day) in days.iter_mut().zip(cells(year, month)) {
                match day {
                    Some(day) => {
                        button.set_label(&day.to_string());
                        button.activate();
                        let date = Some((year, month, day));
                        button.set_color(if date == picked {
                            Color::from_rgb(189, 215, 255)
                        } else {
                            Color::BackGround
                        });
                        button.set_label_font(if date == Some(now) {
                            Font::HelveticaBold
                        } else {
                            Font::Helvetica
                        });
                    }
                    None => {
                        button.set_label("");
                        button.set_color(Color::BackGround);
                        button.deactivate();
                    }
                }
            }
            window.redraw();
        }
    };
    let draw = Rc::new(RefCell::new(draw));
    (draw.borrow_mut())();

    for (control, step) in [(&mut back, -1), (&mut forward, 1)] {
        let (shown, draw) = (shown.clone(), draw.clone());
        control.set_callback(move |_| {
            let (year, month) = shown.get();
            shown.set(shift_month(year, month, step));
            (draw.borrow_mut())();
        });
    }
    for button in &mut days {
        let (shown, result) = (shown.clone(), result.clone());
        let mut closing = window.clone();
        button.set_callback(move |button| {
            let (year, month) = shown.get();
            if let Ok(day) = button.label().parse::<i64>() {
                *result.borrow_mut() = Some(iso(year, month, day));
                closing.hide();
            }
        });
    }
    {
        let result = result.clone();
        let mut closing = window.clone();
        today_button.set_callback(move |_| {
            *result.borrow_mut() = Some(iso(now.0, now.1, now.2));
            closing.hide();
        });
    }

    (window, result)
}

/// Shows the calendar until a day is picked or the window is closed.
pub fn pick(current: &str) -> Option<String> {
    let parent = fltk::group::Group::try_current();
    let (mut window, result) = build(current);
    window.show();
    while window.shown() {
        if app::wait_for(0.05).is_err() {
            break;
        }
    }
    if let Some(parent) = parent {
        fltk::group::Group::set_current(Some(&parent));
    }
    let answer = result.borrow_mut().take();
    Window::delete(window);
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_month_starts_under_its_weekday_and_has_all_its_days() {
        // December 2026 begins on a Tuesday.
        let month = cells(2026, 12);
        assert_eq!((month[0], month[1], month[31]), (None, Some(1), Some(31)));
        assert_eq!(month.iter().flatten().count(), 31);
    }
}
