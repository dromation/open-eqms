//! Optional HTML view (ADR-0008): the same View Models as the window, drawn as plain HTML
//! with links and no scripts, so any browser on this computer can show them.
//!
//! The server listens on 127.0.0.1 only, on a port the system picks, and answers only paths
//! that start with a random token made when it starts, so other programs and users on the
//! same computer cannot guess the address. It is read-only: GET requests only, nothing it
//! serves changes data. It uses only the standard library and is polled from the window's
//! event loop on the UI thread, so it reads the same application state as the window.

use crate::{build, ViewState};
use open_eqms_demo::scenario::DemoApp;
use open_eqms_demo::view_model::{render_start_html, render_workspace_html};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub struct HtmlServer {
    listener: TcpListener,
    base: String,
    token: String,
}

fn random_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    (0..2)
        .map(|round| {
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_u128(nanos);
            hasher.write_u32(std::process::id());
            hasher.write_u8(round);
            format!("{:016x}", hasher.finish())
        })
        .collect()
}

/// Ids, layer names and positions are short ASCII words; anything else is refused.
fn plain_segment(segment: &str) -> Option<&str> {
    (!segment.is_empty()
        && segment.len() <= 64
        && segment
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_".contains(character)))
    .then_some(segment)
}

fn optional(segment: &str) -> Option<String> {
    (segment != "-").then(|| segment.to_owned())
}

impl HtmlServer {
    pub fn start() -> Result<Self, String> {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .map_err(|error| format!("could not start the HTML view: {error}"))?;
        listener
            .set_nonblocking(true)
            .map_err(|error| format!("could not start the HTML view: {error}"))?;
        let port = listener
            .local_addr()
            .map_err(|error| format!("could not start the HTML view: {error}"))?
            .port();
        Ok(Self {
            listener,
            base: format!("http://127.0.0.1:{port}"),
            token: random_token(),
        })
    }

    fn path_for(&self, state: &ViewState) -> String {
        let at = state
            .at
            .map(|position| position.to_string())
            .unwrap_or_else(|| "now".to_owned());
        if let Some(page) = &state.page {
            return format!(
                "/{}/{at}/p/{page}/{}",
                self.token,
                state.page_select.as_deref().unwrap_or("-")
            );
        }
        match &state.centre {
            None => format!("/{}/{at}/", self.token),
            Some(centre) => format!(
                "/{}/{at}/w/{centre}/{}/{}",
                self.token,
                state.layer.as_deref().unwrap_or("-"),
                state.select.as_deref().unwrap_or("-")
            ),
        }
    }

    /// The address of what the window shows now.
    pub fn url_for(&self, state: &ViewState) -> String {
        format!("{}{}", self.base, self.path_for(state))
    }

    /// Answers every request that is waiting, without blocking.
    pub fn poll(&mut self, app: &mut DemoApp) {
        while let Ok((stream, _)) = self.listener.accept() {
            let _ = self.answer(stream, app);
        }
    }

    fn parse(&self, path: &str) -> Option<ViewState> {
        let rest = path.strip_prefix('/')?.strip_prefix(self.token.as_str())?;
        let parts = rest
            .trim_matches('/')
            .split('/')
            .map(plain_segment)
            .collect::<Option<Vec<_>>>()?;
        let at = match parts.first()? {
            &"now" => None,
            position => Some(position.parse::<u64>().ok()?),
        };
        match parts.as_slice() {
            [_] => Some(ViewState {
                at,
                ..ViewState::default()
            }),
            [_, "w", centre, layer, select] => Some(ViewState {
                centre: Some((*centre).to_owned()),
                layer: optional(layer),
                select: optional(select),
                at,
                ..ViewState::default()
            }),
            [_, "p", page, select] => Some(ViewState {
                page: Some((*page).to_owned()),
                page_select: optional(select),
                at,
                ..ViewState::default()
            }),
            _ => None,
        }
    }

    fn answer(&self, stream: TcpStream, app: &mut DemoApp) -> std::io::Result<()> {
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut request_line = String::new();
        reader.read_line(&mut request_line)?;
        // Read and drop the headers.
        let mut header = String::new();
        while reader.read_line(&mut header)? > 2 {
            header.clear();
        }
        let mut words = request_line.split_whitespace();
        let (method, path) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
        let (status, body) = if method != "GET" {
            (
                "405 Method Not Allowed",
                "Only GET is supported.".to_owned(),
            )
        } else {
            match self.parse(path) {
                None => ("404 Not Found", "Not found.".to_owned()),
                Some(state) => ("200 OK", self.render(app, &state)),
            }
        };
        let mut stream = stream;
        write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\
             Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )?;
        stream.flush()
    }

    fn render(&self, app: &mut DemoApp, state: &ViewState) -> String {
        let at = state.at;
        let home = self.path_for(&ViewState {
            at,
            ..ViewState::default()
        });
        let href = |object: &str, layer: Option<&str>, select: Option<&str>| {
            self.path_for(&ViewState {
                centre: Some(object.to_owned()),
                layer: layer.map(str::to_owned),
                select: select.map(str::to_owned),
                at,
                ..ViewState::default()
            })
        };
        if let Some(id) = &state.page {
            let at = at.map(|position| position.to_string());
            return match app.page_at(id, state.page_select.as_deref(), at.as_deref()) {
                Ok(page) => render_start_html(&page, &home, &href),
                Err(error) => error_page(&error, &home),
            };
        }
        let (start, workspace) = build(app, state);
        match (workspace, start) {
            (Some(Ok(workspace)), _) => render_workspace_html(&workspace, &home, &href),
            (Some(Err(error)), _) | (None, Err(error)) => error_page(&error, &home),
            (None, Ok(page)) => render_start_html(&page, &home, &href),
        }
    }
}

