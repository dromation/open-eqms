//! Draws the easy view: a list, the selected line in plain words, and one large button per
//! task. It decides nothing; the demo says which buttons apply and what each one asks for.

use crate::{
    browser_line, cell_text, fill_table, find_row, icon, label, muted, section, tone_colour, Msg,
};
use fltk::{
    app,
    browser::HoldBrowser,
    button::Button,
    enums::{Align, Color, Font},
    group::Flex,
    input::Input,
    prelude::*,
};
use open_eqms_demo::cartoons::Cartoon;
use open_eqms_demo::icons;
use open_eqms_demo::pictures;
use open_eqms_demo::view_model::{ActionForm, Cell, Chart, Tone, Worksheet, EASY_AREAS};

pub struct EasyWidgets {
    pub root: Flex,
    heading: fltk::frame::Frame,
    area_row: Flex,
    areas: Vec<Button>,
    hint: fltk::frame::Frame,
    pub find: Input,
    pub table: HoldBrowser,
    chart_box: Flex,
    detail: HoldBrowser,
    buttons: Flex,
}

/// The icon of each area of the easy view.
fn area_icon(area: &str) -> &'static str {
    match area {
        "home" => "home",
        "operations" => "gear",
        "production" => "factory",
        "maintenance" => "wrench",
        "kpi" => "rank",
        "spc" => "chart",
        "msa" => "gauge-pin",
        "claims" => "truck",
        "activity" => "noise",
        _ => "warning",
    }
}

/// The size of the name and of the picture of an area on a button `wide` pixels wide: the
/// largest that still fit beside each other.
fn area_fit(name: &str, wide: i32) -> (i32, i32) {
    const CHOICES: [(i32, i32); 4] = [(15, 28), (14, 22), (13, 18), (11, 16)];
    CHOICES
        .into_iter()
        .find(|(size, side)| {
            fltk::draw::set_font(Font::Helvetica, *size);
            fltk::draw::measure(name, false).0 + side + 8 <= wide
        })
        .unwrap_or(CHOICES[CHOICES.len() - 1])
}

/// The icon of each task of the easy view.
pub(crate) fn task_icon(button: &str) -> &'static str {
    match button {
        "New item" => "new",
        "New risk" => "warning",
        "Add cause" => "branch",
        "Prevention" => "shield",
        "Detection" => "eye",
        "Existing check" => "link",
        "Control" => "chart",
        "New action" => "action",
        "Action status" => "progress",
        "Instruction" | "PDF report" | "Batch report" => "document",
        "Training" => "training",
        "New order" | "New maintenance" => "new",
        "Report production" | "Order status" | "Maintenance status" => "progress",
        "Report scrap" => "crack",
        "Report downtime" | "Report shift" => "clock",
        "Set target" => "rank",
        "Record value" => "pencil",
        "New study" | "New claim" => "new",
        "Step status" => "progress",
        "Claim cause" => "branch",
        "Add member" => "person",
        "Close claim" | "Record decision" => "check",
        "Issue notice" => "warning",
        "New activity" => "new",
        "Trace to claim" => "link",
        _ => "pencil",
    }
}

#[derive(Default)]
pub struct EasyShown {
    /// The record id behind every line of the list (line 1 is the header).
    pub rows: Vec<Option<String>>,
    /// The form behind every button.
    pub forms: Vec<Option<ActionForm>>,
}

impl EasyWidgets {
    pub fn build(sender: app::Sender<Msg>) -> Self {
        let mut root = Flex::default().column();
        root.set_pad(6);
        let heading = label("What do you want to do?", 22, true);
        root.fixed(&heading, 32);
        // One large picture button for each area; the one shown is pressed in.
        let mut area_row = Flex::default().row();
        area_row.set_pad(6);
        let mut areas = Vec::new();
        for (index, (id, name)) in EASY_AREAS.iter().enumerate() {
            let mut button = Button::default().with_label(name);
            button.set_label_size(15);
            match pictures::easy_picture(id).and_then(|name| crate::picture(&name, 28)) {
                Some(image) => button.set_image(Some(image)),
                None => button.set_image(icon(area_icon(id), 28, &pictures::easy_colour(id))),
            }
            button.set_align(Align::ImageNextToText);
            button.emit(sender, Msg::EasyArea(index));
            areas.push(button);
        }
        area_row.end();
        root.fixed(&area_row, 46);
        let hint = label("", 14, false);
        root.fixed(&hint, 20);
        let (find_line, find) = find_row(sender);
        root.fixed(&find_line, 26);
        let mut table = HoldBrowser::default();
        table.set_callback(move |browser| sender.send(Msg::EasyRow(browser.value())));
        // The charts of the selected line, when it has any; no height otherwise.
        let mut chart_box = Flex::default().column();
        chart_box.set_pad(2);
        chart_box.end();
        // (A fixed size of 0 would make it flexible and take half the room of the list.)
        root.fixed(&chart_box, 1);
        let mut buttons = Flex::default().column();
        buttons.set_pad(4);
        buttons.end();
        root.fixed(&buttons, 84);
        let heading = section("SELECTED LINE");
        root.fixed(&heading, 18);
        let detail = HoldBrowser::default();
        root.fixed(&detail, 210);
        root.end();
        EasyWidgets {
            root,
            heading,
            area_row,
            areas,
            hint,
            find,
            table,
            chart_box,
            detail,
            buttons,
        }
    }

