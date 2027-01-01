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
    enums::{Align, Color, Event, Font, FrameType},
    frame::Frame,
    group::{Flex, Scroll},
    prelude::*,
    widget::Widget,
};
use open_eqms_demo::diagram::{Drawing, WORD_WIDE};
use open_eqms_demo::icons;
use open_eqms_demo::spc_model::figure;
use open_eqms_demo::view_model::{chart_range, Chart, Graph, GraphNode, Page, Tone, FEW_POINTS};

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
pub(crate) fn chart_widget(chart: &Chart) -> Widget {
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
        let scatter = chart.spread_across();
        let bottom = if chart.labels.is_empty() && scatter.is_none() {
            TOP
        } else {
            16
        };
        // A chart of bars keeps a line above the bars for its legend.
        let head = if chart.bars.is_empty() { TOP } else { TOP + 12 };
        let plot_height = (height - head - bottom) as f64;
        let to_y = |value: f64| y + head + ((high - value) / (high - low) * plot_height) as i32;
        let plot_width = (width - LEFT - RIGHT) as f64;
        let places = chart.places().max(1);
        let slot = plot_width / places as f64;
        let steps = chart.places().saturating_sub(1).max(1) as f64;
        let to_x = |index: usize| {
            if let Some(places) = &scatter {
                x + LEFT + 6 + (places[index] * (plot_width - 12.0)) as i32
            } else if chart.bars.is_empty() {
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
            // The figure at the side is the highest value, not the edge of the drawing.
            let most = chart
                .bars
                .iter()
                .flat_map(|series| series.values.iter().copied())
                .fold(0.0, f64::max);
            draw::draw_text2(
                &figure(most),
                x + 4,
                to_y(most) - 7,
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
                draw::draw_rectf(right, y + 5, 8, 8);
                draw::set_draw_color(muted());
                draw::draw_text2(
                    &name,
                    right + 10,
                    y + 2,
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
        if let Some((left, right)) = chart.across_range() {
            // The least and the most across; the points of a scatter plot are not joined.
            draw::set_draw_color(muted());
            for (value, align) in [(left, Align::Left), (right, Align::Right)] {
                draw::draw_text2(
                    &figure(value),
                    x + LEFT,
                    y + height - bottom,
                    plot_width as i32,
                    bottom,
                    align | Align::Inside,
                );
            }
        }
        draw::set_draw_color(ink);
        let joined = if scatter.is_some() {
            0
        } else {
            chart.points.len()
        };
        for index in 1..joined {
            draw::draw_line(
                to_x(index - 1),
                to_y(chart.points[index - 1]),
                to_x(index),
                to_y(chart.points[index]),
            );
        }
        // What is expected: the range as a pale band, the middle of it dashed.
        if let (false, Some(&last)) = (chart.forecast.is_empty(), chart.points.last()) {
            let from = chart.points.len() - 1;
            let mut before = (to_x(from), last, last, last);
            for (step, expected) in chart.forecast.iter().enumerate() {
                let at = to_x(from + 1 + step);
                draw::set_draw_color(Color::from_rgb(0xd6, 0xe2, 0xef));
                draw::draw_polygon3(
                    draw::Coord(before.0, to_y(before.3)),
                    draw::Coord(at, to_y(expected.high)),
                    draw::Coord(at, to_y(expected.low)),
                    draw::Coord(before.0, to_y(before.2)),
                );
                draw::set_draw_color(ink);
                draw::set_line_style(draw::LineStyle::Dash, 2);
                draw::draw_line(before.0, to_y(before.1), at, to_y(expected.value));
                draw::set_line_style(draw::LineStyle::Solid, 2);
                before = (at, expected.value, expected.low, expected.high);
            }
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
            if chart.points.len() <= FEW_POINTS {
                draw::set_draw_color(muted());
                draw::draw_text2(
                    &figure(*point),
                    to_x(index) - 30,
                    (to_y(*point) - 17).max(y + 1),
                    60,
                    12,
                    Align::Center,
                );
            }
        }
        if chart.points.is_empty() && chart.bars.is_empty() {
            draw::set_draw_color(muted());
            draw::draw_text2("no values yet", x, y, width, height, Align::Center);
        }
        draw::pop_clip();
    });
    canvas
}

const NODE_HIGH: i32 = 32;
const NODE_BETWEEN: i32 = 8;

/// Where the boxes of a graph are inside an area: (left, top, width) of one of them.
fn node_place(graph: &Graph, node: &GraphNode, x: i32, y: i32, width: i32) -> (i32, i32, i32) {
    const GAP: i32 = 36;
    let columns = graph.columns().max(1) as i32;
    let wide = ((width - 12 - GAP * (columns - 1)) / columns).clamp(40, 230);
    (
        x + 6 + node.column as i32 * (wide + GAP),
        y + NODE_BETWEEN + node.row as i32 * (NODE_HIGH + NODE_BETWEEN),
        wide,
    )
}

/// The records of a graph as boxes joined by lines; a click on a box goes to its record.
fn graph_widget(graph: &Graph, sender: app::Sender<Msg>) -> Widget {
    let mut canvas = Widget::default();
    canvas.set_tooltip("Click a box to move the centre of the graph there");
    let drawn = graph.clone();
    canvas.draw(move |canvas| {
        let (x, y, width, height) = (canvas.x(), canvas.y(), canvas.w(), canvas.h());
        draw::draw_box(FrameType::BorderBox, x, y, width, height, Color::White);
        draw::push_clip(x + 1, y + 1, width - 2, height - 2);
        draw::set_draw_color(muted());
        for &(a, b) in &drawn.edges {
            let (Some(a), Some(b)) = (drawn.nodes.get(a), drawn.nodes.get(b)) else {
                continue;
            };
            let (a, b) = if a.column <= b.column { (a, b) } else { (b, a) };
            let (ax, ay, wide) = node_place(&drawn, a, x, y, width);
            let (bx, by, _) = node_place(&drawn, b, x, y, width);
            let (ay, by) = (ay + NODE_HIGH / 2, by + NODE_HIGH / 2);
            if a.column == b.column {
                // Within one column the line goes round by the right side.
                let side = ax + wide;
                draw::draw_line(side, ay, side + 12, ay);
                draw::draw_line(side + 12, ay, side + 12, by);
                draw::draw_line(side + 12, by, side, by);
            } else {
                draw::draw_line(ax + wide, ay, bx, by);
            }
        }
        for node in &drawn.nodes {
            let (left, top, wide) = node_place(&drawn, node, x, y, width);
            draw::draw_rect_fill(left, top, wide, NODE_HIGH, Color::White);
            draw::set_draw_color(tone_colour(node.tone));
            draw::draw_rect(left, top, wide, NODE_HIGH);
            if node.column == 0 {
                draw::draw_rect(left + 1, top + 1, wide - 2, NODE_HIGH - 2);
            }
            draw::push_clip(left + 2, top + 1, wide - 4, NODE_HIGH - 2);
            draw::set_draw_color(Color::Foreground);
            draw::set_font(Font::HelveticaBold, 11);
            draw::draw_text(&node.title, left + 5, top + 13);
            draw::set_draw_color(muted());
            draw::set_font(Font::Helvetica, 10);
            draw::draw_text(
                format!("{} {}", node.shown_id(), node.kind).trim_start(),
                left + 5,
                top + 26,
            );
            draw::pop_clip();
        }
        draw::pop_clip();
    });
    let clicked = graph.clone();
    canvas.handle(move |canvas, event| {
        if event != Event::Push {
            return false;
        }
        let (at_x, at_y) = app::event_coords();
        let hit = clicked.nodes.iter().find(|node| {
            let (left, top, wide) = node_place(&clicked, node, canvas.x(), canvas.y(), canvas.w());
            (left..left + wide).contains(&at_x) && (top..top + NODE_HIGH).contains(&at_y)
        });
        if let Some(node) = hit {
            sender.send(Msg::GraphNode(node.id.clone()));
        }
        hit.is_some()
    });
    canvas
}

/// A diagram, made smaller when the window is narrow; a click on a box or a word goes to
/// its record.
fn drawing_widget(drawing: Drawing, sender: app::Sender<Msg>) -> Widget {
    const EDGE: f64 = 6.0;
    let scale = |drawing: &Drawing, wide: i32| {
        ((f64::from(wide) - 2.0 * EDGE) / drawing.width).clamp(0.4, 1.0)
    };
    let mut canvas = Widget::default();
    canvas.set_tooltip("Click a box or a word to see its record");
    let drawn = drawing.clone();
    canvas.draw(move |canvas| {
        let (x, y, width, height) = (canvas.x(), canvas.y(), canvas.w(), canvas.h());
        draw::draw_box(FrameType::BorderBox, x, y, width, height, Color::White);
        draw::push_clip(x + 1, y + 1, width - 2, height - 2);
        let factor = scale(&drawn, width);
        let at = |left: f64, top: f64| {
            (
                x + (EDGE + left * factor) as i32,
                y + (EDGE + top * factor) as i32,
            )
        };
        let size = ((11.0 * factor).round() as i32).max(8);
        for stroke in &drawn.strokes {
            draw::set_draw_color(muted());
            draw::set_line_style(draw::LineStyle::Solid, if stroke.heavy { 3 } else { 1 });
            let (from, to) = (
                at(stroke.from.0, stroke.from.1),
                at(stroke.to.0, stroke.to.1),
            );
            draw::draw_line(from.0, from.1, to.0, to.1);
        }
        draw::set_line_style(draw::LineStyle::Solid, 1);
        for frame in &drawn.boxes {
            let (left, top) = at(frame.x, frame.y);
            let wide = (frame.width * factor) as i32;
            let high = (frame.height * factor) as i32;
            draw::draw_rect_fill(left, top, wide, high, Color::White);
            draw::set_draw_color(tone_colour(frame.tone));
            draw::draw_rect(left, top, wide, high);
            draw::push_clip(left + 2, top + 1, wide - 4, high - 2);
            draw::set_draw_color(Color::Foreground);
            let font = if frame.head {
                Font::HelveticaBold
            } else {
                Font::Helvetica
            };
            draw::set_font(font, size);
            draw::draw_text2(&frame.text, left, top, wide, high, Align::Center);
            draw::pop_clip();
        }
        draw::set_draw_color(Color::Foreground);
        draw::set_font(Font::Helvetica, size);
        for word in &drawn.words {
            let (left, top) = at(word.x, word.y);
            draw::draw_text(&word.text, left, top);
        }
        draw::pop_clip();
    });
    canvas.handle(move |canvas, event| {
        if event != Event::Push {
            return false;
        }
        let factor = scale(&drawing, canvas.w());
        let (event_x, event_y) = app::event_coords();
        let left = (f64::from(event_x - canvas.x()) - EDGE) / factor;
        let top = (f64::from(event_y - canvas.y()) - EDGE) / factor;
        let within = |x: f64, y: f64, wide: f64, high: f64| {
            (x..x + wide).contains(&left) && (y..y + high).contains(&top)
        };
        let hit = drawing
            .boxes
            .iter()
            .find(|frame| within(frame.x, frame.y, frame.width, frame.height))
            .map(|frame| frame.id.clone())
            .or_else(|| {
                drawing
                    .words
                    .iter()
                    .find(|word| within(word.x, word.y - 11.0, WORD_WIDE, 15.0))
                    .map(|word| word.id.clone())
            });
        match hit {
            Some(id) => {
                sender.send(Msg::GraphNode(id));
                true
            }
            None => false,
        }
    });
    canvas
}

/// Adds the charts to the layout, one under the other, and returns the height they take.
/// The first chart is the one to read; the spread chart beneath it can be flatter.
pub fn charts(root: &mut Flex, sender: app::Sender<Msg>, charts: &[Chart]) -> i32 {
    charts_with_room(root, sender, charts, 0)
}

/// The same, with `more` height for every chart of values.
fn charts_with_room(root: &mut Flex, sender: app::Sender<Msg>, charts: &[Chart], more: i32) -> i32 {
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
        if let Some(drawing) = chart.graph.as_ref().and_then(Graph::drawing) {
            let tall = drawing.height as i32 + 12;
            let canvas = drawing_widget(drawing, sender);
            root.fixed(&canvas, tall);
            height += 18 + tall;
            continue;
        }
        if let Some(graph) = &chart.graph {
            let canvas = graph_widget(graph, sender);
            let tall = graph.rows() as i32 * (NODE_HIGH + NODE_BETWEEN) + NODE_BETWEEN;
            root.fixed(&canvas, tall);
            height += 18 + tall;
            continue;
        }
        let canvas = chart_widget(chart);
        let base = if !chart.bars.is_empty() {
            130
        } else if index == 0 {
            110
        } else {
            80
        };
        let tall = base + more + if chart.labels.is_empty() { 0 } else { 14 };
        root.fixed(&canvas, tall);
        height += 18 + tall;
    }
    height
}

/// The width of the button of a page action.
fn button_width(label: &str) -> i32 {
    (label.chars().count() as i32 * 7 + 38).min(200)
}

/// Splits widths into rows that fit `room`, with `pad` between neighbours. Each row is how
/// many of them stand in it; one too wide by itself has a row of its own.
fn in_rows(widths: &[i32], room: i32, pad: i32) -> Vec<usize> {
    let mut rows = Vec::new();
    let (mut count, mut used) = (0, 0);
    for width in widths {
        if count > 0 && used + pad + width > room {
            rows.push(count);
            (count, used) = (0, 0);
        }
        used += width + if count > 0 { pad } else { 0 };
        count += 1;
    }
    if count > 0 {
        rows.push(count);
    }
    rows
}

/// Draws the buttons of the page, on as many rows as they need, and returns that number.
fn action_buttons(
    root: &mut Flex,
    sender: app::Sender<Msg>,
    page: &Page,
    shown: &mut PageShown,
) -> i32 {
    let mut drawn = 0;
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
        let widths = group
            .iter()
            .map(|action| button_width(&action.label))
            .collect::<Vec<_>>();
        let mut left = group.into_iter();
        for count in in_rows(&widths, root.w(), 4) {
            let mut row = Flex::default().row();
            row.set_pad(4);
            for action in left.by_ref().take(count) {
                let mut button = Button::default().with_label(&button_label(&action.label));
                button.set_label_size(12);
                let picture = match page_link(&action.command) {
                    Some((page, _)) => icons::page_icon(&page),
                    None => crate::easy_view::task_icon(&action.label),
                };
                let own = page_link(&action.command)
                    .and_then(|(page, _)| open_eqms_demo::pictures::page_picture(&page))
                    .and_then(|name| crate::picture(&name, 20));
                if let Some(image) = own {
                    button.set_image(Some(image));
                    button.set_align(Align::ImageNextToText | Align::Inside);
                } else if let Some(svg) = icons::svg(
                    picture,
                    14,
                    &page_link(&action.command).map_or_else(
                        || icons::INK.to_owned(),
                        |(page, _)| open_eqms_demo::pictures::page_colour(&page),
                    ),
                ) {
                    button.set_image(fltk::image::SvgImage::from_data(&svg).ok());
                    button.set_align(Align::ImageNextToText | Align::Inside);
                }
                button.set_tooltip(&action.command);
                button.emit(sender, Msg::PageAction(shown.actions.len()));
                row.fixed(&button, button_width(&action.label));
                shown.actions.push(action.command.clone());
            }
            Frame::default();
            row.end();
            root.fixed(&row, 26);
            drawn += 1;
        }
    }
    drawn
}

