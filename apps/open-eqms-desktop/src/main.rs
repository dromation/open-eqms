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

mod controller;
mod easy_view;
mod form_dialog;
mod friendliness;
mod html_server;
mod menu;
mod page_view;
mod settings_dialog;
#[cfg(test)]
mod snapshot;

use fltk::{
    app,
    browser::HoldBrowser,
    button::{Button, CheckButton},
    draw,
    enums::{Align, Color, Event, Font, FrameType},
    frame::Frame,
    group::Flex,
    image::{PngImage, SvgImage},
    input::Input,
    menu::{MenuButton, MenuFlag},
    prelude::*,
    text::{TextBuffer, TextDisplay},
    valuator::HorNiceSlider,
    window::Window,
};
use open_eqms_demo::brand;
use open_eqms_demo::cli;
use open_eqms_demo::icons;
use open_eqms_demo::journal::Journal;
use open_eqms_demo::scenario::DemoApp;
use open_eqms_demo::session;
use open_eqms_demo::view_model::{
    ActionForm, Cell, ObjectCard, ObjectWorkspace, Page, Table, TimelineEvent, Tone, Worksheet,
};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Debug)]
enum Msg {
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
    OpenHtmlVersion,
    OpenContainer,
    OpenSettings,
    EasyArea(usize),
    SaveContainer,
    RunCommand,
    MenuRow(i32),
    PageRow(usize, i32),
    PageAction(usize),
    /// Between the easy view and the full view.
    ToggleView,
    /// The home page: the command center, in the full view.
    Home,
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
    /// Exact-match search text; the objects list shows its results while set.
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
    /// Only the rows containing this text are listed.
    pub filter: String,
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
    let mut widths = table
        .columns
        .iter()
        .map(|column| column.chars().count() + 2)
        .collect::<Vec<_>>();
    for row in &table.rows {
        for (index, cell) in row.cells.iter().enumerate() {
            if let Some(width) = widths.get_mut(index) {
                // A status is drawn in brackets and bold, which takes more room.
                let extra = if matches!(cell, Cell::Pill(..)) { 4 } else { 2 };
                *width = (*width).max(cell_text(cell).chars().count() + extra);
            }
        }
    }
    // Capitals are wider than the average letter.
    let capitals = |index: usize| {
        table
            .rows
            .iter()
            .filter_map(|row| row.cells.get(index))
            .map(|cell| {
                cell_text(cell)
                    .chars()
                    .filter(|character| character.is_uppercase())
                    .count()
            })
            .max()
            .unwrap_or(0)
    };
    let pixel_widths = widths
        .iter()
        .enumerate()
        .map(|(index, chars)| (*chars as i32 * 7 + capitals(index) as i32 * 2 + 10).min(420))
        .collect::<Vec<_>>();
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
    command_row: Flex,
    easy: easy_view::EasyWidgets,
    view_toggle: Button,
    find: Button,
    search: Input,
    past: CheckButton,
    slider: HorNiceSlider,
    status: Frame,
    objects_heading: Frame,
    objects: HoldBrowser,
    clear_search: Button,
    menu: HoldBrowser,
    centre: Flex,
    workspace_box: Flex,
    page_box: Flex,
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
        .with_size(1360, 860)
        .with_label("Open-EQMS");
    set_window_icon(&mut window);
    let mut root = Flex::default_fill().column();
    root.set_margin(6);
    root.set_pad(6);

