//! Open-EQMS native desktop renderer (ADR-0008): an FLTK window that draws the demo
//! application's View Models. The layout follows the owner's Open-EQMS M1 design
//! (`open_eqms.html`, 2026): a top bar with search, the M1 menu and the objects on the left,
//! the command center and the other pages or the object workspace in the middle (PRS-000 Section 26: object -> context -> layer -> isolate ->
//! inspect), a context panel on the right (Properties, Relations, Actions, History), and a
//! timeline along the bottom. The window opens on the easy view: one list of risks with
//! what prevents and detects them, and one button per task. "Full view" shows the rest.
//! Optionally the same View Models are served as plain HTML (no
//! scripts) on this computer only, so any browser can show them.
//!
//! The renderer holds no business rules, reads no storage and filters no records: every
//! view comes from `DemoApp` View Model functions, which read through the Query Engine, and
//! every change is an ordinary demo command, journaled and audited as in the shell.
//! Everything runs on the one UI thread; the HTML server is polled from the event loop.

// The released application is a window only: no black console behind it.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod calendar_dialog;
mod cartoon_panel;
mod connections_dialog;
mod controller;
mod easy_view;
mod form_dialog;
mod friendliness;
mod html_server;
mod measure_dialog;
mod menu;
mod page_view;
mod report_dialog;
mod room;
mod settings_dialog;
#[cfg(test)]
mod snapshot;
mod study_dialog;

use fltk::{
    app,
    browser::HoldBrowser,
    button::{Button, CheckButton},
    draw,
    enums::{Align, Color, Event, Font, FrameType},
    frame::Frame,
    group::{Flex, Scroll, ScrollType},
    image::{PngImage, SvgImage},
    input::Input,
    menu::{MenuButton, MenuFlag},
    prelude::*,
    text::{TextBuffer, TextDisplay},
    valuator::HorNiceSlider,
    window::Window,
};
use open_eqms_demo::brand;
use open_eqms_demo::icons;
use open_eqms_demo::journal::Journal;
use open_eqms_demo::pictures;
use open_eqms_demo::scenario::DemoApp;
use open_eqms_demo::session;
use open_eqms_demo::view_model::{
    ActionForm, Cell, ObjectCard, ObjectWorkspace, Page, Table, TimelineEvent, Tone, Worksheet,
};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Debug)]
enum Msg {
    /// The window now has more or less room than what is drawn was made for.
    Resized,
    ObjectRow(i32),
    ThreadStep(usize),
    LayerTab(usize),
    ContextRow(i32),
    LayerRow(i32),
    RelationRow(i32),
    CentreOnInspected,
    CloseInspect,
    Past(bool),
    At(u64),
    TimelineClick(u64, String),
    Search,
    ClearSearch,
    OpenForm(usize),
    OpenInBrowser,
    AiLead(bool),
    /// One of the owner's tools (`menu::TOOLS`).
    OpenTool(usize),
    OpenContainer,
    OpenSettings,
    EasyArea(usize),
    SaveContainer,
    ExportContainer,
    /// Every page and the container in one HTML file.
    ExportHtml,
    ImportContainer,
    ImportFmea,
    ImportPpap,
    ImportAqdef,
    NextCartoon,
    EnlargeCartoon,
    HideCartoon,
    ImportCustomers,
    ImportMeetings,
    ImportEvents,
    ImportTolerances,
    ImportEmails,
    ImportEmailFolder,
    ImportDocument,
    ImportDocumentFolder,
    Connections,
    AutoFetch,
    Fetched,
    /// A report as a PDF: the page shown, the record picked, the latest minutes of the claims team.
    ReportPage,
    ReportRecord,
    ReportMinutes,
    /// The report for the management: a cover, contents and the key sections.
    ReportManagement,
    /// The same as slides, on paper on its side.
    ReportSlides,
    ReportChoose,
    RunCommand,
    MenuRow(i32),
    PageRow(usize, i32),
    /// A box of the relationship graph.
    GraphNode(String),
    PageAction(usize),
    /// Between the easy view and the full view.
    ToggleView,
    /// The left column (menu and objects) shown or hidden.
    ToggleMenu,
    /// The context panel on the right shown or hidden.
    ToggleContext,
    /// The context panel on the right made wide (about two thirds of the window) or normal.
    WidenContext,
    /// The terminal view, and back to the view that was left.
    ToggleTerminal,
    /// The home page: the command center, in the full view.
    Home,
    /// The guidelines of the page shown.
    Guide,
    /// Back to the page shown before, and forward again (the full view).
    Back,
    Forward,
    /// Draw everything again from the recorded facts.
    Refresh,
    EasyRow(i32),
    Easy(usize),
    /// The text typed into "Find" over the list shown.
    Filter(String),
}

/// What the user is looking at. Any change rebuilds the View Models once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewState {
    pub centre: Option<String>,
    pub layer: Option<String>,
    /// Selection inside the workspace layer (used by the HTML view).
    pub select: Option<String>,
    /// History position shown, `None` for the current state.
    pub at: Option<u64>,
    /// The object shown in the context panel; the centre when `None`.
    pub inspect: Option<String>,
    /// Search text (identity or words); the objects list shows its results while set.
    pub search: Option<String>,
    /// The menu page shown instead of the object workspace.
    pub page: Option<String>,
    /// The selected record of that page.
    pub page_select: Option<String>,
    /// The easy view instead of everything else. It shows the current state only.
    pub simple: bool,
    /// How friendly the window is, 1 to 5 (see `friendliness`); `simple` follows it.
    pub level: u8,
    /// The selected line of the easy view.
    pub easy_select: Option<String>,
    /// The area of the easy view: an index into `EASY_AREAS`.
    pub easy_area: usize,
    /// Which cartoon the home of the easy view shows: a number, taken modulo the cartoons.
    pub cartoon: usize,
    /// Whether the home of the easy view shows a cartoon (the picture pack may be missing).
    pub cartoons: bool,
    /// Only the rows containing this text are listed.
    pub filter: String,
    /// The left column (menu and objects) is hidden.
    pub menu_hidden: bool,
    /// The context panel on the right is hidden.
    pub context_hidden: bool,
    /// The context panel on the right is wide, about two thirds of the window.
    pub context_wide: bool,
}

impl ViewState {
    fn centre_on(&mut self, id: &str) {
        self.centre = Some(id.to_owned());
        self.layer = None;
        self.select = None;
        self.inspect = None;
        self.page = None;
        self.page_select = None;
    }

    fn open_page(&mut self, page: &str, select: Option<String>) {
        // What was searched for stays while looking at the same list in another way.
        let list = |id: &str| id.split('-').next().unwrap_or(id).to_owned();
        if self.page.as_deref().map(list) != Some(list(page)) {
            self.filter.clear();
        }
        self.page = Some(page.to_owned());
        // The selected record is also inspected; the context panel ignores a selection
        // that is not an object (a matrix cell).
        self.inspect = select.clone();
        self.page_select = select;
    }

    /// A click on a page row: a row that names a page opens it, a menu-area row opens the
    /// area, any other row selects and inspects its record on the same page.
    fn follow_row(&mut self, click: page_view::RowClick) {
        if let Some((page, select)) = click.link {
            self.open_page(&page, select);
        } else if let Some(page) = menu::area_page(&click.id) {
            self.open_page(&page, None);
        } else {
            self.inspect = Some(click.id.clone());
            self.page_select = Some(click.id);
        }
    }

    fn at_text(&self) -> Option<String> {
        self.at.map(|position| position.to_string())
    }
}

type Built = (
    Result<Page, String>,
    Option<Result<ObjectWorkspace, String>>,
);

/// Builds the start page and the workspace for one state.
pub fn build(app: &mut DemoApp, state: &ViewState) -> Built {
    let at = state.at_text();
    let start = app.workspace_start_at(at.as_deref());
    let workspace = state.centre.as_deref().map(|centre| {
        app.workspace_at(
            centre,
            state.layer.as_deref(),
            state.select.as_deref(),
            at.as_deref(),
        )
    });
    (start, workspace)
}

fn tone_colour(tone: Tone) -> Color {
    match tone {
        Tone::Red => Color::from_rgb(190, 45, 45),
        Tone::Orange => Color::from_rgb(210, 120, 20),
        Tone::Green => Color::from_rgb(35, 140, 70),
        Tone::Blue => Color::from_rgb(45, 95, 175),
    }
}

fn layer_colour(layer: &str) -> Color {
    match layer {
        "structure" => Color::from_rgb(110, 110, 120),
        "characteristics" => tone_colour(Tone::Blue),
        "fmea" => tone_colour(Tone::Orange),
        "controls" => tone_colour(Tone::Green),
        "quality" => tone_colour(Tone::Red),
        "operations" => Color::from_rgb(128, 90, 175),
        _ => Color::from_rgb(150, 150, 160),
    }
}

fn muted() -> Color {
    Color::from_rgb(110, 110, 125)
}

fn cell_text(cell: &Cell) -> &str {
    match cell {
        Cell::Text(text) | Cell::Link(text) | Cell::Pill(text, _) => text,
    }
}

/// One browser line: FLTK format codes per column, then `@.` so data is never read as codes.
fn browser_line(cells: &[(String, Option<Color>, bool)]) -> String {
    cells
        .iter()
        .map(|(text, colour, bold)| {
            let mut codes = String::new();
            if let Some(colour) = colour {
                codes.push_str(&format!("@C{}", colour.bits()));
            }
            if *bold {
                codes.push_str("@b");
            }
            format!("{codes}@.{}", text.replace('\t', " "))
        })
        .collect::<Vec<_>>()
        .join("\t")
}