/// How many lines the tables, the detail and the findings may show before they scroll, so the
/// stacked boxes fit the page area instead of drawing over one another. Each starts at its usual
/// most; the largest is cut down, a line at a time, until everything fits or all are at three
/// (the header and two rows). The last number is the height the page then needs: more than
/// `space` means the page scrolls.
fn line_caps(page: &Page, space: i32, taken: i32) -> (usize, usize, usize, i32) {
    const PAD: i32 = 4;
    let finding_lines = page
        .findings
        .iter()
        .map(|finding| 1 + finding.items.len())
        .sum::<usize>();
    let mut tables = 8usize;
    let mut detail = 7usize;
    let mut findings = 4usize;
    // Headings, the boxes' spacing and the box of the flexible table are not in `taken`.
    let boxes =
        page.tables.len() * 2 + page.detail.iter().len() * 2 + usize::from(finding_lines > 0);
    let fixed = taken
        + page.tables.len() as i32 * 18
        + page.detail.iter().len() as i32 * 18
        + boxes as i32 * PAD;
    let wanted = |tables: usize, detail: usize, findings: usize| -> i32 {
        let tables_height = page
            .tables
            .iter()
            .map(|table| row_height(table.rows.len() + 1, tables))
            .sum::<i32>();
        let detail_height = page.detail.as_ref().map_or(0, |detail_panel| {
            row_height(detail_panel.fields.len(), detail)
        });
        let findings_height = if finding_lines > 0 {
            row_height(finding_lines, findings)
        } else {
            0
        };
        fixed + tables_height + detail_height + findings_height
    };
    const FLOOR: usize = 3;
    while wanted(tables, detail, findings) > space
        && (tables > FLOOR || detail > FLOOR || findings > FLOOR)
    {
        if tables >= detail && tables >= findings + 3 && tables > FLOOR {
            tables -= 1;
        } else if detail >= findings && detail > FLOOR {
            detail -= 1;
        } else if findings > FLOOR {
            findings -= 1;
        } else {
            tables -= 1;
        }
    }
    (tables, detail, findings, wanted(tables, detail, findings))
}

