//! Methods for engineering, research and market work, worked out on the table of any page. A
//! method takes a table (the records a page shows) and gives figures and tables again: what the
//! numbers are like, whether two of them go together, whether groups differ, which few things
//! make most of a total, how concentrated a market is, which option scores best on weighted
//! criteria, which factor moves a result most. Plain arithmetic on the records: no model, no
//! random number, no clock; the same records give the same answer, and every answer names the
//! records it was worked out from. A reading is a reading of the records and never a proof of a
//! cause. Nothing is stored here; a saved run is a record of the register `method-run`.

use crate::view_model::{Cell, Kpi, Table, TableRow, Tone};

pub struct Method {
    pub id: &'static str,
    pub title: &'static str,
    /// Engineering, Research or Market.
    pub group: &'static str,
    pub use_for: &'static str,
    pub needs: &'static str,
}

pub const METHODS: [Method; 10] = [
    Method {
        id: "describe",
        title: "Describe the numbers",
        group: "Research",
        use_for: "Count, mean, spread, smallest, middle and largest of every numeric column, and the values far outside the rest.",
        needs: "numeric columns",
    },
    Method {
        id: "correlation",
        title: "Do two columns go together",
        group: "Research",
        use_for: "The straight line through two numeric columns and how closely the records follow it (r and r squared).",
        needs: "two numeric columns",
    },
    Method {
        id: "compare",
        title: "Compare groups",
        group: "Research",
        use_for: "Whether the mean of a number differs between the groups of a column more than within them (one-way F and eta squared).",
        needs: "a numeric column and a column that divides the records in groups",
    },
    Method {
        id: "effects",
        title: "Main effects (two-level experiment)",
        group: "Engineering",
        use_for: "For each factor with two levels, how far the mean result moves from its low to its high level, largest first, with its p; and the interaction of every pair of factors (does the effect of one depend on the level of the other).",
        needs: "a numeric result and columns with two values each",
    },
    Method {
        id: "regression",
        title: "Line through several columns",
        group: "Research",
        use_for: "How a result follows several numeric columns together: the coefficients with their p, R squared, and the p of the whole line.",
        needs: "a numeric result and numeric columns to follow it",
    },
    Method {
        id: "priority",
        title: "Priority matrix (QFD)",
        group: "Engineering",
        use_for: "Which characteristics matter most: the importance of each requirement times how strongly it bears on each characteristic (0, 1, 3, 9).",
        needs: "a column of importance and numeric columns of relations",
    },
    Method {
        id: "stack",
        title: "Tolerance stack",
        group: "Engineering",
        use_for: "The gap of a chain of parts with its worst case and its statistical (RSS) range.",
        needs: "numeric columns of nominal size and tolerance, and optionally a direction",
    },
    Method {
        id: "weighted",
        title: "Weighted decision matrix",
        group: "Engineering",
        use_for: "Scores each record as an option over criteria with weights (a minus before a weight means lower is better) and ranks them.",
        needs: "numeric columns as criteria",
    },
    Method {
        id: "pareto",
        title: "Pareto / ABC",
        group: "Market",
        use_for: "Which few categories make most of the total (A to 80 %, B to 95 %, C the rest): customers by sales, defects by cost.",
        needs: "a column that divides the records, and optionally a number to add up",
    },
    Method {
        id: "share",
        title: "Shares and concentration",
        group: "Market",
        use_for: "The share of each category in the total and how concentrated the whole is (Herfindahl-Hirschman index).",
        needs: "a column that divides the records, and optionally a number to add up",
    },
];

/// The identities of the methods, as a register field takes them.
pub const METHOD_IDS: [&str; METHODS.len()] = method_ids();

const fn method_ids() -> [&'static str; METHODS.len()] {
    let mut ids = [""; METHODS.len()];
    let mut at = 0;
    while at < METHODS.len() {
        ids[at] = METHODS[at].id;
        at += 1;
    }
    ids
}

pub fn method_of(id: &str) -> Option<&'static Method> {
    METHODS.iter().find(|method| method.id == id)
}

/// The columns a run uses and the filter; empty is chosen by what the table holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    /// The number worked on (the result, the first of two, the total to add up).
    pub value: String,
    /// The column that divides the records in groups or categories.
    pub group: String,
    /// The second number (correlation).
    pub second: String,
    /// Criteria and weights of the decision matrix: `Cost:-2, Quality:3`.
    pub weights: String,
    pub filter_column: String,
    pub filter_value: String,
}

/// What a method makes of a table.
#[derive(Debug, Default)]
pub struct Done {
    pub kpis: Vec<Kpi>,
    pub tables: Vec<Table>,
    /// How to read it, and what it does not say.
    pub notes: Vec<String>,
    /// What was taken for the method, to tell the person.
    pub used: Vec<(String, String)>,
    /// The records the figures are worked out from: their identity and name.
    pub records: Vec<(String, String)>,
}

/// The most rows of a table of results, and of the list of the records behind them.
const MOST_ROWS: usize = 40;

fn text(cell: &Cell) -> String {
    match cell {
        Cell::Text(text) => text.clone(),
        Cell::Link(id) => id.clone(),
        Cell::Pill(text, _) => text.clone(),
    }
}

fn cell_at(row: &TableRow, column: usize) -> String {
    row.cells.get(column).map(text).unwrap_or_default()
}

/// The number a cell says: `12.5`, `95 %`, `3.2 mm`; not a date, an identity or a word.
pub fn number(text: &str) -> Option<f64> {
    let mut words = text.split_whitespace();
    let first = words.next()?;
    let first = first.strip_suffix('%').unwrap_or(first);
    let value = first
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())?;
    match words.next() {
        None => Some(value),
        Some(unit) if words.next().is_none() && number_free(unit) => Some(value),
        Some(_) => None,
    }
}

fn number_free(text: &str) -> bool {
    text.parse::<f64>().is_err()
}

fn column_named(table: &Table, name: &str) -> Result<Option<usize>, String> {
    if name.is_empty() {
        return Ok(None);
    }
    table
        .columns
        .iter()
        .position(|column| column.eq_ignore_ascii_case(name.trim()))
        .map(Some)
        .ok_or_else(|| {
            format!(
                "there is no column {name}; the columns are: {}",
                table.columns.join(", ")
            )
        })
}

fn is_identity(rows: &[&TableRow], column: usize) -> bool {
    rows.iter()
        .all(|row| matches!(row.cells.get(column), Some(Cell::Link(_))))
}

/// The columns that hold numbers: at least three, and four of five of what is filled.
fn numeric_columns(table: &Table, rows: &[&TableRow]) -> Vec<usize> {
    (0..table.columns.len())
        .filter(|&column| {
            if is_identity(rows, column) {
                return false;
            }
            let filled = rows
                .iter()
                .filter(|row| !cell_at(row, column).is_empty())
                .count();
            let numbers = rows
                .iter()
                .filter(|row| number(&cell_at(row, column)).is_some())
                .count();
            numbers >= 3 && numbers * 5 >= filled * 4
        })
        .collect()
}

fn distinct(rows: &[&TableRow], column: usize) -> Vec<String> {
    let mut values = rows
        .iter()
        .map(|row| cell_at(row, column))
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    values.sort();
    values.dedup();
    values
}

/// The columns to divide records by: two to twelve different values, not an identity, not a
/// number. A column named like a status or a type comes first.
fn category_columns(table: &Table, rows: &[&TableRow], numeric: &[usize]) -> Vec<usize> {
    let mut found = (0..table.columns.len())
        .filter(|column| !numeric.contains(column) && !is_identity(rows, *column))
        .filter(|&column| {
            let values = distinct(rows, column);
            (2..=12).contains(&values.len()) && values.len() < rows.len().max(3)
        })
        .collect::<Vec<_>>();
    let rank = |column: &usize| {
        let name = table.columns[*column].to_lowercase();
        [
            "status", "state", "level", "phase", "type", "kind", "result", "category", "customer",
        ]
        .iter()
        .position(|word| name.contains(word))
        .unwrap_or(99)
    };
    found.sort_by_key(rank);
    found
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// The sample standard deviation; none for fewer than two values.
fn deviation(values: &[f64]) -> Option<f64> {
    if values.len() < 2 {
        return None;
    }
    let centre = mean(values);
    let sum = values.iter().map(|v| (v - centre).powi(2)).sum::<f64>();
    Some((sum / (values.len() as f64 - 1.0)).sqrt())
}

/// The value a fraction of the way through the sorted values, between neighbours.
fn quantile(sorted: &[f64], fraction: f64) -> f64 {
    let at = fraction * (sorted.len() as f64 - 1.0);
    let (low, high) = (at.floor() as usize, at.ceil() as usize);
    sorted[low] + (sorted[high] - sorted[low]) * (at - low as f64)
}

fn sorted(values: &[f64]) -> Vec<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted
}

