//! The Connections window: where the access data of a mailbox, of Microsoft 365 with its
//! SharePoint site and of a shared folder are entered, so that new content comes in by itself.

use crate::{label, set_window_icon};
use fltk::{
    app,
    button::{Button, CheckButton, ReturnButton},
    enums::{Align, Color},
    frame::Frame,
    group::Flex,
    input::{Input, SecretInput},
    prelude::*,
    window::Window,
};
use open_eqms_demo::connections::{Connections, Entered};
use std::cell::RefCell;
use std::rc::Rc;

/// What the person asked for when the window closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Save,
    /// Save and fetch now.
    Fetch,
    /// Save and start signing in to Microsoft.
    SignIn,
    /// The person has signed in on the page of Microsoft.
    FinishSignIn,
    /// Forget the passwords and sign-ins kept.
    Forget,
}

pub type Answer = Option<(Entered, Action)>;

fn section(column: &mut Flex, text: &str) {
    let heading = label(text, 14, true);
    column.fixed(&heading, 24);
}

/// A row with the name of a field on the left.
fn row(column: &mut Flex, name: &str) -> (Flex, Frame) {
    let line = Flex::default().row();
    let mut named = label(name, 12, false);
    named.set_align(Align::Left | Align::Inside | Align::Clip);
    column.fixed(&line, 26);
    (line, named)
}

fn field(column: &mut Flex, name: &str, value: &str, hint: &str) -> Input {
    let (mut line, named) = row(column, name);
    line.fixed(&named, 190);
    let mut input = Input::default();
    input.set_value(value);
    input.set_tooltip(hint);
    line.end();
    input
}

fn note(column: &mut Flex, text: &str, height: i32) {
    let mut frame = label(text, 11, false);
    frame.set_label_color(Color::from_rgb(100, 100, 100));
    frame.set_align(Align::Left | Align::Top | Align::Inside | Align::Wrap | Align::Clip);
    column.fixed(&frame, height);
}

