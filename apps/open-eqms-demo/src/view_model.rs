//! View Models for the demo GUI (Baseline Section 12: the Runtime is GUI-agnostic, renderers
//! draw View Models).
//!
//! The primary View Model is the object workspace (PRS-000 Section 26: object -> context ->
//! layer -> isolate -> inspect): one object in the centre, its digital-thread context, the
//! semantic layers it has, and the active layer isolated to what is connected to it. Its
//! building blocks (KPI cards, tables, detail panel, findings, status pills) are shared with
//! the page View Models (`navigation`, `page`). Their menu is grouped as in the owner's
//! Open-EQMS M1 design (`open_eqms.html`); the pages themselves were first modelled on the
//! Open FMEA HTML example.
//!
//! Nothing here draws anything. `render_text` is the renderer the command line uses; a native
//! desktop renderer (ADR-0007, proposed) would draw the same structures.

use std::fmt::Write;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tone {
    Red,
    Orange,
    Green,
    Blue,
}

impl Tone {
    /// The HTML version's pill rule: critical, extreme, high, overdue are red; progress,
    /// medium, review, planned, under analysis are orange; active, closed, completed,
    /// effective, low are green; everything else is blue.
    pub fn for_text(text: &str) -> Self {
        let text = text.to_lowercase();
        let any = |words: &[&str]| words.iter().any(|word| text.contains(word));
        if any(&["critical", "extreme", "high", "overdue"]) {
            Tone::Red
        } else if any(&["progress", "medium", "review", "planned", "under analysis"]) {
            Tone::Orange
        } else if any(&["active", "closed", "completed", "effective", "low"]) {
            Tone::Green
        } else {
            Tone::Blue
        }
    }