/// A figure for a table, with no more digits than say something.
pub fn figure(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    if value.fract() == 0.0 && value.abs() < 1e15 {
        return format!("{value:.0}");
    }
    let magnitude = value.abs();
    let digits = if magnitude >= 1000.0 {
        0
    } else if magnitude >= 100.0 {
        1
    } else if magnitude >= 1.0 {
        2
    } else {
        3
    };
    format!("{value:.digits$}")
}

fn kpi(label: &str, value: String, foot: &str) -> Kpi {
    Kpi {
        label: label.to_owned(),
        value,
        foot: foot.to_owned(),
        tone: Tone::Blue,
    }
}

fn result_table(title: String, columns: &[&str], lines: Vec<Vec<String>>) -> Table {
    Table {
        title,
        columns: columns.iter().map(|&column| column.to_owned()).collect(),
        rows: lines
            .into_iter()
            .map(|cells| TableRow {
                id: String::new(),
                cells: cells.into_iter().map(Cell::Text).collect(),
            })
            .collect(),
    }
}

/// A column that must hold numbers: the one named, or the first the table has that is not in
/// `not`.
fn numeric_choice(
    data: &Table,
    name: &str,
    numeric: &[usize],
    not: &[usize],
    what: &str,
) -> Result<usize, String> {
    match column_named(data, name)? {
        Some(column) if numeric.contains(&column) => Ok(column),
        Some(column) => Err(format!("{} does not hold numbers", data.columns[column])),
        None => numeric
            .iter()
            .copied()
            .find(|column| !not.contains(column))
            .ok_or_else(|| format!("the table has no numeric column for {what}")),
    }
}

/// The records behind a result, named, so that the answer can be traced to them.
fn name_of(row: &TableRow) -> String {
    [cell_at(row, 0), cell_at(row, 1)]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" - ")
}

/// The method applied to a table. `title` names the page the table is from.
pub fn apply(method: &Method, title: &str, data: &Table, choice: &Choice) -> Result<Done, String> {
    let filter = column_named(data, &choice.filter_column)?;
    let rows: Vec<&TableRow> = data
        .rows
        .iter()
        .filter(|row| match filter {
            Some(column) => cell_at(row, column)
                .to_lowercase()
                .contains(&choice.filter_value.to_lowercase()),
            None => true,
        })
        .collect();
    if rows.is_empty() {
        return Err(if filter.is_some() {
            "no record has that value in that column".to_owned()
        } else {
            "the table has no records yet".to_owned()
        });
    }
    let numeric = numeric_columns(data, &rows);
    let categories = category_columns(data, &rows, &numeric);
    let mut done = Done {
        used: vec![("Records".to_owned(), rows.len().to_string())],
        ..Done::default()
    };
    if let Some(column) = filter {
        done.used.push((
            "Filter".to_owned(),
            format!("{} contains {}", data.columns[column], choice.filter_value),
        ));
    }
    match method.id {
        "describe" => describe(title, data, &rows, &numeric, &mut done)?,
        "correlation" => correlation(data, &rows, &numeric, choice, &mut done)?,
        "compare" => compare(data, &rows, &numeric, &categories, choice, &mut done)?,
        "effects" => effects(data, &rows, &numeric, choice, &mut done)?,
        "weighted" => weighted(data, &rows, &numeric, choice, &mut done)?,
        "regression" => regression(data, &rows, &numeric, choice, &mut done)?,
        "priority" => priority(data, &rows, &numeric, choice, &mut done)?,
        "stack" => stack(data, &rows, &numeric, choice, &mut done)?,
        "pareto" | "share" => totals(
            method.id == "pareto",
            data,
            &rows,
            &numeric,
            &categories,
            choice,
            &mut done,
        )?,
        other => return Err(format!("there is no method {other}")),
    }
    Ok(done)
}

fn describe(
    title: &str,
    data: &Table,
    rows: &[&TableRow],
    numeric: &[usize],
    done: &mut Done,
) -> Result<(), String> {
    if numeric.is_empty() {
        return Err("the table has no numeric column to describe".to_owned());
    }
    let mut lines = Vec::new();
    let mut far = 0;
    for &column in numeric.iter().take(12) {
        let values = rows
            .iter()
            .filter_map(|row| number(&cell_at(row, column)))
            .collect::<Vec<_>>();
        let sorted = sorted(&values);
        let (q1, q3) = (quantile(&sorted, 0.25), quantile(&sorted, 0.75));
        let (low, high) = (q1 - 1.5 * (q3 - q1), q3 + 1.5 * (q3 - q1));
        let outside = values.iter().filter(|v| **v < low || **v > high).count();
        far += outside;
        lines.push(vec![
            data.columns[column].clone(),
            values.len().to_string(),
            figure(mean(&values)),
            deviation(&values).map_or("-".to_owned(), figure),
            figure(sorted[0]),
            figure(quantile(&sorted, 0.5)),
            figure(sorted[sorted.len() - 1]),
            outside.to_string(),
        ]);
    }
    done.kpis.push(kpi(
        "Numeric columns",
        numeric.len().to_string(),
        &format!("of {} columns", data.columns.len()),
    ));
    done.kpis.push(kpi(
        "Values far outside",
        far.to_string(),
        "beyond 1.5 spreads of the middle half",
    ));
    done.tables.push(result_table(
        format!("{title}: the numbers"),
        &[
            "Column",
            "n",
            "Mean",
            "Std dev",
            "Min",
            "Median",
            "Max",
            "Far outside",
        ],
        lines,
    ));
    done.notes
        .push("A value far outside is a value to look at, not a value to leave out.".to_owned());
    behind(rows, done);
    Ok(())
}

fn correlation(
    data: &Table,
    rows: &[&TableRow],
    numeric: &[usize],
    choice: &Choice,
    done: &mut Done,
) -> Result<(), String> {
    let x = numeric_choice(data, &choice.value, numeric, &[], "the first number")?;
    let y = numeric_choice(data, &choice.second, numeric, &[x], "the second number")?;
    if x == y {
        return Err("the two columns are the same column".to_owned());
    }
    let pairs = rows
        .iter()
        .filter_map(|row| Some((row, number(&cell_at(row, x))?, number(&cell_at(row, y))?)))
        .collect::<Vec<_>>();
    if pairs.len() < 3 {
        return Err("fewer than three records have both numbers".to_owned());
    }
    let n = pairs.len() as f64;
    let (mx, my) = (
        pairs.iter().map(|p| p.1).sum::<f64>() / n,
        pairs.iter().map(|p| p.2).sum::<f64>() / n,
    );
    let sxx = pairs.iter().map(|p| (p.1 - mx).powi(2)).sum::<f64>();
    let syy = pairs.iter().map(|p| (p.2 - my).powi(2)).sum::<f64>();
    let sxy = pairs.iter().map(|p| (p.1 - mx) * (p.2 - my)).sum::<f64>();
    if sxx == 0.0 || syy == 0.0 {
        return Err("one of the two columns has the same number in every record".to_owned());
    }
    let r = sxy / (sxx * syy).sqrt();
    let slope = sxy / sxx;
    let intercept = my - slope * mx;
    let strength = match r.abs() {
        v if v < 0.3 => "weak",
        v if v < 0.7 => "moderate",
        _ => "strong",
    };
    let way = if r >= 0.0 {
        "rise together"
    } else {
        "move opposite"
    };
    done.used
        .push(("First number".to_owned(), data.columns[x].clone()));
    done.used
        .push(("Second number".to_owned(), data.columns[y].clone()));
    done.kpis.push(kpi(
        "r",
        format!("{r:.3}"),
        &format!("{strength}, they {way}"),
    ));
    if pairs.len() > 2 && r.abs() < 1.0 {
        let t = r * ((n - 2.0) / (1.0 - r * r)).sqrt();
        done.kpis.push(kpi(
            "p",
            p_text(p_of_t(t, n - 2.0)),
            "chance of such an r if the columns were unrelated",
        ));
    }
    done.kpis.push(kpi(
        "r squared",
        format!("{:.3}", r * r),
        "share of the spread followed by the line",
    ));
    done.kpis.push(kpi(
        "Records used",
        pairs.len().to_string(),
        "with both numbers",
    ));
    done.kpis.push(kpi(
        "Line",
        format!(
            "{} = {} + {} x {}",
            data.columns[y],
            figure(intercept),
            figure(slope),
            data.columns[x]
        ),
        "",
    ));
    done.tables.push(result_table(
        format!("{} against {}", data.columns[y], data.columns[x]),
        &[
            "Record",
            &data.columns[x],
            &data.columns[y],
            "On the line",
            "Difference",
        ],
        pairs
            .iter()
            .take(MOST_ROWS)
            .map(|(row, a, b)| {
                let fitted = intercept + slope * a;
                vec![
                    name_of(row),
                    figure(*a),
                    figure(*b),
                    figure(fitted),
                    figure(b - fitted),
                ]
            })
            .collect(),
    ));
    done.notes.push(
        "The columns go together in these records; that does not say that one makes the other. With few records a strong r can be chance."
            .to_owned(),
    );
    for (row, _, _) in &pairs {
        done.records.push((row.id.clone(), name_of(row)));
    }
    Ok(())
}

