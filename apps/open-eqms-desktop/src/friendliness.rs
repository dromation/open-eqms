//! How friendly the window is, on a scale from 0 to 5: at 0 only a terminal (the command line
//! and what it answers), at 1 everything is shown and typed, at 5 there are many pictures,
//! large buttons and little typing. The scale is one number;
//! this module says what each number means, so the window and the tests ask it and nothing
//! else decides. No widgets here.

use open_eqms_demo::view_model::{ActionForm, FormArg};

pub const LOWEST: u8 = 0;
pub const HIGHEST: u8 = 5;
/// The level of a window nobody has set yet: the easy view, every field of its forms.
pub const DEFAULT: u8 = 4;

pub fn clamp(level: u8) -> u8 {
    level.clamp(LOWEST, HIGHEST)
}

/// The terminal view: the command line and its output over the whole window, nothing else.
pub fn terminal(level: u8) -> bool {
    level == 0
}

/// The easy view (one list, one large button per task) instead of the full view.
pub fn easy_view(level: u8) -> bool {
    level >= 4
}

/// The command line and the output of what was run, in the full view.
pub fn command_line(level: u8) -> bool {
    level <= 2
}

/// The timeline of recorded changes, in the full view.
pub fn timeline(level: u8) -> bool {
    (1..=3).contains(&level)
}

/// A picture beside every menu line.
pub fn menu_pictures(level: u8) -> bool {
    level >= 2
}

/// Forms ask only what must be answered; every other field takes its default.
pub fn only_required_fields(level: u8) -> bool {
    level >= 5
}

pub fn name(level: u8) -> &'static str {
    match clamp(level) {
        0 => "0 - Terminal",
        1 => "1 - Micromanagement",
        2 => "2 - Detailed",
        3 => "3 - Balanced",
        4 => "4 - Friendly",
        _ => "5 - Very friendly",
    }
}

/// What the level shows and asks, in words, for the Settings dialog.
pub fn describe(level: u8) -> &'static str {
    match clamp(level) {
        0 => {
            "The terminal view: only the command line and what it answers, over the whole              window. Type help to see the commands; the pages, the menu and the timeline              are hidden."
        }
        1 => {
            "Everything is shown and typed. The full view with the command line and its \
             output, the timeline and every page; plain menu text without pictures; every \
             field of every form."
        }
        2 => {
            "The full view with the command line, the timeline and every page; pictures \
             in the menu; every field of every form."
        }
        3 => {
            "The full view without the command line: pages, context and timeline, all \
             worked with the mouse; pictures in the menu; every field of every form."
        }
        4 => {
            "The easy view: one list and a large picture button for each task. Choices \
             are picked from pictures; every field of every form is still asked."
        }
        _ => {
            "The easy view with the least typing: a form asks only what must be answered \
             and takes the defaults for everything else. Pick from pictures, press a button."
        }
    }
}

/// The level a settings file holds: a line `friendliness=3`, or the older `interface=simple`
/// (the easy view) or `interface=detailed`.
pub fn from_settings(text: &str) -> Option<u8> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        let value = value.trim();
        match key.trim() {
            "friendliness" => value.parse::<u8>().ok().map(clamp),
            "interface" => match value {
                "simple" => Some(DEFAULT),
                "detailed" => Some(2),
                _ => None,
            },
            _ => None,
        }
    })
}

/// Everything the Settings dialog sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub level: u8,
    /// Whether the home of the easy view shows a cartoon.
    pub cartoons: bool,
}

/// Whether the cartoons are wanted: they are, unless the file has a line `cartoons=off`.
pub fn cartoons_from_settings(text: &str) -> bool {
    !text.lines().any(|line| {
        line.split_once('=').is_some_and(|(key, value)| {
            key.trim() == "cartoons" && matches!(value.trim(), "off" | "no" | "false" | "0")
        })
    })
}

pub fn settings_text(settings: Settings) -> String {
    format!(
        "friendliness={}\ncartoons={}\n",
        clamp(settings.level),
        if settings.cartoons { "on" } else { "off" }
    )
}

