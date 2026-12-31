//! The whole application in one HTML file: every page as the application shows it, the left
//! menu in its groups, the side columns that hide and show, and the container itself
//! inside the file as a download link, so one file holds the data and its views. The file
//! has no script (the pages switch with the address, the columns with check boxes), needs no
//! server and no network, and the application takes it in again with `import-container`.

use crate::brand::{base64, logo_data_uri};
use crate::view_model::{html_escape_text, html_page_body_static, navigation, Page};
use std::fmt::Write;

/// The marker the container link carries, so a file can be read back.
const LINK_ID: &str = "container-download";

/// The container held in an HTML file made by `render`, as text, or `None` for another text.
pub fn container_in_html(text: &str) -> Option<String> {
    let at = text.find(&format!("id=\"{LINK_ID}\""))?;
    let rest = &text[at..];
    let start = rest.find("base64,")? + "base64,".len();
    let end = rest[start..].find('"')? + start;
    let bytes = unbase64(&rest[start..end])?;
    String::from_utf8(bytes).ok()
}

fn unbase64(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut count) = (0u32, 0);
    for character in text.bytes() {
        let value = match character {
            b'A'..=b'Z' => character - b'A',
            b'a'..=b'z' => character - b'a' + 26,
            b'0'..=b'9' => character - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            b'\r' | b'\n' | b' ' => continue,
            _ => return None,
        };
        bits = bits << 6 | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count) as u8);
            bits &= (1 << count) - 1;
        }
    }
    Some(bytes)
}

const STYLE: &str = "\
:root{--bg:#12161c;--panel:#1a2029;--panel2:#212a35;--panel3:#28323f;--line:#2c3745;--line2:#374556;\
--text:#dfe6ee;--muted:#8b98a8;--muted2:#6b7684;--accent:#4ea3c9;--accentdim:#2f6a86;--nav:230px;--ctx:340px}\
*{box-sizing:border-box}html,body{height:100%;margin:0}\
body{background:var(--bg);color:var(--text);font:14px/1.45 system-ui,-apple-system,'Segoe UI',Roboto,Helvetica,Arial,sans-serif}\
.sw{position:absolute;left:-9999px}\
.app{display:grid;height:100vh;grid-template-columns:var(--nav) 1fr var(--ctx);grid-template-rows:52px 1fr;grid-template-areas:'top top top' 'nav main ctx'}\
#t-menu:checked~.app{--nav:0px}#t-menu:checked~.app .nav{display:none}\
#t-ctx:checked~.app{--ctx:0px}#t-ctx:checked~.app .ctx{display:none}\
#t-wide:checked~.app{--ctx:62vw}\
.top{grid-area:top;display:flex;align-items:center;gap:12px;padding:0 14px;background:linear-gradient(180deg,var(--panel2),var(--panel));border-bottom:1px solid var(--line)}\
.top img{width:24px;height:24px}.top b{font-size:16px}.top .scope{color:var(--muted)}.top .right{margin-left:auto;display:flex;gap:8px;align-items:center}\
.tb{display:inline-block;background:var(--panel3);border:1px solid var(--line2);border-radius:6px;padding:6px 12px;color:var(--text);cursor:pointer;text-decoration:none;user-select:none}\
.tb:hover{border-color:var(--accentdim)}\
#t-menu:not(:checked)~.app .m-menu,#t-ctx:not(:checked)~.app .m-ctx,#t-wide:checked~.app .m-wide{background:var(--accentdim);border-color:var(--accent)}\
#t-ctx:checked~.app .m-wide{display:none}\
.nav{grid-area:nav;background:var(--panel);border-right:1px solid var(--line);padding:8px;overflow:auto}\
.nav .g{color:var(--muted2);font-size:11px;font-weight:600;padding:12px 10px 4px;letter-spacing:.3px;text-transform:uppercase}\
.nav .a{color:var(--muted);font-size:11px;padding:6px 10px 2px}\
.nav a{display:block;color:var(--muted);text-decoration:none;padding:6px 10px;border-radius:6px}\
.nav a:hover{background:var(--panel2);color:var(--text)}\
.main{grid-area:main;overflow:auto;padding:16px 20px}\
.ctx{grid-area:ctx;background:var(--panel);border-left:1px solid var(--line);padding:14px;overflow:auto}\
.ctx h3{margin:0 0 6px;font-size:13px;color:var(--muted)}.ctx p{margin:6px 0 12px}.ctx .big{font-size:22px;font-weight:650}\
.page{display:none}.page:target{display:block}\
.main:not(:has(.page:target)) #p-home{display:block}\
h2{font-size:19px;margin:4px 0 4px;font-weight:650}.main h2+h2,.main table+h2,.main p+h2{margin-top:20px}\
.main>.page>h2:first-child{font-size:21px}\
.muted{color:var(--muted)}a{color:var(--accent)}\
.kpi{display:inline-block;vertical-align:top;min-width:170px;background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:12px 14px;margin:0 10px 10px 0;color:var(--muted)}\
.kpi b{display:block;font-size:26px;margin:4px 0}\
table{border-collapse:collapse;background:var(--panel);border:1px solid var(--line);margin:6px 0 12px;min-width:50%}\
th,td{border-bottom:1px solid var(--line);padding:8px 12px;text-align:left;white-space:nowrap}\
th{background:var(--panel2);color:var(--muted);font-weight:600;font-size:12.5px}\
.pill{color:#fff;border-radius:10px;padding:1px 9px;font-size:12px}\
.finding{color:#e07a7a}li{color:var(--muted)}\
svg text{fill:var(--muted)}\
details{margin-top:8px}summary{cursor:pointer;color:var(--accent)}\
.kpis{margin:10px 0}section.card{background:var(--panel);border:1px solid var(--line);border-radius:10px;margin:0 0 16px;overflow:hidden}.ch{display:flex;align-items:center;gap:8px;padding:10px 14px;border-bottom:1px solid var(--line)}.main .ch h2{margin:0;font-size:14px}.ch .n{margin-left:auto;color:var(--muted2);font-size:12px}section.card .scroll{overflow-x:auto}section.card table{border:0;margin:0;width:100%}section.card>p{padding:0 14px}\
@media (prefers-color-scheme:light){:root{--bg:#f3f5f8;--panel:#ffffff;--panel2:#eef2f6;--panel3:#e6ecf2;--line:#d5dde6;--line2:#bfcad6;--text:#1b2531;--muted:#4f5d6e;--muted2:#6a7887;--accent:#1c6a9e;--accentdim:#2a7ab0}}\
@media print{.nav,.ctx,.top{display:none}.app{display:block;height:auto}.page{display:block}body{background:#fff;color:#000}}\
";

