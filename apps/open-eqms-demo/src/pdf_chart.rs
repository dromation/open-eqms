//! A chart of a page drawn into a report: the same `Chart` the window and the browser draw,
//! as lines, bars or boxes. Nothing about the data is decided here.

use crate::diagram::Drawing;
use crate::pdf::{Document, Ink};
use crate::spc_model::figure;
use crate::view_model::{chart_range, Chart, Graph, GraphNode, Tone};

const BLUE: Ink = Ink(0.12, 0.31, 0.47);
const PALE: Ink = Ink(0.84, 0.89, 0.94);
const GREY: Ink = Ink(0.6, 0.62, 0.66);
const BLACK: Ink = Ink(0.0, 0.0, 0.0);
const MUTED: Ink = Ink(0.4, 0.4, 0.45);

pub(crate) fn ink(tone: Tone) -> Ink {
    match tone {
        Tone::Red => Ink(0.73, 0.16, 0.16),
        Tone::Orange => Ink(0.85, 0.52, 0.05),
        Tone::Green => Ink(0.13, 0.53, 0.24),
        Tone::Blue => BLUE,
    }
}

/// The chart under its title, kept together on one page.
pub fn draw(doc: &mut Document, chart: &Chart) {
    match &chart.graph {
        Some(graph) => draw_graph(doc, &chart.title, graph),
        None => draw_values(doc, chart),
    }
}

fn draw_values(doc: &mut Document, chart: &Chart) {
    const HIGH: f32 = 150.0;
    const LEFT: f32 = 56.0;
    const UNDER: f32 = 14.0;
    doc.keep(HIGH + UNDER + 40.0);
    doc.heading(&chart.title);
    if chart.points.is_empty() && chart.bars.is_empty() {
        doc.note("No values yet.");
        return;
    }
    let (left, width) = doc.body();
    let top = doc.canvas(HIGH + UNDER);
    let (low, high) = chart_range(chart);
    let y = |value: f64| top + 6.0 + ((high - value) / (high - low)) as f32 * (HIGH - 12.0);
    let places = chart.places().max(1);
    let plot = width - LEFT - 6.0;
    let slot = plot / places as f32;
    let scatter = chart.spread_across();
    let x = |index: usize| {
        if let Some(places) = &scatter {
            left + LEFT + 4.0 + places[index] as f32 * (plot - 8.0)
        } else if chart.bars.is_empty() {
            let steps = places.saturating_sub(1).max(1);
            left + LEFT + index as f32 / steps as f32 * plot
        } else {
            left + LEFT + (index as f32 + 0.5) * slot
        }
    };
    doc.frame(left, top, width, HIGH, GREY, 0.5);
    if let (false, Some(&last)) = (chart.forecast.is_empty(), chart.points.last()) {
        let from = chart.points.len() - 1;
        let side = |pick: fn(&crate::forecast::Expected) -> f64| {
            std::iter::once((x(from), y(last)))
                .chain(
                    chart
                        .forecast
                        .iter()
                        .enumerate()
                        .map(|(step, expected)| (x(from + 1 + step), y(pick(expected)))),
                )
                .collect::<Vec<_>>()
        };
        let mut range = side(|expected| expected.high);
        range.extend(side(|expected| expected.low).into_iter().rev());
        doc.area(&range, PALE);
        doc.stroke(&side(|expected| expected.value), BLUE, 1.0, true);
    }
    for line in &chart.lines {
        let at = y(line.value);
        let dash = line.tone != Tone::Red;
        doc.stroke(
            &[(left + LEFT, at), (left + width - 6.0, at)],
            ink(line.tone),
            0.6,
            dash,
        );
        doc.label(
            left + 3.0,
            at - 4.0,
            &format!("{} {}", line.label, figure(line.value)),
            7.0,
            false,
            ink(line.tone),
        );
    }
    for (set, series) in chart.bars.iter().enumerate() {
        let wide = slot * 0.8 / chart.bars.len() as f32;
        for (place, value) in series.values.iter().enumerate() {
            let from = left + LEFT + place as f32 * slot + slot * 0.1 + set as f32 * wide;
            let (over, base) = (y(value.max(0.0)), y(0.0));
            doc.area(
                &[
                    (from, over),
                    (from + wide, over),
                    (from + wide, base),
                    (from, base),
                ],
                ink(series.tone),
            );
        }
    }
    if !chart.bars.is_empty() {
        // The highest value and zero at the side.
        let most = chart
            .bars
            .iter()
            .flat_map(|series| series.values.iter().copied())
            .fold(0.0, f64::max);
        for value in [most, 0.0] {
            doc.label(
                left + 3.0,
                y(value) - 4.0,
                &figure(value),
                7.0,
                false,
                MUTED,
            );
        }
    }
    let line = chart
        .points
        .iter()
        .enumerate()
        .map(|(index, value)| (x(index), y(*value)))
        .collect::<Vec<_>>();
    if let Some((from, to)) = chart.across_range() {
        // The least and the most across; the points of a scatter plot are not joined.
        for (at, value) in [(left + LEFT, from), (left + width - 30.0, to)] {
            doc.label(at, top + HIGH + 3.0, &figure(value), 7.0, false, MUTED);
        }
    } else {
        doc.stroke(&line, BLUE, 1.0, false);
    }
    for (index, &(px, py)) in line.iter().enumerate() {
        let (half, colour) = if chart.flagged.contains(&index) {
            (2.4, ink(Tone::Red))
        } else {
            (1.6, BLUE)
        };
        doc.area(
            &[
                (px - half, py - half),
                (px + half, py - half),
                (px + half, py + half),
                (px - half, py + half),
            ],
            colour,
        );
    }
    let every = places.div_ceil(8).max(1);
    for (place, label) in chart.labels.iter().enumerate().step_by(every) {
        doc.label(x(place) - 12.0, top + HIGH + 3.0, label, 7.0, false, MUTED);
    }
    if !chart.bars.is_empty() {
        let names = chart
            .bars
            .iter()
            .map(|series| series.label.as_str())
            .collect::<Vec<_>>();
        doc.note(&format!(
            "Bars, left to right at each place: {}",
            names.join(", ")
        ));
    }
    if !chart.forecast.is_empty() {
        let expected = chart
            .forecast
            .iter()
            .map(|next| {
                format!(
                    "{} ({} to {})",
                    figure(next.value),
                    figure(next.low),
                    figure(next.high)
                )
            })
            .collect::<Vec<_>>();
        doc.note(&format!(
            "Dashed: expected next, with the 95 % range: {}",
            expected.join(", ")
        ));
    }
}

