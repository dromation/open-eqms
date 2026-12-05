//! Draws one page View Model in the window: KPI cards, the page's action buttons, its
//! tables, the detail of the selected record and its findings. It decides nothing about the
//! content; a click is turned into a message for the window's event loop.

use crate::menu::page_link;
use crate::{browser_line, cell_text, fill_table, label, muted, section, tone_colour, Msg};
use fltk::{
    app,
    browser::HoldBrowser,
    button::Button,
    enums::{Align, Color, Font, FrameType},
    frame::Frame,
    group::Flex,
    prelude::*,
};
use open_eqms_demo::view_model::{Page, Tone};

/// What a table line stands for.
#[derive(Clone, Debug, PartialEq)]
pub struct RowClick {
    pub id: String,
    /// The page the row points to, when one of its cells is a `page ...` command.
    pub link: Option<(String, Option<String>)>,
}

#[derive(Default)]
pub struct PageShown {
    /// Per table, the click of every browser line (line 1 is the header).
    pub tables: Vec<Vec<Option<RowClick>>>,
    /// The command behind every action button.
    pub actions: Vec<String>,
    /// The browser of every table, for tests that click them.
    #[cfg(test)]
    pub browsers: Vec<HoldBrowser>,
}

/// Button labels treat `&` and `@` specially.
fn button_label(text: &str) -> String {
    text.replace('&', "&&").replace('@', "@@")
}

/// Height for a browser of `lines` lines, at most `most` before it scrolls, with room for
/// the horizontal scrollbar that wide tables get.
fn row_height(lines: usize, most: usize) -> i32 {
    (lines.clamp(2, most) as i32) * 18 + 28
}

fn kpi_cards(root: &mut Flex, page: &Page) {
    if page.kpis.is_empty() {
        return;
    }
    let mut row = Flex::default().row();
    row.set_pad(6);
    for kpi in &page.kpis {
        let mut card = Flex::default().column();
        card.set_frame(FrameType::BorderBox);
        card.set_margin(3);
        card.set_pad(0);
        card.set_color(Color::White);
        let mut value = Frame::default().with_label(&kpi.value);
        value.set_label_size(19);
        value.set_label_font(Font::HelveticaBold);
        value.set_label_color(tone_colour(kpi.tone));
        value.set_align(Align::Inside | Align::Clip);
        // Captions wrap: six cards across the centre leave about 110 pixels each.
        let mut name = Frame::default().with_label(&kpi.label);
        name.set_label_size(11);
        name.set_align(Align::Inside | Align::Wrap | Align::Clip);
        name.set_tooltip(&kpi.foot);
        let mut foot = Frame::default().with_label(&kpi.foot);
        foot.set_label_size(10);
        foot.set_label_color(muted());
        foot.set_align(Align::Inside | Align::Wrap | Align::Clip);
        card.fixed(&name, 28);
        card.fixed(&foot, 26);
        card.end();
    }
    row.end();
    root.fixed(&row, 86);
}

fn action_buttons(root: &mut Flex, sender: app::Sender<Msg>, page: &Page, shown: &mut PageShown) {
    if page.actions.is_empty() {
        return;
    }
    let mut row = Flex::default().row();
    row.set_pad(4);
    // The window always shows the menu, so a button that only prints it is left out.
    let offered = page
        .actions
        .iter()
        .filter(|action| action.command != "navigation");
    for (index, action) in offered.enumerate() {
        let mut button = Button::default().with_label(&button_label(&action.label));
        button.set_label_size(12);
        button.set_tooltip(&action.command);
        button.emit(sender, Msg::PageAction(index));
        let width = (action.label.chars().count() as i32 * 7 + 22).min(180);
        row.fixed(&button, width);
        shown.actions.push(action.command.clone());
    }
    Frame::default();
    row.end();
    root.fixed(&row, 26);
}

/// Rebuilds the page area. `root` must be a column Flex; it is emptied first. The row of
/// the `selected` record stays highlighted and in view after the rebuild a click causes.
pub fn fill(
    root: &mut Flex,
    sender: app::Sender<Msg>,
    page: &Page,
    selected: Option<&str>,
) -> PageShown {
    let mut shown = PageShown::default();
    // Selected after layout: a browser without a size yet would scroll its header away.
    let mut highlighted = Vec::<(HoldBrowser, i32)>::new();
    root.clear();
    root.begin();
    kpi_cards(root, page);
    action_buttons(root, sender, page, &mut shown);

    for (table_index, table) in page.tables.iter().enumerate() {
        let heading = section(&table.title);
        root.fixed(&heading, 18);
        let mut browser = HoldBrowser::default();
        browser.set_callback(move |browser| {
            sender.send(Msg::PageRow(table_index, browser.value()));
        });
        let ids = fill_table(&mut browser, table);
        if let Some(index) = ids
            .iter()
            .position(|id| id.is_some() && id.as_deref() == selected)
        {
            highlighted.push((browser.clone(), index as i32 + 1));
        }
        let clicks =
            ids.iter()
                .enumerate()
                .map(|(line, id)| {
                    let id = id.clone()?;
                    // Line 0 is the header, so data line n is table row n - 1.
                    let link = table.rows.get(line.checked_sub(1)?).and_then(|row| {
                        row.cells.iter().find_map(|cell| page_link(cell_text(cell)))
                    });
                    Some(RowClick { id, link })
                })
                .collect();
        shown.tables.push(clicks);
        #[cfg(test)]
        shown.browsers.push(browser.clone());
        // The first table takes the free space; later ones are as tall as they need.
        if table_index > 0 {
            root.fixed(&browser, row_height(table.rows.len() + 1, 8));
        }
    }

    if let Some(detail) = &page.detail {
        let heading = section(&detail.title);
        root.fixed(&heading, 18);
        let mut browser = HoldBrowser::default();
        browser.set_column_widths(&[240, 900]);
        browser.set_column_char('\t');
        for (name, value) in &detail.fields {
            let colour = match value {
                open_eqms_demo::view_model::Cell::Pill(_, tone) => Some(tone_colour(*tone)),
                _ => None,
            };
            browser.add(&browser_line(&[
                (name.clone(), Some(muted()), false),
                (cell_text(value).to_owned(), colour, false),
            ]));
        }
        root.fixed(&browser, row_height(detail.fields.len(), 7));
    }

    if !page.findings.is_empty() {
        let mut browser = HoldBrowser::default();
        let mut lines = 0;
        for finding in &page.findings {
            browser.add(&format!(
                "@C{}@b@.FINDING: {} {}",
                tone_colour(Tone::Red).bits(),
                finding.items.len(),
                finding.title
            ));
            for item in &finding.items {
                browser.add(&format!("@.    {item}"));
            }
            lines += 1 + finding.items.len();
        }
        root.fixed(&browser, row_height(lines, 6));
    }

    // A page with no table still needs something to take the free space.
    if page.tables.is_empty() {
        label("", 12, false);
    }
    root.end();
    root.layout();
    for (mut browser, line) in highlighted {
        browser.select(line);
        if line > 8 {
            browser.middle_line(line);
        } else {
            browser.top_line(1);
        }
    }
    shown
}
