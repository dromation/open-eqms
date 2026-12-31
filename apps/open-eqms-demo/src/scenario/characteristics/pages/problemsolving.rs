//! The page `problemsolving`: a problem worked through a method (PRS-000 Section 20, Appendix B
//! template B.5): the steps of the method and what is written in each, the possible causes with
//! the evidence for and against them, and the records that may be related. A related record is
//! only a suggestion until a person accepts it as evidence.

use super::super::*;
use super::claimtimeline::{day_of, Subject};
use super::operations::table;
use super::{field, rows};
use crate::eight_d_model::{ANALYSIS_ENTRY_TYPE, EIGHT_D_TYPE};
use crate::fmea_model::{rpn, ACTION_TYPE, FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE};
use crate::quality_model::CONTROL_TYPE;
use crate::view_model::{Cell, DetailPanel, Finding, Kpi, Page, PageAction, TableRow, Tone};

const PROBLEM: &str = "registry.problem";
const ENTRY: &str = "registry.problem_entry";
const HYPOTHESIS: &str = "registry.problem_hypothesis";
const EVIDENCE: &str = "registry.problem_evidence";

/// How many days before the problem was seen a change or a failure is suggested.
const BEFORE: i64 = 90;
/// How many related records are listed.
const SUGGESTED: usize = 40;

/// A method: its key, its name and its steps, each with what to write in it.
type Method = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

/// The methods and their steps, each with what to write in it. This is content a plant may
/// change; the program only reads it.
const METHODS: [Method; 12] = [
    (
        "8d",
        "8D",
        &[
            ("D0 Prepare", "Is a full 8D needed; emergency action"),
            ("D1 Team", "Who works on it"),
            ("D2 Problem", "What is wrong, where, when, how much"),
            ("D3 Containment", "What keeps the customer safe now"),
            ("D4 Root cause", "Why it happened and why it was not caught"),
            ("D5 Actions", "The permanent actions chosen"),
            ("D6 Verify", "Actions done and shown to work"),
            ("D7 Prevent", "What changes so it cannot come back"),
            ("D8 Close", "What was learned, the team thanked"),
        ],
    ),
    (
        "pdca",
        "PDCA",
        &[
            ("Plan", "The problem, its cause and the plan"),
            ("Do", "What was tried, on what scale"),
            ("Check", "What the figures show against the plan"),
            ("Act", "Adopt, change or drop"),
        ],
    ),
    (
        "dmaic",
        "DMAIC",
        &[
            ("Define", "The problem, the goal, who is affected"),
            ("Measure", "How big it is now"),
            ("Analyze", "The causes shown by the data"),
            ("Improve", "The solution and its trial"),
            ("Control", "How the gain is held"),
        ],
    ),
    (
        "a3",
        "A3",
        &[
            ("Background", "Why it matters"),
            ("Current condition", "What happens now"),
            ("Goal", "What shall be, by when"),
            ("Root cause analysis", "Why the gap exists"),
            ("Countermeasures", "What closes it"),
            ("Plan", "Who does what, by when"),
            ("Follow-up", "Did it close the gap"),
        ],
    ),
    (
        "five_why",
        "5 Why",
        &[
            ("Problem", "The one thing that happened"),
            ("Why 1", "Why did it happen"),
            ("Why 2", "Why that"),
            ("Why 3", "Why that"),
            ("Why 4", "Why that"),
            ("Why 5", "Why that"),
            ("Root cause", "What the chain ends in"),
            ("Action", "What removes it"),
        ],
    ),
    (
        "ishikawa",
        "Ishikawa / 6M",
        &[
            ("Problem", "The effect at the head of the diagram"),
            ("Machine", "Causes in machines and tools"),
            ("Method", "Causes in the way of working"),
            ("Material", "Causes in material"),
            ("Manpower", "Causes in people and their skills"),
            ("Measurement", "Causes in measuring"),
            ("Environment", "Causes in the surroundings"),
            ("Chosen causes", "Which to test first"),
        ],
    ),
    (
        "is_is_not",
        "Is / Is not",
        &[
            ("What", "What it is, and what it could be but is not"),
            ("Where", "Where it is seen, and where not"),
            ("When", "When it is seen, and when not"),
            ("Extent", "How much, and how much not"),
            ("Distinctions", "What differs between is and is not"),
            ("Changes", "What changed about the differences"),
            ("Possible causes", "Causes that explain both"),
        ],
    ),
    (
        "5w2h",
        "5W2H",
        &[
            ("What", "What happens"),
            ("Why", "Why it is a problem"),
            ("Where", "Where"),
            ("When", "When"),
            ("Who", "Who sees or does it"),
            ("How", "How it happens"),
            ("How much", "How often, how many, what cost"),
        ],
    ),
    (
        "capa",
        "CAPA",
        &[
            ("Nonconformity", "What did not conform to what"),
            ("Correction", "What was done with what was found"),
            ("Root cause", "Why it happened"),
            ("Corrective action", "What stops it from coming back"),
            ("Preventive action", "Where else it could happen"),
            ("Effectiveness check", "How and when it is checked"),
        ],
    ),
    (
        "incident",
        "Incident investigation",
        &[
            ("What happened", "The event, as seen"),
            ("Containment", "Immediate care and securing"),
            ("Facts and timeline", "What is known, in order"),
            ("Causes", "Direct and underlying"),
            ("Actions", "What changes"),
            ("Check", "Did it work"),
        ],
    ),
    (
        "supplier",
        "Supplier corrective action",
        &[
            ("Claim to supplier", "What was sent, with what proof"),
            ("Supplier containment", "What the supplier holds back"),
            ("Supplier root cause", "Their cause, and how shown"),
            ("Supplier actions", "What they change"),
            ("Incoming check", "What we check until it is shown"),
        ],
    ),
    (
        "maintenance",
        "Maintenance problem",
        &[
            ("Failure", "What failed and how it showed"),
            ("Restore", "Making safe and running again"),
            ("Diagnosis", "What was examined"),
            ("Root cause", "Why it failed"),
            ("Repair", "What was done"),
            ("Prevention", "What changes in the maintenance plan"),
            ("Check", "Has it failed again"),
        ],
    ),
];