    pub fn fill(
        &mut self,
        sender: app::Sender<Msg>,
        worksheet: &Worksheet,
        area: usize,
        news: Option<&[String]>,
    ) -> EasyShown {
        let gaps = self.area_row.pad() * (EASY_AREAS.len() as i32 - 1);
        let wide = (self.root.w() - gaps) / EASY_AREAS.len() as i32;
        for (index, button) in self.areas.iter_mut().enumerate() {
            let on = index == area;
            button.set_color(if on {
                tone_colour(Tone::Blue)
            } else {
                Color::BackGround
            });
            button.set_label_color(if on { Color::White } else { Color::Foreground });
            let (id, name) = EASY_AREAS[index];
            let colour = pictures::easy_colour(id);
            let (size, side) = area_fit(name, wide);
            button.set_label_size(size);
            match pictures::easy_picture(id).and_then(|name| crate::picture(&name, side)) {
                Some(image) => button.set_image(Some(image)),
                None => button.set_image(icon(
                    area_icon(id),
                    side,
                    if on { "#ffffff" } else { &colour },
                )),
            }
            button.redraw();
        }
        let mut shown = EasyShown {
            rows: fill_table(&mut self.table, &worksheet.table),
            forms: Vec::new(),
        };
        self.hint.set_label(&worksheet.hint);
        self.hint.set_tooltip(&worksheet.hint);

        self.detail.clear();
        self.detail.set_column_widths(&[180, 1100]);
        self.detail.set_column_char('\t');
        for (name, value) in worksheet.detail.iter().flat_map(|detail| &detail.fields) {
            let colour = match value {
                Cell::Pill(_, tone) => Some(tone_colour(*tone)),
                _ => None,
            };
            self.detail.add(&browser_line(&[
                (name.clone(), Some(muted()), false),
                (cell_text(value).to_owned(), colour, false),
            ]));
        }

        let space = self.root.h();
        let tight = space < TIGHT;
        self.chart_box.clear();
        self.chart_box.begin();
        let mut chart_height = if worksheet.charts.len() == 2
            && worksheet.charts.iter().all(|chart| chart.graph.is_none())
        {
            side_by_side(&mut self.chart_box, &worksheet.charts, tight)
        } else {
            crate::page_view::charts(&mut self.chart_box, sender, &worksheet.charts)
        };
        let drawn = news.map_or(0, |news| draw_news(&mut self.chart_box, news));
        chart_height += drawn;
        self.chart_box.end();
        // The gaps between what was drawn are part of its height.
        chart_height += self.chart_box.pad() * (self.chart_box.children() - 1).max(0);
        self.chart_box.layout();
        self.root.fixed(&self.chart_box, chart_height.max(1));

        self.buttons.clear();
        self.buttons.begin();
        // Up to four stand in one row; more take two, so every label stays readable: the
        // analysis above, what follows below.
        let lines = if worksheet.buttons.len() > 4 { 2 } else { 1 };
        let per_row = worksheet.buttons.len().div_ceil(lines).max(1);
        let mut row = Flex::default().row();
        for (index, offered) in worksheet.buttons.iter().enumerate() {
            if index > 0 && index % per_row == 0 {
                row.end();
                row = Flex::default().row();
            }
            let mut button = Button::default().with_label(offered.label);
            button.set_label_size(14);
            button.emit(sender, Msg::Easy(index));
            match &offered.form {
                Some(form) => button.set_tooltip(&form.label),
                None => button.deactivate(),
            }
            let ink = if offered.suggested {
                "#ffffff"
            } else {
                icons::INK
            };
            match pictures::task_picture(offered.label).and_then(|name| crate::picture(name, 24)) {
                Some(image) => button.set_image(Some(image)),
                None => button.set_image(icon(task_icon(offered.label), 24, ink)),
            }
            button.set_align(Align::ImageNextToText);
            if offered.suggested {
                button.set_color(tone_colour(Tone::Blue));
                button.set_label_color(Color::White);
                button.set_label_font(Font::HelveticaBold);
            }
            shown.forms.push(offered.form.clone());
        }
        row.end();
        self.buttons.end();
        self.buttons.layout();
        // One row of buttons is one row high; none is no room at all.
        let rows = worksheet.buttons.len().div_ceil(per_row) as i32;
        self.root.fixed(&self.buttons, (rows * 42).max(1));

        // What is left after the fixed parts is shared by the list and the selected line. In a
        // low window the question above the areas goes first, then the selected line shrinks.
        let fixed = |heading: i32| heading + 46 + 20 + 26 + 18 + chart_height + rows * 42 + 42;
        let heading = if space - fixed(32) - LEAST_DETAIL >= LEAST_LIST {
            32
        } else {
            0
        };
        if heading > 0 {
            self.heading.show();
        } else {
            self.heading.hide();
        }
        self.root.fixed(&self.heading, heading);
        self.root.fixed(&self.area_row, if tight { 40 } else { 46 });
        // The news need the room: the selected line is then a shorter list.
        let most = if drawn > 0 { 110 } else { 210 };
        let detail = (space - fixed(heading) - LIST).clamp(LEAST_DETAIL, most);
        self.root.fixed(&self.detail, detail);
        self.root.layout();

        // Selected after layout, so the list does not scroll its header away.
        let selected = worksheet.selected.as_deref();
        if let Some(index) = shown
            .rows
            .iter()
            .position(|id| id.is_some() && id.as_deref() == selected)
        {
            let line = index as i32 + 1;
            self.table.select(line);
            if line > 8 {
                self.table.middle_line(line);
            } else {
                self.table.top_line(1);
            }
        }
        shown
    }
}

