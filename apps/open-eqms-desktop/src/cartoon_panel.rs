//! The cartoons in a panel of their own at the very bottom, beside the command line, in the
//! window and in the browser. The panel changes with time, not with what is being done, and
//! takes nothing from the columns of the work; it can be hidden (Settings brings it back). The
//! pictures are the owner's own pack; without it there is no panel.

use crate::easy_view::{caption, cartoon_file, cartoon_frame, cartoon_picture, words_fit};
use crate::{label, muted, plain, Msg};
use fltk::{app, button::Button, enums::Align, group::Flex, prelude::*};
use open_eqms_demo::brand::base64;
use open_eqms_demo::cartoons::{bubbles, Cartoon};
use std::fmt::Write as _;

/// How often another cartoon comes, in seconds.
pub const EVERY: f64 = 90.0;

/// The side of the square the cartoon is drawn in: as high as the panel.
pub const SIDE: i32 = 140;

/// The room beside the picture for its theme, or for its words when its bubbles are too small.
pub const CAPTION_WIDTH: i32 = 250;
pub const CAPTION: i32 = SIDE - 24 - 4;

/// The size of the panel.
pub const HEIGHT: i32 = SIDE;
pub const WIDTH: i32 = SIDE + 6 + CAPTION_WIDTH;

/// What stands in the bubbles when the words are under the picture.
const NUMBERS: [&str; 2] = ["1", "2"];
const ELLIPSIS: [&str; 1] = ["..."];

pub struct CartoonPanel {
    pub root: Flex,
    sender: app::Sender<Msg>,
    shown: Option<&'static Cartoon>,
}

impl CartoonPanel {
    /// The empty panel, as the next child of the group being built.
    pub fn build(sender: app::Sender<Msg>) -> Self {
        let mut root = Flex::default().row();
        root.set_pad(6);
        root.end();
        root.hide();
        Self {
            root,
            sender,
            shown: None,
        }
    }

    /// Draws this cartoon, or hides the panel when there is none to show. Says whether the
    /// panel is shown.
    pub fn fill(&mut self, cartoon: Option<&'static Cartoon>) -> bool {
        let Some(cartoon) = cartoon else {
            self.root.hide();
            return false;
        };
        if !self.shown.is_some_and(|shown| std::ptr::eq(shown, cartoon)) {
            let Some(picture) = cartoon_picture(cartoon) else {
                self.root.hide();
                return false;
            };
            let sender = self.sender;
            self.root.clear();
            self.root.begin();
            // Words that cannot be read in the bubbles go under the picture.
            let inside = words_fit(cartoon, SIDE);
            let marks: &'static [&'static str] = match (inside, cartoon.says.len()) {
                (true, _) => cartoon.says,
                (false, 1) => &ELLIPSIS,
                (false, _) => &NUMBERS,
            };
            let frame = cartoon_frame(picture, cartoon, marks);
            self.root.fixed(&frame, SIDE);
            let mut beside = Flex::default().column();
            beside.set_pad(4);
            if inside {
                let mut theme = label(cartoon.theme, 13, true);
                theme.set_label_color(muted());
                theme.set_align(Align::Center | Align::Inside);
            } else {
                let (size, lines) = caption(cartoon.says, CAPTION_WIDTH, CAPTION);
                let mut words = label(&plain(&lines.join("\n")), size, true);
                words.set_align(Align::Center | Align::Inside);
            }
            let mut buttons = Flex::default().row();
            buttons.set_pad(4);
            for (text, tip, msg) in [
                ("Next", "Another cartoon", Msg::NextCartoon),
                (
                    "Bigger",
                    "Look at it in a window of its own",
                    Msg::EnlargeCartoon,
                ),
                (
                    "Hide",
                    "No cartoons; Settings brings them back",
                    Msg::HideCartoon,
                ),
            ] {
                let mut button = Button::default().with_label(text);
                button.set_tooltip(tip);
                button.set_label_size(12);
                button.clear_visible_focus();
                button.emit(sender, msg);
            }
            buttons.end();
            beside.fixed(&buttons, 24);
            beside.end();
            self.root.end();
            self.shown = Some(cartoon);
        }
        self.root.show();
        self.root.layout();
        true
    }
}

