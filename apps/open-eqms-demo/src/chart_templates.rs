//! Templates for charts and diagrams. A template takes any table a page shows and draws it: the
//! table is the data, its columns are what can be picked, and a column nobody picked is chosen
//! by what it holds. Nothing here reads records; the pages did that through the Query Engine.

use crate::spc_model::{control_chart, figure, ChartKind};
use crate::view_model::{
    Cell, Chart, ChartLine, ChartSeries, Graph, GraphNode, Table, Tone, AVAILABLE_PAGES,
};
use std::collections::BTreeSet;

/// How many groups or boxes in one column are drawn; what is left out is said.
const PLACES: usize = 12;
/// How many months a trend goes back.
const MONTHS: usize = 36;
const EMPTY: &str = "(none)";

#[derive(Debug)]
pub struct Template {
    pub id: &'static str,
    pub title: &'static str,
    /// `Chart` or `Diagram`.
    pub kind: &'static str,
    pub use_for: &'static str,
    /// What the columns Group, Value and Second are for in this template.
    pub needs: &'static str,
}

const fn template(
    id: &'static str,
    title: &'static str,
    kind: &'static str,
    use_for: &'static str,
    needs: &'static str,
) -> Template {
    Template {
        id,
        title,
        kind,
        use_for,
        needs,
    }
}

pub const TEMPLATES: [Template; 17] = [
    template(
        "pareto",
        "Pareto chart",
        "Chart",
        "Which few groups make up most of it, with the running total and the 80 % line.",
        "Group; Value to add up (else records are counted)",
    ),
    template(
        "count",
        "Records by group",
        "Chart",
        "How many records there are of each kind, status or customer.",
        "Group",
    ),
    template(
        "total",
        "Total by group",
        "Chart",
        "An amount added up for each group.",
        "Group; Value",
    ),
    template(
        "average",
        "Average by group",
        "Chart",
        "The mean of a number in each group.",
        "Group; Value",
    ),
    template(
        "share",
        "Share by group",
        "Chart",
        "What part of the whole each group is, in per cent.",
        "Group; Value to add up (else records are counted)",
    ),
    template(
        "cross",
        "Groups side by side",
        "Chart",
        "Records of each group, split by a second group.",
        "Group; Second group",
    ),
    template(
        "compare",
        "Two numbers side by side",
        "Chart",
        "Planned against actual, or any two numbers of each record.",
        "Value; Second value",
    ),
    template(
        "trend",
        "Trend by month",
        "Chart",
        "How many records, or how much, in each month.",
        "Group is the date; Value to add up (else records are counted)",
    ),
    template(
        "run",
        "Run chart",
        "Chart",
        "A number in the order of the records, against its median.",
        "Value",
    ),
    template(
        "control",
        "Control chart",
        "Chart",
        "A number in the order of the records with its control limits (individuals).",
        "Value",
    ),
    template(
        "histogram",
        "Histogram",
        "Chart",
        "How a number is spread.",
        "Value",
    ),
    template(
        "scatter",
        "Scatter plot",
        "Chart",
        "Whether two numbers go together.",
        "Value is across; Second value is up",
    ),
    template(
        "tree",
        "Tree diagram",
        "Diagram",
        "The records under their groups.",
        "Group; Second group between (optional)",
    ),
    template(
        "causeeffect",
        "Cause and effect diagram",
        "Diagram",
        "Causes by category, leading to one effect.",
        "Group is the category; Second is the cause (else the name)",
    ),
    template(
        "flow",
        "Flow diagram",
        "Diagram",
        "The records as steps, one after another.",
        "Second is the text of a step (else the name)",
    ),
    template(
        "timeline",
        "Timeline",
        "Diagram",
        "The records in the order of a date.",
        "Group is the date",
    ),
    template(
        "relation",
        "Relation diagram",
        "Diagram",
        "Which values of one column go with which of another.",
        "Group; Second group",
    ),
];

const fn template_ids() -> [&'static str; TEMPLATES.len()] {
    let mut ids = [""; TEMPLATES.len()];
    let mut at = 0;
    while at < ids.len() {
        ids[at] = TEMPLATES[at].id;
        at += 1;
    }
    ids
}

/// The identities of the templates, as a register field takes them.
pub const TEMPLATE_IDS: [&str; TEMPLATES.len()] = template_ids();

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut at = 0;
    while at < a.len() {
        if a[at] != b[at] {
            return false;
        }
        at += 1;
    }
    true
}

/// Pages that hold no data of their own to draw. Home gathers what all pages found, this one
/// included: drawing it would never end.
const fn no_source(page: &str) -> bool {
    same(page, "home")
        || same(page, "dashboard")
        || same(page, "charts")
        || same(page, "graph")
        || same(page, "guidelines")
        || same(page, "projectdocs")
        || same(page, "layouts")
        || same(page, "analyses")
}

const fn sources() -> [&'static str; AVAILABLE_PAGES.len() - 8] {
    let mut found = [""; AVAILABLE_PAGES.len() - 8];
    let (mut at, mut free) = (0, 0);
    while at < AVAILABLE_PAGES.len() {
        if !no_source(AVAILABLE_PAGES[at]) {
            found[free] = AVAILABLE_PAGES[at];
            free += 1;
        }
        at += 1;
    }
    found
}

/// The pages whose tables can be drawn.
pub const SOURCES: [&str; AVAILABLE_PAGES.len() - 8] = sources();