/// Fills a browser with a View Model table: a bold header line, then one line per row.
/// Returns the record id behind every line, index 0 being line 1 (the header).
fn fill_table(browser: &mut HoldBrowser, table: &Table) -> Vec<Option<String>> {
    browser.clear();
    // Each column is as wide as its widest text is drawn, so that no room is wasted and the
    // last columns are not pushed out of sight.
    let size = browser.text_size();
    let width_of = |text: &str, bold: bool| {
        let font = if bold {
            Font::HelveticaBold
        } else {
            Font::Helvetica
        };
        fltk::draw::set_font(font, size);
        fltk::draw::width(text).ceil() as i32
    };
    let mut pixel_widths = table
        .columns
        .iter()
        .map(|column| width_of(column, true))
        .collect::<Vec<_>>();
    for row in &table.rows {
        for (cell, width) in row.cells.iter().zip(&mut pixel_widths) {
            *width = (*width).max(match cell {
                // A status is drawn in brackets and bold.
                Cell::Pill(text, _) => width_of(&format!("[{text}]"), true),
                _ => width_of(cell_text(cell), false),
            });
        }
    }
    for width in &mut pixel_widths {
        *width = (*width + 16).min(420);
    }
    browser.set_column_widths(&pixel_widths);
    browser.set_column_char('\t');
    browser.add(&browser_line(
        &table
            .columns
            .iter()
            .map(|column| (column.clone(), None, true))
            .collect::<Vec<_>>(),
    ));
    let mut ids = vec![None];
    if table.rows.is_empty() {
        browser.add("@i@.(none)");
        ids.push(None);
        return ids;
    }
    for row in &table.rows {
        let cells = row
            .cells
            .iter()
            .map(|cell| match cell {
                Cell::Text(text) => (text.clone(), None, false),
                Cell::Link(id) => (id.clone(), Some(tone_colour(Tone::Blue)), false),
                Cell::Pill(text, tone) => (format!("[{text}]"), Some(tone_colour(*tone)), true),
            })
            .collect::<Vec<_>>();
        browser.add(&browser_line(&cells));
        ids.push(Some(row.id.clone()));
    }
    ids
}

/// FLTK reads `@` in a label as the start of a symbol and drops what follows it, so every
/// label made from recorded text is written through here ("Porosity @ Press").
fn plain(text: &str) -> String {
    text.replace('@', "@@")
}

fn label(text: &str, size: i32, bold: bool) -> Frame {
    let mut frame = Frame::default().with_label(&plain(text));
    frame.set_align(Align::Left | Align::Inside | Align::Clip);
    frame.set_label_size(size);
    if bold {
        frame.set_label_font(Font::HelveticaBold);
    }
    frame
}

fn section(text: &str) -> Frame {
    let mut frame = label(text, 12, true);
    frame.set_label_color(muted());
    frame
}

/// What the timeline strip draws: every recorded change of the centre and of what is
/// connected below it, and the position shown.
#[derive(Default)]
struct TimelineData {
    events: Vec<TimelineEvent>,
    /// The strip shows the latest changes of everything, not those of one object.
    recent: bool,
    last: u64,
    at: Option<u64>,
}

/// How many of the latest changes the timeline shows when it is not about one object.
const RECENT_CHANGES: usize = 60;

fn timeline_x(position: u64, last: u64, x: i32, w: i32) -> i32 {
    if last <= 1 {
        return x + w / 2;
    }
    x + 12 + ((position - 1) as f64 / (last - 1) as f64 * f64::from(w - 24)) as i32
}

fn build_timeline(sender: app::Sender<Msg>) -> (Frame, Rc<RefCell<TimelineData>>) {
    let data = Rc::new(RefCell::new(TimelineData::default()));
    let mut strip = Frame::default();
    strip.set_frame(FrameType::BorderBox);
    strip.set_tooltip(
        "Each dot is a recorded change of the centre or of something connected to it. Click one to see the state at that point.",
    );
    let drawn = data.clone();
    strip.draw(move |frame| {
        let data = drawn.borrow();
        let (x, y, w, h) = (frame.x(), frame.y(), frame.w(), frame.h());
        draw::draw_rect_fill(x, y, w, h, Color::from_rgb(250, 250, 252));
        let axis = y + h / 2 + 4;
        draw::set_draw_color(Color::from_rgb(190, 195, 205));
        draw::draw_line(x + 8, axis, x + w - 8, axis);
        draw::set_font(Font::Helvetica, 10);
        if data.events.is_empty() {
            draw::set_draw_color(muted());
            draw::draw_text2(
                "Timeline: pick an object to see its recorded changes",
                x,
                y,
                w,
                h,
                Align::Center,
            );
            return;
        }
        if let Some(at) = data.at {
            let cx = timeline_x(at, data.last, x, w);
            draw::set_draw_color(tone_colour(Tone::Orange));
            draw::draw_line(cx, y + 14, cx, y + h - 2);
        }
        for event in &data.events {
            let cx = timeline_x(event.position, data.last, x, w);
            let future = data.at.is_some_and(|at| event.position > at);
            draw::set_draw_color(if future {
                Color::from_rgb(215, 215, 220)
            } else {
                layer_colour(&event.layer)
            });
            draw::draw_pie(cx - 5, axis - 5, 10, 10, 0.0, 360.0);
        }
        draw::set_draw_color(muted());
        let first = data.events.first().map(|event| event.position).unwrap_or(1);
        let newest = data.events.last().map(|event| event.position).unwrap_or(1);
        let what = if data.recent {
            "latest changes of everything"
        } else {
            "changes"
        };
        draw::draw_text2(
            &format!(
                "Timeline: {} {what}, history positions {first}-{newest} of {}   (grey: structure, blue: characteristics, orange: FMEA, green: controls, red: quality, purple: operations)",
                data.events.len(),
                data.last
            ),
            x + 8,
            y + 2,
            w - 16,
            12,
            Align::Left,
        );
    });
    let clicked = data.clone();
    strip.handle(move |frame, event| {
        if event != Event::Push {
            return false;
        }
        let data = clicked.borrow();
        let (x, w) = (frame.x(), frame.w());
        let mouse = app::event_x();
        let distance = |position: u64| (timeline_x(position, data.last, x, w) - mouse).abs();
        if let Some(event) = data
            .events
            .iter()
            .min_by_key(|event| distance(event.position))
        {
            if distance(event.position) <= 8 {
                sender.send(Msg::TimelineClick(event.position, event.object_id.clone()));
            }
        }
        true
    });
    (strip, data)
}

struct Ui {
    window: Window,
    root: Flex,
    top: Flex,
    body: Flex,
    middle: Flex,
    side: Flex,
    /// The band at the very bottom: the cartoon beside the command line and its output.
    bottom: Flex,
    corner: Flex,
    console: Flex,
    cartoon: cartoon_panel::CartoonPanel,
    command_row: Flex,
    easy: easy_view::EasyWidgets,
    view_toggle: Button,
    /// The name of the program beside the logo, and the buttons that keep only their pictures
    /// where there is no room for words.
    brand: Frame,
    home: Button,
    browser_menu: MenuButton,
    container_menu: MenuButton,
    settings: Button,
    menu_toggle: Button,
    context_toggle: Button,
    widen_toggle: Button,
    terminal_toggle: Button,
    left: Flex,
    panel: Flex,
    find: Button,
    search: Input,
    guide: Button,
    past: CheckButton,
    ai_lead: CheckButton,
    slider: HorNiceSlider,
    status: Frame,
    objects_heading: Frame,
    objects: HoldBrowser,
    clear_search: Button,
    menu: HoldBrowser,
    centre: Flex,
    workspace_box: Flex,
    page_box: Flex,
    page_scroll: Scroll,
    page_find: Flex,
    page_find_input: Input,
    title: Frame,
    note: Frame,
    thread_row: Flex,
    tabs_row: Flex,
    context: HoldBrowser,
    layer_title: Frame,
    kpis: Frame,
    layer: HoldBrowser,
    card_type: Frame,
    card_title: Frame,
    card_id: Frame,
    properties: HoldBrowser,
    relations: HoldBrowser,
    actions_box: Flex,
    history: HoldBrowser,
    centre_button: Button,
    close_button: Button,
    timeline: Frame,
    timeline_data: Rc<RefCell<TimelineData>>,
    command: Input,
    output: TextDisplay,
}

/// Ids and forms behind what is shown, so a click can be turned into a state change.
#[derive(Default)]
struct Shown {
    objects: Vec<Option<String>>,
    thread: Vec<String>,
    tabs: Vec<String>,
    context: Vec<Option<String>>,
    layer: Vec<Option<String>>,
    relations: Vec<Option<String>>,
    forms: Vec<ActionForm>,
    menu: Vec<menu::MenuTarget>,
    page: page_view::PageShown,
    easy: easy_view::EasyShown,
}

/// The official logo drawn `size` pixels high and wide.
fn official_logo(size: i32) -> Option<PngImage> {
    let mut logo = PngImage::from_data(brand::LOGO).ok()?;
    logo.scale(size, size, true, true);
    Some(logo)
}