/// The form with only the fields that must be answered, or none when that would change
/// nothing (every field is required) or leave nothing to ask (none is).
pub fn required_only(form: &ActionForm) -> Option<ActionForm> {
    let fields = form.fields();
    if fields.iter().all(|field| field.required) || fields.iter().all(|field| !field.required) {
        return None;
    }
    let mut reduced = form.clone();
    reduced.args.retain(|arg| match arg {
        FormArg::Field(field) => field.required,
        FormArg::Fixed(_) => true,
    });
    Some(reduced)
}

/// The command of the whole form for the values of its required fields: every other field
/// takes its default.
pub fn line_with_defaults(form: &ActionForm, required: &[String]) -> Option<String> {
    let mut asked = required.iter();
    let values = form
        .fields()
        .into_iter()
        .map(|field| {
            if field.required {
                asked.next().cloned()
            } else {
                Some(field.default.clone())
            }
        })
        .collect::<Option<Vec<_>>>()?;
    form.command_line(&values).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_eqms_demo::view_model::{FieldArg, FieldKind, FormField};

    fn field(label: &str, required: bool, default: &str, arg: FieldArg) -> FormArg {
        FormArg::Field(FormField {
            label: label.to_owned(),
            arg,
            kind: FieldKind::Text,
            default: default.to_owned(),
            required,
        })
    }

    #[test]
    fn each_level_shows_a_little_less_and_asks_a_little_less() {
        // Levels 0 and 1 have no menu pictures, 2 to 5 have them.
        assert!(!menu_pictures(0) && !menu_pictures(1) && (2..=5).all(menu_pictures));
        // The terminal has only the command line; then the command line goes first, then
        // the timeline, then the whole full view.
        assert!(terminal(0) && !terminal(1));
        assert!(command_line(0) && command_line(1) && command_line(2) && !command_line(3));
        assert!(!timeline(0) && timeline(1) && timeline(3) && !timeline(4));
        assert!(!easy_view(3) && easy_view(4) && easy_view(5));
        // Only the last level stops asking for optional fields.
        assert!(!only_required_fields(4) && only_required_fields(5));
        assert_eq!(clamp(0), 0);
        assert_eq!(clamp(9), 5);
        assert!((0..=5).all(
            |level| !describe(level).is_empty() && name(level).starts_with(&level.to_string())
        ));
    }

    #[test]
    fn the_settings_file_holds_the_level() {
        let three = Settings {
            level: 3,
            cartoons: true,
        };
        assert_eq!(from_settings(&settings_text(three)), Some(3));
        // The cartoons are on unless the file says otherwise.
        assert!(cartoons_from_settings(&settings_text(three)));
        assert!(cartoons_from_settings(""));
        assert!(cartoons_from_settings("friendliness=2"));
        let off = Settings {
            cartoons: false,
            ..three
        };
        assert!(!cartoons_from_settings(&settings_text(off)));
        assert_eq!(from_settings(&settings_text(off)), Some(3));
        assert_eq!(from_settings("x=1\n friendliness = 5 \n"), Some(5));
        assert_eq!(from_settings("friendliness=9"), Some(5));
        assert_eq!(from_settings("interface=simple"), Some(DEFAULT));
        assert_eq!(from_settings("interface=detailed"), Some(2));
        assert_eq!(from_settings(""), None);
        assert_eq!(from_settings("friendliness=loud"), None);
    }

    #[test]
    fn a_form_asks_only_what_must_be_answered_and_defaults_the_rest() {
        let form = ActionForm {
            label: "Detection".to_owned(),
            verb: "easy-detection".to_owned(),
            args: vec![
                FormArg::Fixed("q-1".to_owned()),
                field("Technique", true, "", FieldArg::Positional),
                field("Sample", false, "5", FieldArg::Option("sample")),
                field("Note", false, "", FieldArg::Option("note")),
            ],
        };
        let reduced = required_only(&form).unwrap();
        assert_eq!(reduced.fields().len(), 1);
        let line = line_with_defaults(&form, &["X-ray".to_owned()]).unwrap();
        assert_eq!(line, "easy-detection q-1 X-ray --sample=5");
        // Nothing to leave out, or nothing that must be asked: the form stays as it is.
        let all = ActionForm {
            args: vec![field("A", true, "", FieldArg::Positional)],
            ..form.clone()
        };
        assert!(required_only(&all).is_none());
        let none = ActionForm {
            args: vec![field("A", false, "", FieldArg::Positional)],
            ..form
        };
        assert!(required_only(&none).is_none());
    }
}