pub fn template_of(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|template| template.id == id)
}

/// The columns picked by name; an empty one is chosen by the template.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picks {
    pub by: String,
    pub value: String,
    pub second: String,
}

/// A drawn template, the figures behind it, and what was taken for it.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub chart: Chart,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// Which column was used for what.
    pub used: Vec<(String, String)>,
    /// What is left out of the picture, when something is.
    pub notes: Vec<String>,
}

fn raw(cell: &Cell) -> &str {
    match cell {
        Cell::Text(text) | Cell::Link(text) | Cell::Pill(text, _) => text.trim(),
    }
}

/// A number as tables write it: a decimal comma and a per cent sign are understood.
fn number(text: &str) -> Option<f64> {
    let text = text.trim().trim_end_matches('%').trim_end();
    if !text.starts_with(|c: char| c.is_ascii_digit() || "+-.".contains(c)) {
        return None;
    }
    text.replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

/// The `YYYY-MM` of a date or a time that starts with one.
fn month(text: &str) -> Option<(i32, u32)> {
    let bytes = text.as_bytes();
    let digits = |range: std::ops::Range<usize>| {
        bytes
            .get(range)
            .is_some_and(|part| part.iter().all(u8::is_ascii_digit))
    };
    if !(digits(0..4) && bytes.get(4) == Some(&b'-') && digits(5..7)) {
        return None;
    }
    if bytes.len() > 7 && !(bytes[7] == b'-' && digits(8..10)) {
        return None;
    }
    let found = (text[..4].parse().ok()?, text[5..7].parse().ok()?);
    (1..=12).contains(&found.1).then_some(found)
}

/// A table with what its columns hold.
struct Data<'a> {
    table: &'a Table,
}

impl Data<'_> {
    fn text(&self, row: usize, column: usize) -> &str {
        self.table.rows[row].cells.get(column).map_or("", raw)
    }

    fn rows(&self) -> std::ops::Range<usize> {
        0..self.table.rows.len()
    }

    fn filled(&self, column: usize) -> impl Iterator<Item = &str> {
        self.rows()
            .map(move |row| self.text(row, column))
            .filter(|text| !text.is_empty())
    }

    fn all(&self, column: usize, test: impl Fn(&str) -> bool) -> bool {
        self.filled(column).next().is_some() && self.filled(column).all(test)
    }

    fn is_identity(&self, column: usize) -> bool {
        self.table.columns[column].eq_ignore_ascii_case("id")
            || self.rows().all(|row| {
                matches!(self.table.rows[row].cells.get(column), Some(Cell::Link(id)) if *id == self.table.rows[row].id)
            })
    }

    fn columns_where(&self, test: impl Fn(usize) -> bool) -> Vec<usize> {
        (0..self.table.columns.len())
            .filter(|&column| test(column))
            .collect()
    }

    fn dates(&self) -> Vec<usize> {
        self.columns_where(|column| self.all(column, |text| month(text).is_some()))
    }

    fn numbers(&self) -> Vec<usize> {
        self.columns_where(|column| {
            !self.is_identity(column) && self.all(column, |text| number(text).is_some())
        })
    }

    /// Columns of words, the ones that make groups (few different values) first.
    fn groups(&self) -> Vec<usize> {
        let words = self.columns_where(|column| {
            !self.is_identity(column)
                && self.all(column, |_| true)
                && !self.all(column, |text| number(text).is_some())
                && !self.all(column, |text| month(text).is_some())
        });
        let grouping = |column: &usize| {
            let different = self.filled(*column).collect::<BTreeSet<_>>().len();
            (2..=PLACES).contains(&different) && different < self.table.rows.len()
        };
        let (mut first, rest): (Vec<_>, Vec<_>) = words.into_iter().partition(grouping);
        first.extend(rest);
        first
    }

    /// What a record is called: its first column that is not the identity.
    fn name(&self) -> usize {
        (0..self.table.columns.len())
            .find(|&column| !self.is_identity(column) && self.all(column, |_| true))
            .unwrap_or(0)
    }

    fn picked(&self, name: &str) -> Result<Option<usize>, String> {
        let name = name.trim();
        if name.is_empty() {
            return Ok(None);
        }
        self.table
            .columns
            .iter()
            .position(|column| column.eq_ignore_ascii_case(name))
            .map(Some)
            .ok_or_else(|| {
                format!(
                    "there is no column {name}; the columns are: {}",
                    self.table.columns.join(", ")
                )
            })
    }

    fn label(&self, row: usize, column: usize) -> String {
        match self.text(row, column) {
            "" => EMPTY.to_owned(),
            text => text.to_owned(),
        }
    }
}

fn chart(title: String) -> Chart {
    Chart {
        title,
        points: Vec::new(),
        lines: Vec::new(),
        flagged: Vec::new(),
        bars: Vec::new(),
        labels: Vec::new(),
        forecast: Vec::new(),
        graph: None,
        across: Vec::new(),
    }
}

fn series(label: &str, values: Vec<f64>, tone: Tone) -> ChartSeries {
    ChartSeries {
        label: label.to_owned(),
        values,
        tone,
    }
}

fn line(label: &str, value: f64, tone: Tone) -> ChartLine {
    ChartLine {
        label: label.to_owned(),
        value,
        tone,
    }
}