/// The logo in the title bar and the task bar. Set before the window is shown.
fn set_window_icon(window: &mut Window) {
    window.set_icon(PngImage::from_data(brand::LOGO).ok());
}

fn build_ui(sender: app::Sender<Msg>) -> Ui {
    let mut window = Window::default()
        .with_size(1500, 860)
        .with_label("Open-EQMS");
    set_window_icon(&mut window);
    let mut root = Flex::default_fill().column();
    root.set_margin(6);
    root.set_pad(6);

    let mut top = Flex::default().row();
    // The two columns of the full view each have their button at their own edge of the bar:
    // the menu at the left end, the context panel at the right end.
    let mut menu_toggle = Button::default().with_label("Menu");
    menu_toggle.set_tooltip("Show or hide the menu and the objects on the left");
    menu_toggle.emit(sender, Msg::ToggleMenu);
    top.fixed(&menu_toggle, 64);
    let mut logo = Frame::default();
    logo.set_image(official_logo(30));
    top.fixed(&logo, 34);
    let name = label("Open-EQMS", 17, true);
    top.fixed(&name, 112);
    let mut back = Button::default();
    back.set_tooltip("Back to the page shown before");
    back.emit(sender, Msg::Back);
    with_picture(&mut back, "previous", 22);
    top.fixed(&back, 34);
    let mut forward = Button::default();
    forward.set_tooltip("Forward again to the page you came back from");
    forward.emit(sender, Msg::Forward);
    with_picture(&mut forward, "next", 22);
    top.fixed(&forward, 34);
    let mut home = Button::default().with_label("Home");
    home.set_tooltip("The home page: what needs attention, and where to go from there");
    home.emit(sender, Msg::Home);
    with_icon(&mut home, "home");
    with_picture(&mut home, "home", 22);
    top.fixed(&home, 80);
    let mut guide = Button::default().with_label("Guide");
    guide.set_tooltip("How to work on the page shown: the steps and what each button asks for");
    guide.emit(sender, Msg::Guide);
    top.fixed(&guide, 56);
    let mut search = Input::default();
    search.set_tooltip("Identity (q-0012) or words in any text; Enter to search");
    search.set_trigger(fltk::enums::CallbackTrigger::EnterKeyAlways);
    search.emit(sender, Msg::Search);
    top.fixed(&search, 62);
    // The picture says what it does: the box it works on is right beside it.
    let mut find = Button::default();
    find.set_tooltip("Search every record for the words typed beside");
    find.emit(sender, Msg::Search);
    with_icon(&mut find, "magnifier");
    with_picture(&mut find, "search", 22);
    top.fixed(&find, 34);
    let mut refresh = Button::default();
    refresh.set_tooltip("Draw everything again from the recorded facts");
    refresh.emit(sender, Msg::Refresh);
    with_picture(&mut refresh, "sync", 22);
    top.fixed(&refresh, 34);
    label("", 12, false);
    let mut past = CheckButton::default().with_label("Past state");
    past.set_callback(move |button| sender.send(Msg::Past(button.is_checked())));
    top.fixed(&past, 92);
    let mut slider = HorNiceSlider::default();
    slider.set_step(1.0, 1);
    slider.deactivate();
    slider.set_callback(move |slider| sender.send(Msg::At(slider.value().round() as u64)));
    top.fixed(&slider, 60);
    let mut ai_lead = CheckButton::default().with_label("AI leads");
    ai_lead.set_tooltip(
        "Let an AI (Claude, ChatGPT, Ollama on this computer) lead the project: it reads the brief and sends commands over a local address. Off until you tick it.",
    );
    ai_lead.set_checked(false);
    ai_lead.set_callback(move |button| sender.send(Msg::AiLead(button.is_checked())));
    top.fixed(&ai_lead, 82);
    let mut browser = MenuButton::default().with_label("Browser");
    browser.set_tooltip("Show Open-EQMS in your browser");
    browser.add_emit(
        "This view, live data",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::OpenInBrowser,
    );
    for (index, tool) in menu::TOOLS.iter().enumerate() {
        browser.add_emit(
            &format!("{} (existing tool)", tool.name),
            fltk::enums::Shortcut::None,
            MenuFlag::Normal,
            sender,
            Msg::OpenTool(index),
        );
    }
    with_icon(&mut browser, "link");
    with_picture(&mut browser, "front", 22);
    top.fixed(&browser, 98);
    let mut container = MenuButton::default().with_label("Container");
    container.set_tooltip("The file that holds everything recorded: open another, or save a copy");
    container.add_emit(
        "Open container...",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::OpenContainer,
    );
    container.add_emit(
        "Save container as...",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::SaveContainer,
    );
    container.add_emit(
        "Export shared container (JSON)...",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::ExportContainer,
    );
    container.add_emit(
        "Export everything as one HTML file...",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::ExportHtml,
    );
    container.add_emit(
        "Import shared container (JSON)...",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::ImportContainer,
    );
    container.add_emit(
        "Import Open FMEA container...",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::ImportFmea,
    );
    container.add_emit(
        "Import Open PPAP backup...",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::ImportPpap,
    );
    container.add_emit(
        "Import measurements (Q-DAS .dfq)...",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::ImportAqdef,
    );
    for (label, msg) in [
        ("Import customers (CSV)...", Msg::ImportCustomers),
        ("Import the daily meeting log (CSV)...", Msg::ImportMeetings),
        (
            "Import the weekly quality events (CSV)...",
            Msg::ImportEvents,
        ),
        ("Import a tolerance table (CSV)...", Msg::ImportTolerances),
        ("Import e-mail (.eml, .msg, .mbox)...", Msg::ImportEmails),
        ("Import a folder of e-mail...", Msg::ImportEmailFolder),
        (
            "Import a document (Office, LibreOffice, PDF)...",
            Msg::ImportDocument,
        ),
        ("Import a folder of documents...", Msg::ImportDocumentFolder),
        (
            "Connections (mail, SharePoint, folders)...",
            Msg::Connections,
        ),
    ] {
        container.add_emit(
            label,
            fltk::enums::Shortcut::None,
            MenuFlag::Normal,
            sender,
            msg,
        );
    }
    for (label, msg) in [
        ("Report: this page (PDF)", Msg::ReportPage),
        ("Report: selected record (PDF)", Msg::ReportRecord),
        (
            "Report: latest minutes of the claims team (PDF)",
            Msg::ReportMinutes,
        ),
        ("Report: for the management (PDF)", Msg::ReportManagement),
        ("Report: slides (PDF)", Msg::ReportSlides),
        ("Report: choose the sections...", Msg::ReportChoose),
    ] {
        container.add_emit(
            label,
            fltk::enums::Shortcut::None,
            MenuFlag::Normal,
            sender,
            msg,
        );
    }
    with_icon(&mut container, "cube");
    with_picture(&mut container, "folder", 22);
    top.fixed(&container, 104);
    let mut settings = Button::default().with_label("Settings");
    settings
        .set_tooltip("How friendly the window is: from everything typed to pictures and buttons");
    settings.emit(sender, Msg::OpenSettings);
    with_icon(&mut settings, "gear");
    with_picture(&mut settings, "settings", 22);
    top.fixed(&settings, 98);
    let mut view_toggle = Button::default();
    view_toggle.emit(sender, Msg::ToggleView);
    top.fixed(&view_toggle, 98);
    let mut terminal_toggle = Button::default().with_label("Terminal");
    terminal_toggle
        .set_tooltip("Only the command line and what it answers; press again to come back");
    terminal_toggle.emit(sender, Msg::ToggleTerminal);
    top.fixed(&terminal_toggle, 70);
    let mut widen_toggle = Button::default().with_label("Wider");
    widen_toggle.set_tooltip("Make the context panel on the right wide, or normal again");
    widen_toggle.emit(sender, Msg::WidenContext);
    top.fixed(&widen_toggle, 68);
    let mut context_toggle = Button::default().with_label("Context");
    context_toggle.set_tooltip("Show or hide the context panel on the right");
    context_toggle.emit(sender, Msg::ToggleContext);
    top.fixed(&context_toggle, 72);
    top.end();
    root.fixed(&top, 30);

    // The middle of the window: at the left the menu with the cartoon panel under it, then
    // the view that is shown.
    let mut middle = Flex::default().row();
    middle.set_pad(8);
    let mut side = Flex::default().column();
    side.set_pad(4);

    let mut left = Flex::default().column();
    let menu_heading = label("Menu", 15, true);
    left.fixed(&menu_heading, 24);
    let mut menu = HoldBrowser::default();
    menu.set_callback(move |browser| sender.send(Msg::MenuRow(browser.value())));
    let objects_heading = label("Objects", 15, true);
    left.fixed(&objects_heading, 24);
    let mut objects = HoldBrowser::default();
    objects.set_callback(move |browser| sender.send(Msg::ObjectRow(browser.value())));
    left.fixed(&objects, 90);
    let mut clear_search = Button::default().with_label("Clear search");
    clear_search.emit(sender, Msg::ClearSearch);
    left.fixed(&clear_search, 26);
    left.end();
    side.end();
    middle.fixed(&side, 250);

    let easy = easy_view::EasyWidgets::build(sender);

    let mut body = Flex::default().row();
    body.set_pad(8);

    let mut centre = Flex::default().column();
    centre.set_pad(4);
    let title = label("Pick an object on the left", 18, true);
    centre.fixed(&title, 30);
    let note = label("", 13, false);
    centre.fixed(&note, 18);
    let mut workspace_box = Flex::default().column();
    workspace_box.set_pad(4);
    let thread_row = Flex::default().row();
    thread_row.end();
    workspace_box.fixed(&thread_row, 26);
    // The layer tabs take two lines: eleven do not fit side by side.
    let mut tabs_row = Flex::default().column();
    tabs_row.set_pad(2);
    tabs_row.end();
    workspace_box.fixed(&tabs_row, 54);
    let context_label = section("CONTEXT");
    workspace_box.fixed(&context_label, 18);
    let mut context = HoldBrowser::default();
    context.set_callback(move |browser| sender.send(Msg::ContextRow(browser.value())));
    workspace_box.fixed(&context, 140);
    let layer_title = label("", 14, true);
    workspace_box.fixed(&layer_title, 22);
    let kpis = label("", 13, false);
    workspace_box.fixed(&kpis, 20);
    let mut layer = HoldBrowser::default();
    layer.set_callback(move |browser| sender.send(Msg::LayerRow(browser.value())));
    workspace_box.end();
    let (mut page_find, page_find_input) = find_row(sender);
    centre.fixed(&page_find, 26);
    page_find.hide();
    // A page that has more than the area can show scrolls instead of drawing over itself.
    let mut page_scroll = Scroll::default();
    page_scroll.set_type(ScrollType::Vertical);
    let mut page_box = Flex::default().column();
    page_box.set_pad(4);
    page_box.end();
    page_scroll.end();
    page_view::keep_width(&mut page_scroll, &page_box);
    page_scroll.hide();
    centre.end();

    let mut panel = Flex::default().column();
    panel.set_pad(3);
    let card_type = label("Context", 12, false);
    panel.fixed(&card_type, 16);
    let card_title = label("Nothing selected", 16, true);
    panel.fixed(&card_title, 24);
    let card_id = label("", 12, false);
    panel.fixed(&card_id, 16);
    let properties_label = section("PROPERTIES");
    panel.fixed(&properties_label, 18);
    let properties = HoldBrowser::default();
    let relations_label = section("RELATIONS");
    panel.fixed(&relations_label, 18);
    let mut relations = HoldBrowser::default();
    relations.set_callback(move |browser| sender.send(Msg::RelationRow(browser.value())));
    panel.fixed(&relations, 100);
    let actions_label = section("ACTIONS");
    panel.fixed(&actions_label, 18);
    let actions_box = Flex::default().column();
    actions_box.end();
    panel.fixed(&actions_box, 140);
    let history_label = section("HISTORY");
    panel.fixed(&history_label, 18);
    let history = HoldBrowser::default();
    panel.fixed(&history, 80);
    let buttons = Flex::default().row();
    let mut centre_button = Button::default().with_label("Centre on it");
    centre_button.emit(sender, Msg::CentreOnInspected);
    let mut close_button = Button::default().with_label("Back to centre");
    close_button.emit(sender, Msg::CloseInspect);
    buttons.end();
    panel.fixed(&buttons, 26);
    panel.end();
    body.fixed(&panel, 360);
    body.end();
    middle.end();

    let (timeline, timeline_data) = build_timeline(sender);
    root.fixed(&timeline, 48);

    // The cartoon has the corner of the band at the very bottom, beside the command line: it
    // takes nothing from the columns of the work above.
    let mut bottom = Flex::default().row();
    bottom.set_pad(8);
    let mut corner = Flex::default().column();
    // Stays at the bottom when the band is as high as the window (the terminal view).
    Frame::default();
    let cartoon = cartoon_panel::CartoonPanel::build(sender);
    corner.fixed(&cartoon.root, cartoon_panel::HEIGHT);
    corner.end();
    bottom.fixed(&corner, cartoon_panel::WIDTH);
    let mut console = Flex::default().column();
    console.set_pad(6);
    let mut command_row = Flex::default().row();
    let command_label = label("Command:", 13, true);
    command_row.fixed(&command_label, 80);
    let mut command = Input::default();
    command.set_trigger(fltk::enums::CallbackTrigger::EnterKeyAlways);
    command.emit(sender, Msg::RunCommand);
    command.set_tooltip("Any demo command, as in the shell. Changes are saved to the journal.");
    let mut run = Button::default().with_label("Run");
    run.emit(sender, Msg::RunCommand);
    with_icon(&mut run, "bolt");
    with_picture(&mut run, "play", 22);
    command_row.fixed(&run, 90);
    command_row.end();
    console.fixed(&command_row, 28);
    let mut output = TextDisplay::default();
    output.set_buffer(TextBuffer::default());
    output.set_text_size(12);
    output.set_text_font(Font::Courier);
    console.end();
    bottom.end();
    root.fixed(&bottom, 80);
    let status = label("", 12, false);
    root.fixed(&status, 20);
    root.end();
    window.end();
    window.make_resizable(true);
    let mut shown = room::of(window.w(), window.h());
    window.resize_callback(move |_, _, _, w, h| {
        let now = room::of(w, h);
        if now != shown {
            shown = now;
            sender.send(Msg::Resized);
        }
    });

    Ui {
        window,
        root,
        top,
        body,
        middle,
        side,
        bottom,
        corner,
        console,
        cartoon,
        command_row,
        easy,
        view_toggle,
        brand: name,
        home,
        browser_menu: browser,
        container_menu: container,
        settings,
        menu_toggle,
        context_toggle,
        widen_toggle,
        terminal_toggle,
        left,
        panel,
        find,
        search,
        guide,
        past,
        ai_lead,
        slider,
        status,
        objects_heading,
        objects,
        clear_search,
        menu,
        centre,
        workspace_box,
        page_box,
        page_scroll,
        page_find,
        page_find_input,
        title,
        note,
        thread_row,
        tabs_row,
        context,
        layer_title,
        kpis,
        layer,
        card_type,
        card_title,
        card_id,
        properties,
        relations,
        actions_box,
        history,
        centre_button,
        close_button,
        timeline,
        timeline_data,
        command,
        output,
    }
}