/// The panel of a browser page: the picture inside the page itself, the words over its
/// bubbles, and a cross that hides it. No script. `None` without the picture.
pub fn html(cartoon: &Cartoon) -> Option<String> {
    let picture = base64(&std::fs::read(cartoon_file(cartoon)?).ok()?);
    // The bubbles are small in the panel: they hold a number, the words are read below.
    let mut words = String::new();
    let many = cartoon.says.len() > 1;
    for (index, place) in bubbles(cartoon.image)
        .iter()
        .take(cartoon.says.len())
        .enumerate()
    {
        let mark = if many {
            (index + 1).to_string()
        } else {
            "...".to_owned()
        };
        let _ = write!(
            words,
            "<div class=\"skec-b\" style=\"left:{}%;top:{}%;width:{}%;height:{}%\">{mark}</div>",
            place.x, place.y, place.width, place.height
        );
    }
    let mut said = String::new();
    for (index, line) in cartoon.says.iter().enumerate() {
        let mark = if many {
            format!("{}: ", index + 1)
        } else {
            String::new()
        };
        let _ = write!(said, "<div class=\"skec-s\">{mark}{}</div>", escape(line));
    }
    Some(format!(
        "<style>body{{padding-bottom:160px}}\
         .skec{{position:fixed;left:0;right:0;bottom:0;height:152px;box-sizing:border-box;padding:5px 10px;display:flex;align-items:center;gap:14px;background:#fff;color:#111;border-top:1px solid #999;z-index:20}}\
         .skec-p{{position:relative;flex:none;width:140px;height:140px}}.skec-p img{{width:100%;height:100%;display:block}}\
         .skec-b{{position:absolute;display:flex;align-items:center;justify-content:center;overflow:hidden;font:bold 11px sans-serif;color:#1e1e1e;box-sizing:border-box;padding:1px}}\
         .skec p{{margin:6px 0 0;font:bold 12px sans-serif;color:#777}}.skec-s{{font:bold 14px/1.4 sans-serif}}\
         .skec label{{cursor:pointer;margin:0}}.skec .skec-x{{position:absolute;right:10px;top:6px;font:bold 18px sans-serif}}\
         .skec-c{{display:flex;align-items:center;gap:8px;margin-top:6px}}.skec-c form{{display:inline}}.skec-c button,.skec .skec-more{{display:inline-block;font:12px sans-serif;border:1px solid #999;border-radius:4px;background:#fff;color:#111;padding:2px 10px;cursor:pointer}}\
         #skec-off,#skec-big{{display:none}}#skec-off:checked~.skec{{display:none}}body:has(#skec-off:checked){{padding-bottom:0}}\
         #skec-big:checked~.skec{{height:min(82vh,500px)}}#skec-big:checked~.skec .skec-p{{width:min(78vh,480px);height:min(78vh,480px)}}#skec-big:checked~.skec .skec-b{{font-size:34px}}\
         @media print{{.skec{{display:none}}body{{padding-bottom:0}}}}</style>\
         <input type=\"checkbox\" id=\"skec-off\"><input type=\"checkbox\" id=\"skec-big\"><aside class=\"skec\">\
         <label class=\"skec-x\" for=\"skec-off\" title=\"Hide\">&times;</label>\
         <div class=\"skec-p\"><img src=\"data:image/png;base64,{picture}\" alt=\"\">{words}</div><div>{said}<p>{}</p>\
         <div class=\"skec-c\"><form method=\"post\" action=\"__SKEC_NEXT__\"><input type=\"hidden\" name=\"back\" value=\"__SKEC_BACK__\"><button>Next</button></form>\
         <label class=\"skec-more\" for=\"skec-big\">Bigger / smaller</label></div></div></aside>",
        escape(cartoon.theme)
    ))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A development aid: `OPEN_EQMS_PANEL_PAGE=<file.html> cargo test -p open-eqms-desktop
    /// writes_a_page -- --ignored` writes a page with the panel, to look at in a browser.
    #[test]
    #[ignore = "writes a page to look at; set OPEN_EQMS_PANEL_PAGE and OPEN_EQMS_CARTOONS"]
    fn writes_a_page_with_the_panel() {
        let target = std::env::var("OPEN_EQMS_PANEL_PAGE").expect("OPEN_EQMS_PANEL_PAGE");
        let panel = html(open_eqms_demo::cartoons::cartoon_for(4)).expect("the picture pack");
        let page =
            format!("<!doctype html><meta charset=\"utf-8\"><body><h1>Page</h1>{panel}</body>");
        std::fs::write(target, page).unwrap();
    }
}