/// A name short enough to stand under a bar; the table below the chart has it in full.
fn short(text: &str) -> String {
    const MOST: usize = 14;
    if text.chars().count() <= MOST {
        return text.to_owned();
    }
    format!("{}..", text.chars().take(MOST - 2).collect::<String>())
}

/// Different values in the order they come, with the rows of each.
fn grouped(data: &Data, column: usize) -> Vec<(String, Vec<usize>)> {
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for row in data.rows() {
        let name = data.label(row, column);
        match groups.iter_mut().find(|(known, _)| *known == name) {
            Some((_, rows)) => rows.push(row),
            None => groups.push((name, vec![row])),
        }
    }
    groups
}

/// The largest first; the ones that do not fit become one, `Other`.
fn largest(mut sums: Vec<(String, f64)>) -> Vec<(String, f64)> {
    sums.sort_by(|a, b| b.1.total_cmp(&a.1));
    if sums.len() > PLACES {
        let rest = sums.split_off(PLACES - 1);
        sums.push((
            format!("Other ({})", rest.len()),
            rest.iter().map(|(_, value)| value).sum(),
        ));
    }
    sums
}

/// Boxes of one column beside the middle of what belongs to them.
struct Boxes<'a> {
    key: &'a str,
    nodes: Vec<GraphNode>,
    edges: Vec<(usize, usize)>,
}

impl Boxes<'_> {
    /// A box of a record, or of no record when `id` is empty; a click on it stays in the picture.
    fn add(&mut self, id: &str, title: &str, kind: &str, at: (usize, usize), tone: Tone) -> usize {
        let plain = |text: &str| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|letter| letter.is_ascii_alphanumeric() || letter == '-')
        };
        self.nodes.push(GraphNode {
            id: format!("{}_{}", self.key, if plain(id) { id } else { "-" }),
            title: title.to_owned(),
            kind: kind.to_owned(),
            column: at.0,
            row: at.1,
            tone,
        });
        self.nodes.len() - 1
    }
}

fn no_column(what: &str) -> String {
    format!("this table has no column with {what}")
}