fn compare(
    data: &Table,
    rows: &[&TableRow],
    numeric: &[usize],
    categories: &[usize],
    choice: &Choice,
    done: &mut Done,
) -> Result<(), String> {
    let value = numeric_choice(data, &choice.value, numeric, &[], "the number")?;
    let group = match column_named(data, &choice.group)? {
        Some(column) => column,
        None => categories
            .iter()
            .copied()
            .find(|column| *column != value)
            .ok_or("the table has no column that divides the records in groups")?,
    };
    let mut groups: Vec<(String, Vec<f64>)> = Vec::new();
    let mut taken = Vec::new();
    for row in rows {
        let (Some(v), name) = (number(&cell_at(row, value)), cell_at(row, group)) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        taken.push(*row);
        match groups.iter_mut().find(|(known, _)| *known == name) {
            Some((_, values)) => values.push(v),
            None => groups.push((name, vec![v])),
        }
    }
    groups.sort_by(|a, b| a.0.cmp(&b.0));
    let total: usize = groups.iter().map(|(_, v)| v.len()).sum();
    if groups.len() < 2 || total <= groups.len() {
        return Err("it needs at least two groups and more records than groups".to_owned());
    }
    let all = groups
        .iter()
        .flat_map(|(_, v)| v.iter().copied())
        .collect::<Vec<_>>();
    let grand = mean(&all);
    let between = groups
        .iter()
        .map(|(_, v)| v.len() as f64 * (mean(v) - grand).powi(2))
        .sum::<f64>();
    let within = groups
        .iter()
        .map(|(_, v)| {
            let centre = mean(v);
            v.iter().map(|x| (x - centre).powi(2)).sum::<f64>()
        })
        .sum::<f64>();
    let (df1, df2) = (groups.len() - 1, total - groups.len());
    let f = if within > 0.0 {
        Some((between / df1 as f64) / (within / df2 as f64))
    } else {
        None
    };
    let eta = if between + within > 0.0 {
        between / (between + within)
    } else {
        0.0
    };
    done.used
        .push(("Number".to_owned(), data.columns[value].clone()));
    done.used
        .push(("Groups by".to_owned(), data.columns[group].clone()));
    done.kpis.push(kpi(
        "F",
        f.map_or("-".to_owned(), figure),
        &format!("{df1} and {df2} degrees of freedom"),
    ));
    if let Some(f) = f {
        done.kpis.push(kpi(
            "p",
            p_text(p_of_f(f, df1 as f64, df2 as f64)),
            "chance of such a gap if the groups did not differ",
        ));
    }
    done.kpis.push(kpi(
        "Eta squared",
        format!("{eta:.3}"),
        "share of the spread that lies between the groups",
    ));
    done.kpis.push(kpi(
        "Groups",
        groups.len().to_string(),
        &format!("{total} records"),
    ));
    done.tables.push(result_table(
        format!("{} by {}", data.columns[value], data.columns[group]),
        &["Group", "n", "Mean", "Std dev", "Min", "Max"],
        groups
            .iter()
            .map(|(name, v)| {
                let s = sorted(v);
                vec![
                    name.clone(),
                    v.len().to_string(),
                    figure(mean(v)),
                    deviation(v).map_or("-".to_owned(), figure),
                    figure(s[0]),
                    figure(s[s.len() - 1]),
                ]
            })
            .collect(),
    ));
    done.notes.push(
        "A large F, or an eta squared near 1, says the groups differ more than the records within them. A small p says the groups probably differ in these records, and it does not say why. It assumes about equal spread in the groups; with very few records in a group, read it with care."
            .to_owned(),
    );
    behind(&taken, done);
    Ok(())
}

fn effects(
    data: &Table,
    rows: &[&TableRow],
    numeric: &[usize],
    choice: &Choice,
    done: &mut Done,
) -> Result<(), String> {
    let result = numeric_choice(data, &choice.value, numeric, &[], "the result")?;
    let factors = (0..data.columns.len())
        .filter(|&column| column != result && !is_identity(rows, column))
        .filter(|&column| distinct(rows, column).len() == 2)
        .collect::<Vec<_>>();
    if factors.is_empty() {
        return Err(
            "no column other than the result has exactly two values (the two levels of a factor)"
                .to_owned(),
        );
    }
    let mut lines = Vec::new();
    let mut unbalanced = Vec::new();
    for &factor in &factors {
        let levels = distinct(rows, factor);
        let at = |level: &String| {
            rows.iter()
                .filter(|row| &cell_at(row, factor) == level)
                .filter_map(|row| number(&cell_at(row, result)))
                .collect::<Vec<_>>()
        };
        let (low, high) = (at(&levels[0]), at(&levels[1]));
        if low.is_empty() || high.is_empty() {
            continue;
        }
        if low.len() != high.len() {
            unbalanced.push(data.columns[factor].clone());
        }
        lines.push((
            mean(&high) - mean(&low),
            vec![
                data.columns[factor].clone(),
                format!("{} (n {})", levels[0], low.len()),
                format!("{} (n {})", levels[1], high.len()),
                figure(mean(&low)),
                figure(mean(&high)),
                figure(mean(&high) - mean(&low)),
                welch(&low, &high).map_or("-".to_owned(), |(t, df)| p_text(p_of_t(t, df))),
                interval(&low, &high),
            ],
        ));
    }
    if lines.is_empty() {
        return Err("no factor has a result at both of its levels".to_owned());
    }
    lines.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    done.used
        .push(("Result".to_owned(), data.columns[result].clone()));
    done.kpis.push(kpi(
        "Factors",
        lines.len().to_string(),
        "columns with two values",
    ));
    done.kpis.push(kpi(
        "Largest effect",
        figure(lines[0].0),
        &lines[0].1[0].clone(),
    ));
    done.tables.push(result_table(
        format!("Main effects on {}", data.columns[result]),
        &[
            "Factor",
            "Low level",
            "High level",
            "Mean at low",
            "Mean at high",
            "Effect",
            "p",
            "95 % interval",
        ],
        lines.into_iter().map(|(_, line)| line).collect(),
    ));
    done.notes.push(
        "The effect is the mean result at the second value of the factor less the mean at the first (in alphabetical order). p is the chance of a gap this large between the two levels if the factor did nothing (Welch's t); with the other factors moving as well, it is a cautious reading."
            .to_owned(),
    );
    interactions(data, rows, result, &factors, done);
    if !unbalanced.is_empty() {
        done.notes.push(format!(
            "Not balanced for {}: the levels have different numbers of records, so the effect is mixed with the other factors.",
            unbalanced.join(", ")
        ));
    }
    behind(rows, done);
    Ok(())
}