    let mut top = Flex::default().row();
    let mut logo = Frame::default();
    logo.set_image(official_logo(30));
    top.fixed(&logo, 34);
    let name = label("Open-EQMS", 17, true);
    top.fixed(&name, 110);
    let mut home = Button::default().with_label("Home");
    home.set_tooltip("The home page: what needs attention, and where to go from there");
    home.emit(sender, Msg::Home);
    with_icon(&mut home, "home");
    top.fixed(&home, 90);
    let mut search = Input::default();
    search.set_tooltip("Identity (q-0012) or exact name; Enter to search");
    search.set_trigger(fltk::enums::CallbackTrigger::EnterKeyAlways);
    search.emit(sender, Msg::Search);
    top.fixed(&search, 260);
    let mut find = Button::default().with_label("Search");
    find.emit(sender, Msg::Search);
    with_icon(&mut find, "magnifier");
    top.fixed(&find, 92);
    label("", 12, false);
    let mut past = CheckButton::default().with_label("Past state");
    past.set_callback(move |button| sender.send(Msg::Past(button.is_checked())));
    top.fixed(&past, 100);
    let mut slider = HorNiceSlider::default();
    slider.set_step(1.0, 1);
    slider.deactivate();
    slider.set_callback(move |slider| sender.send(Msg::At(slider.value().round() as u64)));
    top.fixed(&slider, 130);
    let mut browser = MenuButton::default().with_label("Browser");
    browser.set_tooltip("Show Open-EQMS in your browser");
    browser.add_emit(
        "This view, live data",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::OpenInBrowser,
    );
    browser.add_emit(
        "EQMS browser (HTML version)",
        fltk::enums::Shortcut::None,
        MenuFlag::Normal,
        sender,
        Msg::OpenHtmlVersion,
    );
    with_icon(&mut browser, "link");
    top.fixed(&browser, 120);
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
    with_icon(&mut container, "cube");
    top.fixed(&container, 120);
    let mut settings = Button::default().with_label("Settings");
    settings
        .set_tooltip("How friendly the window is: from everything typed to pictures and buttons");
    settings.emit(sender, Msg::OpenSettings);
    with_icon(&mut settings, "gear");
    top.fixed(&settings, 108);
    let mut view_toggle = Button::default();
    view_toggle.emit(sender, Msg::ToggleView);
    top.fixed(&view_toggle, 120);
    top.end();
    root.fixed(&top, 30);

    let easy = easy_view::EasyWidgets::build(sender);

    let mut body = Flex::default().row();
    body.set_pad(8);

    let mut left = Flex::default().column();
    let menu_heading = label("Menu", 15, true);
    left.fixed(&menu_heading, 24);
    let mut menu = HoldBrowser::default();
    menu.set_callback(move |browser| sender.send(Msg::MenuRow(browser.value())));
    let objects_heading = label("Objects", 15, true);
    left.fixed(&objects_heading, 24);
    let mut objects = HoldBrowser::default();
    objects.set_callback(move |browser| sender.send(Msg::ObjectRow(browser.value())));
    left.fixed(&objects, 190);
    let mut clear_search = Button::default().with_label("Clear search");
    clear_search.emit(sender, Msg::ClearSearch);
    left.fixed(&clear_search, 26);
    left.end();
    body.fixed(&left, 250);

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
    let mut page_box = Flex::default().column();
    page_box.set_pad(4);
    page_box.end();
    page_box.hide();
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

    let (timeline, timeline_data) = build_timeline(sender);
    root.fixed(&timeline, 48);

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
    command_row.fixed(&run, 90);
    command_row.end();
    root.fixed(&command_row, 28);
    let mut output = TextDisplay::default();
    output.set_buffer(TextBuffer::default());
    output.set_text_size(12);
    output.set_text_font(Font::Courier);
    root.fixed(&output, 46);
    let status = label("", 12, false);
    root.fixed(&status, 20);
    root.end();
    window.end();
    window.make_resizable(true);

