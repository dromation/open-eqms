//! The reports the application makes itself, as PDF files (`pdf`): any page as it is shown, the
//! report of a claim, the notice of poor quality, and the minutes of the claims team. They are
//! worked out from the recorded facts when asked for; nothing of them is stored.

use super::claim_notices::{decision_text, notice_text};
use super::claims::ClaimView;
use super::*;
use crate::claims_model::{pattern_name, STEPS};
use crate::operations_model::{CUSTOMER_TYPE, SALES_ORDER_TYPE};
use crate::pdf::Document;
use crate::records_model::{
    CALIBRATION_TYPE, DELIVERY_TYPE, RECEIVING_TYPE, REVIEW_TYPE, SAMPLE_CHECK_TYPE,
};
use crate::view_model::{Cell, Finding, Page};

/// What a report was asked for, as its trace says it: `report <kind> :: <arg> :: <select>`,
/// a dash where there is nothing.
fn report_source(kind: &str, arg: &str, select: Option<&str>) -> String {
    let some = |text: &str| if text.is_empty() { "-" } else { text }.to_owned();
    format!(
        "report {kind} :: {} :: {}",
        some(arg),
        some(select.unwrap_or_default())
    )
}

pub(super) fn dash(text: String) -> String {
    if text.is_empty() {
        "-".to_owned()
    } else {
        text
    }
}

pub(super) fn file_name(parts: &[&str]) -> String {
    let joined = parts
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("-");
    let clean = joined
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>();
    format!("{clean}.pdf")
}

pub(super) fn pair(name: &str, value: impl Into<String>) -> (String, String) {
    (name.to_owned(), dash(value.into()))
}

fn plain(cells: &[Cell]) -> Vec<String> {
    cells.iter().map(Cell::plain).collect()
}

/// From this many columns a page report is laid out on paper on its side.
const WIDE_TABLE: usize = 9;

/// The pages of the management report, in its order: (the name of the section, the page).
const MANAGEMENT_SECTIONS: [(&str, &str); 11] = [
    ("Key performance indicators", "kpi"),
    ("Risks", "riskmatrix"),
    ("Risk trajectory", "risktrajectory"),
    ("Customer claims", "claims"),
    ("Operations", "operations"),
    ("Sales", "salesoverview"),
    ("Finance", "finance"),
    ("Cost of quality", "costofquality"),
    ("Projects", "projects"),
    ("Portfolio", "portfolio"),
    ("Project risks and issues", "projectrisks"),
];

/// The sections asked for, in the order of the report: all of them for `all` or nothing,
/// else those named, by the name of their page, separated by commas.
fn chosen_sections(asked: &str) -> Result<Vec<(&'static str, &'static str)>, String> {
    let asked = asked
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    if asked.is_empty() || asked == ["all"] {
        return Ok(MANAGEMENT_SECTIONS.to_vec());
    }
    let known = MANAGEMENT_SECTIONS.map(|(_, id)| id);
    if let Some(unknown) = asked.iter().find(|id| !known.contains(id)) {
        return Err(format!(
            "there is no section {unknown}; the sections are: {}",
            known.join(", ")
        ));
    }
    Ok(MANAGEMENT_SECTIONS
        .into_iter()
        .filter(|(_, id)| asked.contains(id))
        .collect())
}

/// How many rows of a table the management report shows; the rest stays on the page itself.
const MANAGEMENT_ROWS: usize = 12;

/// A page as the reports draw it: what it says, its cards, charts, the record picked, its
/// tables and its findings. With `limit` only that many rows of a table are shown.
pub(super) fn draw_page(doc: &mut Document, built: &Page, limit: Option<usize>) {
    if !built.description.is_empty() {
        doc.paragraph(&built.description);
    }
    if !built.kpis.is_empty() {
        doc.pairs(&kpi_pairs(built));
    }
    for chart in &built.charts {
        crate::pdf_chart::draw(doc, chart);
    }
    if let Some(detail) = built.detail.as_ref().filter(|_| limit.is_none()) {
        doc.heading(&detail.title);
        let fields = detail
            .fields
            .iter()
            .map(|(name, cell)| pair(name, cell.plain()))
            .collect::<Vec<_>>();
        doc.pairs(&fields);
    }
    for table in &built.tables {
        doc.heading(&table.title);
        if table.rows.is_empty() {
            doc.note("Nothing recorded yet.");
            continue;
        }
        let shown = limit.map_or(table.rows.len(), |limit| limit.min(table.rows.len()));
        let rows = table
            .rows
            .iter()
            .take(shown)
            .map(|row| plain(&row.cells))
            .collect::<Vec<_>>();
        doc.table(&table.columns, &rows);
        if shown < table.rows.len() {
            doc.note(&format!(
                "{} more rows are on the page itself.",
                table.rows.len() - shown
            ));
        }
    }
    for hint in built.findings.iter().filter_map(Finding::hint) {
        doc.note(&hint);
    }
    let findings = built
        .findings
        .iter()
        .filter(|finding| !finding.items.is_empty())
        .collect::<Vec<_>>();
    if !findings.is_empty() {
        doc.heading("Findings");
        for finding in findings {
            doc.paragraph(&format!("- {}", finding.title));
            for item in &finding.items {
                doc.note(&format!("      {item}"));
            }
        }
    }
}

