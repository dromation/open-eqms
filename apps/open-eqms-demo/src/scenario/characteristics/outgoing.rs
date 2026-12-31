//! The documents that leave the company: a request for quotation and a questionnaire for a
//! supplier, and a quotation for a customer. Each is made for one record, as a text and a PDF in
//! the folder `Outgoing`, with the document control block of its form. Only what the receiver
//! is meant to read is put in: the rating of a supplier and the cost of a product never are, and
//! the drawings, bill of materials and requirements come only with a part that has records
//! linked to it. What is not in the records is left as a place to fill in.

use super::form_control::Form;
use super::project_documents::{cell_text, TEMPLATES};
use super::sending::recipient_field;
use super::workspace::{field, fixed, form, text_opt};
use super::*;
use crate::pdf::Document;
use crate::registers_model::register_of_slug;
use crate::view_model::{ActionForm, FieldArg, FieldKind};
use std::path::Path;

/// The folder the documents go to, in the folder of the project documents.
const FOLDER: &str = "Outgoing";
/// Classifications of a form that keep its documents in the company.
const STAYS_INSIDE: [&str; 5] = [
    "internal",
    "confidential",
    "trade secret",
    "restricted ip",
    "personal data",
];

/// The templates of the project documents that go with a request for a part.
const WITH_A_PART: [&str; 3] = ["requirements", "drawings", "bom"];

/// What can be made: the name in the command, the file and the register of its record.
const KINDS_OF_DOCUMENT: [(&str, &str, &str); 3] = [
    ("rfq", "Request_for_Quotation", "supplier"),
    ("questionnaire", "Supplier_Questionnaire", "supplier"),
    ("quotation", "Quotation", "quotation"),
];

const USAGE: &str = "make-outgoing rfq|questionnaire <supplier-id> | make-outgoing quotation <quotation-id>   [--by=YYYY-MM-DD] [--part=<part-id-or-number>] [--quantity=N] [--valid-until=YYYY-MM-DD] [--currency=..] [--folder=<folder>]";

/// The questions asked of a supplier, by subject.
const QUESTIONS: [(&str, &[&str]); 6] = [
    (
        "The company",
        &[
            "Legal name, address and the site that would make the goods.",
            "Number of employees at that site, and in quality.",
            "Which products and processes are your main work?",
            "Who is the contact for quality, for technical questions and for orders?",
        ],
    ),
    (
        "Quality management",
        &[
            "Which management system certificates do you hold, and until when are they valid?",
            "How are nonconforming goods marked, kept apart and decided on?",
            "How do you find the cause of a complaint, and how soon do you answer?",
            "How are changes of a product, a process, a site or a sub-supplier told to the customer?",
        ],
    ),
    (
        "Production and capacity",
        &[
            "Which processes would you do yourself and which would you buy?",
            "What capacity is free for the quantity asked, and how could it grow?",
            "How are machines and tools maintained?",
            "What happens when a key machine, tool or person is not available?",
        ],
    ),
    (
        "Materials, measurement and traceability",
        &[
            "How are incoming materials checked, and which certificates are kept?",
            "Which characteristics can you measure yourself, and with what equipment?",
            "How is measuring equipment calibrated?",
            "How far can a delivered piece be traced back (lot, machine, date, operator)?",
        ],
    ),
    (
        "Delivery",
        &[
            "What is the usual lead time for samples and for series?",
            "How are the goods packed and marked?",
            "What share of your deliveries was on time in the last year?",
        ],
    ),
    (
        "Safety, environment and information",
        &[
            "How do you meet the safety and environmental rules that apply to you?",
            "Which of the substances you use are restricted, and how do you follow that?",
            "How do you keep drawings and data of customers from others?",
        ],
    ),
];