    Ui {
        window,
        root,
        top,
        body,
        command_row,
        easy,
        view_toggle,
        find,
        search,
        past,
        slider,
        status,
        objects_heading,
        objects,
        clear_search,
        menu,
        centre,
        workspace_box,
        page_box,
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

/// A small picture before the label of a button, when the level of friendliness wants pictures
/// (always drawn here; the plainest level only hides the menu pictures).
fn with_icon<W: WidgetExt>(widget: &mut W, name: &str) {
    widget.set_image(icon(name, 16, icons::INK));
    widget.set_align(Align::ImageNextToText | Align::Inside);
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
                    "@.Nothing has exactly this identity or name."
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
const MENU_LINES_IN_VIEW: i32 = 18;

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
            _ => Some("more"),
        };
        if let Some(picture) = picture.filter(|_| friendliness::menu_pictures(state.level)) {
            let ink = if matches!(line.target, menu::MenuTarget::Empty(_)) {
                "#8a8a8a"
            } else {
                icons::INK
            };
            ui.menu.set_icon(index as i32 + 1, icon(picture, 16, ink));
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
            ui.note.set_label(&match &at {
                Some(at) => format!("Past state: as of history position {at}"),
                None => page.description.clone(),
            });
            if at.is_some() {
                ui.note.set_label_color(tone_colour(Tone::Orange));
            }
            shown.page = page_view::fill(
                &mut ui.page_box,
                sender,
                &page,
                state.page_select.as_deref(),
            );
            ui.status.set_label(
                "Click a row to inspect its record; a row that names a page opens that page.",
            );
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
    ui.actions_box.begin();
    for (index, form) in shown.forms.iter().enumerate() {
        let mut button = Button::default().with_label(&form.label);
        button.set_label_size(12);
        button.set_tooltip(&form.template());
        button.emit(sender, Msg::OpenForm(index));
        ui.actions_box.fixed(&button, 24);
    }
    if shown.forms.is_empty() {
        let mut none = label("(nothing to create here)", 12, false);
        none.set_label_color(muted());
        ui.actions_box.fixed(&none, 20);
    }
    Frame::default();
    ui.actions_box.end();
    ui.actions_box.layout();
}

/// Shows the widgets of the easy view or those of the full view.
fn show_view(ui: &mut Ui, level: u8) {
    let simple = friendliness::easy_view(level);
    fn visible(widget: &mut impl WidgetExt, on: bool) {
        if on {
            widget.show();
        } else {
            widget.hide();
        }
    }
    visible(&mut ui.easy.root, simple);
    visible(&mut ui.body, !simple);
    visible(&mut ui.timeline, !simple && friendliness::timeline(level));
    visible(
        &mut ui.command_row,
        !simple && friendliness::command_line(level),
    );
    visible(&mut ui.output, !simple && friendliness::command_line(level));
    visible(&mut ui.search, !simple);
    visible(&mut ui.find, !simple);
    visible(&mut ui.past, !simple);
    visible(&mut ui.slider, !simple);
    ui.view_toggle
        .set_label(if simple { "Full view" } else { "Simple view" });
    ui.top.layout();
    ui.root.layout();
}

/// The easy view's list narrowed to what is searched for. The buttons always act on a
/// line that is in the list.
/// The id of an area of the easy view, the risk list for an index that is not one.
fn easy_area_id(index: usize) -> &'static str {
    open_eqms_demo::view_model::EASY_AREAS
        .get(index)
        .map_or("risks", |(id, _)| id)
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
                    .skip(usize::from(state.easy_area == 0))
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
    show_view(ui, state.level);
    if state.simple {
        ui.status.set_label("");
        ui.status.set_label_color(Color::Foreground);
        let mut shown = Shown::default();
        if ui.easy.find.value() != state.filter {
            ui.easy.find.set_value(&state.filter);
        }
        match found_worksheet(demo, state) {
            Ok(worksheet) => shown.easy = ui.easy.fill(sender, &worksheet, state.easy_area),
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
        ui.page_box.show();
    } else {
        ui.page_find.hide();
        ui.page_box.hide();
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
            for (index, step) in workspace.thread.iter().enumerate() {
                let mut button = Button::default().with_label(&plain(&step.title));
                button.set_label_size(13);
                button.set_tooltip(&step.id);
                if step.id == workspace.object_id {
                    button.set_label_font(Font::HelveticaBold);
                    button.set_frame(FrameType::FlatBox);
                } else {
                    button.set_label_color(tone_colour(Tone::Blue));
                    button.emit(sender, Msg::ThreadStep(index));
                }
                let width = (step.title.chars().count() as i32 * 8 + 20).min(320);
                ui.thread_row.fixed(&button, width);
                shown.thread.push(step.id.clone());
            }
            Frame::default();
            ui.thread_row.end();
            ui.thread_row.layout();

            ui.tabs_row.begin();
            let per_line = workspace.layers.len().div_ceil(2).max(1);
            let mut line = Flex::default().row();
            line.set_pad(2);
            for (index, tab) in workspace.layers.iter().enumerate() {
                if index == per_line {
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
            // The second line is as wide per tab as the first.
            for _ in workspace.layers.len()..per_line * 2 {
                Frame::default();
            }
            line.end();
            ui.tabs_row.end();
            ui.tabs_row.layout();

            shown.context = fill_table(&mut ui.context, &workspace.context);

            let page = &workspace.layer;
            ui.layer_title
                .set_label(&format!("{}  -  {}", page.title, page.description));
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
                ui.layer.add(&format!(
                    "@C{}@b@.FINDING: {} {}",
                    tone_colour(Tone::Red).bits(),
                    finding.items.len(),
                    finding.title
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

fn main() {
    let fltk_app = app::App::default().with_scheme(app::Scheme::Gtk);
    let (sender, receiver) = app::channel::<Msg>();

    let mut demo = DemoApp::new();
    let journal = Journal::from_env();
    let problem = session::replay_journal(&mut demo, &journal).err();

    let mut controller = controller::Controller::new(
        sender,
        demo,
        journal,
        Box::new(form_dialog::ask),
        Box::new(open_in_browser),
    );
    let settings = settings_path();
    if let Some(level) = std::fs::read_to_string(&settings)
        .ok()
        .and_then(|text| friendliness::from_settings(&text))
    {
        controller.set_level(level);
        controller.redraw();
    }
    controller.settings_file = Some(settings);
    controller.ui.window.show();
    if let Some(problem) = problem {
        controller.set_status(&problem);
    }

    loop {
        // While the HTML server runs, wake up regularly to answer the browser.
        let running = if controller.serving() {
            app::wait_for(0.05).is_ok() && controller.ui.window.shown()
        } else {
            fltk_app.wait()
        };
        if !running {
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
    let args = match cli::split_command_line(line) {
        Ok(args) if !args.is_empty() => args,
        Ok(_) => {
            return (
                "Type a command, or use the Actions in the context panel.".to_owned(),
                false,
            )
        }
        Err(message) => return (message, false),
    };
    if has_placeholder(line) && cli::is_mutating(&args[0]) {
        return (
            "Fill in every <...> placeholder before running the command.".to_owned(),
            false,
        );
    }
    if matches!(args[0].as_str(), "run-demo" | "shell") {
        return (format!("{} cannot run inside the window.", args[0]), false);
    }
    let recorded = session::run_recorded(app, journal, &args);
    let mut text = format!(
        "> {line}\n{}{}",
        recorded.output.stdout, recorded.output.stderr
    );
    if let Some(error) = &recorded.journal_error {
        text.push_str(error);
        text.push('\n');
    }
    let ok = recorded.output.exit_code == 0 && recorded.journal_error.is_none();
    (text, ok)
}

/// A `<...>` placeholder from an action template: `<` then a word without spaces, then `>`.
/// Values such as `<= 30 s` are not placeholders.
fn has_placeholder(line: &str) -> bool {
    line.match_indices('<').any(|(start, _)| {
        let rest = &line[start + 1..];
        match rest.find('>') {
            Some(end) => end > 0 && !rest[..end].contains(char::is_whitespace),
            None => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_found_but_comparison_values_are_not() {
        assert!(has_placeholder(
            "add-action q-1 \"<title>\" --due=<YYYY-MM-DD>"
        ));
        assert!(has_placeholder("set-action-status q-1 <open|closed>"));
        assert!(!has_placeholder(
            "assign-characteristic q-1 q-2 --requirement=\"<= 30 s\""
        ));
        assert!(!has_placeholder(
            "assign-characteristic q-1 q-2 --requirement=\">= 55 HRC\""
        ));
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