/// "Find" over a list: every keystroke narrows the rows to those containing the text.
fn find_row(sender: app::Sender<Msg>) -> (Flex, Input) {
    let mut row = Flex::default().row();
    let name = label("Find:", 13, true);
    row.fixed(&name, 44);
    let mut input = Input::default();
    input.set_tooltip("Type any word: only the rows that contain it stay in the list");
    input.set_trigger(fltk::enums::CallbackTrigger::Changed);
    input.set_callback(move |input| sender.send(Msg::Filter(input.value())));
    row.fixed(&input, 320);
    label("", 12, false);
    row.end();
    (row, input)
}

/// The icon of that name as an image, `size` pixels square.
fn icon(name: &str, size: i32, colour: &str) -> Option<SvgImage> {
    let svg = icons::svg(name, size.unsigned_abs(), colour)?;
    SvgImage::from_data(&svg).ok()
}

/// One of the owner's picture icons as an image, `size` pixels square.
fn picture(name: &str, size: i32) -> Option<PngImage> {
    let mut image = PngImage::from_data(pictures::picture(name)?).ok()?;
    image.scale(size, size, true, true);
    Some(image)
}

/// A small picture before the label of a button, when the level of friendliness wants pictures
/// (always drawn here; the plainest level only hides the menu pictures).
fn with_icon<W: WidgetExt>(widget: &mut W, name: &str) {
    widget.set_image(icon(name, 16, icons::INK));
    widget.set_align(Align::ImageNextToText | Align::Inside);
}

/// The same, with one of the picture icons (a little larger, they hold more to see).
fn with_picture<W: WidgetExt>(widget: &mut W, name: &str, size: i32) {
    if let Some(image) = picture(name, size) {
        widget.set_image(Some(image));
        widget.set_align(Align::ImageNextToText | Align::Inside);
    }
}

fn fill_objects(ui: &mut Ui, page: &Result<Page, String>, state: &ViewState, shown: &mut Shown) {
    ui.objects.clear();
    match page {
        Ok(page) => {
            for row in page.tables.iter().flat_map(|table| &table.rows) {
                let name = row
                    .cells
                    .iter()
                    .skip(1)
                    .map(cell_text)
                    .collect::<Vec<_>>()
                    .join(" - ");
                let mark = if state.centre.as_deref() == Some(row.id.as_str()) {
                    "@b"
                } else {
                    ""
                };
                ui.objects.add(&format!("{mark}@.{}  {name}", row.id));
                shown.objects.push(Some(row.id.clone()));
            }
            if shown.objects.is_empty() {
                ui.objects.add(if state.search.is_some() {
                    "@.Nothing has this identity or these words."
                } else {
                    "@.No objects yet: use the Actions on the right."
                });
                shown.objects.push(None);
            }
        }
        Err(error) => {
            ui.objects.add(&format!("@.{error}"));
            shown.objects.push(None);
        }
    }
}

/// Menu lines that fit in the left column at the window's initial size.
const MENU_LINES_IN_VIEW: i32 = 25;