/// The reviews that close the loop (PRS-000 Section 21).
const REVIEWS: [(&str, &str); 3] = [
    ("fmea_review", "FMEA"),
    ("control_plan_review", "Control plan"),
    ("instruction_review", "Instructions and maintenance"),
];

/// Words that say nothing about what a problem is.
const COMMON: [&str; 30] = [
    "the", "and", "for", "not", "was", "are", "has", "had", "but", "its", "too", "out", "off",
    "all", "one", "two", "new", "old", "with", "from", "that", "this", "after", "before", "when",
    "part", "parts", "problem", "claim", "customer",
];

/// The words of a text that may find the same problem elsewhere.
fn words_of(text: &str) -> Vec<String> {
    let mut words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|word| word.chars().count() >= 3 && !COMMON.contains(&word.as_str()))
        .collect();
    words.sort();
    words.dedup();
    words
}

/// The records searched for the same words: what they are, their type and the text fields.
const ALIKE: [(&str, &str, &[&str]); 8] = [
    ("Earlier problem", PROBLEM, &["name", "symptom"]),
    (
        "Lesson learned",
        "registry.lesson",
        &["name", "escape", "containment", "applicability"],
    ),
    (
        "Know-how",
        "registry.know_how",
        &["name", "problem", "cause", "action"],
    ),
    (
        "Claim",
        crate::claims_model::CLAIM_TYPE,
        &["title", "description", "lessons"],
    ),
    ("FMEA failure mode", FAILURE_MODE_TYPE, &["mode"]),
    ("FMEA cause", FAILURE_CAUSE_TYPE, &["cause"]),
    ("8D", EIGHT_D_TYPE, &["title"]),
    ("Analysis entry", ANALYSIS_ENTRY_TYPE, &["text"]),
];

/// One line of the FMEA: a failure mode with one of its causes, when it has any.
struct FmeaLine {
    mode_id: String,
    mode: String,
    effect: String,
    severity: u8,
    cause_id: Option<String>,
    cause: String,
    occurrence: Option<u8>,
    detection: Option<u8>,
    prevention: String,
    detection_control: String,
}

impl FmeaLine {
    fn rpn(&self) -> Option<u32> {
        Some(rpn(self.severity, self.occurrence?, self.detection?))
    }
}

struct Suggestion {
    record: String,
    kind: String,
    what: String,
    why: String,
    date: String,
}

impl DemoApp {
    /// The identities of the problems and of what is written on them.
    pub(crate) fn problem_ids(&self) -> Result<Vec<String>, String> {
        let mut ids = Vec::new();
        for type_name in [PROBLEM, ENTRY, HYPOTHESIS, EVIDENCE] {
            ids.extend(
                rows(&self.query_quality(type_name, None, None)?)
                    .into_iter()
                    .map(|row| row.id),
            );
        }
        Ok(ids)
    }

