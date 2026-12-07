//! The pages of what Quality hands to the people doing the work: Work Instructions and
//! Training. Both show the same paperwork the easy view points to (`instructions`).

use super::super::instructions::{Document, Paper};
use super::*;
use crate::instruction_model::{INSTRUCTION_TYPE, TRAINING_TYPE};

fn state_cell(paper: &Paper) -> Cell {
    let tone = match paper.state() {
        Document::Current => Tone::Green,
        Document::NotIssued | Document::OutOfDate => Tone::Orange,
        Document::Nothing => Tone::Blue,
    };
    Cell::Pill(paper.state_text(), tone)
}

fn action(label: &str, command: String) -> PageAction {
    PageAction {
        label: label.to_owned(),
        command,
    }
}

/// The lines of two texts together: kept ones marked ' ', removed ones '-', new ones '+'.
fn changes<'a>(old: &'a str, new: &'a str) -> Vec<(char, &'a str)> {
    let (old, new) = (
        old.lines().collect::<Vec<_>>(),
        new.lines().collect::<Vec<_>>(),
    );
    // The longest common run of lines from each pair of positions onwards.
    let mut common = vec![vec![0_usize; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] = if old[i] == new[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut lines = Vec::new();
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            lines.push((' ', old[i]));
            i += 1;
            j += 1;
        } else if i < old.len() && (j == new.len() || common[i + 1][j] >= common[i][j + 1]) {
            lines.push(('-', old[i]));
            i += 1;
        } else {
            lines.push(('+', new[j]));
            j += 1;
        }
    }
    lines
}

/// The revision in force with what the next one would change.
fn change_table(title: String, id: &str, old: &str, new: &str) -> Table {
    Table {
        title,
        columns: vec!["Text".to_owned()],
        rows: changes(old, new)
            .into_iter()
            .map(|(mark, line)| TableRow {
                id: id.to_owned(),
                cells: vec![match mark {
                    '-' => Cell::Pill(format!("- {line}"), Tone::Red),
                    '+' => Cell::Pill(format!("+ {line}"), Tone::Green),
                    _ => Cell::text(format!("  {line}")),
                }],
            })
            .collect(),
    }
}

/// A text, one table row per line; a click keeps the same record selected.
fn text_table(title: String, id: &str, text: &str) -> Table {
    Table {
        title,
        columns: vec!["Text".to_owned()],
        rows: text
            .lines()
            .map(|line| TableRow {
                id: id.to_owned(),
                // Leading spaces are kept visible in a table cell.
                cells: vec![Cell::text(line.to_owned())],
            })
            .collect(),
    }
}