fn fill_menu(ui: &mut Ui, state: &ViewState, shown: &mut Shown, counts: &[(&str, usize)]) {
    ui.menu.clear();
    let mut current = 0;
    for (index, line) in menu::menu_lines(state.page.as_deref())
        .into_iter()
        .enumerate()
    {
        let indent = "   ".repeat(line.depth);
        let style = match (&line.target, line.current) {
            (menu::MenuTarget::Heading, _) => format!("@C{}@b", muted().bits()),
            (menu::MenuTarget::Empty(_), _) => format!("@C{}@i", muted().bits()),
            (_, true) => "@b".to_owned(),
            _ => String::new(),
        };
        // How much the entry holds, as in the mockup's number beside each entry.
        let count = counts
            .iter()
            .find(|(name, _)| line.depth == 1 && *name == line.text)
            .map(|(_, count)| format!("  ({count})"))
            .unwrap_or_default();
        ui.menu
            .add(&format!("{style}@.{indent}{}{count}", line.text));
        let picture = match (&line.target, line.depth) {
            (menu::MenuTarget::Heading, _) => None,
            (_, 1) => Some(icons::area_icon(&line.text)),
            (menu::MenuTarget::Page(page), _) => Some(icons::page_icon(page)),
            (menu::MenuTarget::Empty(title), _) => Some(
                menu::page_titled(title)
                    .map(icons::page_icon)
                    .unwrap_or("more"),
            ),
            _ => Some("more"),
        };
        // An entry the owner's icon set has a picture for shows it instead of a drawn icon.
        let own_picture = match (&line.target, line.depth) {
            (menu::MenuTarget::Heading, _) => None,
            // A page that is not built yet stays a quiet grey drawn icon.
            (menu::MenuTarget::Empty(_), _) => None,
            (_, 1) => pictures::area_picture(&line.text),
            (menu::MenuTarget::Page(page), _) => pictures::page_picture(page),
            _ => None,
        };
        // A tool with a logo of its own shows it instead of a drawn icon.
        let own_logo = match &line.target {
            menu::MenuTarget::Tool(tool) => menu::TOOLS
                .get(*tool)
                .and_then(|tool| brand::tool_logo(tool.name)),
            _ => None,
        };
        if let Some(mut logo) = own_logo
            .and_then(|bytes| PngImage::from_data(bytes).ok())
            .filter(|_| friendliness::menu_pictures(state.level))
        {
            logo.scale(16, 16, true, true);
            ui.menu.set_icon(index as i32 + 1, Some(logo));
        } else if let Some(image) = own_picture
            .and_then(|name| self::picture(&name, 18))
            .filter(|_| friendliness::menu_pictures(state.level))
        {
            ui.menu.set_icon(index as i32 + 1, Some(image));
        } else if let Some(picture) = picture.filter(|_| friendliness::menu_pictures(state.level)) {
            // Each area has its own colour, and its pages the shades of it.
            let ink = match &line.target {
                menu::MenuTarget::Empty(_) => "#8a8a8a".to_owned(),
                _ if line.depth == 1 => pictures::area_colour(&line.text),
                menu::MenuTarget::Page(page) => pictures::page_colour(page),
                _ => icons::INK.to_owned(),
            };
            ui.menu.set_icon(index as i32 + 1, icon(picture, 16, &ink));
        }
        if line.current {
            current = index as i32 + 1;
        }
        shown.menu.push(line.target);
    }
    // Keep the top of the menu in view unless the shown page is further down than fits.
    ui.menu.top_line(1);
    if current > 0 {
        ui.menu.select(current);
        if current > MENU_LINES_IN_VIEW {
            ui.menu.middle_line(current);
        } else {
            ui.menu.top_line(1);
        }
    }
}

/// Shows the chosen page, if any. A selection the page refuses (a record that is no longer
/// part of it, for example in a past state) is dropped rather than hiding the page.
fn fill_page(
    ui: &mut Ui,
    sender: app::Sender<Msg>,
    demo: &mut DemoApp,
    state: &ViewState,
    shown: &mut Shown,
) {
    let Some(id) = state.page.as_deref() else {
        return;
    };
    if ui.page_find_input.value() != state.filter {
        ui.page_find_input.set_value(&state.filter);
    }
    let at = state.at_text();
    let page = demo
        .page_at(id, state.page_select.as_deref(), at.as_deref())
        .or_else(|_| demo.page_at(id, None, at.as_deref()));
    match page {
        Ok(mut page) => {
            for table in &mut page.tables {
                *table = table.filtered(&state.filter);
            }
            ui.title.set_label(&plain(&page.title));
            // The picture before the title, for a page that has one of its own.
            ui.title.set_image(
                pictures::page_picture(id)
                    .and_then(|name| picture(&name, 26))
                    .filter(|_| friendliness::menu_pictures(state.level)),
            );
            ui.title
                .set_align(Align::Left | Align::Inside | Align::Clip | Align::ImageNextToText);
            ui.note.set_label(&match &at {
                Some(at) => format!("Past state: as of history position {at}"),
                None => page.description.clone(),
            });
            if at.is_some() {
                ui.note.set_label_color(tone_colour(Tone::Orange));
            }
            fit_note(ui);
            shown.page = page_view::fill(
                &mut ui.page_scroll,
                &mut ui.page_box,
                sender,
                &page,
                state.page_select.as_deref(),
            );
            // The page the program starts on says whose it is and under what terms.
            ui.status.set_label(if id == "home" {
                open_eqms_demo::brand::COPYRIGHT
            } else {
                "Click a row to inspect its record; a row that names a page opens that page."
            });
        }
        Err(error) => {
            ui.title.set_label("This page cannot be shown");
            ui.page_box.clear();
            ui.status.set_label(&plain(&error));
            ui.status.set_label_color(tone_colour(Tone::Red));
        }
    }
}

fn fill_card(ui: &mut Ui, sender: app::Sender<Msg>, card: Option<&ObjectCard>, shown: &mut Shown) {
    ui.properties.clear();
    ui.relations.clear();
    ui.history.clear();
    ui.actions_box.clear();
    match card {
        None => {
            ui.card_type.set_label("Context");
            ui.card_title.set_label("Nothing selected");
            ui.card_id
                .set_label("Select an object to inspect it, or create one below.");
            ui.card_id.set_label_color(muted());
        }
        Some(card) => {
            ui.card_type.set_label(&card.object_type);
            ui.card_title.set_label(&plain(&card.title));
            ui.card_id.set_label(&match &card.status {
                Some(status) => format!("{}  -  {}", card.id, cell_text(status)),
                None => card.id.clone(),
            });
            ui.card_id.set_label_color(match &card.status {
                Some(Cell::Pill(_, tone)) => tone_colour(*tone),
                _ => muted(),
            });
            ui.properties.set_column_widths(&[130, 210]);
            ui.properties.set_column_char('\t');
            for (name, value) in &card.properties {
                ui.properties.add(&browser_line(&[
                    (name.clone(), Some(muted()), false),
                    (cell_text(value).to_owned(), None, false),
                ]));
            }
            ui.relations.set_column_widths(&[26, 110, 210]);
            ui.relations.set_column_char('\t');
            for line in &card.relations {
                let arrow = if line.direction == "up" { "->" } else { "<-" };
                ui.relations.add(&browser_line(&[
                    (arrow.to_owned(), None, true),
                    (line.relation.replace('_', " "), Some(muted()), false),
                    (
                        format!("{}  {}", line.title, line.id),
                        Some(tone_colour(Tone::Blue)),
                        false,
                    ),
                ]));
                shown.relations.push(Some(line.id.clone()));
            }
            ui.history.set_column_widths(&[40, 40, 240]);
            ui.history.set_column_char('\t');
            for event in card.history.iter().take(20) {
                ui.history.add(&browser_line(&[
                    (event.position.to_string(), None, false),
                    (format!("v{}", event.version), None, false),
                    (event.command.clone(), None, false),
                ]));
            }
        }
    }
    let low = room::of(ui.window.w(), ui.window.h()).low;
    let row = if low { 20 } else { 24 };
    let across = if low && shown.forms.len() > 3 { 2 } else { 1 };
    ui.actions_box.begin();
    for (line, forms) in shown.forms.chunks(across).enumerate() {
        let buttons = Flex::default().row();
        for (place, form) in forms.iter().enumerate() {
            let mut button = Button::default().with_label(&form.label);
            button.set_label_size(if across > 1 { 11 } else { 12 });
            button.set_align(Align::Inside | Align::Clip);
            button.set_tooltip(&format!("{}: {}", form.label, form.template()));
            button.emit(sender, Msg::OpenForm(line * across + place));
        }
        // A lone button on the last line is as wide as the others.
        for _ in forms.len()..across {
            Frame::default();
        }
        buttons.end();
        ui.actions_box.fixed(&buttons, row);
    }
    if shown.forms.is_empty() {
        let mut none = label("(nothing to create here)", 12, false);
        none.set_label_color(muted());
        ui.actions_box.fixed(&none, 20);
    }
    Frame::default();
    ui.actions_box.end();
    // As tall as its buttons, so that the last one never lies over the history below.
    let buttons = shown.forms.len().div_ceil(across) as i32 * (row + ui.actions_box.pad());
    ui.panel
        .fixed(&ui.actions_box, buttons.max(if low { 64 } else { 140 }));
    ui.panel.layout();
}

