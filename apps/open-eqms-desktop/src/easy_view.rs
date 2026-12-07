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
use open_eqms_demo::icons;
use open_eqms_demo::view_model::{ActionForm, Cell, Tone, Worksheet, EASY_AREAS};

pub struct EasyWidgets {
    pub root: Flex,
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
        "Instruction" => "document",
        "Training" => "training",
        "New order" | "New maintenance" => "new",
        "Report production" | "Order status" | "Maintenance status" => "progress",
        "Set target" => "rank",
        "Record value" => "pencil",
        "New study" | "New claim" => "new",
        "Step status" => "progress",
        "Claim cause" => "branch",
        "Add member" => "person",
        "Close claim" => "check",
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
            button.set_image(icon(area_icon(id), 28, icons::INK));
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
        root.fixed(&chart_box, 0);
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
    ) -> EasyShown {
        for (index, button) in self.areas.iter_mut().enumerate() {
            let on = index == area;
            button.set_color(if on {
                tone_colour(Tone::Blue)
            } else {
                Color::BackGround
            });
            button.set_label_color(if on { Color::White } else { Color::Foreground });
            let (id, _) = EASY_AREAS[index];
            button.set_image(icon(
                area_icon(id),
                28,
                if on { "#ffffff" } else { icons::INK },
            ));
            button.redraw();
        }
        let mut shown = EasyShown {
            rows: fill_table(&mut self.table, &worksheet.table),
            forms: Vec::new(),
        };
        self.hint.set_label(&worksheet.hint);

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

        self.chart_box.clear();
        self.chart_box.begin();
        let chart_height = crate::page_view::charts(&mut self.chart_box, &worksheet.charts);
        self.chart_box.end();
        self.chart_box.layout();
        self.root.fixed(&self.chart_box, chart_height);

        self.buttons.clear();
        self.buttons.begin();
        // Two rows, so every label stays readable: the analysis above, what follows below.
        let per_row = worksheet.buttons.len().div_ceil(2).max(1);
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
            button.set_image(icon(task_icon(offered.label), 24, ink));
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
