// SPDX-License-Identifier: GPL-2.0-only

//! The drawn diagrams: the fishbone of an Ishikawa analysis and the SIPOC of a process.
//! Where every line, box and word stands is decided here, once, so that the window, the
//! browser and the PDF draw the same picture.

use crate::view_model::{Chart, Graph, GraphNode, GraphShape, Tone};

/// A diagram as lines, boxes and words on a plane that starts at the top left.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    pub width: f64,
    pub height: f64,
    pub strokes: Vec<Stroke>,
    pub boxes: Vec<Frame>,
    pub words: Vec<Word>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub heavy: bool,
}

/// A box with a text in it. `text` is cut to the room there is; `full` is all of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub text: String,
    pub full: String,
    /// The record a click on the box leads to.
    pub id: String,
    pub tone: Tone,
    /// A heading: filled and written bold.
    pub head: bool,
}

/// A word that stands by itself; `y` is its baseline.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub full: String,
    pub id: String,
}

/// The most room a word takes, for the click on it.
pub const WORD_WIDE: f64 = 200.0;

const CATEGORY: &str = "category";
const CAUSE: &str = "cause";
const PROBLEM: &str = "problem";
const HEAD: &str = "head";
const ITEM: &str = "item";

fn short(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        text.to_owned()
    } else {
        let kept = text
            .chars()
            .take(most.saturating_sub(3))
            .collect::<String>();
        format!("{}...", kept.trim_end())
    }
}

fn chart(title: &str, shape: GraphShape, nodes: Vec<GraphNode>) -> Chart {
    Chart {
        title: title.to_owned(),
        points: Vec::new(),
        lines: Vec::new(),
        flagged: Vec::new(),
        bars: Vec::new(),
        labels: Vec::new(),
        forecast: Vec::new(),
        graph: Some(Graph {
            nodes,
            edges: Vec::new(),
            shape,
        }),
        across: Vec::new(),
    }
}

fn node(id: &str, title: &str, kind: &str, column: usize, row: usize) -> GraphNode {
    GraphNode {
        id: id.to_owned(),
        title: title.to_owned(),
        kind: kind.to_owned(),
        column,
        row,
        tone: Tone::Blue,
    }
}

/// The fishbone of one problem: six categories of causes, three above the spine and three
/// below. Every box and word leads to the record `id`.
pub fn fishbone(title: &str, id: &str, problem: &str, bones: &[(String, Vec<String>)]) -> Chart {
    let mut head = node(id, problem, PROBLEM, 0, 0);
    head.tone = Tone::Red;
    let mut nodes = vec![head];
    for (column, (category, causes)) in bones.iter().take(6).enumerate() {
        nodes.push(node(id, category, CATEGORY, column, 0));
        for (row, cause) in causes.iter().enumerate() {
            nodes.push(node(id, cause, CAUSE, column, row + 1));
        }
    }
    chart(title, GraphShape::Fishbone, nodes)
}

/// The SIPOC of one process: a column each for suppliers, inputs, the process, outputs and
/// customers.
pub fn sipoc(title: &str, id: &str, columns: [Vec<String>; 5]) -> Chart {
    let mut nodes = Vec::new();
    let names = ["Suppliers", "Inputs", "Process", "Outputs", "Customers"];
    for (column, (name, items)) in names.into_iter().zip(columns).enumerate() {
        nodes.push(node(id, name, HEAD, column, 0));
        for (row, item) in items.iter().enumerate() {
            nodes.push(node(id, item, ITEM, column, row + 1));
        }
    }
    chart(title, GraphShape::Sipoc, nodes)
}