    /// Action Priority letters, which the word rule cannot see.
    pub fn for_priority(priority: &str) -> Self {
        match priority {
            "H" => Tone::Red,
            "M" => Tone::Orange,
            "L" => Tone::Green,
            _ => Tone::Blue,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(String),
    /// A record identity the user can open (the HTML version's id links).
    Link(String),
    Pill(String, Tone),
}

impl Cell {
    pub fn text(value: impl Into<String>) -> Self {
        Cell::Text(value.into())
    }

    pub fn pill(value: impl Into<String>) -> Self {
        let value = value.into();
        let tone = Tone::for_text(&value);
        Cell::Pill(value, tone)
    }

    fn plain(&self) -> String {
        match self {
            Cell::Text(text) | Cell::Link(text) => text.clone(),
            Cell::Pill(text, _) => format!("[{text}]"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Kpi {
    pub label: String,
    pub value: String,
    pub foot: String,
    pub tone: Tone,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableRow {
    pub id: String,
    pub cells: Vec<Cell>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub title: String,
    pub columns: Vec<String>,
    pub rows: Vec<TableRow>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DetailPanel {
    pub title: String,
    pub fields: Vec<(String, Cell)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub title: String,
    pub items: Vec<String>,
}

/// A command the page offers, shown as a button in a graphical renderer.
#[derive(Clone, Debug, PartialEq)]
pub struct PageAction {
    pub label: String,
    pub command: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub id: String,
    pub title: String,
    pub description: String,
    pub actions: Vec<PageAction>,
    pub kpis: Vec<Kpi>,
    pub tables: Vec<Table>,
    pub detail: Option<DetailPanel>,
    pub findings: Vec<Finding>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NavItem {
    pub id: &'static str,
    pub title: &'static str,
    /// The M1 menu entry the page belongs to (Quality, Engineering, Risks, ...).
    pub area: &'static str,
    /// Whether the demo can show this page yet.
    pub available: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NavSection {
    pub title: &'static str,
    pub items: Vec<NavItem>,
}

impl NavSection {
    /// The menu entries of the group, each with its pages, in menu order.
    pub fn areas(&self) -> Vec<(&'static str, Vec<&NavItem>)> {
        let mut areas = Vec::<(&'static str, Vec<&NavItem>)>::new();
        for item in &self.items {
            match areas.iter_mut().find(|(area, _)| *area == item.area) {
                Some((_, pages)) => pages.push(item),
                None => areas.push((item.area, vec![item])),
            }
        }
        areas
    }
}

/// Page identities the demo can build.
pub const AVAILABLE_PAGES: [&str; 19] = [
    "home",
    "systemchars",
    "processflow",
    "processctrl",
    "pfmea",
    "failuremodes",
    "effects",
    "causes",
    "prevention",
    "detection",
    "actions",
    "riskmatrix",
    "risktrajectory",
    "changeimpact",
    "evidence",
    "validation",
    "ishikawa",
    "why",
    "eightd",
];

type NavArea = (&'static str, &'static [(&'static str, &'static str)]);

/// The menu of the owner's Open-EQMS M1 design (`open_eqms.html`): groups, the menu entries
/// (areas) in each group, and the pages under each area. An area with no page yet is listed
/// as one entry of its own, not available.
const M1_NAVIGATION: [(&str, &[NavArea]); 5] = [
    ("OVERVIEW", &[("Workspace", &[("home", "Command center")])]),
    (
        "OPERATIONS",
        &[
            ("Operations", &[("operations", "Operations")]),
            ("Production", &[("production", "Production")]),
            ("Maintenance", &[("maintenance", "Maintenance")]),
        ],
    ),
    (
        "QUALITY & ENGINEERING",
        &[
            (
                "Quality",
                &[
                    ("processctrl", "Control Plan"),
                    ("pfmea", "PFMEA"),
                    ("failuremodes", "Failure Modes"),
                    ("effects", "Effects"),
                    ("causes", "Causes"),
                    ("prevention", "Prevention Controls"),
                    ("detection", "Detection Controls"),
                    ("actions", "Actions"),
                    ("eightd", "8D Problem Solving"),
                    ("why", "5 Why"),
                    ("ishikawa", "Ishikawa / 6M"),
                    ("evidence", "Evidence & Tests"),
                    ("validation", "Validation Trajectory"),
                ],
            ),
            (
                "Engineering",
                &[
                    ("systemchars", "System Characteristics"),
                    ("processflow", "Process Flow"),
                    ("dfmea", "DFMEA"),
                ],
            ),
            (
                "Risks",
                &[
                    ("riskmatrix", "Risk Matrix"),
                    ("risktrajectory", "Risk Trajectory & Propagation"),
                    ("changeimpact", "Change Impact"),
                ],
            ),
            ("Documents", &[("documents", "Documents")]),
        ],
    ),
    (
        "VALUE CHAIN",
        &[
            ("Projects & tasks", &[("projects", "Projects & tasks")]),
            ("Suppliers", &[("suppliers", "Suppliers")]),
            ("Customers", &[("customers", "Customers")]),
        ],
    ),
    (
        "SYSTEM",
        &[
            ("Analytics", &[("analytics", "Analytics")]),
            ("Administration", &[("administration", "Administration")]),
        ],
    ),
];

/// The navigation, grouped as in the owner's Open-EQMS M1 design.
pub fn navigation() -> Vec<NavSection> {
    M1_NAVIGATION
        .iter()
        .map(|(title, areas)| NavSection {
            title,
            items: areas
                .iter()
                .flat_map(|(area, pages)| {
                    pages.iter().map(|(id, title)| NavItem {
                        id,
                        title,
                        area,
                        available: AVAILABLE_PAGES.contains(id),
                    })
                })
                .collect(),
        })
        .collect()
}

pub fn render_navigation(sections: &[NavSection]) -> String {
    let mut output = String::from("Navigation (pages marked * can be shown with `page <id>`)\n");
    for section in sections {
        let _ = writeln!(output, "  {}", section.title);
        let mut area = "";
        let headed = section.items.iter().any(|item| {
            section
                .items
                .iter()
                .filter(|other| other.area == item.area)
                .count()
                > 1
        });
        for item in &section.items {
            // Area headings in a group where some area holds more than one page; then every
            // area of that group gets one, so no entry reads as part of the area above it.
            if item.area != area {
                area = item.area;
                if headed {
                    let _ = writeln!(output, "   {area}:");
                }
            }
            let _ = writeln!(
                output,
                "    {} {:<16} {}",
                if item.available { "*" } else { " " },
                item.id,
                item.title
            );
        }
    }
    output
}

/// Draws a page as text: header, actions, KPI cards, tables with aligned columns, the
/// detail panel and the findings.
pub fn render_text(page: &Page) -> String {
    let mut output = format!("{}\n  {}\n", page.title, page.description);
    if !page.actions.is_empty() {
        let _ = writeln!(
            output,
            "  Actions: {}",
            page.actions
                .iter()
                .map(|action| format!("{} ({})", action.label, action.command))
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }
    if !page.kpis.is_empty() {
        let _ = writeln!(
            output,
            "  {}",
            page.kpis
                .iter()
                .map(|kpi| format!("{}: {} ({})", kpi.label, kpi.value, kpi.foot))
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }
    for table in &page.tables {
        render_table(&mut output, table);
    }
    if let Some(detail) = &page.detail {
        let _ = writeln!(output, "  {}", detail.title);
        for (label, value) in &detail.fields {
            let _ = writeln!(
                output,
                "{}",
                format!("    {label}: {}", value.plain()).trim_end()
            );
        }
    }
    for finding in &page.findings {
        let _ = writeln!(
            output,
            "  FINDING: {} {}:",
            finding.items.len(),
            finding.title
        );
        for item in &finding.items {
            let _ = writeln!(output, "    {item}");
        }
    }
    output
}

/// How a form field becomes part of the command line.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldArg {
    /// A positional argument, in the order of the form's arguments.
    Positional,
    /// A `--name=value` option.
    Option(&'static str),
}

/// What a form field accepts.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldKind {
    Text,
    /// One of these (value, label) pairs.
    Choice(Vec<(String, String)>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct FormField {
    pub label: String,
    pub arg: FieldArg,
    pub kind: FieldKind,
    pub default: String,
    pub required: bool,
}

/// One part of a form's command line: a value already known (such as the centre object) or
/// a field the user fills in.
#[derive(Clone, Debug, PartialEq)]
pub enum FormArg {
    Fixed(String),
    Field(FormField),
}

/// Something that can be created or changed, as a form. Filling it in gives an ordinary
/// demo command, so it is journaled and audited exactly as when typed in the shell.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionForm {
    pub label: String,
    pub verb: String,
    pub args: Vec<FormArg>,
}

impl ActionForm {
    pub fn fields(&self) -> Vec<&FormField> {
        self.args
            .iter()
            .filter_map(|arg| match arg {
                FormArg::Field(field) => Some(field),
                FormArg::Fixed(_) => None,
            })
            .collect()
    }

    /// The command line for these field values (one per field, in order).
    pub fn command_line(&self, values: &[String]) -> Result<String, String> {
        let fields = self.fields();
        if values.len() != fields.len() {
            return Err(format!("{} needs {} values", self.label, fields.len()));
        }
        let mut positional = vec![self.verb.clone()];
        let mut options = Vec::new();
        let mut values = values.iter();
        for arg in &self.args {
            let field = match arg {
                FormArg::Fixed(value) => {
                    positional.push(quote_arg(value)?);
                    continue;
                }
                FormArg::Field(field) => field,
            };
            let value = values.next().map(|value| value.trim()).unwrap_or_default();
            if value.is_empty() {
                if field.required {
                    return Err(format!("{} is required", field.label));
                }
                continue;
            }
            if let FieldKind::Choice(choices) = &field.kind {
                if !choices.iter().any(|(choice, _)| choice == value) {
                    return Err(format!("{} must be one of the offered values", field.label));
                }
            }
            match field.arg {
                FieldArg::Positional => positional.push(quote_arg(value)?),
                FieldArg::Option(name) => options.push(format!("--{name}={}", quote_arg(value)?)),
            }
        }
        positional.extend(options);
        Ok(positional.join(" "))
    }

    /// The command with `<label>` where a value is still needed, for text renderers.
    pub fn template(&self) -> String {
        let mut positional = vec![self.verb.clone()];
        let mut options = Vec::new();
        for arg in &self.args {
            match arg {
                FormArg::Fixed(value) => positional.push(value.clone()),
                FormArg::Field(field) => {
                    let shown = if field.default.is_empty() {
                        format!(
                            "<{}>",
                            field
                                .label
                                .split(" (")
                                .next()
                                .unwrap_or_default()
                                .to_lowercase()
                                .replace(' ', "-")
                        )
                    } else {
                        field.default.clone()
                    };
                    match field.arg {
                        FieldArg::Positional => positional.push(shown),
                        FieldArg::Option(name) if field.required || !field.default.is_empty() => {
                            options.push(format!("--{name}={shown}"))
                        }
                        FieldArg::Option(_) => {}
                    }
                }
            }
        }
        positional.extend(options);
        positional.join(" ")
    }
}

/// Quotes one argument for the demo command line, which groups words with double quotes
/// and has no escape character.
fn quote_arg(value: &str) -> Result<String, String> {
    if value.contains('"') {
        return Err("values cannot contain double quotes".to_owned());
    }
    Ok(if value.is_empty() || value.contains(char::is_whitespace) {
        format!("\"{value}\"")
    } else {
        value.to_owned()
    })
}

/// A related object in an object card.
#[derive(Clone, Debug, PartialEq)]
pub struct RelationLine {
    /// `up` (this object references it) or `down` (it references this object).
    pub direction: String,
    pub relation: String,
    pub id: String,
    pub object_type: String,
    pub title: String,
}

/// One recorded state of an object.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineEvent {
    pub position: u64,
    pub layer: String,
    pub object_id: String,
    pub object_type: String,
    pub version: u64,
    pub command: String,
}

/// The context panel for one object: properties, relations, permitted actions, history.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectCard {
    pub id: String,
    pub object_type: String,
    pub title: String,
    pub status: Option<Cell>,
    pub properties: Vec<(String, Cell)>,
    pub relations: Vec<RelationLine>,
    pub actions: Vec<ActionForm>,
    /// Newest first.
    pub history: Vec<TimelineEvent>,
}

/// One semantic layer of an object workspace (PRS-000 Section 26).
#[derive(Clone, Debug, PartialEq)]
pub struct LayerTab {
    pub id: &'static str,
    pub title: &'static str,
    /// Objects (or, for History, entries) in this layer that are connected to the centre.
    pub count: usize,
    /// False when the demo has no content for this layer yet.
    pub available: bool,
}

/// One step of the digital thread from the top of the structure down to the centre object.
#[derive(Clone, Debug, PartialEq)]
pub struct ThreadStep {
    pub id: String,
    pub title: String,
}

/// An object workspace: one object in the centre (object), its direct links and the path
/// to it (context), the layers it has (layer), the active layer reduced to what is
/// connected to the centre (isolate), and one selected object's fields (inspect).
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectWorkspace {
    pub object_id: String,
    pub object_type: String,
    pub title: String,
    /// The point in time shown, when it is not the current state.
    pub as_of: Option<String>,
    pub thread: Vec<ThreadStep>,
    pub context: Table,
    pub layers: Vec<LayerTab>,
    pub active_layer: &'static str,
    /// The active layer's content, drawn like a page.
    pub layer: Page,
    /// What can be created or changed from the centre object, as forms.
    pub actions: Vec<ActionForm>,
    /// Every recorded state of the centre and of what is connected below it, oldest first.
    pub timeline: Vec<TimelineEvent>,
}

/// Draws an object workspace as text: the centre, the thread, the layer tabs, the context
/// and the active layer.
pub fn render_workspace_text(workspace: &ObjectWorkspace) -> String {
    let mut output = format!(
        "Workspace: {} ({} {})\n",
        workspace.title, workspace.object_type, workspace.object_id
    );
    if let Some(at) = &workspace.as_of {
        let _ = writeln!(output, "  State as of {at}");
    }
    let _ = writeln!(
        output,
        "  Thread: {}",
        workspace
            .thread
            .iter()
            .map(|step| format!("{} {}", step.id, step.title))
            .collect::<Vec<_>>()
            .join(" > ")
    );
    let tab = |layer: &LayerTab| {
        let text = format!("{} ({})", layer.title, layer.count);
        if layer.id == workspace.active_layer {
            format!("*{text}*")
        } else {
            text
        }
    };
    let _ = writeln!(
        output,
        "  Layers: {}",
        workspace
            .layers
            .iter()
            .filter(|layer| layer.available)
            .map(tab)
            .collect::<Vec<_>>()
            .join(" | ")
    );
    let missing = workspace
        .layers
        .iter()
        .filter(|layer| !layer.available)
        .map(|layer| layer.title)
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        let _ = writeln!(
            output,
            "  No content in the demo yet: {}",
            missing.join(", ")
        );
    }
    if !workspace.actions.is_empty() {
        let _ = writeln!(output, "  Can do here:");
        for action in &workspace.actions {
            let _ = writeln!(output, "    {}: {}", action.label, action.template());
        }
    }
    render_table(&mut output, &workspace.context);
    output.push_str(&render_text(&workspace.layer));
    output
}

fn render_table(output: &mut String, table: &Table) {
    let _ = writeln!(output, "  {}", table.title);
    if table.rows.is_empty() {
        output.push_str("    (none)\n");
        return;
    }
    let texts = table
        .rows
        .iter()
        .map(|row| row.cells.iter().map(Cell::plain).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let widths = table
        .columns
        .iter()
        .enumerate()
        .map(|(index, title)| {
            texts
                .iter()
                .filter_map(|cells| cells.get(index))
                .map(|text| text.chars().count())
                .chain([title.chars().count()])
                .max()
                .unwrap_or(0)
        })
        .collect::<Vec<_>>();
    let line = |cells: &[String]| {
        let joined = cells
            .iter()
            .zip(&widths)
            .map(|(cell, width)| format!("{cell:<width$}"))
            .collect::<Vec<_>>()
            .join("  ");
        format!("    {}\n", joined.trim_end())
    };
    output.push_str(&line(&table.columns));
    for cells in &texts {
        output.push_str(&line(cells));
    }
}

/// Where a link in an HTML page leads: an object to centre on, with an optional layer and
/// selection. The renderer that serves the pages decides what URL that becomes.
pub type HtmlHref<'a> = &'a dyn Fn(&str, Option<&str>, Option<&str>) -> String;

fn html_escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn tone_css(tone: Tone) -> &'static str {
    match tone {
        Tone::Red => "#be2d2d",
        Tone::Orange => "#d27814",
        Tone::Green => "#238c46",
        Tone::Blue => "#2d5faf",
    }
}

const HTML_STYLE: &str = "body{font-family:system-ui,sans-serif;margin:0;color:#1d2430;background:#f6f7f9}\
header{background:#1d2430;color:#fff;padding:10px 18px}header a{color:#cfe0ff}\
main{padding:14px 18px}h1{font-size:20px;margin:6px 0}h2{font-size:15px;margin:16px 0 6px}\
.muted{color:#667}.thread a{margin-right:4px}\
.tabs a,.tabs span{display:inline-block;padding:4px 10px;margin:2px;border:1px solid #c7cdd6;border-radius:4px;text-decoration:none;color:#1d2430;background:#fff}\
.tabs .on{background:#2d5faf;color:#fff;border-color:#2d5faf}.tabs .off{color:#99a}\
table{border-collapse:collapse;background:#fff;margin-bottom:8px}\
td,th{border:1px solid #dde2e8;padding:3px 8px;text-align:left;font-size:13px}\
th{background:#eef1f5}.pill{color:#fff;border-radius:9px;padding:1px 8px;font-size:12px}\
.kpi{display:inline-block;background:#fff;border:1px solid #dde2e8;border-radius:6px;padding:6px 12px;margin:0 6px 6px 0}\
.kpi b{font-size:20px;display:block}.cols{display:flex;gap:24px;flex-wrap:wrap}.finding{color:#be2d2d}";

fn html_link(url: &str, text: &str) -> String {
    format!("<a href=\"{}\">{}</a>", html_escape(url), html_escape(text))
}

fn html_cell(cell: &Cell, href: HtmlHref) -> String {
    match cell {
        Cell::Text(text) => html_escape(text),
        Cell::Link(id) => html_link(&href(id, None, None), id),
        Cell::Pill(text, tone) => format!(
            "<span class=\"pill\" style=\"background:{}\">{}</span>",
            tone_css(*tone),
            html_escape(text)
        ),
    }
}

/// A table; `row_href` turns a row's record id into the link its first cell follows.
fn html_table(table: &Table, href: HtmlHref, row_href: &dyn Fn(&str) -> String) -> String {
    let mut output = format!("<h2>{}</h2>", html_escape(&table.title));
    if table.rows.is_empty() {
        output.push_str("<p class=\"muted\">(none)</p>");
        return output;
    }
    output.push_str("<table><tr>");
    for column in &table.columns {
        let _ = write!(output, "<th>{}</th>", html_escape(column));
    }
    output.push_str("</tr>");
    for row in &table.rows {
        output.push_str("<tr>");
        for (index, cell) in row.cells.iter().enumerate() {
            let text = match (index, cell) {
                (0, Cell::Link(id)) => html_link(&row_href(id), id),
                _ => html_cell(cell, href),
            };
            let _ = write!(output, "<td>{text}</td>");
        }
        output.push_str("</tr>");
    }
    output.push_str("</table>");
    output
}

fn html_document(title: &str, home: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>{}</title>\
         <style>{HTML_STYLE}</style></head><body><header><b>Open-EQMS</b> \
         <span class=\"muted\">object workspace, HTML view</span> | {}</header>\
         <main>{body}</main></body></html>",
        html_escape(title),
        html_link(home, "Objects")
    )
}

fn html_page_body(page: &Page, href: HtmlHref, row_href: &dyn Fn(&str) -> String) -> String {
    let mut body = format!(
        "<h2>{}</h2><p class=\"muted\">{}</p>",
        html_escape(&page.title),
        html_escape(&page.description)
    );
    for kpi in &page.kpis {
        let _ = write!(
            body,
            "<span class=\"kpi\">{}<b style=\"color:{}\">{}</b><span class=\"muted\">{}</span></span>",
            html_escape(&kpi.label),
            tone_css(kpi.tone),
            html_escape(&kpi.value),
            html_escape(&kpi.foot)
        );
    }
    for table in &page.tables {
        body.push_str(&html_table(table, href, row_href));
    }
    if let Some(detail) = &page.detail {
        let _ = write!(body, "<h2>{}</h2><table>", html_escape(&detail.title));
        for (label, value) in &detail.fields {
            let _ = write!(
                body,
                "<tr><th>{}</th><td>{}</td></tr>",
                html_escape(label),
                html_cell(value, href)
            );
        }
        body.push_str("</table>");
        for action in &page.actions {
            if let Some(id) = action.command.strip_prefix("workspace ") {
                if !id.starts_with('<') {
                    let _ = write!(
                        body,
                        "<p>{}</p>",
                        html_link(&href(id, None, None), &action.label)
                    );
                }
            }
        }
    }
    for finding in &page.findings {
        let _ = write!(
            body,
            "<p class=\"finding\">FINDING: {} {}</p><ul>",
            finding.items.len(),
            html_escape(&finding.title)
        );
        for item in &finding.items {
            let _ = write!(body, "<li>{}</li>", html_escape(item));
        }
        body.push_str("</ul>");
    }
    body
}

/// The workspace start page as one HTML document (no scripts).
pub fn render_start_html(page: &Page, home: &str, href: HtmlHref) -> String {
    let body = html_page_body(page, href, &|id| href(id, None, None));
    html_document("Open-EQMS", home, &body)
}

/// An object workspace as one HTML document: the same View Model the native window draws,
/// with links instead of clicks and no scripts.
pub fn render_workspace_html(workspace: &ObjectWorkspace, home: &str, href: HtmlHref) -> String {
    let centre = workspace.object_id.as_str();
    let mut body = format!(
        "<h1>{} <span class=\"muted\">{} {}</span></h1>",
        html_escape(&workspace.title),
        html_escape(&workspace.object_type),
        html_escape(centre)
    );
    if let Some(at) = &workspace.as_of {
        let _ = write!(
            body,
            "<p style=\"color:#d27814\">Past state: as of history position {}</p>",
            html_escape(at)
        );
    }
    body.push_str("<p class=\"thread\"><span class=\"muted\">Thread:</span> ");
    let steps = workspace
        .thread
        .iter()
        .map(|step| {
            if step.id == centre {
                format!("<b>{}</b>", html_escape(&step.title))
            } else {
                html_link(&href(&step.id, None, None), &step.title)
            }
        })
        .collect::<Vec<_>>();
    body.push_str(&steps.join(" &gt; "));
    body.push_str("</p><p class=\"tabs\">");
    for tab in &workspace.layers {
        let text = format!("{} ({})", tab.title, tab.count);
        if !tab.available {
            let _ = write!(
                body,
                "<span class=\"off\" title=\"No content in the demo yet\">{}</span>",
                html_escape(&text)
            );
        } else if tab.id == workspace.active_layer {
            let _ = write!(body, "<span class=\"on\">{}</span>", html_escape(&text));
        } else {
            body.push_str(&html_link(&href(centre, Some(tab.id), None), &text));
        }
    }
    body.push_str("</p>");
    if !workspace.actions.is_empty() {
        body.push_str("<p class=\"muted\">Can do here (run in the window's command bar or the shell):</p><ul>");
        for action in &workspace.actions {
            let _ = write!(
                body,
                "<li>{}: <code>{}</code></li>",
                html_escape(&action.label),
                html_escape(&action.template())
            );
        }
        body.push_str("</ul>");
    }
    body.push_str("<div class=\"cols\"><div>");
    body.push_str(&html_table(&workspace.context, href, &|id| {
        href(id, None, None)
    }));
    body.push_str("</div><div>");
    let layer = workspace.active_layer;
    let history = layer == "history";
    let row_href = |id: &str| {
        if history {
            href(id, None, None)
        } else {
            href(centre, Some(layer), Some(id))
        }
    };
    body.push_str(&html_page_body(&workspace.layer, href, &row_href));
    body.push_str("</div></div>");
    html_document(&workspace.title, home, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pill_tones_follow_the_html_rule() {
        assert_eq!(Tone::for_text("Very High"), Tone::Red);
        assert_eq!(Tone::for_text("in_progress"), Tone::Orange);
        assert_eq!(Tone::for_text("Medium"), Tone::Orange);
        assert_eq!(Tone::for_text("closed"), Tone::Green);
        assert_eq!(Tone::for_text("open"), Tone::Blue);
        assert_eq!(Tone::for_priority("H"), Tone::Red);
    }

    #[test]
    fn navigation_follows_the_m1_groups_and_marks_what_exists() {
        let sections = navigation();
        assert_eq!(
            sections
                .iter()
                .map(|section| section.title)
                .collect::<Vec<_>>(),
            vec![
                "OVERVIEW",
                "OPERATIONS",
                "QUALITY & ENGINEERING",
                "VALUE CHAIN",
                "SYSTEM"
            ]
        );
        // Every page the demo can build is in the menu exactly once.
        for page in AVAILABLE_PAGES {
            assert_eq!(
                sections
                    .iter()
                    .flat_map(|section| &section.items)
                    .filter(|item| item.id == page)
                    .count(),
                1,
                "{page}"
            );
        }
        let text = render_navigation(&sections);
        assert!(text.contains("  OVERVIEW\n    * home             Command center\n"));
        assert!(text.contains("   Quality:\n    * processctrl      Control Plan\n"));
        assert!(text.contains("   Risks:\n    * riskmatrix       Risk Matrix\n"));
        assert!(text.contains("   Documents:\n      documents        Documents\n"));
        assert!(text.contains("  OPERATIONS\n      operations       Operations\n"));
        assert!(text.contains("  VALUE CHAIN\n      projects         Projects & tasks\n"));
        let available = sections
            .iter()
            .flat_map(|section| &section.items)
            .filter(|item| item.available)
            .map(|item| item.id)
            .collect::<Vec<_>>();
        assert_eq!(
            available,
            vec![
                "home",
                "processctrl",
                "pfmea",
                "failuremodes",
                "effects",
                "causes",
                "prevention",
                "detection",
                "actions",
                "eightd",
                "why",
                "ishikawa",
                "evidence",
                "validation",
                "systemchars",
                "processflow",
                "riskmatrix",
                "risktrajectory",
                "changeimpact"
            ]
        );
    }

    #[test]
    fn text_renderer_aligns_columns_and_shows_every_part() {
        let page = Page {
            id: "x".to_owned(),
            title: "Title".to_owned(),
            description: "What it is".to_owned(),
            actions: vec![PageAction {
                label: "New".to_owned(),
                command: "do-it".to_owned(),
            }],
            kpis: vec![Kpi {
                label: "Lines".to_owned(),
                value: "2".to_owned(),
                foot: "all".to_owned(),
                tone: Tone::Blue,
            }],
            tables: vec![Table {
                title: "Rows".to_owned(),
                columns: vec!["ID".to_owned(), "Status".to_owned()],
                rows: vec![TableRow {
                    id: "q-1".to_owned(),
                    cells: vec![Cell::Link("q-1".to_owned()), Cell::pill("open")],
                }],
            }],
            detail: Some(DetailPanel {
                title: "Selected".to_owned(),
                fields: vec![("ID".to_owned(), Cell::text("q-1"))],
            }),
            findings: vec![Finding {
                title: "gaps".to_owned(),
                items: vec!["one".to_owned()],
            }],
        };
        assert_eq!(
            render_text(&page),
            "Title\n  What it is\n  Actions: New (do-it)\n  Lines: 2 (all)\n  Rows\n    ID   Status\n    q-1  [open]\n  Selected\n    ID: q-1\n  FINDING: 1 gaps:\n    one\n"
        );
    }
}