/// The gap of the means of two samples in units of its error (Welch's t) and the degrees of
/// freedom; none when a sample has fewer than two values or both have no spread.
fn welch(a: &[f64], b: &[f64]) -> Option<(f64, f64)> {
    let (sa, sb) = (deviation(a)?, deviation(b)?);
    let (va, vb) = (sa * sa / a.len() as f64, sb * sb / b.len() as f64);
    if va + vb <= 0.0 {
        return None;
    }
    let t = (mean(b) - mean(a)) / (va + vb).sqrt();
    let df =
        (va + vb).powi(2) / (va * va / (a.len() as f64 - 1.0) + vb * vb / (b.len() as f64 - 1.0));
    Some((t, df))
}

/// The t that leaves 5 % of the chance outside -t and t (two-sided), for these degrees of
/// freedom, found by halving.
fn t_critical(df: f64) -> f64 {
    let (mut low, mut high) = (0.0_f64, 1000.0_f64);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        if p_of_t(middle, df) > 0.05 {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low + high) / 2.0
}

/// The 95 % interval of the gap of the means (second less first) as text, "-" when the
/// samples are too small or have no spread.
fn interval(a: &[f64], b: &[f64]) -> String {
    let Some((t, df)) = welch(a, b) else {
        return "-".to_owned();
    };
    let gap = mean(b) - mean(a);
    // The error of the gap is the gap over t (t is not 0 unless the gap is).
    let error = if t.abs() > 1e-12 {
        (gap / t).abs()
    } else {
        let (sa, sb) = (deviation(a).unwrap_or(0.0), deviation(b).unwrap_or(0.0));
        (sa * sa / a.len() as f64 + sb * sb / b.len() as f64).sqrt()
    };
    let half = t_critical(df) * error;
    format!("{} to {}", figure(gap - half), figure(gap + half))
}

/// The interaction of every pair of factors: the factors are read as -1 (first value) and +1
/// (second); the interaction effect is the mean result where the product is +1 less the mean
/// where it is -1. A large one says the effect of one factor depends on the level of the other.
fn interactions(
    data: &Table,
    rows: &[&TableRow],
    result: usize,
    factors: &[usize],
    done: &mut Done,
) {
    // The pairs of the first eight factors only, so the table stays readable.
    let factors = &factors[..factors.len().min(8)];
    let levels: Vec<Vec<String>> = factors.iter().map(|&f| distinct(rows, f)).collect();
    let mut lines: Vec<(f64, Vec<String>)> = Vec::new();
    for first in 0..factors.len() {
        for second in first + 1..factors.len() {
            let (mut minus, mut plus) = (Vec::new(), Vec::new());
            for row in rows {
                let Some(value) = number(&cell_at(row, result)) else {
                    continue;
                };
                let a = cell_at(row, factors[first]) == levels[first][1];
                let b = cell_at(row, factors[second]) == levels[second][1];
                if a == b {
                    plus.push(value);
                } else {
                    minus.push(value);
                }
            }
            if minus.is_empty() || plus.is_empty() {
                continue;
            }
            let effect = mean(&plus) - mean(&minus);
            lines.push((
                effect,
                vec![
                    format!(
                        "{} x {}",
                        data.columns[factors[first]], data.columns[factors[second]]
                    ),
                    figure(mean(&minus)),
                    figure(mean(&plus)),
                    figure(effect),
                    welch(&minus, &plus).map_or("-".to_owned(), |(t, df)| p_text(p_of_t(t, df))),
                    interval(&minus, &plus),
                ],
            ));
        }
    }
    if lines.is_empty() {
        return;
    }
    lines.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    done.kpis.push(kpi(
        "Largest interaction",
        figure(lines[0].0),
        &lines[0].1[0].clone(),
    ));
    done.tables.push(result_table(
        format!("Interactions on {}", data.columns[result]),
        &[
            "Factors",
            "Mean where unlike",
            "Mean where alike",
            "Interaction",
            "p",
            "95 % interval",
        ],
        lines.into_iter().take(15).map(|(_, line)| line).collect(),
    ));
    done.notes.push(
        "An interaction is read with the factors as -1 (first value) and +1 (second): alike means both at the same level, unlike means one at each. A large one says the effect of one factor depends on the level of the other, so the two main effects alone mislead. The records should be a full factorial (every combination, the same number of each) for this to be sound."
            .to_owned(),
    );
}

/// The criteria and their weights: those asked for (`Cost:-2, Quality:3`), else every numeric
/// column with weight 1.
fn criteria(data: &Table, numeric: &[usize], asked: &str) -> Result<Vec<(usize, f64)>, String> {
    if asked.trim().is_empty() {
        return Ok(numeric.iter().map(|&column| (column, 1.0)).collect());
    }
    let mut found = Vec::new();
    for part in asked.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (name, weight) = match part.rsplit_once(':') {
            Some((name, weight)) => (
                name.trim(),
                weight
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| format!("{weight} is not a weight in {part}"))?,
            ),
            None => (part, 1.0),
        };
        let column = column_named(data, name)?.ok_or("a criterion has no name")?;
        if !numeric.contains(&column) {
            return Err(format!("{} does not hold numbers", data.columns[column]));
        }
        if weight != 0.0 {
            found.push((column, weight));
        }
    }
    Ok(found)
}

fn weighted(
    data: &Table,
    rows: &[&TableRow],
    numeric: &[usize],
    choice: &Choice,
    done: &mut Done,
) -> Result<(), String> {
    let criteria = criteria(data, numeric, &choice.weights)?;
    if criteria.is_empty() {
        return Err("the table has no numeric column to use as a criterion".to_owned());
    }
    let ranges = criteria
        .iter()
        .map(|&(column, _)| {
            let values = rows
                .iter()
                .filter_map(|row| number(&cell_at(row, column)))
                .collect::<Vec<_>>();
            let sorted = sorted(&values);
            (sorted[0], sorted[sorted.len() - 1])
        })
        .collect::<Vec<_>>();
    let total: f64 = criteria.iter().map(|(_, w)| w.abs()).sum();
    let mut scored = rows
        .iter()
        .take(200)
        .map(|row| {
            let mut score = 0.0;
            for (&(column, weight), &(low, high)) in criteria.iter().zip(&ranges) {
                let Some(value) = number(&cell_at(row, column)) else {
                    continue;
                };
                let level = if high > low {
                    (value - low) / (high - low)
                } else {
                    0.0
                };
                let level = if weight < 0.0 { 1.0 - level } else { level };
                score += weight.abs() * level;
            }
            (*row, 100.0 * score / total)
        })
        .collect::<Vec<_>>();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    done.kpis
        .push(kpi("Options", scored.len().to_string(), "records scored"));
    done.kpis
        .push(kpi("Criteria", criteria.len().to_string(), ""));
    done.kpis.push(kpi(
        "Best",
        name_of(scored[0].0),
        &format!("score {}", figure(scored[0].1)),
    ));
    let mut columns = vec!["Rank".to_owned(), "Option".to_owned(), "Score".to_owned()];
    columns.extend(
        criteria
            .iter()
            .map(|&(column, _)| data.columns[column].clone()),
    );
    done.tables.push(Table {
        title: "Weighted decision matrix".to_owned(),
        columns,
        rows: scored
            .iter()
            .take(MOST_ROWS)
            .enumerate()
            .map(|(at, (row, score))| {
                let mut cells = vec![
                    Cell::Text((at + 1).to_string()),
                    Cell::Text(name_of(row)),
                    Cell::Text(figure(*score)),
                ];
                cells.extend(
                    criteria
                        .iter()
                        .map(|&(column, _)| Cell::Text(cell_at(row, column))),
                );
                TableRow {
                    id: row.id.clone(),
                    cells,
                }
            })
            .collect(),
    });
    done.tables.push(result_table(
        "Criteria".to_owned(),
        &["Criterion", "Weight", "Better when", "Smallest", "Largest"],
        criteria
            .iter()
            .zip(&ranges)
            .map(|(&(column, weight), &(low, high))| {
                vec![
                    data.columns[column].clone(),
                    figure(weight.abs()),
                    if weight < 0.0 { "lower" } else { "higher" }.to_owned(),
                    figure(low),
                    figure(high),
                ]
            })
            .collect(),
    ));
    done.notes.push(
        "Each criterion is first brought to 0 for its worst and 1 for its best value among these records, then weighted; the score is out of 100. The weights are a judgement of the team, and the order changes with them."
            .to_owned(),
    );
    for (row, _) in &scored {
        done.records.push((row.id.clone(), name_of(row)));
    }
    Ok(())
}