/// A diagram, made as large as the page allows but not larger than it was laid out.
fn draw_drawing(doc: &mut Document, title: &str, drawing: &Drawing) {
    let (_, width) = doc.body();
    let scale = (width / drawing.width as f32).min(1.0);
    let tall = drawing.height as f32 * scale + 8.0;
    doc.keep(tall + 40.0);
    doc.heading(title);
    let (left, _) = doc.body();
    let top = doc.canvas(tall) + 4.0;
    let at = |x: f64, y: f64| (left + x as f32 * scale, top + y as f32 * scale);
    let size = (11.0 * scale).max(5.5);
    for stroke in &drawing.strokes {
        let thick = if stroke.heavy { 1.4 } else { 0.6 };
        doc.stroke(
            &[
                at(stroke.from.0, stroke.from.1),
                at(stroke.to.0, stroke.to.1),
            ],
            GREY,
            thick,
            false,
        );
    }
    for frame in &drawing.boxes {
        let (x, y) = at(frame.x, frame.y);
        let (wide, high) = (frame.width as f32 * scale, frame.height as f32 * scale);
        doc.area(
            &[(x, y), (x + wide, y), (x + wide, y + high), (x, y + high)],
            Ink(1.0, 1.0, 1.0),
        );
        doc.frame(x, y, wide, high, ink(frame.tone), 0.8);
        doc.label(
            x + 3.0,
            y + (high - size) / 2.0,
            &fit(&frame.full, wide - 6.0, frame.head),
            size,
            frame.head,
            BLACK,
        );
    }
    for word in &drawing.words {
        let (x, y) = at(word.x, word.y);
        doc.label(x, y - size, &word.text, size, false, BLACK);
    }
}

fn draw_graph(doc: &mut Document, title: &str, graph: &Graph) {
    if let Some(drawing) = graph.drawing() {
        draw_drawing(doc, title, &drawing);
        return;
    }
    const GAP: f32 = 16.0;
    const HIGH: f32 = 26.0;
    const BETWEEN: f32 = 6.0;
    let tall = graph.rows() as f32 * (HIGH + BETWEEN) + BETWEEN;
    doc.keep(tall + 40.0);
    doc.heading(title);
    let (left, width) = doc.body();
    let columns = graph.columns().max(1) as f32;
    let wide = ((width - GAP * (columns - 1.0) - 8.0) / columns).min(150.0);
    let top = doc.canvas(tall);
    let place = |node: &GraphNode| {
        (
            left + node.column as f32 * (wide + GAP),
            top + BETWEEN + node.row as f32 * (HIGH + BETWEEN),
        )
    };
    for &(a, b) in &graph.edges {
        let (Some(a), Some(b)) = (graph.nodes.get(a), graph.nodes.get(b)) else {
            continue;
        };
        let (a, b) = if a.column <= b.column { (a, b) } else { (b, a) };
        let ((ax, ay), (bx, by)) = (place(a), place(b));
        let (ay, by) = (ay + HIGH / 2.0, by + HIGH / 2.0);
        if a.column == b.column {
            // Within one column the line goes round by the right side.
            let side = ax + wide;
            doc.stroke(
                &[(side, ay), (side + 7.0, ay), (side + 7.0, by), (side, by)],
                GREY,
                0.6,
                false,
            );
        } else {
            doc.stroke(&[(ax + wide, ay), (bx, by)], GREY, 0.6, false);
        }
    }
    for node in &graph.nodes {
        let (x, y) = place(node);
        doc.area(
            &[(x, y), (x + wide, y), (x + wide, y + HIGH), (x, y + HIGH)],
            Ink(1.0, 1.0, 1.0),
        );
        let thick = if node.column == 0 { 1.8 } else { 0.7 };
        doc.frame(x, y, wide, HIGH, ink(node.tone), thick);
        doc.label(
            x + 4.0,
            y + 4.0,
            &fit(&node.title, wide - 8.0, true),
            7.0,
            true,
            BLACK,
        );
        let under = format!("{} {}", node.shown_id(), node.kind);
        doc.label(
            x + 4.0,
            y + 15.0,
            &fit(&under, wide - 8.0, false),
            6.5,
            false,
            MUTED,
        );
    }
}

/// As much of a text as goes into a width.
fn fit(text: &str, width: f32, bold: bool) -> String {
    let size = if bold { 7.0 } else { 6.5 };
    let mut fitted = String::new();
    for c in text.chars() {
        fitted.push(c);
        if crate::pdf::text_width(&fitted, size, usize::from(bold)) > width {
            fitted.pop();
            break;
        }
    }
    fitted
}