    /// Takes a record as evidence of a problem: what a person decides, never the program.
    pub fn accept_evidence(
        &mut self,
        problem: &str,
        record: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let found = self.fetch_quality(PROBLEM, problem)?;
        if self.object_type_of(record).is_none() {
            return Err(format!("there is no record {record}"));
        }
        let already = rows(&self.query_quality(EVIDENCE, None, None)?)
            .iter()
            .any(|row| {
                field(Some(row), "problem") == found.id && field(Some(row), "record") == record
            });
        if already {
            return Err(format!("{record} is already evidence of {problem}"));
        }
        let mut bearing = "context".to_owned();
        let mut hypothesis = None;
        for arg in args {
            if let Some(value) = arg.strip_prefix("--bearing=") {
                bearing = value.to_owned();
            } else if let Some(value) = arg.strip_prefix("--hypothesis=") {
                let cause = self.fetch_quality(HYPOTHESIS, value)?;
                if field(Some(&cause), "problem") != found.id {
                    return Err(format!("{value} is a possible cause of another problem"));
                }
                hypothesis = Some(cause.id);
            } else {
                return Err(format!(
                    "unknown option {arg}; allowed: bearing, hypothesis"
                ));
            }
        }
        let mut record_args = vec![
            format!("--problem={problem}"),
            format!("--record={record}"),
            format!("--bearing={bearing}"),
        ];
        if let Some(cause) = hypothesis {
            record_args.push(format!("--hypothesis={cause}"));
        }
        self.add_record(
            "problem-evidence",
            &format!("Evidence {record}"),
            &record_args,
        )
    }

