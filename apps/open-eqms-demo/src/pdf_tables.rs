//! The tables of a PDF page. A PDF says where each piece of text stands, not which pieces
//! make a table, so this is read off the positions: lines of two or more separate pieces,
//! one under the other, whose pieces fall into the same columns.

use crate::documents::Sheet;

/// More columns than this is a drawing with words on it, not a table.
const MOST_COLUMNS: usize = 64;

/// A gap wider than this many times the height of the letters parts two pieces.
pub(crate) const GAP: f64 = 0.6;

/// The most pieces of text of one page that are looked at.
pub(crate) const MOST_PIECES: usize = 20_000;

/// A run of text with no wide gap in it: where it starts and ends along its line, how high
/// up the page it stands, and how high its letters are.
pub(crate) struct Piece {
    pub from: f64,
    pub to: f64,
    pub up: f64,
    pub size: f64,
    pub text: String,
}

struct Line {
    up: f64,
    size: f64,
    cells: Vec<(f64, f64, String)>,
}

/// A table and where its columns are, to tell whether the next page carries it on.
struct Table {
    starts: Vec<f64>,
    size: f64,
    rows: Vec<Vec<String>>,
}

/// The pieces as lines, from the top of the page down.
fn lines(mut pieces: Vec<Piece>) -> Vec<Line> {
    pieces.retain(|piece| {
        piece.from.is_finite()
            && piece.to.is_finite()
            && piece.up.is_finite()
            && !piece.text.trim().is_empty()
    });
    pieces.sort_by(|a, b| b.up.total_cmp(&a.up));
    let mut lines: Vec<Line> = Vec::new();
    for piece in pieces {
        let size = piece.size.abs().max(1.0);
        let cell = (piece.from, piece.to.max(piece.from), piece.text);
        match lines.last_mut() {
            Some(line) if (line.up - piece.up).abs() <= 0.5 * size => line.cells.push(cell),
            _ => lines.push(Line {
                up: piece.up,
                size,
                cells: vec![cell],
            }),
        }
    }
    for line in &mut lines {
        line.cells.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Words drawn one by one are one piece again.
        let mut joined: Vec<(f64, f64, String)> = Vec::new();
        for (from, to, text) in line.cells.drain(..) {
            let text = text.trim().to_owned();
            match joined.last_mut() {
                Some(last) if from - last.1 <= GAP * line.size => {
                    if from - last.1 > 0.17 * line.size {
                        last.2.push(' ');
                    }
                    last.2.push_str(&text);
                    last.1 = last.1.max(to);
                }
                _ => joined.push((from, to, text)),
            }
        }
        line.cells = joined;
    }
    lines
}

/// Adds a stretch to the columns: what touches it becomes one column with it.
fn widen(columns: &mut Vec<(f64, f64)>, (mut from, mut to): (f64, f64)) {
    let first = columns.partition_point(|column| column.1 < from);
    let mut last = first;
    while let Some(column) = columns.get(last).filter(|column| column.0 <= to) {
        from = from.min(column.0);
        to = to.max(column.1);
        last += 1;
    }
    columns.splice(first..last, [(from, to)]);
}

/// The stretches the cells of the lines cover.
fn columns(block: &[Line]) -> Vec<(f64, f64)> {
    let mut columns = Vec::new();
    for cell in block.iter().flat_map(|line| &line.cells) {
        widen(&mut columns, (cell.0, cell.1));
    }
    columns
}

fn column_of(columns: &[(f64, f64)], from: f64) -> usize {
    columns
        .partition_point(|column| column.0 <= from)
        .saturating_sub(1)
}

fn table(block: &[Line]) -> Option<Table> {
    let columns = columns(block);
    if !(2..=MOST_COLUMNS).contains(&columns.len()) {
        return None;
    }
    // A line that stands much closer to the one above than lines usually do is the rest of
    // cells that did not fit on one line.
    let mut gaps = block
        .windows(2)
        .map(|pair| pair[0].up - pair[1].up)
        .collect::<Vec<_>>();
    gaps.sort_by(f64::total_cmp);
    let usual = gaps.get(gaps.len() / 2).copied().unwrap_or(0.0);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut above = None;
    for line in block {
        let goes_on = above.is_some_and(|up: f64| up - line.up < 0.75 * usual);
        above = Some(line.up);
        if !goes_on || rows.is_empty() {
            rows.push(vec![String::new(); columns.len()]);
        }
        let row = rows.last_mut()?;
        for (from, _, text) in &line.cells {
            let cell = &mut row[column_of(&columns, *from)];
            if !cell.is_empty() {
                cell.push(' ');
            }
            cell.push_str(text);
        }
    }
    (rows.len() >= 2).then(|| Table {
        starts: columns.iter().map(|column| column.0).collect(),
        size: block.first().map_or(1.0, |line| line.size),
        rows,
    })
}

/// Whether a line of one piece is the rest of a cell of the block above it, which covers
/// these columns.
fn belongs(block: &[Line], columns: &[(f64, f64)], line: &Line) -> bool {
    let Some(above) = block.last() else {
        return false;
    };
    if above.up - line.up > 1.8 * line.size {
        return false;
    }
    let (from, to, _) = &line.cells[0];
    let at = column_of(columns, *from);
    // In the first column it could as well be the text that follows the table.
    at > 0 && *from >= columns[at].0 - 1.0 && columns.get(at + 1).is_none_or(|next| *to < next.0)
}