fn error_page(error: &str, home: &str) -> String {
    format!(
        "<!DOCTYPE html><meta charset=\"utf-8\"><title>Open-EQMS</title><p>{}</p><p><a href=\"{home}\">Objects</a></p>",
        error.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_eqms_demo::cli;
    use std::io::Read;

    const DATA: &str = r#"define-level System 1
add-subject "Cooling line" System
define-characteristic "Water temperature" --kind=process --value-space=quantitative --unit=C
assign-characteristic q-0003 q-0002 --role=controlled --requirement="20-30 C"
add-failure-mode q-0004 "Temperature too high" --effect="Soft <parts>" --effect-level=end --severity=7"#;

    fn app() -> DemoApp {
        let mut app = DemoApp::new();
        for line in DATA.lines() {
            let output = cli::run_command(&mut app, &cli::split_command_line(line).unwrap());
            assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
        }
        app
    }

    /// Sends one request from another thread while this thread polls the server.
    fn fetch(server: &mut HtmlServer, app: &mut DemoApp, request: String) -> String {
        let address = server.base.trim_start_matches("http://").to_owned();
        let client = std::thread::spawn(move || {
            let mut stream = TcpStream::connect(address).unwrap();
            stream.write_all(request.as_bytes()).unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).unwrap();
            response
        });
        while !client.is_finished() {
            server.poll(app);
            std::thread::sleep(Duration::from_millis(5));
        }
        client.join().unwrap()
    }

    fn get(server: &mut HtmlServer, app: &mut DemoApp, path: &str) -> String {
        fetch(
            server,
            app,
            format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n"),
        )
    }

    #[test]
    fn serves_the_workspace_as_html_behind_a_token() {
        let mut app = app();
        let mut server = HtmlServer::start().unwrap();
        assert!(server.base.starts_with("http://127.0.0.1:"));

        let state = ViewState {
            centre: Some("q-0004".to_owned()),
            layer: Some("fmea".to_owned()),
            select: Some("q-0005".to_owned()),
            at: None,
            ..ViewState::default()
        };
        let path = server.path_for(&state);
        assert_eq!(server.parse(&path), Some(state));

        let token = server.token.clone();
        let page = get(&mut server, &mut app, &path);
        assert!(page.starts_with("HTTP/1.1 200 OK"), "{page}");
        assert!(page.contains("Water temperature @ Cooling line"));
        assert!(page.contains("class=\"on\">FMEA (1)"));
        assert!(page.contains("Soft &lt;parts&gt;"), "data is escaped");
        assert!(page.contains("Inspect q-0005"));
        assert!(!page.contains("<script"), "no scripts");

        let start = get(&mut server, &mut app, &format!("/{}/now/", token));
        assert!(start.contains("Cooling line"));
        let past = get(&mut server, &mut app, &format!("/{}/2/w/q-0004/-/-", token));
        assert!(
            past.contains("q-0004 is not a quality.assignment"),
            "{past}"
        );

        // A menu page is served too, with its selection and past state.
        let page_state = ViewState {
            page: Some("pfmea".to_owned()),
            ..ViewState::default()
        };
        let path = server.path_for(&page_state);
        assert_eq!(server.parse(&path), Some(page_state));
        let served = get(&mut server, &mut app, &path);
        assert!(served.contains("<h2>PFMEA</h2>"), "{served}");
        let home_page = get(&mut server, &mut app, &format!("/{}/now/p/home/-", token));
        assert!(home_page.contains("<h2>Command center</h2>"), "{home_page}");
        let unknown = get(&mut server, &mut app, &format!("/{}/now/p/nope/-", token));
        assert!(unknown.contains("page nope is not built yet"), "{unknown}");

        let wrong_token = get(&mut server, &mut app, "/0000/now/");
        assert!(wrong_token.starts_with("HTTP/1.1 404"));
        let odd = get(&mut server, &mut app, &format!("/{}/now/w/<x>/-/-", token));
        assert!(odd.starts_with("HTTP/1.1 404"));
        let post = fetch(
            &mut server,
            &mut app,
            format!("POST /{}/now/ HTTP/1.1\r\n\r\n", token),
        );
        assert!(post.starts_with("HTTP/1.1 405"));
    }
}