/// One file with the pages `pages` (id and page, in the order given), the container text
/// `container` and the number of objects in it.
pub fn render(pages: &[(String, Page)], container: &str, objects: usize, note: &str) -> String {
    let logo = logo_data_uri();
    let mut nav = String::new();
    for section in navigation() {
        let shown = section
            .items
            .iter()
            .filter(|item| pages.iter().any(|(id, _)| id == item.id))
            .collect::<Vec<_>>();
        if shown.is_empty() {
            continue;
        }
        let _ = write!(
            nav,
            "<div class=\"g\">{}</div>",
            html_escape_text(section.title)
        );
        let mut area = "";
        for item in shown {
            if item.area != area && item.area != section.title {
                area = item.area;
                let _ = write!(nav, "<div class=\"a\">{}</div>", html_escape_text(area));
            }
            let _ = write!(
                nav,
                "<a href=\"#p-{}\">{}</a>",
                item.id,
                html_escape_text(item.title)
            );
        }
    }
    let mut style = STYLE.to_owned();
    for (id, _) in pages {
        let _ = write!(
            style,
            "body:has(#p-{id}:target) .nav a[href=\"#p-{id}\"]{{background:var(--panel3);color:var(--text);box-shadow:inset 2px 0 0 var(--accent)}}"
        );
    }
    style.push_str(
        ".main:not(:has(.page:target)) ~ .none{}body:not(:has(.page:target)) .nav a[href=\"#p-home\"]{background:var(--panel3);color:var(--text);box-shadow:inset 2px 0 0 var(--accent)}",
    );
    let mut sections = String::new();
    for (id, page) in pages {
        let here = format!("#p-{id}");
        let href = |_: &str, _: Option<&str>, _: Option<&str>| here.clone();
        let row = |_: &str| here.clone();
        let _ = write!(
            sections,
            "<section class=\"page\" id=\"p-{id}\">{}</section>",
            html_page_body_static(page, &href, &row)
        );
    }
    let data = base64(container.as_bytes());
    let note = html_escape_text(note);
    format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>Open-EQMS</title><link rel=\"icon\" href=\"{logo}\"><style>{style}</style></head><body>\
         <input type=\"checkbox\" class=\"sw\" id=\"t-menu\"><input type=\"checkbox\" class=\"sw\" id=\"t-ctx\">\
         <input type=\"checkbox\" class=\"sw\" id=\"t-wide\">\
         <div class=\"app\"><div class=\"top\"><label for=\"t-menu\" class=\"tb m-menu\">Menu</label>\
         <img src=\"{logo}\" alt=\"Open-EQMS logo\"><b>Open-EQMS</b>\
         <span class=\"scope\">{objects} objects in this file. {note}</span>\
         <div class=\"right\"><label for=\"t-wide\" class=\"tb m-wide\">Wider</label>\
         <label for=\"t-ctx\" class=\"tb m-ctx\">Context</label></div></div>\
         <nav class=\"nav\"><a href=\"#p-home\">Home</a>{nav}</nav>\
         <main class=\"main\">{sections}</main>\
         <aside class=\"ctx\"><h3>Container</h3><div class=\"big\">{objects} objects</div>\
         <p class=\"muted\">This file holds the data and its views in one. The pages are as the application showed them when the file was made.</p>\
         <p><a class=\"tb\" id=\"{LINK_ID}\" download=\"open-eqms-container.json\" href=\"data:application/json;base64,{data}\">Download the container</a></p>\
         <h3>Back into the application</h3>\
         <p class=\"muted\">In the application: Container &gt; Import shared container, and choose this file or the downloaded container. It is taken in with its references.</p>\
         </aside></div></body></html>"
    )
}