/// The cards of a page as pairs of a name and a value.
fn kpi_pairs(built: &Page) -> Vec<(String, String)> {
    built
        .kpis
        .iter()
        .map(|kpi| {
            let value = if kpi.foot.is_empty() {
                kpi.value.clone()
            } else {
                format!("{} ({})", kpi.value, kpi.foot)
            };
            pair(&kpi.label, value)
        })
        .collect()
}

/// How many cards a slide shows side by side.
const SLIDE_CARDS: usize = 5;

/// The slides: a title slide and one for each section.
fn compose_slides(last: u64, sections: &[(String, Result<Page, String>)]) -> Document {
    use crate::pdf::Ink;
    let dark = Ink(0.11, 0.14, 0.19);
    let muted = Ink(0.4, 0.4, 0.45);
    let mut doc = Document::landscape("Slides");
    let (left, width) = doc.body();
    let top = doc.canvas(300.0);
    doc.label(left, top + 90.0, "Open-EQMS", 40.0, true, dark);
    doc.label(
        left,
        top + 145.0,
        "How the business stands",
        22.0,
        false,
        dark,
    );
    doc.label(
        left,
        top + 185.0,
        &format!("State of the records: history position {last}. Every figure is counted from named records."),
        11.0,
        false,
        muted,
    );
    for (name, page) in sections {
        doc.page_break();
        let top = doc.canvas(46.0);
        doc.label(left, top, name, 26.0, true, dark);
        let Ok(page) = page else {
            doc.note("This section could not be made.");
            continue;
        };
        if !page.description.is_empty() {
            doc.note(&page.description);
        }
        let cards = page.kpis.iter().take(SLIDE_CARDS).collect::<Vec<_>>();
        if !cards.is_empty() {
            let gap = 10.0;
            let each = (width - gap * (cards.len() as f32 - 1.0)) / cards.len() as f32;
            let top = doc.canvas(78.0);
            for (index, card) in cards.iter().enumerate() {
                let x = left + index as f32 * (each + gap);
                let ink = crate::pdf_chart::ink(card.tone);
                doc.frame(x, top, each, 74.0, ink, 1.0);
                doc.label(x + 8.0, top + 8.0, &card.label, 9.0, false, muted);
                doc.label(x + 8.0, top + 26.0, &card.value, 26.0, true, ink);
                doc.label(x + 8.0, top + 58.0, &card.foot, 8.0, false, muted);
            }
        }
        if let Some(chart) = page.charts.first() {
            crate::pdf_chart::draw(&mut doc, chart);
        }
        for finding in page.findings.iter().take(3) {
            match finding.hint() {
                Some(hint) => doc.note(&hint),
                None => doc.paragraph(&format!("- {}", finding.title)),
            }
        }
    }
    doc
}