/// The bar at the top: words beside the pictures where there is room, else the pictures
/// alone (their tooltips say what they do).
fn fit_bar(ui: &mut Ui, narrow: bool) {
    fn sized<W: WidgetExt>(top: &mut Flex, widget: &mut W, label: &str, width: i32) {
        widget.set_label(label);
        top.fixed(widget, width);
    }
    let pick = |wide: &'static str| if narrow { "" } else { wide };
    let width = |wide: i32, close: i32| if narrow { close } else { wide };
    if narrow {
        ui.brand.hide();
    } else {
        ui.brand.show();
    }
    let top = &mut ui.top;
    sized(top, &mut ui.home, pick("Home"), width(80, 34));
    // Where there is little room the Guide is a question mark.
    sized(
        top,
        &mut ui.guide,
        if narrow { "?" } else { "Guide" },
        width(56, 30),
    );
    top.fixed(&ui.slider, width(60, 46));
    sized(top, &mut ui.browser_menu, pick("Browser"), width(98, 52));
    sized(
        top,
        &mut ui.container_menu,
        pick("Container"),
        width(104, 52),
    );
    sized(top, &mut ui.settings, pick("Settings"), width(98, 34));
    top.fixed(&ui.menu_toggle, width(64, 52));
    top.fixed(&ui.view_toggle, width(98, 86));
    top.fixed(&ui.widen_toggle, width(68, 66));
    top.fixed(&ui.context_toggle, width(72, 64));
    top.layout();
    top.redraw();
}

/// The widths of the steps of the thread in a line of `room`: each as wide as its name
/// wants, and when they do not all fit, the long ones cut to one common width.
fn thread_widths(wanted: &[i32], room: i32) -> Vec<i32> {
    const LONGEST: i32 = 320;
    const SHORTEST: i32 = 40;
    let cut = |most: i32| {
        wanted
            .iter()
            .map(|width| (*width).min(most))
            .collect::<Vec<_>>()
    };
    let most = (SHORTEST..=LONGEST)
        .rev()
        .find(|most| cut(*most).iter().sum::<i32>() <= room)
        .unwrap_or(SHORTEST);
    cut(most)
}

/// The description of a page wraps to a second line where one is not enough.
fn fit_note(ui: &mut Ui) {
    fltk::draw::set_font(ui.note.label_font(), ui.note.label_size());
    let (text, _) = fltk::draw::measure(&ui.note.label(), false);
    let text = text.clamp(0, 100_000);
    // (A twentieth more than the measured width: lines break between words.)
    let wide = ui.note.w().max(1);
    let lines = ((text + text / 20 + wide - 1) / wide).clamp(1, 4);
    ui.note
        .set_align(Align::Left | Align::Inside | Align::Clip | Align::Wrap);
    ui.centre.fixed(&ui.note, 18 * lines);
    ui.centre.layout();
}

/// Shows the widgets of the easy view, of the full view or of the terminal view, and of the
/// full view the columns that are not hidden.
fn show_view(ui: &mut Ui, state: &ViewState) {
    let level = state.level;
    let simple = friendliness::easy_view(level);
    let terminal = friendliness::terminal(level);
    fn visible(widget: &mut impl WidgetExt, on: bool) {
        if on {
            widget.show();
        } else {
            widget.hide();
        }
    }
    visible(&mut ui.easy.root, simple);
    visible(&mut ui.body, !simple && !terminal);
    let menu_shown = !simple && !terminal && !state.menu_hidden;
    visible(&mut ui.left, menu_shown);
    visible(&mut ui.side, menu_shown);
    visible(&mut ui.middle, !terminal);
    let room = room::of(ui.window.w(), ui.window.h());
    // The cartoon does not depend on the work: it is there in every view, but in a low window
    // the columns of the full view need its corner.
    let cartoon_shown = ui.cartoon.fill(
        (state.cartoons && (simple || terminal || !room.low))
            .then(|| open_eqms_demo::cartoons::cartoon_for(state.cartoon)),
    );
    visible(&mut ui.corner, cartoon_shown);
    let console_shown = !simple && friendliness::command_line(level);
    visible(&mut ui.console, console_shown);
    visible(&mut ui.bottom, cartoon_shown || console_shown);
    ui.middle
        .fixed(&ui.side, if room.narrow { 220 } else { 250 });
    ui.side.layout();
    ui.middle.layout();
    visible(&mut ui.panel, !state.context_hidden);
    // About two thirds of the window, but never less than the normal width.
    let normal = if room.narrow { 300 } else { 360 };
    let wide = if state.context_wide {
        (ui.window.w() * 6 / 10).max(normal)
    } else {
        normal
    };
    ui.body.fixed(&ui.panel, wide);
    ui.workspace_box
        .fixed(&ui.context, if room.low { 80 } else { 140 });
    ui.panel
        .fixed(&ui.relations, if room.low { 54 } else { 100 });
    ui.panel.fixed(&ui.history, if room.low { 40 } else { 80 });
    ui.body.layout();
    // In the terminal view the output is the whole width above the band; the command line
    // stays in the band, beside the cartoon.
    if terminal
        != (ui.output.parent().map(|parent| parent.as_widget_ptr())
            == Some(ui.root.as_widget_ptr()))
    {
        if terminal {
            let at = ui.root.find(&ui.bottom);
            ui.root.insert(&ui.output, at);
        } else {
            ui.console.add(&ui.output);
        }
    }
    let band = match (cartoon_shown, terminal) {
        (true, _) => cartoon_panel::HEIGHT,
        (false, true) => 28,
        (false, false) if room.low => 60,
        (false, false) => 80,
    };
    ui.root.fixed(&ui.bottom, band);
    visible(&mut ui.timeline, !simple && friendliness::timeline(level));
    visible(&mut ui.command_row, console_shown);
    visible(&mut ui.output, console_shown);
    let full = !simple && !terminal;
    visible(&mut ui.search, full);
    visible(&mut ui.find, full);
    visible(&mut ui.past, full);
    visible(&mut ui.slider, full);
    for button in [&mut ui.menu_toggle, &mut ui.context_toggle] {
        visible(button, full);
    }
    // Wider or normal only means something while the panel is there.
    visible(&mut ui.widen_toggle, full && !state.context_hidden);
    let lit = |button: &mut Button, on: bool| {
        button.set_color(if on {
            tone_colour(Tone::Blue)
        } else {
            Color::BackGround
        });
        button.set_label_color(if on { Color::White } else { Color::Foreground });
        button.redraw();
    };
    lit(&mut ui.menu_toggle, !state.menu_hidden);
    lit(&mut ui.context_toggle, !state.context_hidden);
    lit(&mut ui.widen_toggle, state.context_wide);
    lit(&mut ui.terminal_toggle, terminal);
    ui.widen_toggle.set_label(if state.context_wide {
        "Narrower"
    } else {
        "Wider"
    });
    ui.view_toggle
        .set_label(if simple { "Full view" } else { "Simple view" });
    fit_bar(ui, room.narrow);
    if terminal
        && ui
            .output
            .buffer()
            .is_some_and(|buffer| buffer.text().is_empty())
    {
        show_output(
            ui,
            "Open-EQMS terminal. Type a command and press Enter; help lists them.",
        );
    }
    ui.top.layout();
    ui.root.layout();
}

/// The easy view's list narrowed to what is searched for. The buttons always act on a
/// line that is in the list.
/// The id of an area of the easy view, the home area for an index that is not one.
fn easy_area_id(index: usize) -> &'static str {
    open_eqms_demo::view_model::EASY_AREAS
        .get(index)
        .map_or("home", |(id, _)| id)
}

fn found_worksheet(demo: &mut DemoApp, state: &ViewState) -> Result<Worksheet, String> {
    let area = easy_area_id(state.easy_area);
    let mut sheet = demo.easy_area_sheet(area, state.easy_select.as_deref())?;
    if state.filter.trim().is_empty() {
        return Ok(sheet);
    }
    let mut table = sheet.table.filtered(&state.filter);
    let listed = table
        .rows
        .iter()
        .any(|row| Some(&row.id) == sheet.selected.as_ref());
    if !listed {
        match table.rows.first() {
            Some(first) => {
                sheet = demo.easy_area_sheet(area, Some(&first.id.clone()))?;
                table = sheet.table.filtered(&state.filter);
            }
            None => {
                sheet.hint = "Nothing matches: clear \"Find\" to see all lines.".to_owned();
                sheet.selected = None;
                sheet.detail = None;
                // In the risk list "New item" needs no line; the tasks of the others all do.
                for button in sheet
                    .buttons
                    .iter_mut()
                    .skip(usize::from(state.easy_area == 1))
                {
                    button.form = None;
                    button.suggested = false;
                }
            }
        }
    }
    sheet.table = table;
    Ok(sheet)
}

fn refresh(ui: &mut Ui, sender: app::Sender<Msg>, demo: &mut DemoApp, state: &ViewState) -> Shown {
    let shown = draw(ui, sender, demo, state);
    // What is cut for want of room says itself in full under the pointer.
    for frame in [
        &mut ui.title,
        &mut ui.card_title,
        &mut ui.kpis,
        &mut ui.layer_title,
    ] {
        let label = frame.label();
        frame.set_tooltip(&label);
    }
    shown
}