/// The items written in one field, divided by commas or semicolons.
pub fn items(text: &str) -> Vec<String> {
    text.split([',', ';'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

impl Graph {
    /// The picture of a diagram; `None` for records in columns, which the renderers lay out
    /// to the room they have.
    pub fn drawing(&self) -> Option<Drawing> {
        match self.shape {
            GraphShape::Columns => None,
            GraphShape::Fishbone => Some(draw_fishbone(&self.nodes)),
            GraphShape::Sipoc => Some(draw_sipoc(&self.nodes)),
        }
    }

    /// A diagram as lines of text: each heading with what stands under it.
    pub fn outline(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for first in &self.nodes {
            match first.kind.as_str() {
                PROBLEM => lines.push(format!("Problem: {}", first.title)),
                CATEGORY | HEAD => {
                    let under = self
                        .nodes
                        .iter()
                        .filter(|node| node.column == first.column)
                        .filter(|node| node.kind == CAUSE || node.kind == ITEM)
                        .map(|node| node.title.as_str())
                        .collect::<Vec<_>>();
                    lines.push(format!(
                        "{}: {}",
                        first.title,
                        if under.is_empty() {
                            "-".to_owned()
                        } else {
                            under.join("; ")
                        }
                    ));
                }
                _ => {}
            }
        }
        lines
    }
}

fn draw_fishbone(nodes: &[GraphNode]) -> Drawing {
    const BETWEEN_BONES: f64 = 250.0;
    const FIRST: f64 = 90.0;
    const LEAN: f64 = 70.0;
    const BOX_HIGH: f64 = 26.0;
    const ROW: f64 = 22.0;
    const HEAD_AT: f64 = 890.0;
    let most = nodes
        .iter()
        .filter(|node| node.kind == CAUSE)
        .map(|node| node.row)
        .max()
        .unwrap_or(0);
    let spine = (58.0 + most as f64 * ROW).max(130.0);
    let mut drawing = Drawing {
        width: HEAD_AT + 190.0,
        height: 2.0 * spine,
        strokes: vec![Stroke {
            from: (20.0, spine),
            to: (HEAD_AT, spine),
            heavy: true,
        }],
        boxes: Vec::new(),
        words: Vec::new(),
    };
    let height = drawing.height;
    for node in nodes {
        // Columns 0 to 2 stand above the spine, 3 to 5 below it.
        let below = node.column >= 3;
        let middle = FIRST + (node.column % 3) as f64 * BETWEEN_BONES;
        let turned = |y: f64| if below { height - y } else { y };
        match node.kind.as_str() {
            PROBLEM => drawing.boxes.push(Frame {
                x: HEAD_AT,
                y: spine - 26.0,
                width: 180.0,
                height: 52.0,
                text: short(&node.title, 28),
                full: node.title.clone(),
                id: node.id.clone(),
                tone: node.tone,
                head: true,
            }),
            CATEGORY => {
                drawing.boxes.push(Frame {
                    x: middle - 75.0,
                    y: if below { height - BOX_HIGH } else { 0.0 },
                    width: 150.0,
                    height: BOX_HIGH,
                    text: node.title.clone(),
                    full: node.title.clone(),
                    id: node.id.clone(),
                    tone: node.tone,
                    head: true,
                });
                drawing.strokes.push(Stroke {
                    from: (middle, turned(BOX_HIGH)),
                    to: (middle + LEAN, spine),
                    heavy: false,
                });
            }
            CAUSE => {
                let from_edge = 48.0 + (node.row as f64 - 1.0) * ROW;
                let on_bone = middle + LEAN * (from_edge - BOX_HIGH) / (spine - BOX_HIGH);
                let y = turned(from_edge);
                drawing.strokes.push(Stroke {
                    from: (on_bone, y),
                    to: (on_bone + 12.0, y),
                    heavy: false,
                });
                drawing.words.push(Word {
                    x: on_bone + 16.0,
                    y: y + 4.0,
                    text: short(&node.title, 34),
                    full: node.title.clone(),
                    id: node.id.clone(),
                });
            }
            _ => {}
        }
    }
    drawing
}

fn draw_sipoc(nodes: &[GraphNode]) -> Drawing {
    const WIDE: f64 = 170.0;
    const GAP: f64 = 28.0;
    const HEAD_HIGH: f64 = 30.0;
    const ROW: f64 = 36.0;
    let most = nodes.iter().map(|node| node.row).max().unwrap_or(0).max(1);
    let mut drawing = Drawing {
        width: 5.0 * WIDE + 4.0 * GAP,
        height: HEAD_HIGH + 16.0 + most as f64 * ROW,
        strokes: Vec::new(),
        boxes: Vec::new(),
        words: Vec::new(),
    };
    for node in nodes {
        let x = node.column as f64 * (WIDE + GAP);
        let head = node.kind == HEAD;
        drawing.boxes.push(Frame {
            x,
            y: if head {
                0.0
            } else {
                HEAD_HIGH + 16.0 + (node.row as f64 - 1.0) * ROW
            },
            width: WIDE,
            height: HEAD_HIGH,
            text: short(&node.title, 27),
            full: node.title.clone(),
            id: node.id.clone(),
            tone: node.tone,
            head,
        });
        // An arrow from each heading to the next.
        if head && node.column < 4 {
            let (start, end, y) = (x + WIDE + 3.0, x + WIDE + GAP - 3.0, HEAD_HIGH / 2.0);
            for (from, to) in [
                ((start, y), (end, y)),
                ((end - 7.0, y - 5.0), (end, y)),
                ((end - 7.0, y + 5.0), (end, y)),
            ] {
                drawing.strokes.push(Stroke {
                    from,
                    to,
                    heavy: true,
                });
            }
        }
    }
    drawing
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(drawing: &Drawing) {
        for frame in &drawing.boxes {
            assert!(frame.x >= 0.0 && frame.x + frame.width <= drawing.width + 0.1);
            assert!(frame.y >= 0.0 && frame.y + frame.height <= drawing.height + 0.1);
        }
        for word in &drawing.words {
            assert!(word.x >= 0.0 && word.x + WORD_WIDE <= drawing.width);
            assert!(word.y > 0.0 && word.y < drawing.height);
        }
    }

    #[test]
    fn a_fishbone_keeps_every_cause_between_its_category_and_the_spine() {
        let bones = [
            "Man",
            "Machine",
            "Method",
            "Material",
            "Measurement",
            "Environment",
        ]
        .map(|name| {
            let causes = (1..=9).map(|n| format!("{name} cause {n}")).collect();
            (name.to_owned(), causes)
        });
        let chart = fishbone("Fishbone", "q-1", "Soft parts", &bones);
        let graph = chart.graph.expect("a graph");
        let drawing = graph.drawing().expect("a drawing");
        inside(&drawing);
        assert_eq!(drawing.boxes.len(), 7, "six categories and the problem");
        assert_eq!(drawing.words.len(), 54);
        let spine = drawing.strokes[0].from.1;
        let above = drawing.words.iter().filter(|word| word.y < spine).count();
        assert_eq!(above, 27, "half above the spine, half below");
        assert_eq!(graph.outline()[0], "Problem: Soft parts");
        assert!(graph.outline()[1].starts_with("Man: Man cause 1; Man cause 2"));
    }

    #[test]
    fn a_sipoc_has_five_columns_and_keeps_long_words_whole_for_reading() {
        let long = "A very long name of an input that does not fit into one box";
        let chart = sipoc(
            "SIPOC",
            "q-2",
            [
                items("Resin supplier; Tool shop"),
                items(long),
                vec!["Moulding".to_owned()],
                items("Housing"),
                items(""),
            ],
        );
        let graph = chart.graph.expect("a graph");
        let drawing = graph.drawing().expect("a drawing");
        inside(&drawing);
        assert_eq!(drawing.boxes.iter().filter(|frame| frame.head).count(), 5);
        let cut = drawing
            .boxes
            .iter()
            .find(|frame| frame.full == long)
            .expect("the input");
        assert!(cut.text.ends_with("...") && cut.text.chars().count() <= 27);
        assert_eq!(graph.outline()[4], "Customers: -");
    }
}