/// The management report as a document, and the page each section begins on. `numbers` are
/// the pages of the sections found by an earlier pass (none in the first), for the contents.
fn compose_management(
    last: u64,
    notes: Option<&str>,
    sections: &[(String, Result<Page, String>)],
    numbers: &[usize],
) -> (Document, Vec<usize>) {
    let mut doc = Document::new("Management report");
    doc.title("Management report");
    doc.paragraph(
        "How the business stands, counted from the records of Open-EQMS. Every figure comes \
         from named records and nothing here is estimated; the sections show the first rows of \
         their tables and the pages themselves hold the rest.",
    );
    doc.pairs(&[pair(
        "State of the records",
        format!("history position {last}"),
    )]);
    let mut glance = Vec::new();
    for (name, page) in sections {
        if let Ok(page) = page {
            for kpi in page.kpis.iter().take(2) {
                // The name is what the card says; the section is told after the value, because
                // a name that is too long for its column is cut.
                glance.push(pair(&kpi.label, format!("{}  ({name})", kpi.value)));
            }
        }
    }
    if !glance.is_empty() {
        doc.heading("At a glance");
        doc.pairs(&glance);
    }
    if let Some(notes) = notes.filter(|notes| !notes.trim().is_empty()) {
        doc.heading("Remarks");
        doc.paragraph(notes.trim());
    }
    doc.heading("Contents");
    // One line each, the way a contents is read: a name that is too long for a column of
    // pairs would be cut.
    for (index, (name, _)) in sections.iter().enumerate() {
        let page = numbers
            .get(index)
            .map_or(String::new(), |page| format!("  -  page {page}"));
        doc.paragraph(&format!("{}. {name}{page}", index + 1));
    }
    let mut found = Vec::new();
    for (index, (name, page)) in sections.iter().enumerate() {
        doc.page_break();
        found.push(doc.page_number());
        doc.title(&format!("{}. {name}", index + 1));
        match page {
            Ok(page) => draw_page(&mut doc, page, Some(MANAGEMENT_ROWS)),
            Err(error) => doc.note(&format!("This section could not be made: {error}")),
        }
    }
    (doc, found)
}

impl DemoApp {
    /// The day of the last decision of the claims team, for the latest minutes.
    pub fn latest_decision_date(&mut self) -> Option<String> {
        self.read_claims()
            .ok()?
            .iter()
            .flat_map(|view| view.decisions.iter())
            .filter_map(|decision| decision.text("date"))
            .max()
    }