/// Below this height the easy view draws its charts and areas lower.
const TIGHT: i32 = 640;
/// The height the list is given when there is room, and the least of it and of the selected
/// line.
const LIST: i32 = 160;
const LEAST_LIST: i32 = 90;
const LEAST_DETAIL: i32 = 60;

/// The two charts of a line beside each other: the list above needs the height. Their height.
fn side_by_side(root: &mut Flex, charts: &[Chart], tight: bool) -> i32 {
    let high = if tight { 76 } else { 104 };
    let mut row = Flex::default().row();
    row.set_pad(8);
    for chart in charts {
        let mut column = Flex::default().column();
        let heading = section(&chart.title);
        column.fixed(&heading, 18);
        crate::page_view::chart_widget(chart);
        column.end();
    }
    row.end();
    root.fixed(&row, 18 + high);
    18 + high
}

/// The folders the pictures of the cartoons may be in: the one the variable names, `cartoons`
/// beside the program, `cartoons` where the program was started.
fn cartoon_folders() -> Vec<std::path::PathBuf> {
    let mut folders = Vec::new();
    if let Some(named) = std::env::var_os("OPEN_EQMS_CARTOONS").filter(|value| !value.is_empty()) {
        folders.push(std::path::PathBuf::from(named));
    }
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf))
    {
        // Windows zip or installer: beside the program.
        folders.push(dir.join("cartoons"));
        // Linux (/usr/bin + /usr/share) and a relocatable tar.gz (bin + share).
        folders.push(dir.join("../share/open-eqms/cartoons"));
        // macOS application bundle (Contents/MacOS + Contents/Resources).
        folders.push(dir.join("../Resources/cartoons"));
    }
    folders.push(std::path::PathBuf::from("/usr/share/open-eqms/cartoons"));
    folders.push(std::path::PathBuf::from("cartoons"));
    folders
}

/// The file of the picture of a cartoon, when the pack is there.
pub(crate) fn cartoon_file(cartoon: &Cartoon) -> Option<std::path::PathBuf> {
    cartoon_folders()
        .into_iter()
        .map(|folder| folder.join(format!("{}.png", cartoon.image)))
        .find(|path| path.is_file())
}

