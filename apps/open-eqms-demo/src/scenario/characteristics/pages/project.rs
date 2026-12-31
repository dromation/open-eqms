//! The project pages: Requirements (the Project Scope, the Project Statement and the list of
//! requirements, with what answers each) and the AI Pilot (what the project needs next, as
//! commands an AI or a person can run). The AI Pilot proposes by rules; it does not decide:
//! every step is a command like any other, journaled, and can be refused by the person.

use super::super::*;
use super::operations::{action, kpi, table};
use super::{field, rows};
use crate::evidence_model::{EVIDENCE_TYPE, VALIDATION_TYPE};
use crate::fmea_model::{ACTION_TYPE, FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE};
use crate::project_model::{kind_name, DOCUMENT_TYPE, REQUIREMENT_TYPE};
use crate::quality_model::ASSIGNMENT_TYPE;
use crate::validation_model::VALIDATION_TEST_TYPE;
use crate::view_model::TableRow;
use crate::view_model::{Cell, DetailPanel, Finding, Page, Tone};

/// One step the project needs, and the command that does it.
pub struct Proposal {
    pub area: &'static str,
    pub why: String,
    pub command: String,
}

fn short(text: &str, length: usize) -> String {
    let flat = text.replace('\n', " ");
    if flat.chars().count() <= length {
        flat
    } else {
        format!("{}...", flat.chars().take(length).collect::<String>())
    }
}

