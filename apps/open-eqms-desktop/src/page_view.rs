//! Draws one page View Model in the window: KPI cards, the page's action buttons, its
//! tables, the detail of the selected record and its findings. It decides nothing about the
//! content; a click is turned into a message for the window's event loop.

use crate::menu::page_link;
use crate::{browser_line, cell_text, fill_table, label, muted, section, tone_colour, Msg};
use fltk::{
    app,
    browser::HoldBrowser,
    button::Button,
    draw,
    enums::{Align, Color, Font, FrameType},
    frame::Frame,
    group::Flex,
    prelude::*,
    widget::Widget,
};
use open_eqms_demo::icons;
use open_eqms_demo::spc_model::figure;
use open_eqms_demo::view_model::{chart_range, Chart, Page, Tone};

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
    /// The record of the first row, which a page without a selection shows.
    pub first: Option<String>,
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

/// A chart drawn by hand: its lines with their names, the points joined, a signal in red.
fn chart_widget(chart: &Chart) -> Widget {
    const LEFT: i32 = 74;
    const RIGHT: i32 = 12;
    const TOP: i32 = 8;
    let chart = chart.clone();
    let mut canvas = Widget::default();
    canvas.set_tooltip(&chart.title);
    canvas.draw(move |canvas| {
        let (x, y, width, height) = (canvas.x(), canvas.y(), canvas.w(), canvas.h());
        draw::draw_box(FrameType::BorderBox, x, y, width, height, Color::White);
        draw::push_clip(x + 1, y + 1, width - 2, height - 2);
        let (low, high) = chart_range(&chart);
        // What each place is, written under the chart.
        let bottom = if chart.labels.is_empty() { TOP } else { 16 };
        let plot_height = (height - TOP - bottom) as f64;
        let to_y = |value: f64| y + TOP + ((high - value) / (high - low) * plot_height) as i32;
        let plot_width = (width - LEFT - RIGHT) as f64;
        let places = chart.places().max(1);
        let slot = plot_width / places as f64;
        let steps = chart.points.len().saturating_sub(1).max(1) as f64;
        let to_x = |index: usize| {
            if chart.bars.is_empty() {
                x + LEFT + (index as f64 / steps * plot_width) as i32
            } else {
                x + LEFT + ((index as f64 + 0.5) * slot) as i32
            }
        };
        draw::set_font(Font::Helvetica, 10);
        // Bars stand on the zero line, side by side at each place.
        if !chart.bars.is_empty() {
            let base = to_y(0.0);
            let sets = chart.bars.len() as f64;
            let width_of_bar = (slot * 0.8 / sets).max(1.0);
            for (set, series) in chart.bars.iter().enumerate() {
                draw::set_draw_color(tone_colour(series.tone));
                for (place, value) in series.values.iter().enumerate() {
                    let left = x
                        + LEFT
                        + (place as f64 * slot + slot * 0.1 + set as f64 * width_of_bar) as i32;
                    let top = to_y(value.max(0.0));
                    draw::draw_rectf(left, top, width_of_bar as i32, (base - top).max(0));
                }
            }
            draw::set_draw_color(muted());
            draw::draw_line(x + LEFT - 4, base, x + width - RIGHT, base);
            draw::draw_text2(
                &figure(high),
                x + 4,
                y + TOP - 4,
                LEFT - 10,
                14,
                Align::Left | Align::Inside,
            );
            draw::draw_text2(
                "0",
                x + 4,
                base - 7,
                LEFT - 10,
                14,
                Align::Left | Align::Inside,
            );
            // The legend, top right.
            let mut right = x + width - RIGHT;
            for series in chart.bars.iter().rev() {
                let name = series.label.replace('@', "@@");
                let wide = (name.chars().count() as i32) * 6 + 16;
                right -= wide;
                draw::set_draw_color(tone_colour(series.tone));
                draw::draw_rectf(right, y + TOP, 8, 8);
                draw::set_draw_color(muted());
                draw::draw_text2(
                    &name,
                    right + 10,
                    y + TOP - 3,
                    wide - 10,
                    14,
                    Align::Left | Align::Inside,
                );
            }
        }
        if !chart.labels.is_empty() {
            draw::set_draw_color(muted());
            draw::set_font(Font::Helvetica, 9);
            let every = places
                .div_ceil(((plot_width / 44.0) as usize).max(1))
                .max(1);
            for (place, label) in chart
                .labels
                .iter()
                .enumerate()
                .filter(|(place, _)| place % every == 0)
            {
                draw::draw_text2(
                    &label.replace('@', "@@"),
                    to_x(place) - 22,
                    y + height - bottom,
                    44,
                    bottom,
                    Align::Center | Align::Inside,
                );
            }
            draw::set_font(Font::Helvetica, 10);
        }
        for line in &chart.lines {
            let colour = tone_colour(line.tone);
            draw::set_draw_color(colour);
            let at = to_y(line.value);
            draw::set_line_style(
                if line.tone == Tone::Red {
                    draw::LineStyle::Solid
                } else {
                    draw::LineStyle::Dash
                },
                1,
            );
            draw::draw_line(x + LEFT - 4, at, x + width - RIGHT, at);
            draw::set_line_style(draw::LineStyle::Solid, 1);
            draw::draw_text2(
                &format!("{} {}", line.label, figure(line.value)).replace('@', "@@"),
                x + 4,
                at - 7,
                LEFT - 10,
                14,
                Align::Left | Align::Inside,
            );
        }
        let ink = Color::from_rgb(0x1f, 0x4e, 0x79);
        draw::set_draw_color(ink);
        draw::set_line_style(draw::LineStyle::Solid, 2);
        for index in 1..chart.points.len() {
            draw::draw_line(
                to_x(index - 1),
                to_y(chart.points[index - 1]),
                to_x(index),
                to_y(chart.points[index]),
            );
        }
        draw::set_line_style(draw::LineStyle::Solid, 1);
        for (index, point) in chart.points.iter().enumerate() {
            let flagged = chart.flagged.contains(&index);
            draw::set_draw_color(if flagged { tone_colour(Tone::Red) } else { ink });
            let radius = if flagged { 4 } else { 3 };
            draw::draw_pie(
                to_x(index) - radius,
                to_y(*point) - radius,
                2 * radius,
                2 * radius,
                0.0,
                360.0,
            );
        }
        if chart.points.is_empty() && chart.bars.is_empty() {
            draw::set_draw_color(muted());
            draw::draw_text2("no values yet", x, y, width, height, Align::Center);
        }
        draw::pop_clip();
    });
    canvas
}