fn totals(
    pareto: bool,
    data: &Table,
    rows: &[&TableRow],
    numeric: &[usize],
    categories: &[usize],
    choice: &Choice,
    done: &mut Done,
) -> Result<(), String> {
    let group = match column_named(data, &choice.group)? {
        Some(column) => column,
        None => categories
            .first()
            .copied()
            .ok_or("the table has no column that divides the records in categories")?,
    };
    let value = match column_named(data, &choice.value)? {
        Some(column) if numeric.contains(&column) => Some(column),
        Some(column) => return Err(format!("{} does not hold numbers", data.columns[column])),
        // Not asked for: a column that says an amount is added up, else the records are counted.
        None => numeric.iter().copied().find(|&column| {
            let name = data.columns[column].to_lowercase();
            [
                "amount", "value", "cost", "sales", "revenue", "price", "total", "quantity",
                "hours",
            ]
            .iter()
            .any(|word| name.contains(word))
        }),
    };
    let mut sums: Vec<(String, f64)> = Vec::new();
    for row in rows {
        let name = cell_at(row, group);
        if name.is_empty() {
            continue;
        }
        let amount = match value {
            Some(column) => match number(&cell_at(row, column)) {
                Some(amount) if amount >= 0.0 => amount,
                _ => continue,
            },
            None => 1.0,
        };
        match sums.iter_mut().find(|(known, _)| *known == name) {
            Some((_, sum)) => *sum += amount,
            None => sums.push((name, amount)),
        }
    }
    let total: f64 = sums.iter().map(|(_, sum)| sum).sum();
    if sums.is_empty() || total <= 0.0 {
        return Err("there is nothing to add up in those columns".to_owned());
    }
    sums.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let what = value.map_or("Records".to_owned(), |column| data.columns[column].clone());
    done.used
        .push(("Categories by".to_owned(), data.columns[group].clone()));
    done.used.push(("Added up".to_owned(), what.clone()));
    done.kpis.push(kpi("Total", figure(total), &what));
    done.kpis.push(kpi(
        "Categories",
        sums.len().to_string(),
        &data.columns[group].clone(),
    ));
    if pareto {
        let mut running = 0.0;
        let mut class_a = 0;
        let lines = sums
            .iter()
            .map(|(name, sum)| {
                let before = running;
                running += sum;
                let class = if before < 0.8 * total {
                    class_a += 1;
                    "A"
                } else if before < 0.95 * total {
                    "B"
                } else {
                    "C"
                };
                vec![
                    name.clone(),
                    figure(*sum),
                    format!("{:.1} %", 100.0 * sum / total),
                    format!("{:.1} %", 100.0 * running / total),
                    class.to_owned(),
                ]
            })
            .collect::<Vec<_>>();
        done.kpis.push(kpi(
            "Class A",
            class_a.to_string(),
            &format!("of {} make 80 % of the total", sums.len()),
        ));
        done.tables.push(result_table(
            format!("Pareto of {what} by {}", data.columns[group]),
            &["Category", &what, "Share", "Running share", "Class"],
            lines,
        ));
        done.notes.push(
            "A holds the categories up to 80 % of the total (the one that crosses 80 % included), B up to 95 %, C the rest. Work on A first."
                .to_owned(),
        );
    } else {
        let index = sums
            .iter()
            .map(|(_, sum)| (100.0 * sum / total).powi(2))
            .sum::<f64>();
        let reading = if index < 1500.0 {
            "not concentrated"
        } else if index <= 2500.0 {
            "moderately concentrated"
        } else {
            "highly concentrated"
        };
        done.kpis.push(kpi("HHI", format!("{index:.0}"), reading));
        done.kpis.push(kpi(
            "Largest share",
            format!("{:.1} %", 100.0 * sums[0].1 / total),
            &sums[0].0.clone(),
        ));
        done.tables.push(result_table(
            format!("Shares of {what} by {}", data.columns[group]),
            &["Category", &what, "Share"],
            sums.iter()
                .map(|(name, sum)| {
                    vec![
                        name.clone(),
                        figure(*sum),
                        format!("{:.1} %", 100.0 * sum / total),
                    ]
                })
                .collect(),
        ));
        done.notes.push(
            "HHI is the sum of the squared shares in per cent, from 0 to 10000; below 1500 is read as not concentrated, above 2500 as highly concentrated. A few customers or suppliers holding most of the total is a risk to look at."
                .to_owned(),
        );
    }
    behind(rows, done);
    Ok(())
}

/// The records a result is worked out from, to be named in it.
fn behind(rows: &[&TableRow], done: &mut Done) {
    for row in rows {
        // A row of a lane or an event is no record itself: the record it links to is.
        let record = if row.id.contains('~') || row.id.contains('@') {
            row.cells.iter().find_map(|cell| match cell {
                Cell::Link(id) => Some(id.clone()),
                _ => None,
            })
        } else {
            Some(row.id.clone())
        };
        if let Some(record) = record {
            done.records.push((record, name_of(row)));
        }
    }
}

/// The list of the records behind a result: each a link to the record.
pub fn records_table(done: &Done) -> Option<Table> {
    if done.records.is_empty() {
        return None;
    }
    let shown = done.records.len().min(MOST_ROWS);
    let title = if done.records.len() > shown {
        format!(
            "Records behind this (the first {shown} of {})",
            done.records.len()
        )
    } else {
        format!("Records behind this ({})", done.records.len())
    };
    Some(Table {
        title,
        columns: vec!["Record".to_owned(), "Name".to_owned()],
        rows: done
            .records
            .iter()
            .take(shown)
            .map(|(id, name)| TableRow {
                id: id.clone(),
                cells: vec![Cell::Link(id.clone()), Cell::Text(name.clone())],
            })
            .collect(),
    })
}

// ---- p-values: the regularized incomplete beta function ----

fn ln_gamma(x: f64) -> f64 {
    const COEFFICIENTS: [f64; 6] = [
        76.180_091_729_471_46,
        -86.505_320_329_416_77,
        24.014_098_240_830_91,
        -1.231_739_572_450_155,
        0.001_208_650_973_866_179,
        -0.000_005_395_239_384_953,
    ];
    let mut y = x;
    let tmp = x + 5.5;
    let tmp = tmp - (x + 0.5) * tmp.ln();
    let mut series = 1.000_000_000_190_015;
    for coefficient in COEFFICIENTS {
        y += 1.0;
        series += coefficient / y;
    }
    -tmp + (2.506_628_274_631_000_5 * series / x).ln()
}

/// The continued fraction of the incomplete beta function (Lentz's method).
fn beta_fraction(x: f64, a: f64, b: f64) -> f64 {
    const TINY: f64 = 1e-30;
    let (qab, qap, qam) = (a + b, a + 1.0, a - 1.0);
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < TINY {
        d = TINY;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=300 {
        let m = f64::from(m);
        let step = m * (b - m) * x / ((qam + 2.0 * m) * (a + 2.0 * m));
        d = 1.0 + step * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + step / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        h *= d * c;
        let step = -(a + m) * (qab + m) * x / ((a + 2.0 * m) * (qap + 2.0 * m));
        d = 1.0 + step * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + step / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let change = d * c;
        h *= change;
        if (change - 1.0).abs() < 1e-14 {
            break;
        }
    }
    h
}

/// The regularized incomplete beta function I_x(a, b).
fn incomplete_beta(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let front =
        (ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * x.ln() + b * (1.0 - x).ln()).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        front * beta_fraction(x, a, b) / a
    } else {
        1.0 - front * beta_fraction(1.0 - x, b, a) / b
    }
}

/// The chance of an F at least this large when the groups do not differ at all.
pub fn p_of_f(f: f64, df1: f64, df2: f64) -> f64 {
    incomplete_beta(df2 / (df2 + df1 * f), df2 / 2.0, df1 / 2.0)
}