fn draw(ui: &mut Ui, sender: app::Sender<Msg>, demo: &mut DemoApp, state: &ViewState) -> Shown {
    show_view(ui, state);
    ui.ai_lead.set_checked(demo.ai_lead());
    if state.simple {
        ui.status.set_label("");
        ui.status.set_label_color(Color::Foreground);
        let mut shown = Shown::default();
        if ui.easy.find.value() != state.filter {
            ui.easy.find.set_value(&state.filter);
        }
        match found_worksheet(demo, state) {
            Ok(worksheet) => {
                // In a low window the charts need the corner of the cartoon.
                if room::of(ui.window.w(), ui.window.h()).low && !worksheet.charts.is_empty() {
                    ui.bottom.hide();
                    ui.root.layout();
                }
                let news = (state.easy_area == 0).then(|| demo.buzz_news(4, state.cartoon));
                shown.easy = ui
                    .easy
                    .fill(sender, &worksheet, state.easy_area, news.as_deref());
            }
            Err(error) => {
                ui.status.set_label(&plain(&error));
                ui.status.set_label_color(tone_colour(Tone::Red));
            }
        }
        ui.window.redraw();
        return shown;
    }
    let (start, workspace) = build(demo, state);
    let at = state.at_text();
    let last_position = demo.history_last_position();
    let mut shown = Shown::default();

    ui.slider.set_range(1.0, last_position.max(1) as f64);
    match state.at {
        Some(at) => {
            ui.slider.activate();
            ui.slider.set_value(at as f64);
        }
        None => {
            ui.slider.deactivate();
            ui.slider.set_value(last_position as f64);
        }
    }
    ui.past.set_checked(state.at.is_some());
    ui.ai_lead.set_checked(demo.ai_lead());

    match &state.search {
        Some(text) => {
            ui.objects_heading.set_label("Search results");
            ui.clear_search.show();
            let found = demo.workspace_search(text, at.as_deref());
            fill_objects(ui, &found, state, &mut shown);
        }
        None => {
            ui.objects_heading.set_label("Objects");
            ui.clear_search.hide();
            fill_objects(ui, &start, state, &mut shown);
        }
    }

    ui.thread_row.clear();
    ui.tabs_row.clear();
    ui.context.clear();
    ui.layer.clear();
    ui.status.set_label("");
    ui.status.set_label_color(Color::Foreground);
    ui.note.set_label("");
    ui.note.set_label_color(Color::Foreground);
    ui.layer_title.set_label("");
    ui.kpis.set_label("");
    {
        let mut data = ui.timeline_data.borrow_mut();
        data.events.clear();
        data.recent = false;
        data.last = last_position;
        data.at = state.at;
    }

    let counts = demo.menu_counts();
    fill_menu(ui, state, &mut shown, &counts);
    if state.page.is_some() {
        ui.workspace_box.hide();
        ui.page_find.show();
        ui.page_scroll.show();
    } else {
        ui.page_find.hide();
        ui.page_scroll.hide();
        ui.page_box.clear();
        ui.workspace_box.show();
    }
    ui.centre.layout();

    match workspace.as_ref().filter(|_| state.page.is_none()) {
        None if state.page.is_some() => {
            if let Some(Ok(workspace)) = &workspace {
                ui.timeline_data.borrow_mut().events = workspace.timeline.clone();
            }
            fill_page(ui, sender, demo, state, &mut shown);
            if ui.timeline_data.borrow().events.is_empty() {
                let mut data = ui.timeline_data.borrow_mut();
                data.events = demo.recent_changes(RECENT_CHANGES);
                data.recent = true;
            }
        }
        None => {
            {
                let mut data = ui.timeline_data.borrow_mut();
                data.events = demo.recent_changes(RECENT_CHANGES);
                data.recent = true;
            }
            ui.title.set_label("Pick an object on the left");
            ui.note.set_label(
                "It becomes the centre: the thread down to it, everything it is linked to, and its layers.",
            );
        }
        Some(Err(error)) => {
            ui.title.set_label("This object cannot be shown");
            ui.status.set_label(&plain(error));
            ui.status.set_label_color(tone_colour(Tone::Red));
        }
        Some(Ok(workspace)) => {
            ui.title.set_label(&format!(
                "{}    ({} {})",
                workspace.title, workspace.object_type, workspace.object_id
            ));
            if let Some(at) = &workspace.as_of {
                ui.note
                    .set_label(&format!("Past state: as of history position {at}"));
                ui.note.set_label_color(tone_colour(Tone::Orange));
            }
            ui.timeline_data.borrow_mut().events = workspace.timeline.clone();

            ui.thread_row.begin();
            let mut thread_label = Frame::default().with_label("Thread:");
            thread_label.set_label_size(13);
            ui.thread_row.fixed(&thread_label, 56);
            let widths = thread_widths(
                &workspace
                    .thread
                    .iter()
                    .map(|step| step.title.chars().count() as i32 * 8 + 20)
                    .collect::<Vec<_>>(),
                ui.centre.w() - 64 - (workspace.thread.len() as i32 + 1) * ui.thread_row.pad(),
            );
            for (index, step) in workspace.thread.iter().enumerate() {
                let mut button = Button::default().with_label(&plain(&step.title));
                // A cut name shows its beginning.
                button.set_align(if widths[index] < step.title.chars().count() as i32 * 8 {
                    Align::Left | Align::Inside | Align::Clip
                } else {
                    Align::Inside | Align::Clip
                });
                button.set_label_size(13);
                button.set_tooltip(&format!("{} ({})", step.title, step.id));
                if step.id == workspace.object_id {
                    button.set_label_font(Font::HelveticaBold);
                    button.set_frame(FrameType::FlatBox);
                } else {
                    button.set_label_color(tone_colour(Tone::Blue));
                    button.emit(sender, Msg::ThreadStep(index));
                }
                ui.thread_row.fixed(&button, widths[index]);
                shown.thread.push(step.id.clone());
            }
            Frame::default();
            ui.thread_row.end();
            ui.thread_row.layout();

            ui.tabs_row.begin();
            fltk::draw::set_font(Font::Helvetica, 12);
            let widest = workspace
                .layers
                .iter()
                .map(|tab| {
                    fltk::draw::measure(&format!("{} ({})", tab.title, tab.count), false).0 + 8
                })
                .max()
                .unwrap_or(0)
                // No tab is wider than this, whatever the measure says (it can say anything
                // while another thread measures, as tests do).
                .clamp(0, 300);
            let room = ui.centre.w().max(widest);
            let lines = (2..workspace.layers.len().max(3))
                .find(|lines| workspace.layers.len().div_ceil(*lines) as i32 * (widest + 2) <= room)
                .unwrap_or(2);
            ui.workspace_box.fixed(&ui.tabs_row, lines as i32 * 27);
            let per_line = workspace.layers.len().div_ceil(lines).max(1);
            let mut line = Flex::default().row();
            line.set_pad(2);
            for (index, tab) in workspace.layers.iter().enumerate() {
                if index > 0 && index % per_line == 0 {
                    line.end();
                    line = Flex::default().row();
                    line.set_pad(2);
                }
                let mut button =
                    Button::default().with_label(&format!("{} ({})", tab.title, tab.count));
                button.set_label_size(12);
                if tab.id == workspace.active_layer {
                    button.set_color(tone_colour(Tone::Blue));
                    button.set_label_color(Color::White);
                }
                if tab.available {
                    button.emit(sender, Msg::LayerTab(index));
                } else {
                    button.deactivate();
                    button.set_tooltip("No content in the demo yet");
                }
                shown.tabs.push(tab.id.to_owned());
            }
            // The last line is as wide per tab as the others.
            for _ in workspace.layers.len()..workspace.layers.len().div_ceil(per_line) * per_line {
                Frame::default();
            }
            line.end();
            ui.tabs_row.end();
            ui.workspace_box.layout();
            ui.tabs_row.layout();

            shown.context = fill_table(&mut ui.context, &workspace.context);

            let page = &workspace.layer;
            let heading = format!("{}  -  {}", page.title, page.description);
            ui.layer_title.set_label(&heading);
            ui.layer_title.set_tooltip(&heading);
            ui.kpis.set_label(
                &page
                    .kpis
                    .iter()
                    .map(|kpi| format!("{}: {}", kpi.label, kpi.value))
                    .collect::<Vec<_>>()
                    .join("     "),
            );
            shown.layer = match page.tables.first() {
                Some(table) => fill_table(&mut ui.layer, table),
                None => Vec::new(),
            };
            for finding in &page.findings {
                if let Some(hint) = finding.hint() {
                    ui.layer.add(&format!("@C{}@.{hint}", muted().bits()));
                    continue;
                }
                ui.layer.add(&format!(
                    "@C{}@b@.FINDING: {} ({})",
                    tone_colour(Tone::Red).bits(),
                    finding.title,
                    finding.items.len()
                ));
                for item in &finding.items {
                    ui.layer.add(&format!("@.    {item}"));
                }
            }
            ui.status.set_label(
                "Click an object to see it on the right; click one in Context or the thread to centre on it.",
            );
        }
    }

    // The context panel: the inspected object, else the centre, else what can be created.
    // On a page the centre is not what is looked at, and a selection need not be an object.
    let card_id = state
        .inspect
        .clone()
        .or_else(|| state.centre.clone().filter(|_| state.page.is_none()));
    match card_id
        .as_deref()
        .map(|id| demo.object_card_at(id, at.as_deref()))
        .filter(|card| card.is_ok() || state.page.is_none())
    {
        Some(Ok(card)) => {
            shown.forms = card.actions.clone();
            fill_card(ui, sender, Some(&card), &mut shown);
        }
        Some(Err(error)) => {
            fill_card(ui, sender, None, &mut shown);
            ui.card_id.set_label(&plain(&error));
            ui.card_id.set_label_color(tone_colour(Tone::Red));
        }
        None => {
            shown.forms = demo
                .workspace_start_forms(at.as_deref())
                .unwrap_or_default();
            shown.forms.retain(|form| {
                open_eqms_demo::actions::start_form_belongs(state.page.as_deref(), &form.verb)
            });
            fill_card(ui, sender, None, &mut shown);
        }
    }
    if state.inspect.is_some() && (state.page.is_some() || state.inspect != state.centre) {
        ui.centre_button.activate();
    } else {
        ui.centre_button.deactivate();
    }
    if state.inspect.is_some() {
        ui.close_button.activate();
    } else {
        ui.close_button.deactivate();
    }
    ui.timeline.redraw();
    ui.window.redraw();
    shown
}