/// Draws a table with a template. `title` is what the table is about; `key` is the selection
/// the boxes of a diagram lead back to.
pub fn draw(
    template: &Template,
    title: &str,
    key: &str,
    table: &Table,
    picks: &Picks,
) -> Result<Drawn, String> {
    let data = Data { table };
    if table.rows.is_empty() {
        return Err("there are no records to draw yet".to_owned());
    }
    let by = data.picked(&picks.by)?;
    let value = data.picked(&picks.value)?;
    let second = data.picked(&picks.second)?;
    let head = |column: usize| table.columns[column].clone();
    let group = || {
        by.or_else(|| data.groups().first().copied())
            .ok_or_else(|| no_column("words to group by"))
    };
    let amount = |picked: Option<usize>, not: Option<usize>| -> Result<usize, String> {
        match picked {
            Some(column) if data.all(column, |text| number(text).is_some()) => Ok(column),
            Some(column) => Err(format!("{} does not hold numbers only", head(column))),
            None => data
                .numbers()
                .into_iter()
                .find(|column| Some(*column) != not)
                .ok_or_else(|| {
                    no_column(if not.is_some() {
                        "a second number"
                    } else {
                        "numbers"
                    })
                }),
        }
    };
    // A number to add up only when one was picked: otherwise the records are counted.
    let added = match value {
        Some(_) => Some(amount(value, None)?),
        None => None,
    };
    let measured = added.map_or_else(|| "Records".to_owned(), &head);
    let sum = |rows: &[usize]| match added {
        Some(column) => rows
            .iter()
            .filter_map(|&row| number(data.text(row, column)))
            .sum(),
        None => rows.len() as f64,
    };
    // The values of a column in the order of the records, without the empty ones.
    let values = |column: usize| {
        data.rows()
            .filter_map(|row| Some((row, number(data.text(row, column))?)))
            .collect::<Vec<_>>()
    };
    let date = || match by {
        Some(column) if data.all(column, |text| month(text).is_some()) => Ok(column),
        Some(column) => Err(format!(
            "{} does not hold dates (YYYY-MM-DD) only",
            head(column)
        )),
        None => data
            .dates()
            .first()
            .copied()
            .ok_or_else(|| no_column("dates (YYYY-MM-DD)")),
    };
    let mut drawn = Drawn {
        chart: chart(format!("{title}: {}", template.title.to_lowercase())),
        columns: Vec::new(),
        rows: Vec::new(),
        used: Vec::new(),
        notes: Vec::new(),
    };
    let said = |name: &str, column: usize| (name.to_owned(), head(column));
    match template.id {
        "pareto" | "count" | "total" | "share" => {
            let by = group()?;
            let added = if template.id == "total" {
                Some(amount(value, None)?)
            } else if template.id == "count" {
                None
            } else {
                added
            };
            let sums = grouped(&data, by)
                .into_iter()
                .map(|(name, rows)| {
                    let found = match added {
                        Some(column) => rows
                            .iter()
                            .filter_map(|&row| number(data.text(row, column)))
                            .sum(),
                        None => rows.len() as f64,
                    };
                    (name, found)
                })
                .collect::<Vec<_>>();
            let of = added.map_or_else(|| "Records".to_owned(), &head);
            let whole: f64 = sums.iter().map(|(_, value)| value).sum();
            if template.id != "total"
                && (whole <= 0.0 || sums.iter().any(|(_, value)| *value < 0.0))
            {
                return Err(format!(
                    "{of} has to add up to more than zero, with nothing below it"
                ));
            }
            let sums = largest(sums);
            drawn.used.push(said("Group", by));
            if let Some(column) = added {
                drawn.used.push(said("Value", column));
            }
            drawn.columns = vec![head(by), of.clone()];
            drawn.chart.labels = sums.iter().map(|(name, _)| short(name)).collect();
            let share = template.id == "share";
            drawn.chart.bars = vec![series(
                if share { "Share in %" } else { &of },
                sums.iter()
                    .map(|(_, value)| if share { value / whole * 100.0 } else { *value })
                    .collect(),
                Tone::Blue,
            )];
            if template.id != "total" {
                drawn.columns.push("Share".to_owned());
            }
            if template.id == "pareto" {
                drawn.columns.push("Running share".to_owned());
                drawn.chart.lines = vec![line("80 %", whole * 0.8, Tone::Orange)];
            }
            let mut running = 0.0;
            for (name, value) in &sums {
                running += value;
                let mut cells = vec![name.clone(), figure(*value)];
                if template.id != "total" {
                    cells.push(format!("{:.1} %", value / whole * 100.0));
                }
                if template.id == "pareto" {
                    cells.push(format!("{:.1} %", running / whole * 100.0));
                    drawn.chart.points.push(running);
                }
                drawn.rows.push(cells);
            }
        }
        "average" => {
            let (by, value) = (group()?, amount(value, None)?);
            let mut means = grouped(&data, by)
                .into_iter()
                .filter_map(|(name, rows)| {
                    let found = rows
                        .iter()
                        .filter_map(|&row| number(data.text(row, value)))
                        .collect::<Vec<_>>();
                    (!found.is_empty()).then(|| {
                        let mean = found.iter().sum::<f64>() / found.len() as f64;
                        (name, mean, found.len())
                    })
                })
                .collect::<Vec<_>>();
            means.sort_by(|a, b| b.1.total_cmp(&a.1));
            if means.len() > PLACES {
                drawn.notes.push(format!(
                    "{} more groups are not drawn",
                    means.len() - PLACES
                ));
                means.truncate(PLACES);
            }
            drawn.used = vec![said("Group", by), said("Value", value)];
            drawn.columns = vec![
                head(by),
                format!("Average of {}", head(value)),
                "Records".into(),
            ];
            drawn.chart.labels = means.iter().map(|(name, ..)| short(name)).collect();
            drawn.chart.bars = vec![series(
                &drawn.columns[1],
                means.iter().map(|(_, mean, _)| *mean).collect(),
                Tone::Blue,
            )];
            drawn.rows = means
                .iter()
                .map(|(name, mean, count)| vec![name.clone(), figure(*mean), count.to_string()])
                .collect();
        }
        "cross" => {
            const TONES: [Tone; 4] = [Tone::Blue, Tone::Orange, Tone::Green, Tone::Red];
            let by = group()?;
            let second = second
                .or_else(|| data.groups().into_iter().find(|column| *column != by))
                .ok_or_else(|| no_column("a second group"))?;
            let mut groups = grouped(&data, by);
            let mut parts = grouped(&data, second);
            parts.sort_by_key(|(_, rows)| std::cmp::Reverse(rows.len()));
            for (most, list, what) in [
                (PLACES, &mut groups, head(by)),
                (TONES.len(), &mut parts, head(second)),
            ] {
                if list.len() > most {
                    drawn.notes.push(format!(
                        "{} more values of {what} are not drawn",
                        list.len() - most
                    ));
                    list.truncate(most);
                }
            }
            drawn.used = vec![said("Group", by), said("Second", second)];
            drawn.columns = std::iter::once(head(by))
                .chain(parts.iter().map(|(name, _)| name.clone()))
                .collect();
            drawn.chart.labels = groups.iter().map(|(name, _)| short(name)).collect();
            let count = |rows: &[usize], part: &[usize]| {
                rows.iter().filter(|row| part.contains(row)).count()
            };
            drawn.chart.bars = parts
                .iter()
                .zip(TONES)
                .map(|((name, part), tone)| {
                    series(
                        name,
                        groups
                            .iter()
                            .map(|(_, rows)| count(rows, part) as f64)
                            .collect(),
                        tone,
                    )
                })
                .collect();
            drawn.rows = groups
                .iter()
                .map(|(name, rows)| {
                    std::iter::once(name.clone())
                        .chain(parts.iter().map(|(_, part)| count(rows, part).to_string()))
                        .collect()
                })
                .collect();
        }
        "compare" => {
            let first = amount(value, second)?;
            let other = amount(second, Some(first))?;
            let name = by.unwrap_or_else(|| data.name());
            let mut rows = data
                .rows()
                .filter(|&row| {
                    number(data.text(row, first)).is_some()
                        || number(data.text(row, other)).is_some()
                })
                .collect::<Vec<_>>();
            if rows.len() > PLACES {
                drawn.notes.push(format!(
                    "{} more records are not drawn",
                    rows.len() - PLACES
                ));
                rows.truncate(PLACES);
            }
            let of = |column: usize| {
                rows.iter()
                    .map(|&row| number(data.text(row, column)).unwrap_or(0.0))
                    .collect::<Vec<_>>()
            };
            drawn.used = vec![said("Value", first), said("Second", other)];
            drawn.columns = vec![head(name), head(first), head(other)];
            drawn.chart.labels = rows
                .iter()
                .map(|&row| short(&data.label(row, name)))
                .collect();
            drawn.chart.bars = vec![
                series(&head(first), of(first), Tone::Blue),
                series(&head(other), of(other), Tone::Orange),
            ];
            drawn.rows = rows
                .iter()
                .map(|&row| {
                    vec![
                        data.label(row, name),
                        data.text(row, first).to_owned(),
                        data.text(row, other).to_owned(),
                    ]
                })
                .collect();
        }
        "trend" => {
            let by = date()?;
            let index = |(year, month): (i32, u32)| year * 12 + month as i32 - 1;
            let found = data
                .rows()
                .filter_map(|row| Some((index(month(data.text(row, by))?), row)))
                .collect::<Vec<_>>();
            let first = found.iter().map(|(at, _)| *at).min().unwrap_or(0);
            let last = found.iter().map(|(at, _)| *at).max().unwrap_or(0);
            let from = first.max(last - MONTHS as i32 + 1);
            if from > first {
                drawn
                    .notes
                    .push(format!("only the last {MONTHS} months are drawn"));
            }
            drawn.used.push(said("Date", by));
            if let Some(column) = added {
                drawn.used.push(said("Value", column));
            }
            drawn.columns = vec!["Month".to_owned(), measured.clone()];
            for at in from..=last {
                let rows = found
                    .iter()
                    .filter(|(month, _)| *month == at)
                    .map(|(_, row)| *row)
                    .collect::<Vec<_>>();
                let name = format!("{:04}-{:02}", at.div_euclid(12), at.rem_euclid(12) + 1);
                let total = sum(&rows);
                drawn.chart.points.push(total);
                drawn.chart.labels.push(name.clone());
                drawn.rows.push(vec![name, figure(total)]);
            }
        }
        "run" | "control" => {
            let column = amount(value, None)?;
            let found = values(column);
            let numbers = found.iter().map(|(_, value)| *value).collect::<Vec<_>>();
            drawn.used.push(said("Value", column));
            drawn.columns = vec!["Record".to_owned(), head(column)];
            if template.id == "run" {
                let mut sorted = numbers.clone();
                sorted.sort_by(f64::total_cmp);
                let half = sorted.len() / 2;
                let median = if sorted.len() % 2 == 1 {
                    sorted[half]
                } else {
                    (sorted[half - 1] + sorted[half]) / 2.0
                };
                drawn.chart.lines = vec![line("Median", median, Tone::Green)];
            } else {
                let limits = control_chart(&numbers, ChartKind::Individuals)
                    .ok_or("a control chart needs at least two values")?;
                drawn.chart.lines = vec![
                    line("UCL", limits.upper, Tone::Red),
                    line("CL", limits.centre, Tone::Green),
                    line("LCL", limits.lower, Tone::Red),
                ];
                drawn.chart.flagged = (0..numbers.len())
                    .filter(|&at| numbers[at] > limits.upper || numbers[at] < limits.lower)
                    .collect();
                if let Some(few) = crate::spc_model::preliminary(&limits) {
                    drawn
                        .notes
                        .push(format!("the limits are preliminary: {few}"));
                }
                drawn.columns.push("Limits".to_owned());
            }
            for (at, (row, value)) in found.iter().enumerate() {
                let mut cells = vec![data.label(*row, data.name()), figure(*value)];
                if template.id == "control" {
                    let outside = drawn.chart.flagged.contains(&at);
                    cells.push(if outside { "outside" } else { "inside" }.to_owned());
                }
                drawn.rows.push(cells);
            }
            drawn.chart.points = numbers;
        }
        "histogram" => {
            let column = amount(value, None)?;
            let numbers = values(column)
                .into_iter()
                .map(|(_, value)| value)
                .collect::<Vec<_>>();
            let low = numbers.iter().copied().fold(f64::MAX, f64::min);
            let high = numbers.iter().copied().fold(f64::MIN, f64::max);
            // Sturges' rule; values that are all the same stand in one bar.
            let bins = if high > low {
                ((numbers.len() as f64).log2().ceil() as usize + 1).clamp(3, PLACES)
            } else {
                1
            };
            let width = (high - low) / bins as f64;
            let mut counts = vec![0.0; bins];
            for value in &numbers {
                let at = if width > 0.0 {
                    (((value - low) / width) as usize).min(bins - 1)
                } else {
                    0
                };
                counts[at] += 1.0;
            }
            drawn.used.push(said("Value", column));
            drawn.columns = vec![
                format!("{} from", head(column)),
                "to".into(),
                "Records".into(),
            ];
            for (at, count) in counts.iter().enumerate() {
                let from = low + width * at as f64;
                drawn.chart.labels.push(figure(from + width / 2.0));
                drawn
                    .rows
                    .push(vec![figure(from), figure(from + width), figure(*count)]);
            }
            drawn.chart.bars = vec![series("Records", counts, Tone::Blue)];
        }
        "scatter" => {
            let across = amount(value, second)?;
            let up = amount(second, Some(across))?;
            let pairs = data
                .rows()
                .filter_map(|row| {
                    Some((
                        row,
                        number(data.text(row, across))?,
                        number(data.text(row, up))?,
                    ))
                })
                .collect::<Vec<_>>();
            if pairs.is_empty() {
                return Err("no record has both numbers".to_owned());
            }
            drawn.used = vec![said("Across", across), said("Up", up)];
            if let Some(r) = correlation(&pairs) {
                drawn.used.push((
                    "Correlation r".to_owned(),
                    format!("{r:.2} from {} records", pairs.len()),
                ));
            }
            drawn.columns = vec!["Record".to_owned(), head(across), head(up)];
            drawn.rows = pairs
                .iter()
                .map(|(row, x, y)| vec![data.label(*row, data.name()), figure(*x), figure(*y)])
                .collect();
            drawn.chart.across = pairs.iter().map(|(_, x, _)| *x).collect();
            drawn.chart.points = pairs.iter().map(|(_, _, y)| *y).collect();
            drawn.chart.title = format!("{title}: {} (up) by {} (across)", head(up), head(across));
        }
        "tree" | "causeeffect" => {
            let causes = template.id == "causeeffect";
            let by = group()?;
            let between = second.filter(|_| !causes);
            let name = second.filter(|_| causes).unwrap_or_else(|| {
                let name = data.name();
                if name != by {
                    return name;
                }
                // The group is the first column: the records are told by another one.
                data.columns_where(|column| {
                    column != by && !data.is_identity(column) && data.all(column, |_| true)
                })
                .first()
                .copied()
                .unwrap_or(name)
            });
            drawn.used.push(said("Group", by));
            if let Some(column) = between {
                drawn.used.push(said("Second", column));
            }
            drawn.used.push(said("Boxes", name));
            let mut boxes = Boxes {
                key,
                nodes: Vec::new(),
                edges: Vec::new(),
            };
            // The records stand under each other; a group stands beside the middle of its own.
            let leaf = if causes {
                0
            } else if between.is_some() {
                3
            } else {
                2
            };
            let trunk = if causes { 2 } else { 0 };
            let (mut row_at, mut group_boxes) = (0, Vec::new());
            for (group_name, rows) in grouped(&data, by) {
                if row_at == PLACES {
                    break;
                }
                let from = row_at;
                let parts = match between {
                    Some(column) => grouped(&data, column)
                        .into_iter()
                        .map(|(part, of)| {
                            let of = of.into_iter().filter(|row| rows.contains(row)).collect();
                            (Some(part), of)
                        })
                        .filter(|(_, of): &(_, Vec<usize>)| !of.is_empty())
                        .collect(),
                    None => vec![(None, rows)],
                };
                let mut children = Vec::new();
                for (part, of) in parts {
                    let part_from = row_at;
                    let mut leaves = Vec::new();
                    for row in of {
                        if row_at == PLACES {
                            break;
                        }
                        let kind = head(name).to_lowercase();
                        let id = &table.rows[row].id;
                        let title = data.label(row, name);
                        leaves.push(boxes.add(id, &title, &kind, (leaf, row_at), Tone::Blue));
                        drawn.rows.push(vec![group_name.clone(), title]);
                        row_at += 1;
                    }
                    if leaves.is_empty() {
                        break;
                    }
                    match (part, between) {
                        (Some(part), Some(column)) => {
                            let at = (2, (part_from + row_at - 1) / 2);
                            let kind = head(column).to_lowercase();
                            let parent = boxes.add("", &part, &kind, at, Tone::Green);
                            boxes
                                .edges
                                .extend(leaves.iter().map(|&leaf| (parent, leaf)));
                            children.push(parent);
                        }
                        _ => children.extend(leaves),
                    }
                }
                if children.is_empty() {
                    break;
                }
                let at = (1, (from + row_at - 1) / 2);
                let kind = head(by).to_lowercase();
                let parent = boxes.add("", &group_name, &kind, at, Tone::Orange);
                boxes
                    .edges
                    .extend(children.iter().map(|&child| (parent, child)));
                group_boxes.push(parent);
            }
            let what = if causes { "effect" } else { "all" };
            let tone = if causes { Tone::Red } else { Tone::Blue };
            let root = boxes.add("", title, what, (trunk, (row_at - 1) / 2), tone);
            boxes
                .edges
                .extend(group_boxes.iter().map(|&group| (root, group)));
            left_out(&mut drawn, table.rows.len() - row_at);
            drawn.columns = vec![head(by), head(name)];
            drawn.chart.graph = Some(Graph {
                shape: crate::view_model::GraphShape::Columns,
                nodes: boxes.nodes,
                edges: boxes.edges,
            });
        }
        "flow" | "timeline" => {
            let name = second.unwrap_or_else(|| data.name());
            let mut rows = data.rows().collect::<Vec<_>>();
            let by = if template.id == "timeline" {
                let by = date()?;
                rows.retain(|&row| !data.text(row, by).is_empty());
                rows.sort_by_key(|&row| data.text(row, by));
                drawn.used.push(said("Date", by));
                Some(by)
            } else {
                None
            };
            drawn.used.push(said("Boxes", name));
            let mut boxes = Boxes {
                key,
                nodes: Vec::new(),
                edges: Vec::new(),
            };
            // Columns of steps, read from the top down and then to the right.
            const DOWN: usize = PLACES;
            const COLUMNS: usize = 3;
            left_out(&mut drawn, rows.len().saturating_sub(DOWN * COLUMNS));
            for (at, &row) in rows.iter().take(DOWN * COLUMNS).enumerate() {
                let kind = match by {
                    Some(by) => data.text(row, by).to_owned(),
                    None => format!("step {}", at + 1),
                };
                let title = data.label(row, name);
                let place = (at / DOWN, at % DOWN);
                boxes.add(&table.rows[row].id, &title, &kind, place, Tone::Blue);
                if at > 0 {
                    boxes.edges.push((at - 1, at));
                }
                drawn.rows.push(vec![kind, title]);
            }
            drawn.columns = vec![by.map_or_else(|| "Step".to_owned(), &head), head(name)];
            drawn.chart.graph = Some(Graph {
                shape: crate::view_model::GraphShape::Columns,
                nodes: boxes.nodes,
                edges: boxes.edges,
            });
        }
        "relation" => {
            let by = group()?;
            let second = second
                .or_else(|| data.groups().into_iter().find(|column| *column != by))
                .ok_or_else(|| no_column("a second group"))?;
            let mut sides = [grouped(&data, by), grouped(&data, second)];
            for side in &mut sides {
                if side.len() > PLACES {
                    drawn
                        .notes
                        .push(format!("{} more values are not drawn", side.len() - PLACES));
                    side.truncate(PLACES);
                }
            }
            let mut boxes = Boxes {
                key,
                nodes: Vec::new(),
                edges: Vec::new(),
            };
            for (column, (side, tone)) in sides.iter().zip([Tone::Blue, Tone::Green]).enumerate() {
                let kind = head([by, second][column]).to_lowercase();
                for (row, (name, _)) in side.iter().enumerate() {
                    boxes.add("", name, &kind, (column, row), tone);
                }
            }
            for (a, (name, rows)) in sides[0].iter().enumerate() {
                for (b, (other, of)) in sides[1].iter().enumerate() {
                    let both = rows.iter().filter(|row| of.contains(row)).count();
                    if both > 0 {
                        boxes.edges.push((a, sides[0].len() + b));
                        drawn
                            .rows
                            .push(vec![name.clone(), other.clone(), both.to_string()]);
                    }
                }
            }
            drawn.used = vec![said("Group", by), said("Second", second)];
            drawn.columns = vec![head(by), head(second), "Records".to_owned()];
            drawn.chart.graph = Some(Graph {
                shape: crate::view_model::GraphShape::Columns,
                nodes: boxes.nodes,
                edges: boxes.edges,
            });
        }
        other => return Err(format!("there is no template {other}")),
    }
    Ok(drawn)
}