fn find(lines: Vec<Line>) -> Vec<Table> {
    let mut tables = Vec::new();
    let mut block: Vec<Line> = Vec::new();
    let mut over = Vec::new();
    for line in lines {
        let near = block
            .last()
            .is_none_or(|above| above.up - line.up <= 3.0 * line.size);
        let goes_on = match line.cells.len() {
            1 => belongs(&block, &over, &line),
            _ => near,
        };
        if !goes_on {
            tables.extend(table(&block));
            block.clear();
            over.clear();
        }
        if goes_on || line.cells.len() >= 2 {
            for cell in &line.cells {
                widen(&mut over, (cell.0, cell.1));
            }
            block.push(line);
        }
    }
    tables.extend(table(&block));
    tables
}

/// The text of a line and the whole numbers in it, the numbers taken out of the text.
fn shape(line: &Line) -> (String, Vec<u64>) {
    let text = line
        .cells
        .iter()
        .map(|cell| cell.2.as_str())
        .collect::<Vec<_>>()
        .join("\t");
    let numbers = text
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|digits| digits.parse().ok())
        .collect();
    (text.replace(|c: char| c.is_ascii_digit(), ""), numbers)
}

/// Takes away what stands at the foot of page after page: the same line at the same place,
/// the same but for a number that counts with the pages.
fn without_feet(pages: &mut [Vec<Line>]) {
    let feet = pages
        .iter()
        .map(|lines| lines.last().map(|line| (line.up, shape(line))))
        .collect::<Vec<_>>();
    let same = |a: usize, b: usize| -> bool {
        let (Some((up, (text, numbers))), Some((other_up, (other, others)))) = (&feet[a], &feet[b])
        else {
            return false;
        };
        let apart = b.abs_diff(a) as u64;
        (up - other_up).abs() < 1.0
            && text == other
            && numbers.len() == others.len()
            && numbers
                .iter()
                .zip(others)
                .all(|(x, y)| x == y || x.abs_diff(*y) == apart)
    };
    let drop = (0..pages.len())
        .map(|page| {
            (page > 0 && same(page - 1, page)) || (page + 1 < pages.len() && same(page, page + 1))
        })
        .collect::<Vec<_>>();
    for (lines, drop) in pages.iter_mut().zip(drop) {
        if drop {
            lines.pop();
        }
    }
}

/// The tables of all pages, given the pieces of each.
pub(crate) fn tables(pages: Vec<Vec<Piece>>) -> Vec<Sheet> {
    let mut pages = pages.into_iter().map(lines).collect::<Vec<_>>();
    without_feet(&mut pages);
    join(pages.into_iter().map(find).collect())
}

/// One table where it goes on over a page, without the head that is repeated.
fn join(pages: Vec<Vec<Table>>) -> Vec<Sheet> {
    let mut joined: Vec<Table> = Vec::new();
    for tables in pages {
        for (index, mut table) in tables.into_iter().enumerate() {
            if let Some(last) = joined.last_mut().filter(|last| {
                index == 0
                    && last.starts.len() == table.starts.len()
                    && last
                        .starts
                        .iter()
                        .zip(&table.starts)
                        .all(|(a, b)| (a - b).abs() <= 2.0 * table.size)
            }) {
                if table.rows.first() == last.rows.first() {
                    table.rows.remove(0);
                }
                last.rows.append(&mut table.rows);
            } else {
                joined.push(table);
            }
        }
    }
    joined
        .into_iter()
        .map(|table| Sheet {
            name: String::new(),
            rows: table.rows,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(from: f64, up: f64, text: &str) -> Piece {
        Piece {
            from,
            to: from + 4.0 * text.chars().count() as f64,
            up,
            size: 8.0,
            text: text.to_owned(),
        }
    }

    #[test]
    fn pieces_in_columns_are_a_table_with_wrapped_and_empty_cells() {
        let sheets = tables(vec![vec![
            piece(40.0, 700.0, "A title of the page"),
            piece(40.0, 660.0, "Code"),
            piece(120.0, 660.0, "Name"),
            piece(300.0, 660.0, "Country"),
            // Column by column, as some programs draw.
            piece(40.0, 644.0, "C1"),
            piece(120.0, 644.0, "Acme"),
            piece(120.0, 634.0, "and sons"),
            piece(300.0, 644.0, "SI"),
            piece(40.0, 618.0, "C2"),
            piece(300.0, 618.0, "AT"),
            piece(40.0, 602.0, "C3"),
            piece(120.0, 602.0, "Beta"),
            piece(40.0, 560.0, "A paragraph after the table."),
        ]]);
        assert_eq!(sheets.len(), 1);
        assert_eq!(
            sheets[0].rows,
            [
                ["Code", "Name", "Country"],
                ["C1", "Acme and sons", "SI"],
                ["C2", "", "AT"],
                ["C3", "Beta", ""],
            ]
        );
    }

    #[test]
    fn a_table_over_two_pages_is_one_and_its_head_is_said_once() {
        let page = |first: &str, second: &str| {
            vec![
                piece(40.0, 700.0, "Code"),
                piece(120.0, 700.0, "Name"),
                piece(40.0, 684.0, first),
                piece(120.0, 684.0, second),
                piece(40.0, 30.0, "Made by us"),
                piece(120.0, 30.0, if first == "C1" { "Page 1" } else { "Page 2" }),
            ]
        };
        let sheets = tables(vec![page("C1", "One"), page("C2", "Two")]);
        assert_eq!(sheets.len(), 1);
        assert_eq!(
            sheets[0].rows,
            [["Code", "Name"], ["C1", "One"], ["C2", "Two"]]
        );
    }

    #[test]
    fn running_text_is_not_a_table() {
        let pieces = (0..10)
            .map(|line| piece(40.0, 700.0 - 10.0 * f64::from(line), "Just a line of text"))
            .collect();
        assert!(tables(vec![pieces]).is_empty());
    }
}