/// The picture of a cartoon, when the pack is there.
pub(crate) fn cartoon_picture(cartoon: &Cartoon) -> Option<fltk::image::PngImage> {
    cartoon_file(cartoon).and_then(|path| fltk::image::PngImage::load(path).ok())
}

/// The smallest size the words are shrunk to, so that they stay inside even a tiny bubble.
const SMALLEST: i32 = 7;

/// The room for words inside a bubble, as (x, y, width, height) from the bubble's rectangle on a
/// picture `side` pixels wide: a bubble is round, so the words keep well in from its corners.
fn bubble_room(place: &open_eqms_demo::cartoons::Bubble, side: i32) -> (i32, i32, i32, i32) {
    let part = |percent: u8| i32::from(percent) * side / 100;
    let (width, height) = (part(place.width) * 80 / 100, part(place.height) * 74 / 100);
    let x = part(place.x) + (part(place.width) - width) / 2;
    let y = part(place.y) + (part(place.height) - height) / 2;
    (x, y, width, height)
}

/// The lines of a text wrapped to a width, at the largest size (down to `SMALLEST`) at which they fit a box.
fn fit_text(text: &str, width: i32, height: i32) -> (i32, Vec<String>) {
    let mut wrapped = Vec::new();
    let mut size = SMALLEST;
    for candidate in (SMALLEST..=17).rev() {
        fltk::draw::set_font(Font::HelveticaBold, candidate);
        let mut lines = Vec::<String>::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            let longer = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if line.is_empty() || fltk::draw::width(&longer) <= f64::from(width) {
                line = longer;
            } else {
                lines.push(std::mem::take(&mut line));
                line = word.to_owned();
            }
        }
        lines.push(line);
        let fits = lines.len() as i32 * (candidate + 3) <= height
            && lines
                .iter()
                .all(|line| fltk::draw::width(line) <= f64::from(width));
        wrapped = lines;
        size = candidate;
        if fits {
            break;
        }
    }
    (size, wrapped)
}

/// A frame that draws the cartoon with its words written into the empty bubbles of the picture.
pub(crate) fn cartoon_frame(
    mut picture: fltk::image::PngImage,
    cartoon: &Cartoon,
    says: &'static [&'static str],
) -> fltk::frame::Frame {
    let room = open_eqms_demo::cartoons::bubbles(cartoon.image);
    let mut frame = fltk::frame::Frame::default();
    frame.draw(move |frame| {
        // The picture and the words share one square, whatever room the window gives the
        // frame, so the words always sit in the bubbles.
        let side = frame.w().min(frame.h()).clamp(1, CARTOON_SIDE);
        picture.scale(side, side, true, true);
        // In the middle of the room it has, whatever its width.
        let left = frame.x() + (frame.w() - side).max(0) / 2;
        picture.draw(left, frame.y(), side, side);
        fltk::draw::set_draw_color(Color::from_rgb(30, 30, 30));
        for (place, line) in room.iter().zip(says) {
            let (x, y, width, height) = bubble_room(place, side);
            let (x, y) = (left + x, frame.y() + y);
            let (size, lines) = fit_text(line, width, height);
            fltk::draw::set_font(Font::HelveticaBold, size);
            let used = lines.len() as i32 * (size + 3);
            for (index, text) in lines.iter().enumerate() {
                let top = y + (height - used) / 2 + index as i32 * (size + 3);
                fltk::draw::draw_text2(text, x, top, width, size + 3, Align::Center);
            }
        }
    });
    frame
}

/// The smallest size at which words in a bubble of the panel are still comfortable to read.
const READABLE: i32 = 9;

/// Whether every line of a cartoon can be read inside its bubble on a picture of this side.
pub(crate) fn words_fit(cartoon: &Cartoon, side: i32) -> bool {
    open_eqms_demo::cartoons::bubbles(cartoon.image)
        .iter()
        .zip(cartoon.says)
        .all(|(place, line)| {
            let (_, _, width, height) = bubble_room(place, side);
            let (size, lines) = fit_text(line, width, height);
            size >= READABLE
                && lines.len() as i32 * (size + 3) <= height
                && lines
                    .iter()
                    .all(|line| fltk::draw::width(line) <= f64::from(width))
        })
}