/// Adds the charts to the layout, one under the other, and returns the height they take.
/// The first chart is the one to read; the spread chart beneath it can be flatter.
pub fn charts(root: &mut Flex, charts: &[Chart]) -> i32 {
    // Two charts that tell what each place along the bottom is (the activity graph) stand side
    // by side: they share the places, and the page needs the room below.
    if charts.len() == 2 && charts.iter().all(|chart| !chart.labels.is_empty()) {
        let mut headings = Flex::default().row();
        headings.set_pad(8);
        for chart in charts {
            section(&chart.title);
        }
        headings.end();
        root.fixed(&headings, 18);
        let mut row = Flex::default().row();
        row.set_pad(8);
        for chart in charts {
            chart_widget(chart);
        }
        row.end();
        root.fixed(&row, 112);
        return 18 + 112;
    }
    let mut height = 0;
    for (index, chart) in charts.iter().enumerate() {
        let heading = section(&chart.title);
        root.fixed(&heading, 18);
        let canvas = chart_widget(chart);
        let base = if !chart.bars.is_empty() {
            130
        } else if index == 0 {
            110
        } else {
            80
        };
        let tall = base + if chart.labels.is_empty() { 0 } else { 14 };
        root.fixed(&canvas, tall);
        height += 18 + tall;
    }
    height
}

fn action_buttons(root: &mut Flex, sender: app::Sender<Msg>, page: &Page, shown: &mut PageShown) {
    // The window always shows the menu, so a button that only prints it is left out.
    let offered = page
        .actions
        .iter()
        .filter(|action| action.command != "navigation")
        .collect::<Vec<_>>();
    // Where to look in one row, what to do in the next.
    let (places, tasks): (Vec<_>, Vec<_>) = offered
        .into_iter()
        .partition(|action| action.command.starts_with("page "));
    for group in [places, tasks] {
        if group.is_empty() {
            continue;
        }
        let mut row = Flex::default().row();
        row.set_pad(4);
        for action in group {
            let mut button = Button::default().with_label(&button_label(&action.label));
            button.set_label_size(12);
            let picture = match page_link(&action.command) {
                Some((page, _)) => icons::page_icon(&page),
                None => crate::easy_view::task_icon(&action.label),
            };
            if let Some(svg) = icons::svg(picture, 14, icons::INK) {
                button.set_image(fltk::image::SvgImage::from_data(&svg).ok());
                button.set_align(Align::ImageNextToText | Align::Inside);
            }
            button.set_tooltip(&action.command);
            button.emit(sender, Msg::PageAction(shown.actions.len()));
            let width = (action.label.chars().count() as i32 * 7 + 38).min(200);
            row.fixed(&button, width);
            shown.actions.push(action.command.clone());
        }
        Frame::default();
        row.end();
        root.fixed(&row, 26);
    }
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
    charts(root, &page.charts);

    // The longest table takes the free space; the others are as tall as they need.
    let longest = page.tables.iter().map(|table| table.rows.len()).max();
    let flexible = page
        .tables
        .iter()
        .position(|table| Some(table.rows.len()) == longest)
        .filter(|_| page.charts.is_empty());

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
        if table_index == 0 {
            shown.first = table.rows.first().map(|row| row.id.clone());
        }
        shown.tables.push(clicks);
        #[cfg(test)]
        shown.browsers.push(browser.clone());
        if Some(table_index) != flexible {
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
        root.fixed(&browser, row_height(lines, 4));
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