    /// Names the failure mode, or the cause with its mode, of the FMEA that a problem is about.
    pub fn link_fmea(&mut self, problem: &str, record: &str) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let found = self.fetch_quality(PROBLEM, problem)?;
        let args = match self.object_type_of(record).as_deref() {
            Some(FAILURE_MODE_TYPE) => vec![
                format!("--failure_mode={record}"),
                // A cause of another mode no longer belongs to the problem.
                "--failure_cause=-".to_owned(),
            ],
            Some(FAILURE_CAUSE_TYPE) => {
                let cause = self.fetch_quality(FAILURE_CAUSE_TYPE, record)?;
                vec![
                    format!("--failure_mode={}", field(Some(&cause), "failure_mode")),
                    format!("--failure_cause={record}"),
                ]
            }
            _ => return Err(format!("{record} is no failure mode or cause of the FMEA")),
        };
        self.set_record(&found.id, &args)
    }

    pub(super) fn page_problem_solving(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut problems = rows(&self.query_quality(PROBLEM, None, None)?);
        problems.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let entries = rows(&self.query_quality(ENTRY, None, None)?);
        let causes = rows(&self.query_quality(HYPOTHESIS, None, None)?);
        let evidence = rows(&self.query_quality(EVIDENCE, None, None)?);
        // A problem, `problem@record` for one related record, or anything written on one.
        let (select, picked) = match select.and_then(|select| select.split_once('@')) {
            Some((problem, record)) => (Some(problem), Some(record.to_owned())),
            None => (select, None),
        };
        let chosen = match select {
            None => problems
                .iter()
                .rev()
                .find(|row| field(Some(row), "status") != "closed")
                .or_else(|| problems.last()),
            Some(id) => {
                let owner = entries
                    .iter()
                    .chain(&causes)
                    .chain(&evidence)
                    .find(|row| row.id == id)
                    .map(|row| field(Some(row), "problem"))
                    .unwrap_or_else(|| id.to_owned());
                let found = problems.iter().find(|row| row.id == owner);
                if found.is_none() {
                    return Err(format!("{id} is no problem"));
                }
                found
            }
        };
        let mut page = self.page_register("problemsolving", chosen.map(|row| row.id.as_str()))?;
        page.charts.clear();
        page.findings.clear();
        page.detail = None;
        let Some(problem) = chosen else {
            page.kpis = Vec::new();
            page.findings.push(Finding {
                title: "No problem yet: press New problem and choose its method".to_owned(),
                items: Vec::new(),
            });
            return Ok(page);
        };
        let row = Some(problem);
        let id = problem.id.clone();
        let method_id = field(row, "method");
        let (_, method_name, steps) = METHODS
            .iter()
            .find(|(key, _, _)| *key == method_id)
            .copied()
            .unwrap_or(METHODS[0]);
        let mine = |all: &[Row]| -> Vec<Row> {
            let mut found: Vec<Row> = all
                .iter()
                .filter(|one| field(Some(one), "problem") == id)
                .cloned()
                .collect();
            found.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
            found
        };
        let (entries, causes, evidence) = (mine(&entries), mine(&causes), mine(&evidence));
        let by_ai = |one: &Row| field(Some(one), "source") == "ai-suggestion";
        let marked = |one: &Row, text: String| {
            if by_ai(one) {
                format!("[AI suggestion] {text}")
            } else {
                text
            }
        };
        // The steps of the method, then any other step somebody has written.
        let mut step_names: Vec<(String, &str)> = steps
            .iter()
            .map(|(name, guide)| ((*name).to_owned(), *guide))
            .collect();
        for entry in &entries {
            let name = field(Some(entry), "name");
            if !step_names
                .iter()
                .any(|(known, _)| known.eq_ignore_ascii_case(name.trim()))
            {
                step_names.push((name.trim().to_owned(), "not a step of the method"));
            }
        }
        let mut written = 0;
        let step_rows = step_names
            .iter()
            .map(|(name, guide)| {
                let said: Vec<&Row> = entries
                    .iter()
                    .filter(|one| field(Some(one), "name").trim().eq_ignore_ascii_case(name))
                    .collect();
                // What a person wrote counts; a suggestion of an AI does not fill a step.
                let done = said.iter().any(|one| !by_ai(one));
                if done && steps.iter().any(|(known, _)| known == name) {
                    written += 1;
                }
                let latest = said.last();
                TableRow {
                    id: String::new(),
                    cells: vec![
                        Cell::text(name),
                        Cell::text(*guide),
                        Cell::text(latest.map_or_else(String::new, |one| {
                            marked(one, field(Some(one), "content"))
                        })),
                        Cell::text(latest.map_or_else(String::new, |one| field(Some(one), "date"))),
                        Cell::Pill(
                            if done { "written" } else { "missing" }.to_owned(),
                            if done { Tone::Green } else { Tone::Orange },
                        ),
                    ],
                }
            })
            .collect();
        let bearing_count = |cause: &str, bearing: &str| {
            evidence
                .iter()
                .filter(|one| {
                    field(Some(one), "hypothesis") == cause
                        && field(Some(one), "bearing") == bearing
                })
                .count()
        };
        page.tables.push(table(
            &format!("Steps of {method_name}"),
            &["Step", "What to write", "Written", "Date", "State"],
            step_rows,
        ));
        page.tables.push(table(
            "Possible causes",
            &[
                "ID",
                "Possible cause",
                "How it is tested",
                "Status",
                "For",
                "Against",
            ],
            causes
                .iter()
                .map(|cause| TableRow {
                    id: cause.id.clone(),
                    cells: vec![
                        Cell::Link(cause.id.clone()),
                        Cell::text(marked(cause, field(Some(cause), "name"))),
                        Cell::text(field(Some(cause), "test")),
                        Cell::text(field(Some(cause), "status")),
                        Cell::text(bearing_count(&cause.id, "supports").to_string()),
                        Cell::text(bearing_count(&cause.id, "refutes").to_string()),
                    ],
                })
                .collect(),
        ));
        page.tables.push(table(
            "Evidence accepted",
            &["ID", "Record", "Bearing", "Possible cause"],
            evidence
                .iter()
                .map(|one| TableRow {
                    id: one.id.clone(),
                    cells: vec![
                        Cell::Link(one.id.clone()),
                        Cell::Link(field(Some(one), "record")),
                        Cell::text(field(Some(one), "bearing")),
                        Cell::text(field(Some(one), "hypothesis")),
                    ],
                })
                .collect(),
        ));

        let taken: BTreeSet<String> = evidence
            .iter()
            .map(|one| field(Some(one), "record"))
            .collect();
        let suggestions: Vec<Suggestion> = self
            .suggestions_for(problem)?
            .into_iter()
            .filter(|one| !taken.contains(&one.record))
            .collect();
        let suggested = suggestions.len();
        let confirmed: Vec<&Row> = causes
            .iter()
            .filter(|cause| field(Some(cause), "status") == "confirmed")
            .collect();
        let known = self.fmea_of(problem, &suggestions)?;
        let came_back = self.came_back(problem)?;
        let loop_rows = self.closed_loop(
            problem,
            (written, steps.len()),
            &confirmed,
            &known,
            came_back.as_deref(),
        )?;
        page.tables.insert(
            1,
            table(
                "Closed loop",
                &["Stage", "State", "What shows it"],
                loop_rows,
            ),
        );
        if !known.is_empty() {
            page.tables.push(table(
                "What the FMEA already knows",
                &[
                    "Failure mode",
                    "Effect",
                    "S",
                    "Cause",
                    "O",
                    "D",
                    "RPN",
                    "Prevention",
                    "Detection",
                ],
                known
                    .iter()
                    .map(|line| TableRow {
                        id: format!("{id}@{}", line.cause_id.as_ref().unwrap_or(&line.mode_id)),
                        cells: [
                            line.mode.clone(),
                            line.effect.clone(),
                            line.severity.to_string(),
                            line.cause.clone(),
                            line.occurrence
                                .map_or_else(String::new, |one| one.to_string()),
                            line.detection
                                .map_or_else(String::new, |one| one.to_string()),
                            line.rpn().map_or_else(String::new, |one| one.to_string()),
                            line.prevention.clone(),
                            line.detection_control.clone(),
                        ]
                        .into_iter()
                        .map(Cell::text)
                        .collect(),
                    })
                    .collect(),
            ));
        }
        page.tables.push(table(
            "Possibly related (accept what is evidence)",
            &["Record", "Kind", "What", "Why it is suggested", "Date"],
            suggestions
                .iter()
                .take(SUGGESTED)
                .map(|one| TableRow {
                    id: format!("{id}@{}", one.record),
                    cells: vec![
                        Cell::Link(one.record.clone()),
                        Cell::text(&one.kind),
                        Cell::text(&one.what),
                        Cell::text(&one.why),
                        Cell::text(&one.date),
                    ],
                })
                .collect(),
        ));

        let open_reviews: Vec<&str> = REVIEWS
            .iter()
            .filter(|(name, _)| !matches!(field(row, name).as_str(), "done" | "not_needed"))
            .map(|(_, label)| *label)
            .collect();
        let kpi = |label: &str, value: String, foot: &str, tone: Tone| Kpi {
            label: label.to_owned(),
            value,
            foot: foot.to_owned(),
            tone,
        };
        page.kpis = vec![
            kpi(
                "Steps",
                format!("{written} of {}", steps.len()),
                "written by a person",
                if written == steps.len() {
                    Tone::Green
                } else {
                    Tone::Blue
                },
            ),
            kpi("Causes", causes.len().to_string(), "possible", Tone::Blue),
            kpi(
                "Confirmed",
                confirmed.len().to_string(),
                "causes",
                if confirmed.is_empty() {
                    Tone::Orange
                } else {
                    Tone::Green
                },
            ),
            kpi(
                "Evidence",
                evidence.len().to_string(),
                "accepted",
                Tone::Blue,
            ),
            kpi("Related", suggested.to_string(), "to look at", Tone::Blue),
            kpi(
                "Came back",
                came_back
                    .as_ref()
                    .map_or_else(|| "-".to_owned(), |found| found.len().to_string()),
                if came_back.is_some() {
                    "since then"
                } else {
                    "no date to count from"
                },
                if came_back.as_ref().is_some_and(|found| !found.is_empty()) {
                    Tone::Red
                } else {
                    Tone::Green
                },
            ),
            kpi(
                "Reviews open",
                open_reviews.len().to_string(),
                "of three",
                if open_reviews.is_empty() {
                    Tone::Green
                } else {
                    Tone::Orange
                },
            ),
        ];
        page.actions.push(PageAction {
            label: "New step entry".to_owned(),
            command: "add-record problem-entry".to_owned(),
        });
        page.actions.push(PageAction {
            label: "New possible cause".to_owned(),
            command: "add-record problem-hypothesis".to_owned(),
        });
        if method_id == "8d" {
            page.actions.push(PageAction {
                label: "8D".to_owned(),
                command: "page eightd".to_owned(),
            });
        }

        let unsupported: Vec<String> = confirmed
            .iter()
            .filter(|cause| bearing_count(&cause.id, "supports") == 0)
            .map(|cause| format!("{} {}", cause.id, field(Some(cause), "name")))
            .collect();
        if !unsupported.is_empty() {
            page.findings.push(Finding {
                title: "Confirmed without evidence that supports it".to_owned(),
                items: unsupported,
            });
        }
        if let Some(found) = came_back.as_ref().filter(|found| !found.is_empty()) {
            page.findings.push(Finding {
                title: "The problem came back: the action did not hold".to_owned(),
                items: found.clone(),
            });
        }
        if !confirmed.is_empty() && field(row, "failure_cause").is_empty() {
            page.findings.push(Finding {
                title: "The confirmed cause is not tied to the FMEA".to_owned(),
                items: vec![
                    "Add the failure mode or cause to the FMEA if it is missing, then pick it under What the FMEA already knows and press Link to the FMEA.".to_owned(),
                ],
            });
        }
        if field(row, "status") == "closed" {
            if confirmed.is_empty() {
                page.findings.push(Finding {
                    title: "Closed without a confirmed cause".to_owned(),
                    items: Vec::new(),
                });
            }
            if !open_reviews.is_empty() {
                page.findings.push(Finding {
                    title: "Closed with reviews still open".to_owned(),
                    items: open_reviews.iter().map(|one| (*one).to_owned()).collect(),
                });
            }
        }

        let linkable = picked.as_deref().and_then(|record| {
            known.iter().find(|line| {
                line.cause_id.as_deref() == Some(record)
                    || (line.cause_id.is_none() && line.mode_id == record)
            })
        });
        if let Some(line) = linkable {
            let record = line.cause_id.as_ref().unwrap_or(&line.mode_id);
            page.actions.push(PageAction {
                label: "Link to the FMEA".to_owned(),
                command: format!("link-fmea {id} {record}"),
            });
        }
        if let Some(one) = picked
            .as_deref()
            .and_then(|record| suggestions.iter().find(|one| one.record == record))
        {
            page.actions.push(PageAction {
                label: "Accept as evidence".to_owned(),
                command: format!("accept-evidence {id} {}", one.record),
            });
            page.detail = Some(DetailPanel {
                title: format!("{}: {}", one.kind, one.what),
                fields: vec![
                    ("Record".to_owned(), Cell::Link(one.record.clone())),
                    ("Why it is suggested".to_owned(), Cell::text(&one.why)),
                    ("Date".to_owned(), Cell::text(&one.date)),
                    (
                        "To accept".to_owned(),
                        Cell::text(
                            "Press Accept as evidence; add --bearing=supports or refutes and \
                             --hypothesis=<cause id> if it speaks for or against a cause",
                        ),
                    ),
                ],
            });
        } else {
            let mut fields = vec![
                ("Method".to_owned(), Cell::text(method_name)),
                (
                    "Status".to_owned(),
                    Cell::text(field(row, "status").replace('_', " ")),
                ),
            ];
            for (name, label) in [
                ("symptom", "What is seen"),
                ("product", "Product"),
                ("line", "Line"),
                ("work_order", "Work order"),
                ("date", "Seen on"),
                ("owner", "Responsible"),
            ] {
                fields.push((label.to_owned(), Cell::text(field(row, name))));
            }
            for (name, label) in REVIEWS {
                let state = field(row, name);
                fields.push((
                    format!("{label} reviewed"),
                    Cell::text(if state.is_empty() {
                        "open".to_owned()
                    } else {
                        state.replace('_', " ")
                    }),
                ));
            }
            page.detail = Some(DetailPanel {
                title: format!("{id} {}", field(row, "name")),
                fields,
            });
        }
        page.findings.push(Finding {
            title: "What a suggestion is".to_owned(),
            items: vec![
                format!("Records with the same words as the problem, and what happened in the {BEFORE} days before it on its work order, line, product or machine."),
                "A suggestion is not evidence until a person accepts it, and being earlier or alike does not make it the cause.".to_owned(),
            ],
        });
        Ok(page)
    }

    /// The lines of the FMEA that bear on a problem: its linked mode, or those found by words.
    fn fmea_of(&self, problem: &Row, suggestions: &[Suggestion]) -> Result<Vec<FmeaLine>, String> {
        let row = Some(problem);
        let mut modes = BTreeSet::new();
        let linked = field(row, "failure_mode");
        if !linked.is_empty() {
            modes.insert(linked);
        }
        let causes = rows(&self.query_quality(FAILURE_CAUSE_TYPE, None, None)?);
        for one in suggestions {
            match one.kind.as_str() {
                "FMEA failure mode" => {
                    modes.insert(one.record.clone());
                }
                "FMEA cause" => {
                    if let Some(cause) = causes.iter().find(|cause| cause.id == one.record) {
                        modes.insert(field(Some(cause), "failure_mode"));
                    }
                }
                _ => {}
            }
        }
        let controls = rows(&self.query_quality(CONTROL_TYPE, None, None)?);
        let technique = |id: &str| {
            controls
                .iter()
                .find(|control| control.id == id)
                .map_or_else(String::new, |control| field(Some(control), "technique"))
        };
        let mut lines = Vec::new();
        for mode in rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?) {
            if !modes.contains(&mode.id) {
                continue;
            }
            let line = |cause: Option<&Row>| FmeaLine {
                mode_id: mode.id.clone(),
                mode: field(Some(&mode), "mode"),
                effect: field(Some(&mode), "effect"),
                severity: mode.number("severity").unwrap_or(0.0) as u8,
                cause_id: cause.map(|cause| cause.id.clone()),
                cause: field(cause, "cause"),
                occurrence: cause
                    .and_then(|cause| cause.number("occurrence"))
                    .map(|one| one as u8),
                detection: cause
                    .and_then(|cause| cause.number("detection"))
                    .map(|one| one as u8),
                prevention: field(cause, "prevention"),
                detection_control: technique(&field(cause, "detection_control")),
            };
            let mine: Vec<&Row> = causes
                .iter()
                .filter(|cause| field(Some(cause), "failure_mode") == mode.id)
                .collect();
            if mine.is_empty() {
                lines.push(line(None));
            } else {
                lines.extend(mine.into_iter().map(|cause| line(Some(cause))));
            }
        }
        Ok(lines)
    }

    /// What was recorded after the check of effectiveness (or, without one, after the problem
    /// was seen) that reads like the same problem or names its failure mode; none when there
    /// is no date to count from.
    fn came_back(&self, problem: &Row) -> Result<Option<Vec<String>>, String> {
        let row = Some(problem);
        let Some(since) = day_of(&field(row, "checked_on")).or_else(|| day_of(&field(row, "date")))
        else {
            return Ok(None);
        };
        let words = words_of(&format!("{} {}", field(row, "name"), field(row, "symptom")));
        let enough = words.len().clamp(1, 2);
        let mode = field(row, "failure_mode");
        let mut found = Vec::new();
        let mut look = |type_name: &str, date: &str, fields: &[&str], kind: &str| {
            for other in rows(&self.query_quality(type_name, None, None)?) {
                let one = Some(&other);
                if other.id == problem.id
                    || day_of(&field(one, date)).is_none_or(|day| day <= since)
                {
                    continue;
                }
                let text = fields
                    .iter()
                    .map(|name| field(one, name))
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_lowercase();
                let shared = words
                    .iter()
                    .filter(|word| text.contains(word.as_str()))
                    .count();
                if (!words.is_empty() && shared >= enough)
                    || (!mode.is_empty() && field(one, "failure_mode") == mode)
                {
                    found.push(format!(
                        "{kind} {} {} ({})",
                        other.id,
                        field(one, fields[0]),
                        field(one, date)
                    ));
                }
            }
            Ok::<(), String>(())
        };
        look(PROBLEM, "date", &["name", "symptom"], "Problem")?;
        look(
            crate::claims_model::CLAIM_TYPE,
            "received",
            &["title", "description"],
            "Claim",
        )?;
        if let Some(register) = crate::registers_model::register_of_slug("nonconformity") {
            look(register.type_name, "date", &["name"], "Nonconformity")?;
        }
        Ok(Some(found))
    }

    /// The stages from a real problem to watching that it does not return (PRS-000 Section 21).
    fn closed_loop(
        &self,
        problem: &Row,
        (written, steps): (usize, usize),
        confirmed: &[&Row],
        known: &[FmeaLine],
        came_back: Option<&[String]>,
    ) -> Result<Vec<TableRow>, String> {
        let row = Some(problem);
        let stage = |name: &str, state: (&str, Tone), shows: String| TableRow {
            id: String::new(),
            cells: vec![
                Cell::text(name),
                Cell::Pill(state.0.to_owned(), state.1),
                Cell::text(shows),
            ],
        };
        let done = |yes: bool| {
            if yes {
                ("done", Tone::Green)
            } else {
                ("missing", Tone::Orange)
            }
        };
        let mode = field(row, "failure_mode");
        let cause = field(row, "failure_cause");
        let linked = known.iter().find(|line| line.mode_id == mode);
        let mode_causes: BTreeSet<&str> = known
            .iter()
            .filter(|line| line.mode_id == mode)
            .filter_map(|line| line.cause_id.as_deref())
            .filter(|one| cause.is_empty() || *one == cause)
            .collect();
        let actions: Vec<(String, String)> = rows(&self.query_quality(ACTION_TYPE, None, None)?)
            .iter()
            .filter(|action| mode_causes.contains(field(Some(action), "cause").as_str()))
            .map(|action| (field(Some(action), "title"), field(Some(action), "status")))
            .collect();
        let acted = actions
            .iter()
            .any(|(_, status)| status == "completed" || status == "closed");
        let effective = field(row, "effective");
        let mut all = vec![
            stage(
                "1 Real problem",
                done(true),
                format!("{} {}", problem.id, field(row, "name")),
            ),
            stage(
                "2 Analysis",
                done(written == steps),
                format!("{written} of {steps} steps written"),
            ),
            stage(
                "3 Failure mode",
                done(linked.is_some()),
                match linked {
                    Some(line) => format!("{mode} {} (S {})", line.mode, line.severity),
                    None if mode.is_empty() => "none linked".to_owned(),
                    None => format!("{mode} is no failure mode"),
                },
            ),
            stage(
                "4 Confirmed root cause",
                done(!confirmed.is_empty()),
                confirmed
                    .iter()
                    .map(|one| field(Some(one), "name"))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            stage(
                "5 Corrective action",
                done(acted),
                actions
                    .iter()
                    .map(|(title, status)| format!("{title} ({})", status.replace('_', " ")))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            stage(
                "6 Effectiveness verified",
                match effective.as_str() {
                    "yes" => done(true),
                    "no" => ("not effective", Tone::Red),
                    _ => done(false),
                },
                field(row, "checked_on"),
            ),
        ];
        for (number, (name, label)) in (7..).zip(REVIEWS) {
            let state = field(row, name);
            all.push(stage(
                &format!("{number} {label} review"),
                done(matches!(state.as_str(), "done" | "not_needed")),
                state.replace('_', " "),
            ));
        }
        all.push(stage(
            "10 Recurrence watched",
            match came_back {
                None => done(false),
                Some([]) => ("watching", Tone::Green),
                Some(_) => ("came back", Tone::Red),
            },
            came_back.map_or_else(
                || "no date to count from".to_owned(),
                |found| found.join("; "),
            ),
        ));
        Ok(all)
    }

    /// What may be related to a problem: what happened before it and what reads alike.
    fn suggestions_for(&mut self, problem: &Row) -> Result<Vec<Suggestion>, String> {
        let row = Some(problem);
        let subject = Subject {
            id: problem.id.clone(),
            product: field(row, "product"),
            line: field(row, "line"),
            work_order: field(row, "work_order"),
            order: String::new(),
            machine: String::new(),
            pattern: None,
        };
        let claims = self.read_claims()?;
        let mut suggestions = Vec::new();
        let mut seen = BTreeSet::from([problem.id.clone()]);
        if let Some(seen_on) = day_of(&field(row, "date")) {
            let mut events = self.events_tied_to(&subject, &claims)?;
            events.retain(|one| {
                one.day
                    .is_some_and(|day| day <= seen_on && seen_on - day <= BEFORE)
            });
            // What went wrong first, then the newest first.
            events.sort_by_key(|one| (!one.trouble, std::cmp::Reverse(one.day)));
            for one in events {
                if seen.insert(one.record.clone()) {
                    suggestions.push(Suggestion {
                        record: one.record,
                        kind: "Before the problem".to_owned(),
                        what: one.what,
                        why: format!(
                            "{}, {} days before",
                            one.why,
                            seen_on - one.day.unwrap_or(seen_on)
                        ),
                        date: one.date,
                    });
                }
            }
        }
        let words = words_of(&format!("{} {}", field(row, "name"), field(row, "symptom")));
        if words.is_empty() {
            return Ok(suggestions);
        }
        // Two words in common, or the only word there is.
        let enough = words.len().min(2);
        let mut alike = Vec::new();
        for (kind, type_name, fields) in ALIKE {
            let any = Predicate::Or(
                words
                    .iter()
                    .flat_map(|word| {
                        fields.iter().map(move |name| Predicate::Contains {
                            field: (*name).to_owned(),
                            text: word.clone(),
                        })
                    })
                    .collect(),
            );
            for found in rows(&self.query_quality(type_name, None, Some(any))?) {
                let text = fields
                    .iter()
                    .map(|name| field(Some(&found), name))
                    .collect::<Vec<_>>()
                    .join(" ");
                let lower = text.to_lowercase();
                let shared: Vec<&str> = words
                    .iter()
                    .filter(|word| lower.contains(word.as_str()))
                    .map(String::as_str)
                    .collect();
                if shared.len() >= enough && !seen.contains(&found.id) {
                    seen.insert(found.id.clone());
                    alike.push((
                        shared.len(),
                        Suggestion {
                            record: found.id.clone(),
                            kind: kind.to_owned(),
                            what: field(Some(&found), fields[0]),
                            why: format!("same words: {}", shared.join(", ")),
                            date: field(Some(&found), "date"),
                        },
                    ));
                }
            }
        }
        alike.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| crate::ids::in_order(&a.1.record, &b.1.record))
        });
        suggestions.extend(alike.into_iter().map(|(_, one)| one));
        Ok(suggestions)
    }
}