/// The lines of a cartoon written under its picture, each wrapped to the width, at the largest
/// size from 12 down at which they all fit the height.
pub(crate) fn caption(says: &[&str], width: i32, height: i32) -> (i32, Vec<String>) {
    let mut wrapped = (9, Vec::new());
    for size in (9..=12).rev() {
        fltk::draw::set_font(Font::HelveticaBold, size);
        let mut lines = Vec::new();
        for (index, text) in says.iter().enumerate() {
            let mut line = if says.len() > 1 {
                format!("{}:", index + 1)
            } else {
                String::new()
            };
            for word in text.split_whitespace() {
                let longer = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if line.is_empty() || fltk::draw::width(&longer) <= f64::from(width) {
                    line = longer;
                } else {
                    lines.push(std::mem::replace(&mut line, word.to_owned()));
                }
            }
            lines.push(line);
        }
        let fits = lines.len() as i32 * (size + 3) <= height;
        wrapped = (size, lines);
        if fits {
            break;
        }
    }
    wrapped
}

/// The side of the square a cartoon is drawn in.
pub(crate) const CARTOON_SIDE: i32 = 330;

/// A short break: the cartoon in a small window of its own that stays until it is closed, none
/// without the picture (a missing pack is not an error, the cartoons are a joke).
pub fn show_cartoon(cartoon: &Cartoon) -> Option<fltk::window::Window> {
    let picture = cartoon_picture(cartoon)?;
    fltk::group::Group::set_current(None::<&fltk::group::Group>);
    let mut window = fltk::window::Window::default()
        .with_size(CARTOON_SIDE + 24, CARTOON_SIDE + 100)
        .with_label("A short break");
    crate::set_window_icon(&mut window);
    let mut column = Flex::default_fill().column();
    column.set_margin(10);
    column.set_pad(6);
    let frame = cartoon_frame(picture, cartoon, cartoon.says);
    column.fixed(&frame, CARTOON_SIDE);
    let mut theme = label(cartoon.theme, 14, true);
    theme.set_label_color(muted());
    column.fixed(&theme, 22);
    let mut close = Button::default().with_label("Back to work");
    column.fixed(&close, 28);
    column.end();
    window.end();
    let mut closing = window.clone();
    close.set_callback(move |_| closing.hide());
    window.show();
    Some(window)
}

/// Draws the buzz news: what needs attention and a line of advice. The height it takes.
fn draw_news(root: &mut Flex, news: &[String]) -> i32 {
    let mut column = Flex::default().column();
    column.set_pad(2);
    let heading = section("BUZZ NEWS");
    column.fixed(&heading, 18);
    for line in news {
        let tip = line.starts_with("Tip: ");
        let mut shown = label(line, 14, false);
        shown.set_align(Align::Left | Align::Inside | Align::Clip);
        shown.set_tooltip(line);
        if tip {
            shown.set_label_color(muted());
            shown.set_label_font(Font::HelveticaItalic);
        }
        column.fixed(&shown, 22);
    }
    column.end();
    // The heading, then each line under its gap.
    let height = 18 + (22 + column.pad()) * news.len() as i32;
    root.fixed(&column, height);
    height
}

#[cfg(test)]
mod tests {
    use super::fit_text;
    use open_eqms_demo::cartoons::{bubbles, CARTOONS};

    /// Every line of every cartoon fits the room of its bubble at the smallest size the window
    /// uses, so no words run out of a bubble. The picture is drawn 330 pixels wide in the window of its own.
    #[test]
    fn every_cartoon_line_fits_its_bubble() {
        let mut too_long = Vec::new();
        for cartoon in CARTOONS {
            for (place, line) in bubbles(cartoon.image).iter().zip(cartoon.says) {
                let (_, _, width, height) = super::bubble_room(place, super::CARTOON_SIDE);
                let (size, lines) = fit_text(line, width, height);
                let fits = lines.len() as i32 * (size + 3) <= height
                    && lines
                        .iter()
                        .all(|line| fltk::draw::width(line) <= f64::from(width));
                if !fits {
                    too_long.push(format!("{}: {line}", cartoon.image));
                }
            }
        }
        assert!(too_long.is_empty(), "{too_long:#?}");
        // And they can always be read under the picture in the panel at the bottom left.
        // (One test for both: FLTK measures text on one thread at a time.)
        let (width, height) = (
            crate::cartoon_panel::CAPTION_WIDTH,
            crate::cartoon_panel::CAPTION,
        );
        for cartoon in CARTOONS {
            let (size, lines) = super::caption(cartoon.says, width, height);
            let used = lines.len() as i32 * (size + 3);
            assert!(used <= height, "{}: {used}", cartoon.image);
        }
    }
}