struct Section {
    title: String,
    text: Vec<String>,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

fn section(title: &str, text: &[&str]) -> Section {
    Section {
        title: title.to_owned(),
        text: text.iter().map(|line| (*line).to_owned()).collect(),
        columns: Vec::new(),
        rows: Vec::new(),
    }
}

impl Section {
    fn table(mut self, columns: &[&str], rows: Vec<Vec<String>>) -> Self {
        self.columns = columns.iter().map(|column| (*column).to_owned()).collect();
        self.rows = rows;
        self
    }
}

/// A list of things to be answered: each with an empty place beside it.
fn to_state(items: &[&str]) -> Vec<Vec<String>> {
    items
        .iter()
        .map(|item| vec![(*item).to_owned(), String::new()])
        .collect()
}

struct Outgoing {
    form: Form,
    header: Vec<(String, String)>,
    to: Vec<(String, String)>,
    sections: Vec<Section>,
    /// Who signs at the end.
    signs: Vec<String>,
}

fn markdown(made: &Outgoing) -> String {
    let cell = |text: &str| text.replace('|', "\\|").replace(['\n', '\r'], " ");
    let mut text = format!("# {}\n", made.form.title);
    for (name, block) in [("Document control", &made.header), ("To", &made.to)] {
        text.push_str(&format!("\n| {name} | |\n|---|---|\n"));
        for (label, value) in block {
            text.push_str(&format!("| {label} | {} |\n", cell(value)));
        }
    }
    for section in &made.sections {
        text.push_str(&format!("\n## {}\n", section.title));
        for line in &section.text {
            text.push_str(&format!("\n{line}\n"));
        }
        if !section.columns.is_empty() {
            text.push_str(&format!("\n| {} |\n", section.columns.join(" | ")));
            text.push_str(&format!("|{}\n", "---|".repeat(section.columns.len())));
            for row in &section.rows {
                let cells = row.iter().map(|value| cell(value)).collect::<Vec<_>>();
                text.push_str(&format!("| {} |\n", cells.join(" | ")));
            }
        }
    }
    if !made.signs.is_empty() {
        text.push('\n');
        for name in &made.signs {
            text.push_str(&format!("\n{name}: ______________________\n"));
        }
    }
    text
}

fn paper(made: &Outgoing) -> Vec<u8> {
    let widest = made
        .sections
        .iter()
        .map(|section| section.columns.len())
        .max();
    let mut doc = if widest.unwrap_or(0) >= 8 {
        Document::landscape(&made.form.title)
    } else {
        Document::new(&made.form.title)
    };
    doc.title(&made.form.title);
    doc.pairs(&made.header);
    doc.heading("To");
    doc.pairs(&made.to);
    for section in &made.sections {
        doc.heading(&section.title);
        for line in &section.text {
            doc.paragraph(line);
        }
        if !section.columns.is_empty() {
            doc.table(&section.columns, &section.rows);
        }
    }
    doc.signatures(&made.signs);
    doc.finish()
}

/// A name of a record as a part of a file name.
fn file_word(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// The forms of the documents that leave the company.
pub(super) fn outgoing_forms() -> Vec<Form> {
    KINDS_OF_DOCUMENT
        .iter()
        .map(|(kind, _, _)| form_for(kind))
        .collect()
}

fn form_for(kind: &str) -> Form {
    let (code, title, process) = match kind {
        "rfq" => (
            "FRM-EX-01",
            "Request for quotation",
            "Purchasing and supplier management",
        ),
        "questionnaire" => (
            "FRM-EX-02",
            "Supplier qualification questionnaire",
            "Purchasing and supplier management",
        ),
        _ => ("FRM-EX-03", "Quotation", "Sales and contract review"),
    };
    Form {
        code: code.to_owned(),
        title: title.to_owned(),
        process,
    }
}

impl DemoApp {
    /// The forms of the buttons that make these documents, for the record picked.
    pub fn outgoing_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        let Some(kind) = ["rfq", "questionnaire", "quotation"]
            .into_iter()
            .find(|kind| {
                crate::actions::easy_button(&format!("make-outgoing-{kind}")) == Some(button)
            })
        else {
            return Ok(None);
        };
        let id = select.ok_or_else(|| "Pick the record first".to_owned())?;
        let mut args = vec![fixed(kind), fixed(id)];
        let title = form_for(kind).title;
        match kind {
            "rfq" => {
                let mut parts = vec![(String::new(), "(none: materials only)".to_owned())];
                if let Some(table) = self
                    .page("ppap", None)?
                    .tables
                    .iter()
                    .find(|table| table.title == "Parts")
                {
                    parts.extend(table.rows.iter().map(|row| {
                        let text = |at: usize| row.cells.get(at).map(cell_text).unwrap_or_default();
                        (row.id.clone(), format!("{} {}", text(1), text(2)))
                    }));
                }
                args.push(field(
                    "Part (only what is linked to it goes with the request)",
                    FieldArg::Option("part"),
                    FieldKind::Choice(parts),
                    "",
                    false,
                ));
                args.push(text_opt("Quantity of the part", "quantity", false));
                args.push(text_opt("Answer by (YYYY-MM-DD)", "by", false));
            }
            "questionnaire" => args.push(text_opt("Answer by (YYYY-MM-DD)", "by", false)),
            _ => {
                args.push(text_opt("Valid until (YYYY-MM-DD)", "valid-until", false));
                args.push(text_opt("Currency", "currency", false));
            }
        }
        args.push(recipient_field("partner"));
        Ok(Some(form(
            &format!("{title} for {id}"),
            "make-outgoing",
            args,
        )))
    }

    /// Makes one document that leaves the company, for one record.
    pub fn make_outgoing(&mut self, args: &[String]) -> Result<String, String> {
        let mut words = Vec::new();
        let mut options = BTreeMap::new();
        for arg in args {
            match arg.strip_prefix("--").and_then(|rest| rest.split_once('=')) {
                Some((name, value)) => {
                    options.insert(name.to_owned(), value.trim().to_owned());
                }
                None => words.push(arg.as_str()),
            }
        }
        let [kind, id] = words[..] else {
            return Err(USAGE.to_owned());
        };
        let (_, file, slug) = *KINDS_OF_DOCUMENT
            .iter()
            .find(|(known, _, _)| *known == kind)
            .ok_or_else(|| USAGE.to_owned())?;
        let allowed: &[&str] = match kind {
            "rfq" => &["by", "part", "quantity", "folder"],
            "questionnaire" => &["by", "folder"],
            _ => &["valid-until", "currency", "folder"],
        };
        if let Some(name) = options
            .keys()
            .find(|name| !allowed.contains(&name.as_str()))
        {
            return Err(format!(
                "--{name} does not belong to {kind}; it takes: {}",
                allowed
                    .iter()
                    .map(|name| format!("--{name}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        for name in ["by", "valid-until"] {
            if let Some(date) = options.get(name) {
                if !super::registers::is_date(date) {
                    return Err(format!("--{name} is a date YYYY-MM-DD, not {date}"));
                }
            }
        }
        let register = register_of_slug(slug).ok_or("unknown register")?;
        let record = rows(&self.query_quality(register.type_name, None, None)?)
            .into_iter()
            .find(|row| row.id == id)
            .ok_or_else(|| format!("{id} is not a {}", register.singular))?;
        let mut name = vec![file_word(id), file.to_owned()];
        let mut notes = Vec::new();
        let mut made = match kind {
            "rfq" => self.request_for_quotation(&record, &options, &mut name, &mut notes)?,
            "questionnaire" => questionnaire(&record, &options),
            _ => quotation(&record, &options, &mut notes)?,
        };
        let controls = self.document_controls()?;
        // What is classified to stay inside does not leave (PRS-000 Section 53.4).
        let classified = controls.classification_of(&made.form);
        if STAYS_INSIDE.contains(&classified.as_str()) {
            return Err(format!(
                "{} is classified {classified}: it is not made to be sent. Revise the form and classify it anew if it may leave the company",
                made.form.code
            ));
        }
        made.header = controls.block(&made.form);
        let folder = options
            .get("folder")
            .cloned()
            .unwrap_or_else(|| format!("{}/{FOLDER}", self.documents_folder()));
        let folder = Path::new(&folder);
        std::fs::create_dir_all(folder)
            .map_err(|error| format!("cannot make the folder {}: {error}", folder.display()))?;
        let name = name.join("_");
        let text_file = folder.join(format!("{name}.md"));
        for (path, bytes) in [
            (&text_file, markdown(&made).into_bytes()),
            (&folder.join(format!("{name}.pdf")), paper(&made)),
        ] {
            std::fs::write(path, bytes)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        }
        let mut said = vec![format!(
            "made {} {} for {id}: {} and its PDF",
            made.form.code,
            made.form.title,
            text_file.display()
        )];
        said.extend(notes);
        said.push("Read it before it is sent; Open-EQMS sends nothing.".to_owned());
        Ok(said.join("\n"))
    }

    fn request_for_quotation(
        &mut self,
        supplier: &Row,
        options: &BTreeMap<String, String>,
        name: &mut Vec<String>,
        notes: &mut Vec<String>,
    ) -> Result<Outgoing, String> {
        let text = |field: &str| supplier.text(field).unwrap_or_default();
        let mut sections = vec![section(
            "What is asked",
            &[
                "Please send us your quotation for what is listed below, and state for it what is asked at the end.",
                "What is handed over with this request is given for the quotation only and is not to be passed on.",
            ],
        )];
        let sourcing = register_of_slug("sourcing").ok_or("unknown register")?;
        let goods = rows(&self.query_quality(
            sourcing.type_name,
            None,
            Some(equals("supplier", reference_value(&supplier.id))),
        )?)
        .iter()
        .map(|line| {
            vec![
                line.text(sourcing.primary).unwrap_or_default(),
                String::new(),
                String::new(),
                String::new(),
            ]
        })
        .collect::<Vec<_>>();
        if goods.is_empty() {
            notes.push(format!(
                "no material stands on {} in Supply network & sourcing",
                supplier.id
            ));
        } else {
            sections.push(section("Materials and goods", &[]).table(
                &[
                    "Material",
                    "Price per unit",
                    "Smallest order",
                    "Lead time (days)",
                ],
                goods,
            ));
        }
        if let Some(named) = options.get("part") {
            let (part, number) = self.ppap_part(named)?;
            let Some(scope) = self.scope_of_part(&part)? else {
                return Err(format!(
                    "nothing is linked to part {number}: link-part links its records, so that the request holds only what belongs to it"
                ));
            };
            let quantity = options
                .get("quantity")
                .cloned()
                .unwrap_or_else(|| "to be agreed".to_owned());
            let mut part_said = section("The part", &[]);
            part_said = part_said.table(
                &["Part number", "Quantity"],
                vec![vec![number.clone(), quantity]],
            );
            sections.push(part_said);
            self.document_scope = Some(scope);
            let tables = self.tables_with_a_part();
            self.document_scope = None;
            sections.extend(tables?);
            name.push(file_word(&number));
        }
        // Only the opening words: nothing is named to be quoted.
        if sections.len() == 1 {
            return Err(format!(
                "there is nothing to ask {} for: name a part with --part=, or put the materials it delivers in Supply network & sourcing",
                supplier.id
            ));
        }
        sections.push(section("Please state", &[]).table(
            &["Asked", "Your answer"],
            to_state(&[
                "Price per piece",
                "Tooling and other costs paid once",
                "Smallest order quantity",
                "Lead time for samples",
                "Lead time for series",
                "Capacity per month",
                "Delivery terms",
                "Payment terms",
                "How long the quotation is valid",
                "Where you cannot meet the drawings or requirements",
            ]),
        ));
        let by = options.get("by").cloned().unwrap_or_default();
        Ok(Outgoing {
            form: form_for("rfq"),
            header: Vec::new(),
            to: vec![
                ("Supplier".to_owned(), text("name")),
                ("Country".to_owned(), text("country")),
                ("Contact".to_owned(), text("contact")),
                ("Please answer by".to_owned(), by),
            ],
            sections,
            signs: vec!["For us".to_owned(), "For the supplier".to_owned()],
        })
    }

    /// The requirements, drawings and bill of materials of the part, as the project documents
    /// have them; a table with nothing of the part in it is left out.
    fn tables_with_a_part(&mut self) -> Result<Vec<Section>, String> {
        let mut sections = Vec::new();
        for id in WITH_A_PART {
            let Some(template) = TEMPLATES.iter().find(|template| template.id == id) else {
                continue;
            };
            for (_, _, table) in self.document_parts(template)? {
                if table.rows.is_empty() {
                    continue;
                }
                let rows = table
                    .rows
                    .iter()
                    .map(|row| row.cells.iter().map(cell_text).collect())
                    .collect();
                let columns = table.columns.iter().map(String::as_str).collect::<Vec<_>>();
                sections.push(section(&table.title, &[]).table(&columns, rows));
            }
        }
        Ok(sections)
    }
}

fn questionnaire(supplier: &Row, options: &BTreeMap<String, String>) -> Outgoing {
    let text = |field: &str| supplier.text(field).unwrap_or_default();
    let mut sections = vec![section(
        "About this questionnaire",
        &[
            "Please answer each question and name or attach what shows the answer. An answer without it is noted as stated, not as checked.",
        ],
    )];
    let mut number = 0;
    for (subject, questions) in QUESTIONS {
        let rows = questions
            .iter()
            .map(|question| {
                number += 1;
                vec![
                    number.to_string(),
                    (*question).to_owned(),
                    String::new(),
                    String::new(),
                ]
            })
            .collect();
        sections.push(section(subject, &[]).table(&["No", "Question", "Answer", "Shown by"], rows));
    }
    Outgoing {
        form: form_for("questionnaire"),
        header: Vec::new(),
        to: vec![
            ("Supplier".to_owned(), text("name")),
            ("Country".to_owned(), text("country")),
            ("Contact".to_owned(), text("contact")),
            (
                "Please answer by".to_owned(),
                options.get("by").cloned().unwrap_or_default(),
            ),
        ],
        sections,
        signs: vec!["Answered by (name, role, date)".to_owned()],
    }
}

/// A sum of money or a number of pieces as it is written: two decimals only when needed.
fn amount(value: f64) -> String {
    if value.fract().abs() < 1e-9 {
        format!("{value:.0}")
    } else {
        format!("{value:.2}")
    }
}

fn quotation(
    record: &Row,
    options: &BTreeMap<String, String>,
    notes: &mut Vec<String>,
) -> Result<Outgoing, String> {
    let text = |field: &str| record.text(field).unwrap_or_default();
    let (Some(quantity), Some(price)) = (record.number("quantity"), record.number("price")) else {
        return Err(format!(
            "{} has no quantity or no price: enter both (set-record {} --quantity=.. --price=..) before a quotation is made",
            record.id, record.id
        ));
    };
    let feasibility = text("feasibility");
    if feasibility == "not_feasible" {
        return Err(format!(
            "{} is assessed as not feasible, so no quotation is made of it",
            record.id
        ));
    }
    if feasibility.is_empty() || feasibility == "not_assessed" {
        notes.push("NOTE: feasibility is not assessed in the record.".to_owned());
    }
    let currency = options
        .get("currency")
        .map(|currency| format!(" ({currency})"))
        .unwrap_or_default();
    let columns = [
        "Product".to_owned(),
        "Quantity".to_owned(),
        format!("Price per piece{currency}"),
        format!("Total{currency}"),
    ];
    let mut offer = section(
        "Our offer",
        &["Thank you for your request. We offer the following."],
    );
    offer = offer.table(
        &columns.iter().map(String::as_str).collect::<Vec<_>>(),
        vec![vec![
            text("product"),
            amount(quantity),
            amount(price),
            amount(quantity * price),
        ]],
    );
    let mut terms = vec!["Delivery terms", "Payment terms", "Lead time"];
    if feasibility == "with_changes" {
        terms.push("Changes against your request, on which this offer stands");
    }
    Ok(Outgoing {
        form: form_for("quotation"),
        header: Vec::new(),
        to: vec![
            ("Customer".to_owned(), text("customer")),
            ("Your request".to_owned(), text("title")),
            ("Our reference".to_owned(), record.id.clone()),
            (
                "Valid until".to_owned(),
                options.get("valid-until").cloned().unwrap_or_default(),
            ),
        ],
        sections: vec![
            offer,
            section("Terms", &[]).table(&["Term", "Agreed"], to_state(&terms)),
        ],
        signs: vec!["For us".to_owned(), "Accepted by the customer".to_owned()],
    })
}