/// The window, not yet shown, and where what was asked for will be.
pub fn build(connections: &Connections, status: &str) -> (Window, Rc<RefCell<Answer>>) {
    let shown = Entered::of(connections);
    fltk::group::Group::set_current(None::<&fltk::group::Group>);
    let mut dialog = Window::default()
        .with_size(640, 750)
        .with_label("Connections");
    set_window_icon(&mut dialog);
    dialog.make_modal(true);
    let mut column = Flex::default_fill().column();
    column.set_margin(14);
    column.set_pad(5);

    section(&mut column, "Mailbox (IMAP)");
    let server = field(
        &mut column,
        "Server",
        &shown.server,
        "for example imap.example.com; always encrypted",
    );
    let user = field(
        &mut column,
        "User name",
        &shown.user,
        "usually the e-mail address",
    );
    let (mut line, named) = row(&mut column, "Password or app password");
    line.fixed(&named, 190);
    let password = SecretInput::default();
    line.end();
    note(
        &mut column,
        if connections.mailbox.password.is_empty() {
            "Kept on this computer only, protected by your Windows account."
        } else {
            "A password is kept. Leave empty to keep it, or type a new one."
        },
        16,
    );
    let folder = field(
        &mut column,
        "Mail folder",
        &shown.folder,
        "empty means INBOX",
    );
    let sent = CheckButton::default().with_label("Also read the mail I sent");
    sent.set_checked(shown.sent);
    column.fixed(&sent, 22);
    let days = field(
        &mut column,
        "First look goes back (days)",
        &shown.days,
        "how far back the first fetch reads; a larger number reads again, nothing is doubled",
    );

    section(&mut column, "Microsoft 365 and SharePoint");
    note(
        &mut column,
        "Needs an application registered for your organisation (ask who looks after Microsoft 365). Your password is typed on Microsoft's page only, never here.",
        30,
    );
    let tenant = field(
        &mut column,
        "Directory (tenant)",
        &shown.tenant,
        "identity or domain of the organisation",
    );
    let client = field(
        &mut column,
        "Application (client) ID",
        &shown.client,
        "of the registered application",
    );
    let site = field(
        &mut column,
        "SharePoint site",
        &shown.site,
        "https://organisation.sharepoint.com/sites/name; may stay empty",
    );
    let mail = CheckButton::default().with_label("Read my mail");
    mail.set_checked(shown.mail);
    column.fixed(&mail, 24);
    let mut signing = Flex::default().row();
    let mut sign_in = Button::default().with_label("Sign in...");
    signing.fixed(&sign_in, 130);
    let mut signed_in = Button::default().with_label("I have signed in");
    signing.fixed(&signed_in, 150);
    let mut state = label(
        if connections.microsoft.token.is_empty() {
            "not signed in"
        } else {
            "signed in"
        },
        12,
        false,
    );
    state.set_align(Align::Left | Align::Inside | Align::Clip);
    signing.end();
    column.fixed(&signing, 28);

    section(
        &mut column,
        "Shared folder (SharePoint or OneDrive on this disk, a network folder)",
    );
    let watched = field(
        &mut column,
        "Folder",
        &shown.watched,
        "the whole path; only new and changed files are taken in",
    );
    let watched_mail =
        CheckButton::default().with_label("The folder holds e-mail (.eml or .msg files)");
    watched_mail.set_checked(shown.watched_mail);
    column.fixed(&watched_mail, 24);

    section(&mut column, "Automation");
    let every = field(
        &mut column,
        "Fetch every (minutes)",
        &shown.every,
        "while the program runs; 0 means only when asked",
    );

    let mut told = label(status, 12, false);
    told.set_align(Align::Left | Align::Top | Align::Inside | Align::Wrap | Align::Clip);
    told.set_tooltip(status);

    let mut buttons = Flex::default().row();
    let mut forget = Button::default().with_label("Forget passwords");
    buttons.fixed(&forget, 140);
    Frame::default();
    let mut close = Button::default().with_label("Close");
    buttons.fixed(&close, 90);
    let mut save = Button::default().with_label("Save");
    buttons.fixed(&save, 90);
    let mut fetch = ReturnButton::default().with_label("Fetch now");
    buttons.fixed(&fetch, 120);
    buttons.end();
    column.fixed(&buttons, 30);
    column.end();
    dialog.end();

    let result: Rc<RefCell<Answer>> = Rc::new(RefCell::new(None));
    let entered = move || Entered {
        server: server.value(),
        user: user.value(),
        password: password.value(),
        folder: folder.value(),
        sent: sent.is_checked(),
        days: days.value(),
        tenant: tenant.value(),
        client: client.value(),
        site: site.value(),
        mail: mail.is_checked(),
        watched: watched.value(),
        watched_mail: watched_mail.is_checked(),
        every: every.value(),
    };
    let entered = Rc::new(entered);
    for (button, action) in [
        (&mut sign_in, Action::SignIn),
        (&mut signed_in, Action::FinishSignIn),
        (&mut forget, Action::Forget),
        (&mut save, Action::Save),
    ] {
        let (entered, chosen, mut closing) = (entered.clone(), result.clone(), dialog.clone());
        button.set_callback(move |_| {
            *chosen.borrow_mut() = Some((entered(), action));
            closing.hide();
        });
    }
    let (chosen, mut closing) = (result.clone(), dialog.clone());
    fetch.set_callback(move |_| {
        *chosen.borrow_mut() = Some((entered(), Action::Fetch));
        closing.hide();
    });
    let mut cancelled = dialog.clone();
    close.set_callback(move |_| cancelled.hide());
    (dialog, result)
}

/// Shows the window until something is asked for (`Some`) or it is closed.
pub fn ask(connections: &Connections, status: &str) -> Answer {
    let (mut dialog, result) = build(connections, status);
    dialog.show();
    while dialog.shown() {
        if app::wait_for(0.05).is_err() {
            break;
        }
    }
    result.take()
}