fn open_in_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = std::process::Command::new("rundll32");
        command.args(["url.dll,FileProtocolHandler", url]);
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = std::process::Command::new("open");
        command.arg(url);
        command
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut command = {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(url);
        command
    };
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("could not start a browser: {error}"))
}

fn show_output(ui: &mut Ui, text: &str) {
    if let Some(buffer) = ui.output.buffer().as_mut() {
        buffer.set_text(text);
    }
}

/// The file that keeps the settings between runs: `OPEN_EQMS_SETTINGS`, else a file beside
/// the journal's default place.
fn settings_path() -> std::path::PathBuf {
    std::env::var_os("OPEN_EQMS_SETTINGS")
        .filter(|value| !value.is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("open-eqms-desktop.settings"))
}

/// The file a failure is written into, beside the journal. A window has no console, so
/// without it there would be nothing to say what happened.
fn crash_file(journal: &std::path::Path) -> std::path::PathBuf {
    journal.with_extension("crash.txt")
}

fn write_crash(file: &std::path::Path, what: &str) {
    use std::io::Write;
    if let Ok(mut out) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
    {
        let _ = writeln!(out, "Open-EQMS {}: {what}", env!("CARGO_PKG_VERSION"));
    }
}

fn main() {
    let crashes = crash_file(Journal::from_env().path());
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |what| {
        write_crash(&crashes, &what.to_string());
        before(what);
    }));
    let fltk_app = app::App::default().with_scheme(app::Scheme::Gtk);
    let (sender, receiver) = app::channel::<Msg>();

    let mut demo = DemoApp::new();
    let journal = Journal::from_env();
    // Said at once, not only when the first thing is entered.
    let problem = match session::replay_journal(&mut demo, &journal) {
        Err(problem) => Some(problem),
        Ok(()) => {
            let mut told = open_eqms_demo::kept::open(&mut demo, &journal);
            told.extend(journal.check_writable().err());
            (!told.is_empty()).then(|| told.join("; "))
        }
    };

    let mut controller = controller::Controller::new(
        sender,
        demo,
        journal,
        Box::new(form_dialog::ask),
        Box::new(open_in_browser),
    );
    let settings = settings_path();
    if let Ok(text) = std::fs::read_to_string(&settings) {
        controller.state.cartoons = friendliness::cartoons_from_settings(&text);
        if let Some(level) = friendliness::from_settings(&text) {
            controller.set_level(level);
        }
        controller.redraw();
    }
    controller.settings_file = Some(settings);
    controller.connections_file = Some(open_eqms_demo::connections::file());
    // No larger than the screen the pointer is on, however much that screen is enlarged.
    let (mouse_x, mouse_y) = app::get_mouse();
    let screen = app::screen_num(mouse_x, mouse_y);
    let work = app::screen_work_area(screen);
    let (x, y, w, h) = room::opening(work);
    let (least_w, least_h) = room::smallest(work);
    controller.ui.window.size_range(least_w, least_h, 0, 0);
    // (Without its screen named, FLTK would move a new window to the pointer instead.)
    controller.ui.window.set_screen_num(screen);
    controller.ui.window.resize(x, y, w, h);
    controller.redraw();
    controller.ui.window.show();
    // Another cartoon every so often, whatever is being done.
    app::add_timeout3(cartoon_panel::EVERY, move |handle| {
        sender.send(Msg::NextCartoon);
        app::repeat_timeout3(cartoon_panel::EVERY, handle);
    });
    if let Some(problem) = problem {
        controller.set_status(&problem);
    }
    // The connections are looked at when the time set for it has passed.
    app::add_timeout3(60.0, move |handle| {
        sender.send(Msg::AutoFetch);
        app::repeat_timeout3(60.0, handle);
    });

    loop {
        // While the HTML server runs, wake up regularly to answer the browser.
        let running = if controller.serving() {
            app::wait_for(0.05).is_ok() && controller.ui.window.shown()
        } else {
            fltk_app.wait()
        };
        // A cartoon window left open does not keep the program running.
        if !running || !controller.ui.window.shown() {
            break;
        }
        controller.poll_server();
        while let Some(msg) = receiver.recv() {
            controller.handle(msg);
        }
    }
}

/// Runs one command line typed in the window, exactly as the shell would: through the CLI,
/// recorded in the same journal when it changes state. Returns the text to show and whether
/// the command succeeded.
fn run_line(app: &mut DemoApp, journal: &Journal, line: &str) -> (String, bool) {
    session::run_line(app, journal, line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thread_shares_its_line() {
        assert_eq!(thread_widths(&[60, 100, 400], 800), [60, 100, 320]);
        assert_eq!(thread_widths(&[60, 200, 300], 360), [60, 150, 150]);
        assert_eq!(thread_widths(&[60, 60], 10), [40, 40]);
    }

    #[test]
    fn page_rows_lead_to_the_page_the_area_or_the_record() {
        let mut state = ViewState {
            page: Some("home".to_owned()),
            ..ViewState::default()
        };
        // An attention row names the page that explains it.
        state.follow_row(page_view::RowClick {
            id: "q-0017".to_owned(),
            link: menu::page_link("page pfmea --select=q-0017"),
        });
        assert_eq!(state.page.as_deref(), Some("pfmea"));
        assert_eq!(state.page_select.as_deref(), Some("q-0017"));
        assert_eq!(state.inspect.as_deref(), Some("q-0017"));
        // An ordinary row is selected and inspected where it is.
        state.follow_row(page_view::RowClick {
            id: "q-0018".to_owned(),
            link: None,
        });
        assert_eq!(state.page.as_deref(), Some("pfmea"));
        assert_eq!(state.page_select.as_deref(), Some("q-0018"));
        // A "findings by menu area" row opens the area.
        state.follow_row(page_view::RowClick {
            id: "Risks".to_owned(),
            link: None,
        });
        assert_eq!(state.page.as_deref(), Some("riskmatrix"));
        assert_eq!(state.page_select, None);
        // Centring on an object leaves the page for the workspace.
        state.centre_on("q-0012");
        assert_eq!(state.page, None);
    }

    #[test]
    fn timeline_positions_spread_across_the_strip() {
        assert_eq!(timeline_x(1, 10, 0, 124), 12);
        assert_eq!(timeline_x(10, 10, 0, 124), 112);
        assert_eq!(timeline_x(1, 1, 0, 100), 50);
    }

    #[test]
    fn a_failure_is_written_beside_the_journal() {
        let journal =
            std::env::temp_dir().join(format!("open-eqms-crash-{}.journal", std::process::id()));
        let file = crash_file(&journal);
        assert!(file.to_string_lossy().ends_with(".crash.txt"));
        let _ = std::fs::remove_file(&file);
        write_crash(&file, "first");
        write_crash(&file, "second");
        let text = std::fs::read_to_string(&file).unwrap();
        assert_eq!(text.lines().count(), 2, "{text}");
        assert!(text.contains("second"), "{text}");
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn window_commands_run_through_the_journal_like_the_shell() {
        let path = std::env::temp_dir().join(format!(
            "open-eqms-desktop-test-{}.journal",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let journal = Journal::at(path.clone());
        let mut app = DemoApp::new();

        let (text, ok) = run_line(&mut app, &journal, "define-level System 1");
        assert!(ok, "{text}");
        assert!(text.contains("created quality.structure_level q-0001"));
        let (text, ok) = run_line(&mut app, &journal, "add-subject \"<name>\" System");
        assert!(!ok && text.contains("placeholder"), "{text}");
        let (text, ok) = run_line(&mut app, &journal, "run-demo");
        assert!(
            !ok && text.contains("cannot run inside the window"),
            "{text}"
        );

        // A filled-in form is an ordinary journaled command.
        let card = app.object_card_at("q-0001", None).unwrap();
        let line = card.actions[0]
            .command_line(&["Cooling line".to_owned()])
            .unwrap();
        assert_eq!(line, "add-subject \"Cooling line\" System");
        let (text, ok) = run_line(&mut app, &journal, &line);
        assert!(ok, "{text}");

        // The changes are in the journal: a fresh app replays them.
        let mut replayed = DemoApp::new();
        session::replay_journal(&mut replayed, &journal).unwrap();
        let workspace = replayed.workspace_at("q-0001", None, None, None).unwrap();
        assert_eq!(workspace.title, "System");
        assert_eq!(workspace.actions[0].template(), "add-subject <name> System");
        assert!(replayed
            .object_card_at("q-0002", None)
            .unwrap()
            .relations
            .iter()
            .any(|line| line.id == "q-0001"));
        let _ = std::fs::remove_file(&path);
    }
}