const SCROLLBAR: i32 = 14;
const OUTER_PAD: i32 = 0;

thread_local! {
    /// The height the page being shown needs, for when the window is resized.
    static NEEDED: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}

/// Sets the page box to the scroll area's width (and at least its height) whenever the area is
/// resized: the scroll area does not resize what it holds.
pub fn keep_width(scroll: &mut Scroll, root: &Flex) {
    scroll.set_scrollbar_size(SCROLLBAR);
    let mut root = root.clone();
    scroll.resize_callback(move |scroll, x, y, w, h| {
        let height = NEEDED.with(|needed| needed.get()).max(h - OUTER_PAD);
        root.resize(x, y - scroll.yposition(), (w - SCROLLBAR).max(0), height);
    });
}

/// Rebuilds the page area. `root` must be a column Flex; it is emptied first. The row of
/// the `selected` record stays highlighted and in view after the rebuild a click causes.
pub fn fill(
    scroll: &mut Scroll,
    root: &mut Flex,
    sender: app::Sender<Msg>,
    page: &Page,
    selected: Option<&str>,
) -> PageShown {
    let mut shown = PageShown::default();
    // Selected after layout: a browser without a size yet would scroll its header away.
    let mut highlighted = Vec::<(HoldBrowser, i32)>::new();
    root.clear();
    // Back to the top, at the width of the area; the height follows once the content is known.
    scroll.scroll_to(0, 0);
    let space = scroll.h();
    root.resize(
        scroll.x(),
        scroll.y(),
        (scroll.w() - SCROLLBAR).max(0),
        space,
    );
    root.begin();
    kpi_cards(root, page);
    let button_rows = action_buttons(root, sender, page, &mut shown);
    // On the page of the charts the chart is what is looked at.
    let more = if page.id == "charts" { 110 } else { 0 };
    let chart_height = charts_with_room(root, sender, &page.charts, more);
    let taken = if page.kpis.is_empty() { 0 } else { 86 } + 26 * button_rows + chart_height;
    let (table_most, detail_most, finding_most, needed) = line_caps(page, space, taken);
    let scrolls = needed > space;
    NEEDED.with(|height| height.set(if scrolls { needed } else { 0 }));
    if scrolls {
        root.resize(root.x(), root.y(), root.w(), needed);
    }

    // The longest table takes the free space; the others are as tall as they need.
    let longest = page.tables.iter().map(|table| table.rows.len()).max();
    let flexible = page
        .tables
        .iter()
        .position(|table| Some(table.rows.len()) == longest)
        .filter(|_| page.charts.is_empty() && !scrolls);

    for (table_index, table) in page.tables.iter().enumerate() {
        let heading = section(&table.title);
        root.fixed(&heading, 18);
        let mut browser = HoldBrowser::default();
        browser.set_callback(move |browser| {
            sender.send(Msg::PageRow(table_index, browser.value()));
        });
        let ids = fill_table(&mut browser, table);
        // The selected record is marked once, in the first table that has it: a list of what
        // belongs to it (its recorded values) names it on every line.
        if let Some(index) = ids
            .iter()
            .position(|id| id.is_some() && id.as_deref() == selected)
            .filter(|_| highlighted.is_empty())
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
            shown.first = page.first_row();
        }
        shown.tables.push(clicks);
        #[cfg(test)]
        shown.browsers.push(browser.clone());
        if Some(table_index) != flexible {
            root.fixed(&browser, row_height(table.rows.len() + 1, table_most));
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
        root.fixed(&browser, row_height(detail.fields.len(), detail_most));
    }

    if !page.findings.is_empty() {
        let mut browser = HoldBrowser::default();
        let mut lines = 0;
        for finding in &page.findings {
            if let Some(hint) = finding.hint() {
                browser.add(&format!("@C{}@.{hint}", crate::muted().bits()));
                lines += 1;
                continue;
            }
            browser.add(&format!(
                "@C{}@b@.FINDING: {} ({})",
                tone_colour(Tone::Red).bits(),
                finding.title,
                finding.items.len()
            ));
            for item in &finding.items {
                browser.add(&format!("@.    {item}"));
            }
            lines += 1 + finding.items.len();
        }
        root.fixed(&browser, row_height(lines, finding_most));
    }

    // A page with no table still needs something to take the free space.
    if page.tables.is_empty() {
        label("", 12, false);
    }
    root.end();
    root.layout();
    scroll.redraw();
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

#[cfg(test)]
mod tests {
    #[test]
    fn buttons_that_do_not_fit_one_row_go_to_the_next() {
        assert_eq!(super::in_rows(&[100, 100, 100], 320, 4), [3]);
        assert_eq!(super::in_rows(&[100, 100, 100], 307, 4), [2, 1]);
        assert_eq!(super::in_rows(&[500, 40], 200, 4), [1, 1]);
        assert!(super::in_rows(&[], 200, 4).is_empty());
    }
}