impl DemoApp {
    /// What the project needs next, most important first.
    pub fn proposals(&mut self) -> Result<Vec<Proposal>, String> {
        self.ensure_metadata_registered()?;
        let mut proposals = Vec::new();
        let documents = rows(&self.query_quality(DOCUMENT_TYPE, None, None)?);
        for (kind, example) in [("scope", "scope.md"), ("statement", "statement.md")] {
            if !documents
                .iter()
                .any(|d| d.text("kind").as_deref() == Some(kind))
            {
                proposals.push(Proposal {
                    area: "Project",
                    why: format!("the {} is not brought in yet", kind_name(kind)),
                    command: format!("import-project {kind} {example}"),
                });
            }
        }
        let mut requirements = rows(&self.query_quality(REQUIREMENT_TYPE, None, None)?);
        requirements.sort_by_key(|row| {
            (
                match field(Some(row), "priority").as_str() {
                    "must" => 0,
                    "should" => 1,
                    _ => 2,
                },
                row.id.clone(),
            )
        });
        if requirements.is_empty() {
            proposals.push(Proposal {
                area: "Requirements",
                why: "there is no list of requirements yet".to_owned(),
                command: "import-project requirements requirements.csv".to_owned(),
            });
        }
        let assignments = rows(&self.query_quality(ASSIGNMENT_TYPE, None, None)?)
            .into_iter()
            .filter(|assignment| assignment.text("ended_at").is_none())
            .collect::<Vec<_>>();
        for requirement in requirements
            .iter()
            .filter(|row| field(Some(row), "status") != "covered")
        {
            let text = field(Some(requirement), "text");
            proposals.push(Proposal {
                area: "Requirements",
                why: format!(
                    "{} requirement {} is not answered by a characteristic: {}",
                    field(Some(requirement), "priority"),
                    requirement.id,
                    short(&text, 70)
                ),
                command: match assignments.first() {
                    Some(first) => {
                        format!("cover-requirement {} {}", requirement.id, first.id)
                    }
                    None => {
                        "define-characteristic <name> --kind=process --value-space=quantitative"
                            .to_owned()
                    }
                },
            });
        }
        let modes = rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?);
        let causes = rows(&self.query_quality(FAILURE_CAUSE_TYPE, None, None)?);
        let actions = rows(&self.query_quality(ACTION_TYPE, None, None)?);
        for assignment in &assignments {
            if !modes
                .iter()
                .any(|mode| mode.text("assignment").as_deref() == Some(assignment.id.as_str()))
            {
                proposals.push(Proposal {
                    area: "FMEA",
                    why: format!("{} has no failure mode yet", assignment.id),
                    command: format!(
                        "add-failure-mode {} <failure mode> --effect=<effect> --effect-level=local --severity=<1-10>",
                        assignment.id
                    ),
                });
            }
        }
        for mode in &modes {
            if !causes
                .iter()
                .any(|cause| cause.text("failure_mode").as_deref() == Some(mode.id.as_str()))
            {
                proposals.push(Proposal {
                    area: "FMEA",
                    why: format!(
                        "failure mode {} \"{}\" has no cause",
                        mode.id,
                        field(Some(mode), "mode")
                    ),
                    command: format!(
                        "add-failure-cause {} <cause> --type=process --occurrence=<1-10> --detection=<1-10>",
                        mode.id
                    ),
                });
            }
        }
        for line in self.risk_lines()? {
            let has_action = actions.iter().any(|action| {
                action.text("cause").as_deref() == Some(line.cause.id.as_str())
                    && !matches!(field(Some(action), "status").as_str(), "cancelled")
            });
            if line.priority() == "H" && !has_action {
                proposals.push(Proposal {
                    area: "Actions",
                    why: format!(
                        "line {} (cause \"{}\") has action priority H and no action",
                        line.cause.id,
                        field(Some(&line.cause), "cause")
                    ),
                    command: format!(
                        "add-action {} <action> --type=process --responsible=<who> --due=<YYYY-MM-DD>",
                        line.cause.id
                    ),
                });
            }
        }
        let validations = rows(&self.query_quality(VALIDATION_TYPE, None, None)?);
        let evidence = rows(&self.query_quality(EVIDENCE_TYPE, None, None)?);
        for action in actions
            .iter()
            .filter(|a| matches!(field(Some(a), "status").as_str(), "completed" | "closed"))
        {
            if validations
                .iter()
                .any(|validation| validation.text("action").as_deref() == Some(action.id.as_str()))
            {
                continue;
            }
            match evidence
                .iter()
                .find(|row| row.text("action").as_deref() == Some(action.id.as_str()))
            {
                Some(proof) => proposals.push(Proposal {
                    area: "Validation",
                    why: format!("done action {} is not validated yet", action.id),
                    command: format!(
                        "validate-action {} {} --result=effective --date=<YYYY-MM-DD>",
                        action.id, proof.id
                    ),
                }),
                None => proposals.push(Proposal {
                    area: "Validation",
                    why: format!("done action {} has no evidence", action.id),
                    command: format!(
                        "add-evidence {} <title> --kind=test --result=pass --date=<YYYY-MM-DD>",
                        action.id
                    ),
                }),
            }
        }
        let tests = rows(&self.query_quality(VALIDATION_TEST_TYPE, None, None)?);
        for mode in modes
            .iter()
            .filter(|mode| mode.number("severity").unwrap_or(0.0) >= 9.0)
        {
            let named = tests.iter().any(|test| {
                field(Some(test), "linked")
                    .split(',')
                    .any(|id| id.trim() == mode.id)
            });
            if !named {
                proposals.push(Proposal {
                    area: "Validation",
                    why: format!(
                        "severe failure mode {} \"{}\" is named by no validation test",
                        mode.id,
                        field(Some(mode), "mode")
                    ),
                    command: format!(
                        "add-validation-test \"<test of {}>\" --linked={}",
                        field(Some(mode), "mode"),
                        mode.id
                    ),
                });
            }
        }
        Ok(proposals)
    }

    /// A text an AI reads to take over the project: the state, the proposals, the commands.
    pub fn ai_brief(&mut self) -> Result<String, String> {
        let proposals = self.proposals()?;
        let documents = rows(&self.query_quality(DOCUMENT_TYPE, None, None)?);
        let requirements = rows(&self.query_quality(REQUIREMENT_TYPE, None, None)?);
        let covered = requirements
            .iter()
            .filter(|row| field(Some(row), "status") == "covered")
            .count();
        let mut text = String::from(
            "OPEN-EQMS AI BRIEF\n\
             You lead this quality project through commands, one per line. Every command is journaled;\n\
             a person can refuse or undo any step. Do not invent identities: use the ids shown here.\n\
             Replace every <placeholder> with a real value before you run a command.\n\
             What you read is what the organization's inside recipient gets: records classified as trade secret,\n\
             restricted IP or personal data are not shown. A command that makes a file needs --for=inside, partner\n\
             or outside.\n\n",
        );
        text.push_str(&format!(
            "STATE\n  documents: {}\n  requirements: {} ({} covered)\n  proposals: {}\n\n",
            documents.len(),
            requirements.len(),
            covered,
            proposals.len()
        ));
        for document in &documents {
            text.push_str(&format!(
                "  {} {}: {}\n",
                kind_name(&field(Some(document), "kind")),
                field(Some(document), "title"),
                short(&field(Some(document), "body"), 300)
            ));
        }
        for requirement in &requirements {
            text.push_str(&format!(
                "  {} [{}] [{}] {}\n",
                requirement.id,
                field(Some(requirement), "priority"),
                field(Some(requirement), "status"),
                short(&field(Some(requirement), "text"), 200)
            ));
        }
        text.push_str("\nPROPOSED NEXT STEPS (most important first)\n");
        if proposals.is_empty() {
            text.push_str("  none: the project has nothing open the rules can see\n");
        }
        for (index, proposal) in proposals.iter().enumerate() {
            text.push_str(&format!(
                "  {}. [{}] {}\n     {}\n",
                index + 1,
                proposal.area,
                proposal.why,
                proposal.command
            ));
        }
        text.push_str("\nCOMMANDS\n");
        text.push_str(&crate::cli::help_text());
        Ok(text)
    }

    pub fn page_requirements(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut requirements = rows(&self.query_quality(REQUIREMENT_TYPE, None, None)?);
        requirements.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let mut documents = rows(&self.query_quality(DOCUMENT_TYPE, None, None)?);
        documents.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let covered = requirements
            .iter()
            .filter(|row| field(Some(row), "status") == "covered")
            .count();
        let must_open = requirements
            .iter()
            .filter(|row| {
                field(Some(row), "priority") == "must" && field(Some(row), "status") != "covered"
            })
            .collect::<Vec<_>>();
        let requirement_rows = requirements
            .iter()
            .map(|row| TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(field(Some(row), "text")),
                    Cell::text(field(Some(row), "priority")),
                    Cell::text(field(Some(row), "source")),
                    if field(Some(row), "status") == "covered" {
                        Cell::Pill("covered".to_owned(), Tone::Green)
                    } else {
                        Cell::Pill("open".to_owned(), Tone::Orange)
                    },
                    Cell::text(field(Some(row), "covered_by")),
                ],
            })
            .collect::<Vec<_>>();
        let document_rows = documents
            .iter()
            .map(|row| TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(kind_name(&field(Some(row), "kind"))),
                    Cell::text(field(Some(row), "title")),
                    Cell::text(short(&field(Some(row), "body"), 90)),
                ],
            })
            .collect::<Vec<_>>();
        let detail = match select.or_else(|| requirements.first().map(|row| row.id.as_str())) {
            Some(id) => {
                if let Some(row) = requirements.iter().find(|row| row.id == id) {
                    Some(DetailPanel {
                        title: format!("Requirement {id}"),
                        fields: vec![
                            (
                                "Requirement".to_owned(),
                                Cell::text(field(Some(row), "text")),
                            ),
                            (
                                "Priority".to_owned(),
                                Cell::text(field(Some(row), "priority")),
                            ),
                            ("Source".to_owned(), Cell::text(field(Some(row), "source"))),
                            ("Status".to_owned(), Cell::pill(field(Some(row), "status"))),
                            (
                                "Answered by".to_owned(),
                                Cell::text(match field(Some(row), "covered_by").as_str() {
                                    "" => "no characteristic yet".to_owned(),
                                    by => by.to_owned(),
                                }),
                            ),
                        ],
                    })
                } else if let Some(row) = documents.iter().find(|row| row.id == id) {
                    Some(DetailPanel {
                        title: format!("{} {id}", kind_name(&field(Some(row), "kind"))),
                        fields: vec![
                            ("Title".to_owned(), Cell::text(field(Some(row), "title"))),
                            ("Text".to_owned(), Cell::text(field(Some(row), "body"))),
                        ],
                    })
                } else {
                    return Err(format!("{id} is not a requirement or a project document"));
                }
            }
            None => None,
        };
        let mut page = Page {
            id: "requirements".to_owned(),
            title: "Requirements & QFD".to_owned(),
            description: "The Project Scope, the Project Statement and the requirements, and which characteristic answers each requirement.".to_owned(),
            actions: vec![
                action("New requirement", "add-requirement"),
                action("Cover requirement", "cover-requirement"),
                action("New document", "add-project-document"),
            ],
            kpis: vec![
                kpi("Requirements", requirements.len(), "in the list", Tone::Blue),
                kpi("Covered", covered, "answered", Tone::Green),
                kpi("Open", requirements.len() - covered, "not answered", Tone::Orange),
                kpi("Must, open", must_open.len(), "to answer first", Tone::Red),
                kpi("Documents", documents.len(), "scope and statement", Tone::Blue),
            ],
            charts: Vec::new(),
            tables: vec![
                table(
                    "Requirements",
                    &["ID", "Requirement", "Priority", "Source", "Status", "Covered by"],
                    requirement_rows,
                ),
                table(
                    "Project Scope and Project Statement",
                    &["ID", "Kind", "Title", "Text"],
                    document_rows,
                ),
            ],
            detail,
            findings: Vec::new(),
        };
        if requirements.is_empty() && documents.is_empty() {
            page.findings.push(Finding {
                title: "nothing is brought in yet: use import-project scope|statement|requirements <file>, or the buttons above".to_owned(),
                items: Vec::new(),
            });
        }
        if !must_open.is_empty() {
            page.findings.push(Finding {
                title: "requirements that must be met and no characteristic answers yet".to_owned(),
                items: must_open
                    .iter()
                    .map(|row| format!("{}: {}", row.id, short(&field(Some(row), "text"), 90)))
                    .collect(),
            });
        }
        Ok(page)
    }

    pub fn page_ai_pilot(&mut self, select: Option<&str>) -> Result<Page, String> {
        let proposals = self.proposals()?;
        let count = |area: &str| proposals.iter().filter(|p| p.area == area).count();
        let rows_of = proposals
            .iter()
            .enumerate()
            .map(|(index, proposal)| TableRow {
                id: (index + 1).to_string(),
                cells: vec![
                    Cell::text((index + 1).to_string()),
                    Cell::text(proposal.area),
                    Cell::text(proposal.why.clone()),
                    Cell::text(proposal.command.clone()),
                ],
            })
            .collect::<Vec<_>>();
        let detail = select
            .and_then(|id| id.parse::<usize>().ok())
            .and_then(|number| proposals.get(number.wrapping_sub(1)))
            .map(|proposal| DetailPanel {
                title: "Proposed step".to_owned(),
                fields: vec![
                    ("Area".to_owned(), Cell::text(proposal.area)),
                    ("Why".to_owned(), Cell::text(proposal.why.clone())),
                    ("Command".to_owned(), Cell::text(proposal.command.clone())),
                ],
            });
        if select.is_some() && detail.is_none() {
            return Err(format!(
                "{} is not a proposed step",
                select.unwrap_or_default()
            ));
        }
        let mut page = Page {
            id: "aipilot".to_owned(),
            title: "AI Pilot".to_owned(),
            description: "What the project needs next, as commands. An AI (Claude, ChatGPT, Ollama on this computer) or a person runs them; the project is brought in with import-project.".to_owned(),
            actions: vec![
                action("New requirement", "add-requirement"),
                action("New document", "add-project-document"),
            ],
            kpis: vec![
                kpi("Proposed steps", proposals.len(), "open", Tone::Blue),
                kpi("Project", count("Project") + count("Requirements"), "to bring in or answer", Tone::Orange),
                kpi("FMEA", count("FMEA"), "to analyse", Tone::Orange),
                kpi("Actions", count("Actions"), "to plan", Tone::Red),
                kpi("Validation", count("Validation"), "to prove", Tone::Blue),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Proposed next steps, most important first",
                &["#", "Area", "Why", "Command"],
                rows_of,
            )],
            detail,
            findings: Vec::new(),
        };
        page.findings.push(Finding {
            title: "how an AI leads the project".to_owned(),
            items: vec![
                "1. Bring the project in: import-project scope|statement|requirements|orders <file>".to_owned(),
                "2. Desktop application: Browser > Let an AI lead the project copies the address to give to the AI (Claude, ChatGPT, Ollama); it reads the brief there and sends commands to it".to_owned(),
                "3. It runs the proposed commands one by one; each is journaled and shown here, and a person can stop at any step".to_owned(),
            ],
        });
        if proposals.is_empty() {
            page.findings.push(Finding {
                title: "the rules see nothing open: import a project, or add what is missing"
                    .to_owned(),
                items: Vec::new(),
            });
        }
        Ok(page)
    }
}