impl DemoApp {
    /// One row per part or process; the selected one's instruction is shown as text.
    pub fn page_instructions(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let papers = self.papers()?;
        let selected = match select {
            Some(id) => Some(
                papers
                    .iter()
                    .find(|paper| paper.subject.id == id)
                    .ok_or_else(|| format!("{id} has no work instruction"))?,
            ),
            None => papers
                .iter()
                .find(|paper| paper.state() != Document::Nothing),
        };
        let count = |state: Document| papers.iter().filter(|paper| paper.state() == state).count();

        let mut tables = vec![Table {
            title: "Work instructions".to_owned(),
            columns: [
                "ID",
                "Part or process",
                "State",
                "Trained",
                "To train again",
            ]
            .map(str::to_owned)
            .to_vec(),
            rows: papers
                .iter()
                .map(|paper| TableRow {
                    id: paper.subject.id.clone(),
                    cells: vec![
                        Cell::Link(paper.subject.id.clone()),
                        Cell::text(paper.name()),
                        state_cell(paper),
                        Cell::text(paper.trained.len().to_string()),
                        Cell::text(paper.retrain.len().to_string()),
                    ],
                })
                .collect(),
        }];
        let mut actions = Vec::new();
        if let Some(paper) = selected {
            let id = &paper.subject.id;
            let name = paper.name();
            let issued = paper.issued.as_ref().zip(paper.revision());
            let draft = paper
                .draft
                .as_ref()
                .filter(|_| matches!(paper.state(), Document::NotIssued | Document::OutOfDate));
            if draft.is_some() {
                actions.push(action(
                    "Issue instruction",
                    format!("issue-instruction {id}"),
                ));
            }
            if let Some((row, _)) = issued {
                actions.push(action(
                    "Record training",
                    format!("record-training {} <person> --date=YYYY-MM-DD", row.id),
                ));
            }
            match (issued, draft) {
                (Some((row, revision)), Some(draft)) => tables.push(change_table(
                    format!(
                        "{name}: revision {revision} is in force; revision {} would change the lines marked - and +",
                        revision + 1
                    ),
                    id,
                    &row.text("content").unwrap_or_default(),
                    draft,
                )),
                (Some((row, revision)), None) => tables.push(text_table(
                    format!("{name}: revision {revision}, in force"),
                    id,
                    &row.text("content").unwrap_or_default(),
                )),
                (None, Some(draft)) => tables.push(text_table(
                    format!("{name}: what revision 1 would say"),
                    id,
                    draft,
                )),
                (None, None) => {}
            }
        }
        let outdated = papers
            .iter()
            .filter(|paper| paper.state() == Document::OutOfDate)
            .map(|paper| format!("{} {}", paper.subject.id, paper.name()))
            .collect::<Vec<_>>();

        Ok(Page {
charts: Vec::new(),
            id: "instructions".to_owned(),
            title: "Work Instructions".to_owned(),
            description: "Written from the characteristics, prevention, checks and reactions recorded for each part or process.".to_owned(),
            actions,
            kpis: vec![
                kpi("Current", count(Document::Current), "match the records", Tone::Green),
                kpi("Out of date", count(Document::OutOfDate), "records changed", Tone::Orange),
                kpi("Not issued", count(Document::NotIssued), "text is ready", Tone::Orange),
            ],
            tables,
            detail: None,
            findings: if outdated.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "instructions that no longer say what is recorded".to_owned(),
                    items: outdated,
                }]
            },
        })
    }

    /// One row per recorded training, and who still has to be trained.
    pub fn page_training(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let papers = self.papers()?;
        let instructions = by_id(rows(&self.query_quality(INSTRUCTION_TYPE, None, None)?));
        let trainings = rows(&self.query_quality(TRAINING_TYPE, None, None)?);
        let selected = match select {
            Some(id) => Some(
                trainings
                    .iter()
                    .find(|training| training.id == id)
                    .ok_or_else(|| format!("{id} is not a training"))?,
            ),
            None => None,
        };

        let table_rows = trainings
            .iter()
            .map(|training| {
                let instruction = instructions.get(&field(Some(training), "instruction"));
                let subject = field(instruction, "subject");
                let paper = papers.iter().find(|paper| paper.subject.id == subject);
                let revision = instruction.map(|row| rating(row, "revision")).unwrap_or(0);
                let person = field(Some(training), "person");
                let in_force =
                    paper.is_some_and(|paper| paper.revision() == Some(u32::from(revision)));
                let standing = if in_force {
                    Cell::Pill("on the revision in force".to_owned(), Tone::Green)
                } else if paper.is_some_and(|paper| paper.retrain.contains(&person)) {
                    Cell::Pill("train again".to_owned(), Tone::Orange)
                } else {
                    Cell::Pill("earlier revision".to_owned(), Tone::Blue)
                };
                TableRow {
                    id: training.id.clone(),
                    cells: vec![
                        Cell::Link(training.id.clone()),
                        Cell::text(person),
                        Cell::text(paper.map(Paper::name).unwrap_or_default()),
                        Cell::text(revision.to_string()),
                        Cell::text(field(Some(training), "trained_on")),
                        Cell::text(field(Some(training), "trainer")),
                        standing,
                    ],
                }
            })
            .collect::<Vec<_>>();

        let again = papers
            .iter()
            .flat_map(|paper| {
                paper
                    .retrain
                    .iter()
                    .map(|person| format!("{person}: {}", paper.name()))
            })
            .collect::<Vec<_>>();
        let nobody = papers
            .iter()
            .filter(|paper| paper.issued.is_some() && paper.trained.is_empty())
            .map(|paper| format!("{}, {}", paper.name(), paper.state_text()))
            .collect::<Vec<_>>();
        let mut findings = Vec::new();
        if !again.is_empty() {
            findings.push(Finding {
                title: "people to train again".to_owned(),
                items: again.clone(),
            });
        }
        if !nobody.is_empty() {
            findings.push(Finding {
                title: "instructions in force that nobody is trained on".to_owned(),
                items: nobody.clone(),
            });
        }

        let detail = selected.map(|training| {
            let instruction = instructions.get(&field(Some(training), "instruction"));
            DetailPanel {
                title: format!("Selected training {}", training.id),
                fields: vec![
                    (
                        "Person".to_owned(),
                        Cell::text(field(Some(training), "person")),
                    ),
                    (
                        "Instruction".to_owned(),
                        Cell::Link(field(Some(training), "instruction")),
                    ),
                    (
                        "Part or process".to_owned(),
                        Cell::Link(field(instruction, "subject")),
                    ),
                    (
                        "Date".to_owned(),
                        Cell::text(field(Some(training), "trained_on")),
                    ),
                    (
                        "Trainer".to_owned(),
                        Cell::text(field(Some(training), "trainer")),
                    ),
                ],
            }
        });

        Ok(Page {
            charts: Vec::new(),
            id: "training".to_owned(),
            title: "Training".to_owned(),
            description: "Who was trained on which revision of a work instruction.".to_owned(),
            actions: vec![action("Work instructions", "page instructions".to_owned())],
            kpis: vec![
                kpi("Trainings", trainings.len(), "recorded", Tone::Blue),
                kpi(
                    "To train again",
                    again.len(),
                    "on an earlier revision",
                    Tone::Orange,
                ),
                kpi(
                    "Nobody trained",
                    nobody.len(),
                    "instructions in force",
                    Tone::Red,
                ),
            ],
            tables: vec![Table {
                title: "Trainings".to_owned(),
                columns: [
                    "ID",
                    "Person",
                    "Part or process",
                    "Revision",
                    "Date",
                    "Trainer",
                    "State",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings,
        })
    }
}