/// The chance of a t at least this far from 0, either way, when there is no relation.
pub fn p_of_t(t: f64, df: f64) -> f64 {
    incomplete_beta(df / (df + t * t), df / 2.0, 0.5)
}

fn p_text(p: f64) -> String {
    if p < 0.0001 {
        "< 0.0001".to_owned()
    } else {
        format!("{p:.4}")
    }
}

// ---- multiple regression, priority matrix, tolerance stack ----

/// The inverse of a square matrix by Gauss-Jordan with the largest pivot; none when singular.
fn inverse(matrix: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = matrix.len();
    let mut work = matrix
        .iter()
        .enumerate()
        .map(|(at, row)| {
            let mut line = row.clone();
            line.extend((0..n).map(|k| if k == at { 1.0 } else { 0.0 }));
            line
        })
        .collect::<Vec<_>>();
    for column in 0..n {
        let pivot =
            (column..n).max_by(|&a, &b| work[a][column].abs().total_cmp(&work[b][column].abs()))?;
        if work[pivot][column].abs() < 1e-12 {
            return None;
        }
        work.swap(column, pivot);
        let scale = work[column][column];
        for value in &mut work[column] {
            *value /= scale;
        }
        for row in 0..n {
            if row != column {
                let factor = work[row][column];
                if factor != 0.0 {
                    let pivot_row = work[column].clone();
                    for (cell, taken) in work[row].iter_mut().zip(&pivot_row) {
                        *cell -= taken * factor;
                    }
                }
            }
        }
    }
    Some(work.into_iter().map(|row| row[n..].to_vec()).collect())
}

fn regression(
    data: &Table,
    rows: &[&TableRow],
    numeric: &[usize],
    choice: &Choice,
    done: &mut Done,
) -> Result<(), String> {
    let response = numeric_choice(data, &choice.value, numeric, &[], "the result")?;
    let predictors = if choice.weights.trim().is_empty() {
        numeric
            .iter()
            .copied()
            .filter(|column| *column != response)
            .take(5)
            .collect::<Vec<_>>()
    } else {
        let mut found = Vec::new();
        for name in choice
            .weights
            .split(',')
            .map(str::trim)
            .filter(|n| !n.is_empty())
        {
            let name = name.split(':').next().unwrap_or(name).trim();
            let column = column_named(data, name)?.ok_or("a predictor has no name")?;
            if !numeric.contains(&column) {
                return Err(format!("{} does not hold numbers", data.columns[column]));
            }
            if column != response && !found.contains(&column) {
                found.push(column);
            }
        }
        found
    };
    if predictors.is_empty() {
        return Err("it needs at least one numeric column besides the result".to_owned());
    }
    let used = rows
        .iter()
        .filter_map(|row| {
            let y = number(&cell_at(row, response))?;
            let mut x = vec![1.0];
            for &column in &predictors {
                x.push(number(&cell_at(row, column))?);
            }
            Some((*row, x, y))
        })
        .collect::<Vec<_>>();
    let (n, k) = (used.len(), predictors.len());
    if n < k + 3 {
        return Err(format!(
            "{n} records have all the numbers; it needs at least {} for {k} predictors",
            k + 3
        ));
    }
    let width = k + 1;
    let mut normal = vec![vec![0.0; width]; width];
    let mut moment = vec![0.0; width];
    for (_, x, y) in &used {
        for i in 0..width {
            moment[i] += x[i] * y;
            for j in 0..width {
                normal[i][j] += x[i] * x[j];
            }
        }
    }
    let inverse = inverse(&normal).ok_or(
        "the predictors depend on one another (or one is constant), so no line can be told apart",
    )?;
    let coefficients = (0..width)
        .map(|i| (0..width).map(|j| inverse[i][j] * moment[j]).sum::<f64>())
        .collect::<Vec<_>>();
    let mean_y = used.iter().map(|u| u.2).sum::<f64>() / n as f64;
    let (mut residual, mut total) = (0.0, 0.0);
    for (_, x, y) in &used {
        let fitted = (0..width).map(|i| coefficients[i] * x[i]).sum::<f64>();
        residual += (y - fitted).powi(2);
        total += (y - mean_y).powi(2);
    }
    if total == 0.0 {
        return Err("the result is the same number in every record".to_owned());
    }
    let df = (n - width) as f64;
    let variance = residual / df;
    let r2 = 1.0 - residual / total;
    let adjusted = 1.0 - (1.0 - r2) * (n as f64 - 1.0) / df;
    let f = if residual > 0.0 {
        Some(((total - residual) / k as f64) / variance)
    } else {
        None
    };
    done.used
        .push(("Result".to_owned(), data.columns[response].clone()));
    done.used.push((
        "Predictors".to_owned(),
        predictors
            .iter()
            .map(|&column| data.columns[column].clone())
            .collect::<Vec<_>>()
            .join(", "),
    ));
    done.kpis.push(kpi(
        "R squared",
        format!("{r2:.3}"),
        "share of the spread the predictors follow",
    ));
    done.kpis.push(kpi(
        "Adjusted R squared",
        format!("{adjusted:.3}"),
        "less for each predictor added",
    ));
    done.kpis
        .push(kpi("Records used", n.to_string(), "with all the numbers"));
    if let Some(f) = f {
        done.kpis.push(kpi(
            "p of the whole line",
            p_text(p_of_f(f, k as f64, df)),
            &format!("F {} with {k} and {df:.0} degrees of freedom", figure(f)),
        ));
    }
    let mut lines = Vec::new();
    for i in 0..width {
        let name = if i == 0 {
            "(intercept)".to_owned()
        } else {
            data.columns[predictors[i - 1]].clone()
        };
        let error = (variance * inverse[i][i]).max(0.0).sqrt();
        let (t, p) = if error > 0.0 {
            let t = coefficients[i] / error;
            (figure(t), p_text(p_of_t(t, df)))
        } else {
            ("-".to_owned(), "-".to_owned())
        };
        lines.push(vec![name, figure(coefficients[i]), figure(error), t, p]);
    }
    done.tables.push(result_table(
        format!("Line for {}", data.columns[response]),
        &["Term", "Coefficient", "Std error", "t", "p"],
        lines,
    ));
    done.notes.push(
        "Each coefficient is the change of the result for one more of that column with the others held, in these records. A small p says the column probably matters in these records, not why. Predictors that move together make the coefficients unsteady; few records for many predictors make the line fit chance."
            .to_owned(),
    );
    for (row, _, _) in &used {
        done.records.push((row.id.clone(), name_of(row)));
    }
    Ok(())
}

/// A column whose name says one of the words, among those given.
fn column_like(table: &Table, words: &[&str], among: &[usize]) -> Option<usize> {
    among.iter().copied().find(|&column| {
        let name = table.columns[column].to_lowercase();
        words.iter().any(|word| name.contains(word))
    })
}

