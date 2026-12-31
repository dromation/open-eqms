//! A form as a modal dialog: one row per field, in the order of the form. It builds the
//! command line from what was filled in and decides nothing else. A required list with no
//! default starts at "(choose)", so a rating is never taken because nobody touched it.

use crate::{icon, label, plain, set_window_icon, tone_colour};
use fltk::{
    app,
    button::{Button, ReturnButton},
    enums::{Align, Color, Font},
    frame::Frame,
    group::Flex,
    input::Input,
    menu::Choice,
    prelude::*,
    window::Window,
};
use open_eqms_demo::icons;
use open_eqms_demo::view_model::{ActionForm, FieldKind, FormArg, PickOption, Tone};
use std::cell::RefCell;
use std::rc::Rc;

/// What the user confirmed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    pub line: String,
    /// One value per field, so a refused form can be offered again as it was.
    pub values: Vec<String>,
}

/// The form with these values filled in.
pub fn with_values(form: &ActionForm, values: &[String]) -> ActionForm {
    let mut form = form.clone();
    let fields = form.args.iter_mut().filter_map(|arg| match arg {
        FormArg::Field(field) => Some(field),
        FormArg::Fixed(_) => None,
    });
    for (field, value) in fields.zip(values) {
        field.default = value.clone();
    }
    form
}

/// The entries of a list field as (value, label), and the one it starts at.
fn entries(
    choices: &[(String, String)],
    default: &str,
    required: bool,
) -> (Vec<(String, String)>, usize) {
    let mut entries = Vec::new();
    let known = choices.iter().any(|(value, _)| value == default);
    if !required {
        entries.push((String::new(), "(none)".to_owned()));
    } else if !known {
        entries.push((String::new(), "(choose)".to_owned()));
    }
    entries.extend(choices.iter().cloned());
    let selected = entries
        .iter()
        .position(|(value, _)| value == default)
        .unwrap_or(0);
    (entries, selected)
}

/// FLTK menu labels treat `/`, `&`, `@` and a leading `_` specially.
fn menu_label(text: &str) -> String {
    plain(text)
        .replace('&', "&&")
        .replace('/', "\\/")
        .trim_start_matches('_')
        .to_owned()
}

/// Icons side by side in one row of a `Pick` field.
const PER_ROW: usize = 8;
const PICK_HEIGHT: i32 = 54;

fn field_height(kind: &FieldKind) -> i32 {
    match kind {
        FieldKind::Text | FieldKind::Choice(_) => 28,
        FieldKind::Pick { options, free } => {
            let rows = options.len().div_ceil(PER_ROW) as i32;
            rows * (PICK_HEIGHT + 2) + if *free { 28 } else { 0 }
        }
    }
}