    /// A report as a file: its name and its bytes. `kind` is `page` (the page `arg`, with the
    /// record `select` picked), `record` (the record `arg`: a claim or a part of one, a notice,
    /// a decision) or `minutes` (the decisions of the claims team on the day `arg`).
    /// The sections of the report for the management: what each is called, and its page.
    pub fn report_sections() -> &'static [(&'static str, &'static str)] {
        &MANAGEMENT_SECTIONS
    }

    /// A report as a file, traced: the footer of each page says what was asked for, the state
    /// of the records and a check of the pages, so that `verify-report` can find the report
    /// again from the records of that moment.
    pub fn report(
        &mut self,
        kind: &str,
        arg: &str,
        select: Option<&str>,
    ) -> Result<(String, Vec<u8>), String> {
        let position = self.history_last_position();
        // The list of dates depends on the day: the trace names it, so it can be made again.
        let today;
        let select = if kind == "page" && arg == "duedates" {
            today = select
                .filter(|text| crate::calendar::parts(text).is_some())
                .map_or_else(|| self.today(), str::to_owned);
            Some(today.as_str())
        } else {
            select
        };
        let mut source = report_source(kind, arg, select);
        if let Some(sent) = self.sent() {
            source.push_str(&format!(" :: --for={}", sent.to));
        }
        crate::pdf::traced(&source, position, || {
            self.report_untraced(kind, arg, select)
        })
    }

    /// The report a trace names, made from the records as they are now.
    pub fn report_of_source(&mut self, source: &str) -> Result<Vec<u8>, String> {
        if let Some((rest, to)) = source.rsplit_once(" :: --for=") {
            return self.sending_to(to, |app| app.report_of_source(rest));
        }
        let mut parts = source.splitn(3, " :: ");
        let (Some(first), Some(arg), Some(select)) = (parts.next(), parts.next(), parts.next())
        else {
            return Err(format!("{source} is not the source of a report"));
        };
        let Some(kind) = first.strip_prefix("report ") else {
            return Err(format!("{source} is not the source of a report"));
        };
        let unless_dash = |text: &str| if text == "-" { "" } else { text }.to_owned();
        let (arg, select) = (unless_dash(arg), unless_dash(select));
        let select = (!select.is_empty()).then_some(select);
        self.report(kind, &arg, select.as_deref())
            .map(|(_, bytes)| bytes)
    }

    fn report_untraced(
        &mut self,
        kind: &str,
        arg: &str,
        select: Option<&str>,
    ) -> Result<(String, Vec<u8>), String> {
        match kind {
            "page" => self.report_page(arg, select),
            "record" => self.report_record(arg),
            "minutes" => self.report_minutes(arg),
            "management" => self.report_management(arg, select),
            "slides" => self.report_slides(arg),
            "batch" => self.report_batch(arg),
            other => Err(format!(
                "{other} is not a kind of report; kinds: page, record, batch, minutes, management, slides"
            )),
        }
    }

    /// The same sections as slides: paper on its side, one slide for each section, with its
    /// cards in big figures, its first chart and what it found. For a talk or a screen; the
    /// management report is the one to read.
    fn report_slides(&mut self, asked: &str) -> Result<(String, Vec<u8>), String> {
        let sections = chosen_sections(asked)?
            .into_iter()
            .map(|(name, id)| (name.to_owned(), self.page(id, None)))
            .collect::<Vec<_>>();
        let last = self.history_last_position();
        Ok((
            "slides.pdf".to_owned(),
            compose_slides(last, &sections).finish(),
        ))
    }

    /// Any page as it is shown: its cards, its tables, the record picked and the findings.
    fn report_page(
        &mut self,
        page: &str,
        select: Option<&str>,
    ) -> Result<(String, Vec<u8>), String> {
        let mut built = self.page(page, select)?;
        self.with_whole_records(&mut built)?;
        // A table with many columns is read with the paper on its side, as an FMEA form is.
        let widest = built.tables.iter().map(|table| table.columns.len()).max();
        let mut doc = if widest.unwrap_or(0) >= WIDE_TABLE {
            Document::landscape(&built.title)
        } else {
            Document::new(&built.title)
        };
        doc.title(&built.title);
        draw_page(&mut doc, &built, None);
        Ok((file_name(&[page, select.unwrap_or_default()]), doc.finish()))
    }

    /// The report for the management: a cover with the figures at a glance, the contents, and
    /// a section for each of the pages that say how the business stands, each with its cards,
    /// charts and the first rows of its tables. Worked out from the records when asked for;
    /// it holds no date of the day, so the same records give the same report.
    fn report_management(
        &mut self,
        asked: &str,
        notes: Option<&str>,
    ) -> Result<(String, Vec<u8>), String> {
        let sections = chosen_sections(asked)?
            .into_iter()
            .map(|(name, id)| (name.to_owned(), self.page(id, None)))
            .collect::<Vec<_>>();
        let last = self.history_last_position();
        // The contents say on which page a section begins, which is known after one pass.
        let (_, numbers) = compose_management(last, notes, &sections, &[]);
        let (doc, _) = compose_management(last, notes, &sections, &numbers);
        Ok(("management-report.pdf".to_owned(), doc.finish()))
    }

    /// The report of the record named: what kind of record it is decides what is made.
    fn report_record(&mut self, id: &str) -> Result<(String, Vec<u8>), String> {
        if let Some(report) = self.report_pass_on_record(id)? {
            return Ok(report);
        }
        if let Some(report) = self.report_study(id)? {
            return Ok(report);
        }
        if self.fetch_quality(ASSIGNMENT_TYPE, id).is_ok() {
            return self.report_characteristic(id);
        }
        let claims = self.read_claims()?;
        for view in &claims {
            if view.notices.iter().any(|notice| notice.id == id) {
                return self.report_notice(view, id);
            }
            if let Some(decision) = view.decisions.iter().find(|decision| decision.id == id) {
                let date = decision.text("date").unwrap_or_default();
                return self.report_minutes(&date);
            }
        }
        let view = self.claim_of(id)?;
        self.report_claim(&view)
    }

    /// The report of a record that passes from one department to the next: an inspection, the
    /// checks of a sample, a calibration, a delivery note, the confirmation of an order, a
    /// management review. `None` when the record is none of these.
    fn report_pass_on_record(&mut self, id: &str) -> Result<Option<(String, Vec<u8>)>, String> {
        let get = |row: &Row, name: &str| row.text(name).unwrap_or_default();
        let count = |row: &Row, name: &str| {
            row.number(name)
                .map_or(String::new(), |value| format!("{value}"))
        };
        if let Ok(row) = self.fetch_quality(RECEIVING_TYPE, id) {
            let mut doc = Document::new(&format!("Receiving inspection {id}"));
            doc.title(&format!("Receiving inspection report {id}"));
            doc.pairs(&[
                pair("Material", get(&row, "title")),
                pair("Supplier", get(&row, "supplier")),
                pair("Delivery note", get(&row, "delivery_note")),
                pair("Date", get(&row, "date")),
                pair("Pieces delivered", count(&row, "delivered")),
                pair("Pieces checked", count(&row, "checked")),
                pair("Result", get(&row, "result").replace('_', " ")),
                pair("Findings", get(&row, "findings")),
            ]);
            doc.space(24.0);
            doc.signatures(&[dash(get(&row, "inspector")), "Quality".to_owned()]);
            return Ok(Some((file_name(&["receiving", id]), doc.finish())));
        }
        if let Ok(row) = self.fetch_quality(SAMPLE_CHECK_TYPE, id) {
            // Every check of the same product on the same day is one report.
            let same = rows(&self.query_quality(SAMPLE_CHECK_TYPE, None, None)?)
                .into_iter()
                .filter(|other| {
                    get(other, "subject") == get(&row, "subject")
                        && get(other, "date") == get(&row, "date")
                })
                .collect::<Vec<_>>();
            let measured = same.iter().any(|other| get(other, "kind") == "measurement");
            let visual = same.iter().any(|other| get(other, "kind") == "visual");
            let title = match (visual, measured) {
                (true, true) => "Visual inspection and measurement report",
                (false, true) => "Measurement report",
                _ => "Visual inspection record",
            };
            let mut doc = Document::new(&format!("{title} {}", get(&row, "subject")));
            doc.title(&format!("{title}: {}", get(&row, "subject")));
            doc.pairs(&[
                pair("Date", get(&row, "date")),
                pair("Product or order", get(&row, "subject")),
            ]);
            let lines = same
                .iter()
                .map(|other| {
                    vec![
                        get(other, "sample"),
                        get(other, "title"),
                        get(other, "kind"),
                        count(other, "nominal"),
                        count(other, "lower"),
                        count(other, "upper"),
                        count(other, "measured"),
                        get(other, "unit"),
                        get(other, "result"),
                    ]
                })
                .collect::<Vec<_>>();
            doc.table(
                &[
                    "Sample",
                    "Characteristic",
                    "Kind",
                    "Nominal",
                    "Lower",
                    "Upper",
                    "Measured",
                    "Unit",
                    "Result",
                ]
                .map(String::from),
                &lines,
            );
            let failed = same
                .iter()
                .filter(|other| get(other, "result") == "fail")
                .count();
            doc.paragraph(&if failed == 0 {
                format!(
                    "All {} checks are within their limits or judged good.",
                    same.len()
                )
            } else {
                format!("{failed} of {} checks failed.", same.len())
            });
            doc.space(24.0);
            doc.signatures(&[dash(get(&row, "inspector")), "Quality".to_owned()]);
            return Ok(Some((
                file_name(&["checks", &get(&row, "subject"), &get(&row, "date")]),
                doc.finish(),
            )));
        }
        if let Ok(row) = self.fetch_quality(CALIBRATION_TYPE, id) {
            let equipment = get(&row, "title");
            let mut history = rows(&self.query_quality(CALIBRATION_TYPE, None, None)?)
                .into_iter()
                .filter(|other| get(other, "title") == equipment)
                .collect::<Vec<_>>();
            history.sort_by_key(|other| (get(other, "date"), other.id.clone()));
            let mut doc = Document::new(&format!("Calibration report {equipment}"));
            doc.title(&format!("Calibration report: {equipment}"));
            doc.pairs(&[
                pair("Calibrated on", get(&row, "date")),
                pair("Next due", get(&row, "next_due")),
                pair("Result", get(&row, "result")),
                pair("Standard used", get(&row, "standard")),
                pair("Performed by", get(&row, "performed_by")),
                pair("Certificate", get(&row, "certificate")),
            ]);
            doc.heading("History of this equipment");
            let lines = history
                .iter()
                .map(|other| {
                    vec![
                        get(other, "date"),
                        get(other, "result"),
                        get(other, "next_due"),
                        dash(get(other, "performed_by")),
                    ]
                })
                .collect::<Vec<_>>();
            doc.table(
                &["Calibrated", "Result", "Next due", "By"].map(String::from),
                &lines,
            );
            doc.space(24.0);
            doc.signatures(&[dash(get(&row, "performed_by")), "Quality".to_owned()]);
            return Ok(Some((file_name(&["calibration", id]), doc.finish())));
        }
        if let Ok(row) = self.fetch_quality(DELIVERY_TYPE, id) {
            let order = self
                .fetch_quality(SALES_ORDER_TYPE, &get(&row, "sales_order"))
                .ok();
            let customer = order.as_ref().and_then(|order| {
                self.fetch_quality(CUSTOMER_TYPE, &get(order, "customer"))
                    .ok()
            });
            let number = get(&row, "title");
            let mut doc = Document::new(&format!("Delivery note {number}"));
            doc.title("Delivery note");
            doc.pairs(&[
                pair("Delivery note", number.clone()),
                pair("Date", get(&row, "date")),
                pair(
                    "Customer",
                    customer
                        .as_ref()
                        .map(|c| format!("{} {}", get(c, "code"), get(c, "title")))
                        .unwrap_or_default(),
                ),
                pair(
                    "Order of the customer",
                    order.as_ref().map(|o| get(o, "title")).unwrap_or_default(),
                ),
                pair(
                    "Product",
                    order
                        .as_ref()
                        .map(|o| {
                            format!("{} {}", get(o, "product_code"), get(o, "product"))
                                .trim()
                                .to_owned()
                        })
                        .unwrap_or_default(),
                ),
                pair("Pieces", count(&row, "quantity")),
                pair("Carrier", get(&row, "carrier")),
            ]);
            doc.space(30.0);
            doc.signatures(&["Issued by".to_owned(), "Received by".to_owned()]);
            return Ok(Some((file_name(&["delivery", &number]), doc.finish())));
        }
        if let Ok(row) = self.fetch_quality(SALES_ORDER_TYPE, id) {
            let customer = self
                .fetch_quality(CUSTOMER_TYPE, &get(&row, "customer"))
                .ok();
            let number = get(&row, "title");
            let mut doc = Document::new(&format!("Order confirmation {number}"));
            doc.title("Order confirmation");
            doc.pairs(&[
                pair("Order", number.clone()),
                pair(
                    "Customer",
                    customer
                        .as_ref()
                        .map(|c| format!("{} {}", get(c, "code"), get(c, "title")))
                        .unwrap_or_default(),
                ),
                pair("Ordered on", get(&row, "date")),
                pair(
                    "Product",
                    format!("{} {}", get(&row, "product_code"), get(&row, "product"))
                        .trim()
                        .to_owned(),
                ),
                pair("Pieces", count(&row, "quantity")),
                pair("Delivery", get(&row, "delivery")),
                pair("Status", get(&row, "status").replace('_', " ")),
            ]);
            doc.space(30.0);
            doc.signatures(&["Sales".to_owned()]);
            return Ok(Some((file_name(&["order", &number]), doc.finish())));
        }
        if let Ok(row) = self.fetch_quality(REVIEW_TYPE, id) {
            let mut doc = Document::new(&format!("Management review {}", get(&row, "date")));
            doc.title(&format!("Management review: {}", get(&row, "title")));
            doc.pairs(&[
                pair("Held on", get(&row, "date")),
                pair("Attendees", get(&row, "attendees")),
                pair("Next review", get(&row, "next")),
            ]);
            for (heading, name) in [
                ("Inputs", "inputs"),
                ("Decisions", "decisions"),
                ("Actions", "actions"),
            ] {
                doc.heading(heading);
                doc.paragraph(&dash(get(&row, name)));
            }
            doc.space(24.0);
            doc.signatures(&["Management".to_owned()]);
            return Ok(Some((
                file_name(&["review", &get(&row, "date")]),
                doc.finish(),
            )));
        }
        if let Ok(row) = self.fetch_quality("quality.tool_validation", id) {
            let words = |name: &str| get(&row, name).replace('_', " ");
            let mut doc = Document::new(&format!("Tool validation {}", get(&row, "name")));
            doc.title(&format!("Tool validation: {}", get(&row, "name")));
            doc.pairs(&[
                pair("Date", get(&row, "date")),
                pair("Why", words("reason")),
                pair("Product made with it", get(&row, "product")),
                pair("Parts checked", get(&row, "checked")),
                pair("Result", words("result")),
                pair("Findings and conditions", get(&row, "findings")),
                pair("Next validation", get(&row, "next")),
            ]);
            doc.space(24.0);
            doc.signatures(&[dash(get(&row, "approved_by")), "Quality".to_owned()]);
            return Ok(Some((file_name(&["tool-validation", id]), doc.finish())));
        }
        if let Ok(row) = self.fetch_quality("quality.after_action_review", id) {
            let mut doc = Document::new(&format!("After action review {}", get(&row, "date")));
            doc.title(&format!("After action review: {}", get(&row, "title")));
            doc.pairs(&[
                pair("Date", get(&row, "date")),
                pair("Followed up by", get(&row, "owner")),
            ]);
            for (heading, name) in [
                ("What was expected", "expected"),
                ("What actually happened", "happened"),
                ("Why the difference", "why"),
                ("Keep doing", "keep"),
                ("Do differently", "change"),
            ] {
                doc.heading(heading);
                doc.paragraph(&dash(get(&row, name)));
            }
            return Ok(Some((
                file_name(&["after-action", &get(&row, "date")]),
                doc.finish(),
            )));
        }
        Ok(None)
    }

    /// Everything about a claim, on paper.
    fn report_claim(&self, view: &ClaimView) -> Result<(String, Vec<u8>), String> {
        let claim = &view.claim;
        let id = claim.id.as_str();
        let text = |name: &str| claim.text(name).unwrap_or_default();
        let mut doc = Document::new(&format!("Claim report {id}"));
        doc.title(&format!("Claim report {id}: {}", text("title")));
        let number = |name: &str| {
            claim
                .number(name)
                .map_or(String::new(), |value| format!("{value:.0}"))
        };
        let (done, all) = view.progress();
        let mut facts = vec![
            pair("Customer", text("customer")),
            pair("Received", text("received")),
            pair("Customer's reference", text("reference")),
            pair("Product", text("product")),
            pair("Quantity claimed", number("quantity")),
            pair("Claim value", number("value")),
            pair("Pattern of the defect", pattern_name(&view.pattern())),
            pair("Line", text("line")),
            pair("What was reported", text("description")),
            pair("State", format!("{} ({done} of {all} steps)", view.state())),
        ];
        if let Some(order) = view.order_of(self) {
            facts.push(pair(
                "Production order",
                format!(
                    "{}{} ({}), made {}",
                    order
                        .text("work_order")
                        .map_or(String::new(), |number| format!("WO {number} ")),
                    order.text("title").unwrap_or_default(),
                    order.text("product").unwrap_or_default(),
                    order
                        .number("done")
                        .map_or("-".to_owned(), |made| format!("{made:.0}"))
                ),
            ));
        }
        doc.pairs(&facts);

        doc.heading("Steps");
        let statuses = view.statuses();
        let step_rows = STEPS
            .iter()
            .zip(&statuses)
            .map(|(step, status)| {
                let row = view.step_row(step.id);
                let get = |name: &str| row.and_then(|row| row.text(name)).unwrap_or_default();
                vec![
                    format!("{} {}", step.id, step.short),
                    status.replace('_', " "),
                    dash(get("responsible")),
                    dash(get("due")),
                    dash(get("evidence")),
                    dash(get("note")),
                ]
            })
            .collect::<Vec<_>>();
        doc.table(
            &["Step", "Status", "Responsible", "Due", "Evidence", "Note"].map(String::from),
            &step_rows,
        );

        if !view.causes.is_empty() {
            doc.heading("Causes and actions");
            let rows = view
                .causes
                .iter()
                .map(|cause| {
                    let get = |name: &str| cause.text(name).unwrap_or_default();
                    vec![
                        get("failure"),
                        get("cause"),
                        get("category"),
                        cause
                            .number("severity")
                            .map_or(String::new(), |severity| format!("{severity:.0}")),
                        get("action"),
                        dash(get("responsible")),
                        dash(get("due")),
                    ]
                })
                .collect::<Vec<_>>();
            doc.table(
                &[
                    "Failure",
                    "Cause",
                    "5M+E",
                    "Severity",
                    "Action",
                    "Responsible",
                    "Due",
                ]
                .map(String::from),
                &rows,
            );
        }
        if !view.members.is_empty() {
            doc.heading("Team");
            let rows = view
                .members
                .iter()
                .map(|member| {
                    let get = |name: &str| member.text(name).unwrap_or_default();
                    vec![
                        get("name"),
                        get("role"),
                        dash(get("department")),
                        dash(get("contact")),
                    ]
                })
                .collect::<Vec<_>>();
            doc.table(
                &["Name", "Role", "Department", "Contact"].map(String::from),
                &rows,
            );
        }
        if !view.notices.is_empty() {
            doc.heading("Notices of poor quality");
            for notice in &view.notices {
                doc.paragraph(&notice_text(notice, claim));
            }
        }
        if !view.decisions.is_empty() {
            doc.heading("Decisions of the claims team");
            let order = view.order_of(self);
            for decision in &view.decisions {
                doc.paragraph(&format!(
                    "{}: {}",
                    decision.text("date").unwrap_or_default(),
                    decision_text(decision, claim, order.as_ref())
                ));
            }
        }
        if let Some(lessons) = claim.text("lessons").filter(|text| !text.is_empty()) {
            doc.heading("Lessons learned");
            doc.paragraph(&lessons);
        }
        Ok((file_name(&["claim", id]), doc.finish()))
    }

    /// The notice of poor quality, to be read by the line and signed by those it is told to.
    fn report_notice(&self, view: &ClaimView, id: &str) -> Result<(String, Vec<u8>), String> {
        let claim = &view.claim;
        let notice = view
            .notices
            .iter()
            .find(|notice| notice.id == id)
            .ok_or_else(|| format!("{id} is not a notice"))?;
        let get = |name: &str| notice.text(name).unwrap_or_default();
        let number = get("number");
        let mut doc = Document::new(&format!("Notice of poor quality {number}"));
        doc.title("Notice of POOR QUALITY");
        let order = view.order_of(self);
        let quantity = |value: Option<f64>| value.map_or(String::new(), |v| format!("{v:.0}"));
        doc.pairs(&[
            pair("Notice number", number.clone()),
            pair("About", get("kind")),
            pair("Date", get("date")),
            pair(
                "Claim",
                format!("{} {}", claim.id, claim.text("title").unwrap_or_default()),
            ),
            pair("Customer", claim.text("customer").unwrap_or_default()),
            pair(
                "Product",
                order
                    .as_ref()
                    .and_then(|order| order.text("product"))
                    .or_else(|| claim.text("product"))
                    .unwrap_or_default(),
            ),
            pair(
                "Production order",
                order
                    .as_ref()
                    .and_then(|order| order.text("title"))
                    .unwrap_or_default(),
            ),
            pair(
                "Work order",
                order
                    .as_ref()
                    .and_then(|order| order.text("work_order"))
                    .or_else(|| claim.text("work_order"))
                    .unwrap_or_default(),
            ),
            pair(
                "Mix",
                order
                    .as_ref()
                    .and_then(|order| order.text("mix"))
                    .unwrap_or_default(),
            ),
            pair(
                "Line",
                claim
                    .text("line")
                    .filter(|line| !line.is_empty())
                    .or_else(|| order.as_ref().and_then(|order| order.text("line")))
                    .unwrap_or_default(),
            ),
            pair("Quantity made", quantity(notice.number("produced"))),
            pair("Quantity claimed", quantity(notice.number("claimed"))),
        ]);
        doc.heading("Content");
        doc.paragraph(&get("content"));
        doc.heading("Informed");
        let informed = get("informed");
        let names = informed
            .split([',', ';'])
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if names.is_empty() {
            doc.note("Nobody named yet.");
        } else {
            doc.paragraph(&names.join(", "));
        }
        let mut signing = names;
        if signing.is_empty() {
            signing = vec!["Name and signature".to_owned(); 3];
        }
        for chunk in signing.chunks(3) {
            doc.signatures(chunk);
        }
        doc.space(24.0);
        doc.paragraph(&format!("Prepared by: {}", dash(get("prepared_by"))));
        Ok((file_name(&["notice", &number]), doc.finish()))
    }

    /// The minutes of the claims team for a day: every decision of the day.
    fn report_minutes(&mut self, date: &str) -> Result<(String, Vec<u8>), String> {
        let claims = self.read_claims()?;
        let mut decisions = Vec::new();
        for view in &claims {
            for decision in &view.decisions {
                if decision.text("date").as_deref() == Some(date) {
                    decisions.push((view, decision));
                }
            }
        }
        if decisions.is_empty() {
            return Err(format!(
                "no decision of the claims team is recorded on {date}"
            ));
        }
        let mut doc = Document::new(&format!("Decisions of the claims team {date}"));
        doc.title("Decisions of the claims team meeting");
        doc.paragraph(&format!(
            "The claims team accepted the following conclusions at its meeting on {date}."
        ));
        for (index, (view, decision)) in decisions.iter().enumerate() {
            let order = view.order_of(self);
            doc.heading(&format!("Conclusion {}", index + 1));
            doc.paragraph(&decision_text(decision, &view.claim, order.as_ref()));
        }
        doc.space(10.0);
        doc.paragraph(&format!("Date: {date}"));
        doc.signatures(&["Recorded by".to_owned()]);
        Ok((file_name(&["minutes", date]), doc.finish()))
    }
}