fn priority(
    data: &Table,
    rows: &[&TableRow],
    numeric: &[usize],
    choice: &Choice,
    done: &mut Done,
) -> Result<(), String> {
    let importance = match column_named(data, &choice.value)? {
        Some(column) if numeric.contains(&column) => column,
        Some(column) => return Err(format!("{} does not hold numbers", data.columns[column])),
        None => column_like(data, &["import", "weight", "priority", "need"], numeric)
            .ok_or("it needs a numeric column of the importance of each row (named importance, weight, priority or need)")?,
    };
    let relations = numeric
        .iter()
        .copied()
        .filter(|column| *column != importance)
        .collect::<Vec<_>>();
    if relations.is_empty() {
        return Err("it needs numeric columns that say how strongly each row bears on a characteristic (0, 1, 3, 9)".to_owned());
    }
    let mut scores = relations
        .iter()
        .map(|&column| {
            let score = rows
                .iter()
                .map(|row| {
                    number(&cell_at(row, importance)).unwrap_or(0.0)
                        * number(&cell_at(row, column)).unwrap_or(0.0)
                })
                .sum::<f64>();
            (column, score)
        })
        .collect::<Vec<_>>();
    let total: f64 = scores.iter().map(|(_, s)| s).sum();
    if total <= 0.0 {
        return Err("every score is nothing: the importance or the relations are all 0".to_owned());
    }
    scores.sort_by(|a, b| b.1.total_cmp(&a.1));
    done.used
        .push(("Importance".to_owned(), data.columns[importance].clone()));
    done.kpis
        .push(kpi("Requirements", rows.len().to_string(), "rows weighted"));
    done.kpis.push(kpi(
        "Characteristics",
        scores.len().to_string(),
        "columns scored",
    ));
    done.kpis.push(kpi(
        "First",
        data.columns[scores[0].0].clone(),
        &format!("{:.1} % of the total", 100.0 * scores[0].1 / total),
    ));
    done.tables.push(result_table(
        "Priority of the characteristics".to_owned(),
        &["Rank", "Characteristic", "Score", "Share"],
        scores
            .iter()
            .enumerate()
            .map(|(at, (column, score))| {
                vec![
                    (at + 1).to_string(),
                    data.columns[*column].clone(),
                    figure(*score),
                    format!("{:.1} %", 100.0 * score / total),
                ]
            })
            .collect(),
    ));
    done.notes.push(
        "The score of a characteristic is the sum, over the rows, of the importance of the row times how strongly the row bears on it. Work on the characteristics at the top first; the importance and the relations are a judgement of the team."
            .to_owned(),
    );
    behind(rows, done);
    Ok(())
}