fn left_out(drawn: &mut Drawn, records: usize) {
    if records > 0 {
        drawn
            .notes
            .push(format!("{records} more records are not drawn"));
    }
}

/// Pearson's r; none for fewer than three pairs or a number that never changes.
fn correlation(pairs: &[(usize, f64, f64)]) -> Option<f64> {
    if pairs.len() < 3 {
        return None;
    }
    let count = pairs.len() as f64;
    let (mx, my) = (
        pairs.iter().map(|(_, x, _)| x).sum::<f64>() / count,
        pairs.iter().map(|(_, _, y)| y).sum::<f64>() / count,
    );
    let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
    for (_, x, y) in pairs {
        xy += (x - mx) * (y - my);
        xx += (x - mx).powi(2);
        yy += (y - my).powi(2);
    }
    (xx > 0.0 && yy > 0.0).then(|| xy / (xx * yy).sqrt())
}

/// The columns a person can pick: for a group or a text, and for a number.
pub fn pickable(table: &Table) -> (Vec<String>, Vec<String>) {
    let data = Data { table };
    let named = |columns: Vec<usize>| {
        columns
            .into_iter()
            .map(|column| table.columns[column].clone())
            .collect::<Vec<_>>()
    };
    (
        named(data.columns_where(|column| !data.is_identity(column))),
        named(data.numbers()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view_model::TableRow;

    fn table(columns: &[&str], rows: &[&[&str]]) -> Table {
        Table {
            title: "T".to_owned(),
            columns: columns.iter().map(|&column| column.to_owned()).collect(),
            rows: rows
                .iter()
                .enumerate()
                .map(|(at, cells)| {
                    let id = format!("q-{}", at + 1);
                    TableRow {
                        id: id.clone(),
                        cells: std::iter::once(Cell::Link(id))
                            .chain(cells.iter().map(|&cell| Cell::text(cell)))
                            .collect(),
                    }
                })
                .collect(),
        }
    }

    fn sample() -> Table {
        table(
            &["ID", "Name", "Kind", "Planned", "Actual", "Date"],
            &[
                &["a", "burr", "10", "12", "2026-01-05"],
                &["b", "scratch", "20", "19", "2026-01-20"],
                &["c", "burr", "30", "33", "2026-03-02"],
                &["d", "burr", "40", "41,5", "2026-03-09"],
            ],
        )
    }

    fn drawn(id: &str, picks: Picks) -> Drawn {
        draw(template_of(id).unwrap(), "T", "t_x", &sample(), &picks).unwrap()
    }

    #[test]
    fn every_template_draws_a_table_that_has_everything_with_no_column_picked() {
        for template in &TEMPLATES {
            let found = draw(template, "T", "t_x", &sample(), &Picks::default());
            // Only one column makes groups here, the second falls back to the names.
            let found = found.unwrap_or_else(|error| panic!("{}: {error}", template.id));
            assert_eq!(template.kind == "Diagram", found.chart.graph.is_some());
            assert!(!found.rows.is_empty(), "{}", template.id);
            for row in &found.rows {
                assert_eq!(row.len(), found.columns.len(), "{}", template.id);
            }
        }
    }

    #[test]
    fn a_pareto_is_sorted_and_runs_up_to_the_whole() {
        let counted = drawn("pareto", Picks::default());
        assert_eq!(counted.chart.labels, ["burr", "scratch"]);
        assert_eq!(counted.chart.points, [3.0, 4.0]);
        assert_eq!(counted.rows[0], ["burr", "3", "75.0 %", "75.0 %"]);
        let added = drawn(
            "pareto",
            Picks {
                value: "planned".to_owned(),
                ..Picks::default()
            },
        );
        assert_eq!(added.chart.points, [80.0, 100.0]);
    }

    #[test]
    fn a_trend_keeps_the_months_with_nothing() {
        let trend = drawn("trend", Picks::default());
        assert_eq!(trend.chart.labels, ["2026-01", "2026-02", "2026-03"]);
        assert_eq!(trend.chart.points, [2.0, 0.0, 2.0]);
    }

    #[test]
    fn a_histogram_counts_every_value_once() {
        let spread = drawn("histogram", Picks::default());
        assert_eq!(spread.chart.bars[0].values.iter().sum::<f64>(), 4.0);
        let same = draw(
            template_of("histogram").unwrap(),
            "T",
            "t",
            &table(&["ID", "N"], &[&["5"], &["5"]]),
            &Picks::default(),
        )
        .unwrap();
        assert_eq!(same.chart.bars[0].values, [2.0]);
    }

    #[test]
    fn a_scatter_plot_has_a_place_across_for_every_point() {
        let scatter = drawn("scatter", Picks::default());
        assert_eq!(scatter.chart.across, [10.0, 20.0, 30.0, 40.0]);
        assert_eq!(scatter.chart.points, [12.0, 19.0, 33.0, 41.5]);
        assert!(scatter.used[2].1.starts_with("0.99"));
    }

    #[test]
    fn diagrams_connect_their_boxes_and_stay_on_their_records() {
        let tree = drawn("tree", Picks::default()).chart.graph.unwrap();
        assert_eq!((tree.nodes.len(), tree.edges.len()), (4 + 2 + 1, 4 + 2));
        assert!(tree.nodes.iter().any(|node| node.id == "t_x_q-1"));
        let mut places = tree
            .nodes
            .iter()
            .map(|node| (node.column, node.row))
            .collect::<Vec<_>>();
        places.sort();
        places.dedup();
        assert_eq!(places.len(), tree.nodes.len(), "no box covers another");
        let flow = drawn("flow", Picks::default()).chart.graph.unwrap();
        assert_eq!(flow.edges, [(0, 1), (1, 2), (2, 3)]);
    }

    #[test]
    fn what_does_not_fit_is_said() {
        let names = (0..40).map(|at| format!("n{at}")).collect::<Vec<_>>();
        let rows = names
            .iter()
            .map(|name| vec![name.as_str()])
            .collect::<Vec<_>>();
        let rows = rows.iter().map(Vec::as_slice).collect::<Vec<_>>();
        let many = table(&["ID", "Name"], &rows);
        let of = |id| draw(template_of(id).unwrap(), "T", "t", &many, &Picks::default()).unwrap();
        assert_eq!(of("tree").notes, ["28 more records are not drawn"]);
        assert_eq!(of("flow").notes, ["4 more records are not drawn"]);
        assert_eq!(of("count").rows.last().unwrap()[0], "Other (29)");
        assert_eq!(
            of("count").chart.bars[0].values.iter().sum::<f64>(),
            40.0,
            "nothing is lost in Other"
        );
    }

    #[test]
    fn a_wrong_pick_says_what_can_be_picked() {
        let pick = |by: &str, value: &str| Picks {
            by: by.to_owned(),
            value: value.to_owned(),
            second: String::new(),
        };
        let fails =
            |id, picks| draw(template_of(id).unwrap(), "T", "t", &sample(), &picks).unwrap_err();
        assert!(fails("count", pick("Colour", "")).contains("the columns are: ID, Name, Kind"));
        assert!(fails("total", pick("", "Kind")).contains("does not hold numbers only"));
        assert!(fails("trend", pick("Kind", "")).contains("does not hold dates"));
    }

    #[test]
    fn numbers_and_dates_are_told_from_words() {
        assert_eq!(number("41,5"), Some(41.5));
        assert_eq!(number("12.5 %"), Some(12.5));
        assert_eq!(number("nan"), None);
        assert_eq!(number("inf"), None);
        assert_eq!(number("-3"), Some(-3.0));
        assert_eq!(month("2026-12-15"), Some((2026, 12)));
        assert_eq!(month("2026-13"), None);
        assert_eq!(month("2026-12x"), None);
        assert_eq!(month("č26-12-15"), None);
    }

    #[test]
    fn template_names_are_no_page_names_and_fit_an_address() {
        for id in TEMPLATE_IDS {
            assert!(id.chars().all(|letter| letter.is_ascii_lowercase()));
            assert!(!AVAILABLE_PAGES.contains(&id), "{id}");
        }
        assert!(AVAILABLE_PAGES.iter().all(|page| !page.contains('_')));
        assert!(SOURCES.iter().all(|page| !page.is_empty()));
    }
}