/// One button per icon. A click picks it: with `free` it writes its text into the line
/// above, which can still be changed.
fn pick_field(
    options: &[PickOption],
    free: bool,
    required: bool,
    default: &str,
) -> Box<dyn Fn() -> String> {
    let mut column = Flex::default().column();
    column.set_pad(2);
    let input = free.then(|| {
        let mut input = Input::default();
        input.set_value(default);
        column.fixed(&input, 26);
        input
    });
    let chosen = Rc::new(RefCell::new(default.to_owned()));
    let buttons = Rc::new(RefCell::new(Vec::<(Button, &'static str)>::new()));
    for line in options.chunks(PER_ROW) {
        let mut row = Flex::default().row();
        row.set_pad(2);
        for option in line {
            let mut button = Button::default().with_label(&plain(option.label));
            button.set_label_size(11);
            button.set_image(icon(option.icon, 28, icons::INK));
            button.set_tooltip(option.value);
            button.clear_visible_focus();
            let (value, chosen, all, text) =
                (option.value, chosen.clone(), buttons.clone(), input.clone());
            button.set_callback(move |_| {
                // A pick that is not required is taken back by clicking it again.
                let value = if !required && !free && *chosen.borrow() == value {
                    ""
                } else {
                    value
                };
                *chosen.borrow_mut() = value.to_owned();
                if let Some(mut text) = text.clone() {
                    text.set_value(value);
                }
                mark(&mut all.borrow_mut(), value);
            });
            row.fixed(&button, 102);
            buttons.borrow_mut().push((button, option.value));
        }
        Frame::default();
        row.end();
        column.fixed(&row, PICK_HEIGHT);
    }
    column.end();
    mark(&mut buttons.borrow_mut(), default);
    match input {
        Some(input) => Box::new(move || input.value()),
        None => Box::new(move || chosen.borrow().clone()),
    }
}

/// Shows which icon is picked.
fn mark(buttons: &mut [(Button, &'static str)], picked: &str) {
    for (button, value) in buttons {
        let on = *value == picked;
        button.set_color(if on {
            Color::from_rgb(189, 215, 255)
        } else {
            Color::BackGround
        });
        button.set_label_font(if on {
            Font::HelveticaBold
        } else {
            Font::Helvetica
        });
        button.redraw();
    }
}

/// The dialog, not yet shown, and where the confirmed answer will be.
pub fn build(form: &ActionForm, error: Option<&str>) -> (Window, Rc<RefCell<Option<Answer>>>) {
    let fields = form.fields();
    let height = 126
        + fields
            .iter()
            .map(|field| field_height(&field.kind) + 6)
            .sum::<i32>();
    let with_icons = fields
        .iter()
        .any(|field| matches!(field.kind, FieldKind::Pick { .. }));
    let width = if with_icons { 1060 } else { 640 };
    fltk::group::Group::set_current(None::<&fltk::group::Group>);
    let mut dialog = Window::default()
        .with_size(width, height)
        .with_label(&form.label);
    set_window_icon(&mut dialog);
    dialog.make_modal(true);
    let mut column = Flex::default_fill().column();
    column.set_margin(12);
    column.set_pad(6);
    let heading = label(&form.label, 16, true);
    column.fixed(&heading, 24);
    let mut getters: Vec<Box<dyn Fn() -> String>> = Vec::new();
    for field in &fields {
        let mut row = Flex::default().row();
        let marker = if field.required { " *" } else { "" };
        let name = label(&format!("{}{marker}", field.label), 14, false);
        row.fixed(&name, 220);
        match &field.kind {
            FieldKind::Pick { options, free } => {
                getters.push(pick_field(options, *free, field.required, &field.default));
            }
            FieldKind::Text => {
                let mut input = Input::default();
                input.set_value(&field.default);
                if field.is_date() {
                    // Typed, or picked from a month.
                    let mut open = Button::default().with_label("Calendar");
                    row.fixed(&open, 90);
                    let mut target = input.clone();
                    open.set_callback(move |_| {
                        if let Some(date) = crate::calendar_dialog::pick(&target.value()) {
                            target.set_value(&date);
                        }
                    });
                }
                if field.is_file() || field.is_folder() {
                    // Typed, or chosen on the computer.
                    let folder = field.is_folder();
                    let mut open = Button::default().with_label("Choose...");
                    row.fixed(&open, 90);
                    let mut target = input.clone();
                    open.set_callback(move |_| {
                        let mut chooser = fltk::dialog::NativeFileChooser::new(if folder {
                            fltk::dialog::NativeFileChooserType::BrowseDir
                        } else {
                            fltk::dialog::NativeFileChooserType::BrowseFile
                        });
                        chooser.set_title(if folder {
                            "Choose the folder"
                        } else {
                            "Choose the file"
                        });
                        chooser.show();
                        let chosen = chooser.filename();
                        if !chosen.as_os_str().is_empty() {
                            target.set_value(&chosen.display().to_string());
                        }
                    });
                }
                getters.push(Box::new(move || input.value()));
            }
            FieldKind::Choice(choices) => {
                let (entries, selected) = entries(choices, &field.default, field.required);
                let mut menu = Choice::default();
                for (_, text) in &entries {
                    menu.add_choice(&menu_label(text));
                }
                menu.set_value(selected as i32);
                getters.push(Box::new(move || {
                    usize::try_from(menu.value())
                        .ok()
                        .and_then(|index| entries.get(index))
                        .map(|(value, _)| value.clone())
                        .unwrap_or_default()
                }));
            }
        }
        row.end();
        column.fixed(&row, field_height(&field.kind));
    }
    // Why the last attempt was refused, or what is still missing.
    let mut message = label(error.unwrap_or_default(), 13, false);
    message.set_align(Align::Left | Align::Inside | Align::Wrap | Align::Clip);
    message.set_label_color(tone_colour(Tone::Red));
    column.fixed(&message, 34);
    let mut buttons = Flex::default().row();
    Frame::default();
    let mut cancel = Button::default().with_label("Cancel");
    buttons.fixed(&cancel, 100);
    let mut save = ReturnButton::default().with_label(form.confirm_label());
    buttons.fixed(&save, 100);
    buttons.end();
    column.fixed(&buttons, 30);
    column.end();
    dialog.end();

    let result = Rc::new(RefCell::new(None::<Answer>));
    let form = form.clone();
    let chosen = result.clone();
    let mut closing = dialog.clone();
    save.set_callback(move |_| {
        let values = getters.iter().map(|get| get()).collect::<Vec<_>>();
        match form.command_line(&values) {
            Ok(line) => {
                *chosen.borrow_mut() = Some(Answer { line, values });
                closing.hide();
            }
            Err(error) => {
                message.set_label(&plain(&error));
                message.redraw();
            }
        }
    });
    let mut cancelled = dialog.clone();
    cancel.set_callback(move |_| cancelled.hide());
    (dialog, result)
}

/// Shows the form until it is saved or closed.
pub fn ask(form: &ActionForm, error: Option<&str>) -> Option<Answer> {
    let (mut dialog, result) = build(form, error);
    dialog.show();
    while dialog.shown() {
        if app::wait_for(0.05).is_err() {
            break;
        }
    }
    let answer = result.borrow_mut().take();
    answer
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_eqms_demo::view_model::{FieldArg, FormField};

    #[test]
    fn a_required_list_without_a_default_starts_at_choose() {
        let choices = [
            ("1".to_owned(), "1".to_owned()),
            ("2".to_owned(), "2".to_owned()),
        ];
        let (list, selected) = entries(&choices, "", true);
        assert_eq!(list[selected], (String::new(), "(choose)".to_owned()));
        let (list, selected) = entries(&choices, "2", true);
        assert_eq!((list.len(), list[selected].0.as_str()), (2, "2"));
        let (list, selected) = entries(&choices, "", false);
        assert_eq!(list[selected], (String::new(), "(none)".to_owned()));
    }

    #[test]
    fn a_refused_form_keeps_what_was_typed() {
        let form = ActionForm {
            label: "x".to_owned(),
            verb: "set-prevention".to_owned(),
            args: vec![
                FormArg::Fixed("q-1".to_owned()),
                FormArg::Field(FormField {
                    label: "What prevents it".to_owned(),
                    arg: FieldArg::Positional,
                    kind: FieldKind::Text,
                    default: String::new(),
                    required: true,
                }),
            ],
        };
        let kept = with_values(&form, &["Gauge block".to_owned()]);
        assert_eq!(kept.fields()[0].default, "Gauge block");
        assert_eq!(menu_label("a/b & c"), "a\\/b && c");
        assert_eq!(menu_label("_x"), "x");
        assert_eq!(menu_label("Porosity @ Press"), "Porosity @@ Press");
    }
}