fn stack(
    data: &Table,
    rows: &[&TableRow],
    numeric: &[usize],
    choice: &Choice,
    done: &mut Done,
) -> Result<(), String> {
    let nominal = match column_named(data, &choice.value)? {
        Some(column) if numeric.contains(&column) => column,
        Some(column) => return Err(format!("{} does not hold numbers", data.columns[column])),
        None => column_like(data, &["nominal", "dimension", "size"], numeric)
            .ok_or("it needs a numeric column of the nominal size of each part (named nominal, dimension or size)")?,
    };
    let tolerance = match column_named(data, &choice.second)? {
        Some(column) if numeric.contains(&column) => column,
        Some(column) => return Err(format!("{} does not hold numbers", data.columns[column])),
        None => column_like(data, &["tol", "plus", "+/-", "±"], numeric)
            .filter(|column| *column != nominal)
            .ok_or("it needs a numeric column of the tolerance of each part, plus and minus (named tolerance)")?,
    };
    let direction = (0..data.columns.len()).find(|&column| {
        let name = data.columns[column].to_lowercase();
        (name.contains("direction") || name == "sign" || name.contains("sense"))
            && !numeric.contains(&column)
    });
    let mut lines = Vec::new();
    let (mut sum, mut worst, mut squares) = (0.0, 0.0, 0.0);
    let mut taken = Vec::new();
    for row in rows {
        let (Some(size), Some(plus)) = (
            number(&cell_at(row, nominal)),
            number(&cell_at(row, tolerance)),
        ) else {
            continue;
        };
        let minus = direction.is_some_and(|column| {
            let word = cell_at(row, column).to_lowercase();
            word.starts_with('-') || word.starts_with("minus") || word.starts_with("neg")
        });
        let signed = if minus { -size } else { size };
        sum += signed;
        worst += plus.abs();
        squares += plus * plus;
        lines.push(vec![
            name_of(row),
            if minus { "-" } else { "+" }.to_owned(),
            figure(size),
            figure(plus),
        ]);
        taken.push(*row);
    }
    if lines.len() < 2 {
        return Err("it needs at least two parts with a nominal size and a tolerance".to_owned());
    }
    let rss = squares.sqrt();
    done.used
        .push(("Nominal".to_owned(), data.columns[nominal].clone()));
    done.used
        .push(("Tolerance".to_owned(), data.columns[tolerance].clone()));
    done.kpis.push(kpi(
        "Nominal gap",
        figure(sum),
        "the signed sum of the sizes",
    ));
    done.kpis.push(kpi(
        "Worst case",
        format!("± {}", figure(worst)),
        &format!("{} to {}", figure(sum - worst), figure(sum + worst)),
    ));
    done.kpis.push(kpi(
        "Statistical (RSS)",
        format!("± {}", figure(rss)),
        &format!("{} to {}", figure(sum - rss), figure(sum + rss)),
    ));
    done.tables.push(result_table(
        "Parts in the stack".to_owned(),
        &["Part", "Direction", "Nominal", "Tolerance"],
        lines,
    ));
    done.notes.push(
        "Worst case adds every tolerance at its limit; the statistical sum adds their squares and takes the root, which holds when the parts vary independently and about their middle. A direction column holding - (or minus) turns a size against the others."
            .to_owned(),
    );
    behind(&taken, done);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(columns: &[&str], lines: &[&[&str]]) -> Table {
        Table {
            title: "Test".to_owned(),
            columns: columns.iter().map(|c| (*c).to_owned()).collect(),
            rows: lines
                .iter()
                .enumerate()
                .map(|(at, line)| TableRow {
                    id: format!("q-{:04}", at + 1),
                    cells: line
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            if i == 0 {
                                Cell::Link(format!("q-{:04}", at + 1))
                            } else {
                                Cell::Text((*v).to_owned())
                            }
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    fn run(id: &str, data: &Table, choice: &Choice) -> Result<Done, String> {
        apply(method_of(id).unwrap(), "Test", data, choice)
    }

    #[test]
    fn a_cell_is_a_number_only_when_it_says_one() {
        assert_eq!(number("12.5"), Some(12.5));
        assert_eq!(number("95 %"), Some(95.0));
        assert_eq!(number("3.2 mm"), Some(3.2));
        assert_eq!(number("2026-12-18"), None);
        assert_eq!(number("q-0001"), None);
        assert_eq!(number("1 200"), None);
        assert_eq!(number(""), None);
    }

    #[test]
    fn two_columns_that_go_together_are_read_and_a_flat_one_is_refused() {
        let data = table(
            &["ID", "Speed", "Scrap"],
            &[
                &["q", "1", "2"],
                &["q", "2", "4"],
                &["q", "3", "6"],
                &["q", "4", "8.5"],
            ],
        );
        let done = run("correlation", &data, &Choice::default()).unwrap();
        assert_eq!(done.kpis[0].label, "r");
        assert!(
            done.kpis[0].value.starts_with("0.99"),
            "{}",
            done.kpis[0].value
        );
        assert_eq!(done.records.len(), 4);
        let flat = table(
            &["ID", "A", "B"],
            &[&["q", "1", "5"], &["q", "2", "5"], &["q", "3", "5"]],
        );
        assert!(run("correlation", &flat, &Choice::default())
            .unwrap_err()
            .contains("same number"));
    }

    #[test]
    fn groups_are_compared_and_the_effect_of_a_two_level_factor_is_the_difference_of_means() {
        let data = table(
            &["ID", "Line", "Shift", "Scrap"],
            &[
                &["q", "A", "day", "1"],
                &["q", "A", "night", "3"],
                &["q", "B", "day", "5"],
                &["q", "B", "night", "7"],
            ],
        );
        let choice = Choice {
            value: "Scrap".to_owned(),
            ..Choice::default()
        };
        let effects = run("effects", &data, &choice).unwrap();
        // Line moves the mean by 4, shift by 2; the larger effect comes first.
        assert_eq!(
            effects.tables[0].rows[0].cells[0],
            Cell::Text("Line".to_owned())
        );
        assert_eq!(
            effects.tables[0].rows[0].cells[5],
            Cell::Text("4".to_owned())
        );
        assert_eq!(
            effects.tables[0].rows[1].cells[5],
            Cell::Text("2".to_owned())
        );
        // The two factors of the four records have an interaction table too (0 here: the
        // effects add up), and a p for each effect.
        assert_eq!(effects.tables[0].rows[0].cells.len(), 8);
        let crossed = table(
            &["ID", "Line", "Shift", "Scrap"],
            &[
                &["q", "A", "day", "1"],
                &["q", "A", "day", "3"],
                &["q", "A", "night", "2"],
                &["q", "A", "night", "2"],
                &["q", "B", "day", "2"],
                &["q", "B", "day", "2"],
                &["q", "B", "night", "9"],
                &["q", "B", "night", "11"],
            ],
        );
        let with = run("effects", &crossed, &choice).unwrap();
        let inter = with
            .tables
            .iter()
            .find(|one| one.title.starts_with("Interactions"))
            .expect("interaction table");
        assert_eq!(
            inter.rows[0].cells[0],
            Cell::Text("Line x Shift".to_owned())
        );
        // Alike (A day, B night): (2 + 10) / 2 = 6; unlike (A night, B day): 2; the gap is 4.
        assert_eq!(inter.rows[0].cells[3], Cell::Text("4".to_owned()));
        // The 95 % interval of the gap holds the gap, and t of 2 degrees of freedom is 4.303.
        assert!(
            (t_critical(2.0) - 4.303).abs() < 0.001,
            "{}",
            t_critical(2.0)
        );
        assert!((t_critical(30.0) - 2.042).abs() < 0.001);
        let Cell::Text(range) = &with.tables[0].rows[0].cells[7] else {
            panic!("no interval");
        };
        assert!(range.contains(" to "), "{range}");
        let compared = run(
            "compare",
            &data,
            &Choice {
                value: "Scrap".to_owned(),
                group: "Line".to_owned(),
                ..Choice::default()
            },
        )
        .unwrap();
        assert_eq!(compared.kpis[0].label, "F");
        assert_eq!(compared.tables[0].rows.len(), 2);
    }

    #[test]
    fn a_decision_matrix_ranks_with_weights_and_lower_is_better_with_a_minus() {
        let data = table(
            &["ID", "Cost", "Quality"],
            &[&["q", "10", "5"], &["q", "20", "9"], &["q", "30", "7"]],
        );
        let both = run(
            "weighted",
            &data,
            &Choice {
                weights: "Cost:-1, Quality:1".to_owned(),
                ..Choice::default()
            },
        )
        .unwrap();
        // The middle one scores 75, the cheapest 50, the dearest with middling quality 25.
        let rows = &both.tables[0].rows;
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[2].id, "q-0003");
        let only_quality = run(
            "weighted",
            &data,
            &Choice {
                weights: "Quality".to_owned(),
                ..Choice::default()
            },
        )
        .unwrap();
        assert_eq!(only_quality.tables[0].rows[0].id, "q-0002");
        assert!(run(
            "weighted",
            &data,
            &Choice {
                weights: "Nope:1".to_owned(),
                ..Choice::default()
            }
        )
        .unwrap_err()
        .contains("there is no column Nope"));
    }

    #[test]
    fn a_pareto_names_the_few_that_make_most_and_a_share_names_how_concentrated_it_is() {
        let data = table(
            &["ID", "Customer", "Sales"],
            &[
                &["q", "Big", "70"],
                &["q", "Mid", "20"],
                &["q", "Small", "6"],
                &["q", "Tiny", "4"],
                &["q", "Big", "0"],
            ],
        );
        let choice = Choice {
            group: "Customer".to_owned(),
            value: "Sales".to_owned(),
            ..Choice::default()
        };
        let pareto = run("pareto", &data, &choice).unwrap();
        let rows = &pareto.tables[0].rows;
        assert_eq!(rows[0].cells[0], Cell::Text("Big".to_owned()));
        assert_eq!(rows[0].cells[4], Cell::Text("A".to_owned()));
        assert_eq!(
            rows[1].cells[4],
            Cell::Text("A".to_owned()),
            "Big is 70 %, Mid crosses 80 %"
        );
        assert_eq!(rows[3].cells[4], Cell::Text("C".to_owned()));
        let share = run("share", &data, &choice).unwrap();
        let hhi = share.kpis.iter().find(|k| k.label == "HHI").unwrap();
        assert_eq!(hhi.value, "5352");
        assert_eq!(hhi.foot, "highly concentrated");
    }

    #[test]
    fn the_numbers_of_a_table_are_described_and_the_filter_and_missing_columns_are_said() {
        let data = table(
            &["ID", "Status", "Days"],
            &[
                &["q", "open", "1"],
                &["q", "open", "2"],
                &["q", "done", "3"],
                &["q", "done", "100"],
            ],
        );
        let done = run("describe", &data, &Choice::default()).unwrap();
        assert_eq!(done.tables[0].rows.len(), 1);
        assert_eq!(done.kpis[1].value, "1", "100 is far outside");
        let filtered = run(
            "describe",
            &data,
            &Choice {
                filter_column: "Status".to_owned(),
                filter_value: "open".to_owned(),
                ..Choice::default()
            },
        );
        assert!(filtered.unwrap_err().contains("no numeric column"));
        let words = table(&["ID", "Name"], &[&["q", "a"], &["q", "a"], &["q", "a"]]);
        assert!(run("pareto", &words, &Choice::default()).is_err());
        assert!(records_table(&done).unwrap().rows.len() == 4);
    }

    #[test]
    fn the_p_of_a_known_f_and_a_known_t_is_a_twentieth() {
        // The 5 % points of the tables: F(2, 10) = 4.103 and t(10) = 2.228.
        assert!((p_of_f(4.103, 2.0, 10.0) - 0.05).abs() < 0.001);
        assert!((p_of_t(2.228, 10.0) - 0.05).abs() < 0.001);
        assert!(p_of_t(0.0, 10.0) > 0.999);
    }

    #[test]
    fn a_line_through_several_columns_finds_its_coefficients_and_refuses_dependent_ones() {
        let data = table(
            &["ID", "A", "B", "Y"],
            &[
                &["q", "1", "2", "9.1"],
                &["q", "2", "1", "7.9"],
                &["q", "3", "4", "19.2"],
                &["q", "4", "3", "17.8"],
                &["q", "5", "6", "29.1"],
                &["q", "6", "5", "27.9"],
            ],
        );
        let done = run(
            "regression",
            &data,
            &Choice {
                value: "Y".to_owned(),
                ..Choice::default()
            },
        )
        .unwrap();
        let coefficient = |at: usize| number(&done.tables[0].rows[at].cells[1].plain()).unwrap();
        assert!((coefficient(1) - 2.0).abs() < 0.2, "{}", coefficient(1));
        assert!((coefficient(2) - 3.0).abs() < 0.2, "{}", coefficient(2));
        assert!(done
            .kpis
            .iter()
            .any(|k| k.label == "R squared" && number(&k.value).is_some_and(|r| r > 0.99)));
        // A second column that is twice the first cannot be told apart from it.
        let twice = table(
            &["ID", "A", "B", "Y"],
            &[
                &["q", "1", "2", "3"],
                &["q", "2", "4", "5"],
                &["q", "3", "6", "8"],
                &["q", "4", "8", "9"],
                &["q", "5", "10", "12"],
            ],
        );
        assert!(run(
            "regression",
            &twice,
            &Choice {
                value: "Y".to_owned(),
                ..Choice::default()
            }
        )
        .unwrap_err()
        .contains("depend on one another"));
    }

    #[test]
    fn a_priority_matrix_and_a_tolerance_stack_are_worked_out_from_their_columns() {
        let needs = table(
            &["ID", "Importance", "Weight kg", "Cost"],
            &[
                &["q", "5", "9", "1"],
                &["q", "3", "1", "9"],
                &["q", "1", "3", "3"],
            ],
        );
        let done = run("priority", &needs, &Choice::default()).unwrap();
        // Weight: 5*9 + 3*1 + 1*3 = 51; Cost: 5*1 + 3*9 + 1*3 = 35.
        let rows = &done.tables[0].rows;
        assert_eq!(rows[0].cells[1].plain(), "Weight kg");
        assert_eq!(rows[0].cells[2].plain(), "51");
        assert_eq!(rows[1].cells[2].plain(), "35");
        let parts = table(
            &["ID", "Nominal", "Tolerance", "Direction"],
            &[
                &["q", "10", "0.1", "+"],
                &["q", "4", "0.05", "-"],
                &["q", "5", "0.05", "-"],
            ],
        );
        let done = run("stack", &parts, &Choice::default()).unwrap();
        assert_eq!(done.kpis[0].value, "1");
        assert_eq!(done.kpis[1].value, "± 0.200");
        assert_eq!(done.kpis[2].value, "± 0.122");
        assert!(run("stack", &needs, &Choice::default()).is_err());
    }
}
