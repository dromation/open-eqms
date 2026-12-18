//! Files that are damaged, or made to do harm: attachments come from whoever writes to the
//! person, so no file may bring the application down, hold it for long or fill the memory.
//! Each reader is given many spoilt copies of a good file (the same ones at every run) and a
//! few files built to be as bad as they can.

use std::time::{Duration, Instant};

use crate::archive::zip_of;
use crate::compound::compound_of;

/// Far more than any of these small files needs, also on a slow and busy computer.
const LONGEST: Duration = Duration::from_secs(20);

/// How many spoilt copies to try; `OPEN_EQMS_SPOILT=50000` for a longer search.
fn copies(usual: u64) -> u64 {
    std::env::var("OPEN_EQMS_SPOILT")
        .ok()
        .and_then(|number| number.parse().ok())
        .unwrap_or(usual)
}

/// The next number of a fixed row of numbers (xorshift).
fn next(state: &mut u64) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 16) as usize
}

fn spoil(good: &[u8], seed: u64) -> Vec<u8> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut bytes = good.to_vec();
    const WORDS: [&[u8]; 16] = [
        b"4294967295",
        b"99999999999999999999",
        b"-1",
        b"<<",
        b"[",
        b"(",
        b" 0 R ",
        b" obj ",
        b" stream\n",
        b" Do ",
        b"<a:p>",
        b"&#4294967295;",
        b"\r\n--",
        b"=?utf-8?B?",
        b"\xFF\xFF\xFF\xFF",
        b"\x00\x00\x00\x00",
    ];
    for _ in 0..1 + next(&mut state) % 8 {
        if bytes.is_empty() {
            break;
        }
        let at = next(&mut state) % bytes.len();
        match next(&mut state) % 6 {
            0 => bytes[at] = next(&mut state) as u8,
            1 => bytes.truncate(at),
            2 => {
                let word = WORDS[next(&mut state) % WORDS.len()];
                let end = (at + word.len()).min(bytes.len());
                bytes.splice(at..end, word.iter().copied());
            }
            3 => {
                let word = WORDS[next(&mut state) % WORDS.len()];
                bytes.splice(at..at, word.iter().copied());
            }
            4 => {
                let end = (at + 1 + next(&mut state) % 64).min(bytes.len());
                let again = bytes[at..end].to_vec();
                bytes.splice(at..at, again);
            }
            _ => {
                let end = (at + 1 + next(&mut state) % 64).min(bytes.len());
                bytes.drain(at..end);
            }
        }
    }
    bytes
}

/// Runs one reading; says which file it was when it fails or takes long.
fn check(what: &str, seed: u64, bytes: &[u8], read: &dyn Fn(&[u8])) {
    let start = Instant::now();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read(bytes)));
    assert!(
        outcome.is_ok(),
        "{what}, spoilt copy {seed}: the reader broke down"
    );
    let took = start.elapsed();
    assert!(took < LONGEST, "{what}, spoilt copy {seed}: took {took:?}");
}

fn try_many(what: &str, good: &[u8], read: &dyn Fn(&[u8])) {
    check(what, 0, good, read);
    for seed in 1..=copies(600) {
        check(what, seed, &spoil(good, seed), read);
    }
}

fn pdf_of(objects: &[String]) -> Vec<u8> {
    let mut out = String::from("%PDF-1.5\n");
    for (at, object) in objects.iter().enumerate() {
        out.push_str(&format!("{} 0 obj\n{object}\nendobj\n", at + 1));
    }
    out.push_str("trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    out.into_bytes()
}

fn stream(dict: &str, content: &str) -> String {
    format!(
        "<< {dict} /Length {} >>\nstream\n{content}\nendstream",
        content.len()
    )
}

fn good_pdf() -> Vec<u8> {
    let map =
        "1 beginbfchar <0041> <010D> endbfchar 1 beginbfrange <0042> <0050> <0042> endbfrange";
    pdf_of(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        "<< /Type /Page /Parent 2 0 R /Contents 4 0 R /Resources << /Font << /F1 5 0 R /F2 6 0 R >> /XObject << /X 8 0 R >> >> >>".into(),
        stream("", "BT /F1 10 Tf 1 0 0 1 50 700 Tm (Hello) Tj [(wor) -250 (ld)] TJ 0 -12 Td /F2 10 Tf <00410042> Tj ET q 1 0 0 1 0 0 cm /X Do Q"),
        "<< /Type /Font /Subtype /Type1 /FirstChar 32 /Widths [250 500] /Encoding << /Differences [65 /ccaron /scaron] >> >>".into(),
        "<< /Type /Font /Subtype /Type0 /DescendantFonts [<< /DW 500 /W [65 [500 600] 70 80 400] >>] /ToUnicode 7 0 R >>".into(),
        stream("", map),
        stream("/Type /XObject /Subtype /Form /Matrix [1 0 0 1 0 0]", "BT /F1 10 Tf (inside) Tj ET"),
    ])
}

fn good_mail() -> Vec<u8> {
    b"From: =?utf-8?Q?Ana_=C4=8D?= <ana@example.test>\r\nTo: b@c\r\nSubject: =?windows-1250?B?vmFiYQ==?=\r\nDate: Mon, 7 Dec 2026 09:15:00 +0100\r\nMessage-ID: <a@b>\r\nContent-Type: multipart/mixed; boundary=\"x\"\r\n\r\n--x\r\nContent-Type: text/html; charset=iso-8859-2\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n<p>Text q-0001 =B9</p>\r\n--x\r\nContent-Type: application/pdf\r\nContent-Disposition: attachment; filename=\"a.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQKMSAwIG9iago8PCA+PgplbmRvYmoK\r\n--x--\r\n".to_vec()
}

fn read_mail(bytes: &[u8]) {
    let _ = crate::email_import::parse(bytes);
}

fn office(extension: &'static str) -> impl Fn(&[u8]) {
    move |bytes| {
        let _ = crate::documents::extract_bytes(extension, bytes);
    }
}

/// The XML of a document is spoilt before it is packed, so that the reader of the XML gets
/// it, not only the reader of the zip file.
fn try_parts(extension: &'static str, parts: &[(&str, &str)]) {
    for (spoilt, _) in parts.iter().enumerate() {
        for seed in 1..=copies(300) {
            let changed =
                String::from_utf8_lossy(&spoil(parts[spoilt].1.as_bytes(), seed)).into_owned();
            let mut all = parts.to_vec();
            all[spoilt].1 = &changed;
            check(extension, seed, &zip_of(&all), &office(extension));
        }
    }
    try_many(extension, &zip_of(parts), &office(extension));
}

#[test]
fn damaged_office_documents_are_refused_or_read_in_part() {
    try_parts(
        "docx",
        &[
            ("word/document.xml", "<w:document><w:body><w:p><w:r><w:t>One &amp; two</w:t><w:tab/></w:r></w:p><w:tbl><w:tr><w:tc><w:p><w:r><w:t>a</w:t></w:r></w:p></w:tc></w:tr></w:tbl></w:body></w:document>"),
            ("docProps/core.xml", "<cp><dc:title>T</dc:title><dcterms:modified>2026-12-07T08:15:00Z</dcterms:modified></cp>"),
        ],
    );
    try_parts(
        "xlsx",
        &[
            ("xl/workbook.xml", "<workbook><workbookPr date1904=\"0\"/><sheets><sheet name=\"A\" r:id=\"r1\"/></sheets></workbook>"),
            ("xl/_rels/workbook.xml.rels", "<Relationships><Relationship Id=\"r1\" Target=\"worksheets/sheet1.xml\"/></Relationships>"),
            ("xl/sharedStrings.xml", "<sst><si><t>name</t></si><si><t>x</t></si></sst>"),
            ("xl/styles.xml", "<styleSheet><numFmts><numFmt numFmtId=\"164\" formatCode=\"dd.mm.yyyy\"/></numFmts><cellXfs><xf numFmtId=\"164\"/></cellXfs></styleSheet>"),
            ("xl/worksheets/sheet1.xml", "<worksheet><sheetData><row><c r=\"A1\" t=\"s\"><v>0</v></c><c r=\"C1\" s=\"0\"><v>46000.5</v></c></row></sheetData></worksheet>"),
        ],
    );
    try_parts(
        "ods",
        &[("content.xml", "<office:document-content><table:table table:name=\"S\"><table:table-row><table:table-cell table:number-columns-repeated=\"3\"><text:p>v<text:s text:c=\"4\"/></text:p></table:table-cell><table:table-cell office:date-value=\"2026-12-07T08:15:00\"><text:p>7.12.</text:p></table:table-cell></table:table-row></table:table></office:document-content>")],
    );
    try_parts(
        "pptx",
        &[(
            "ppt/slides/slide1.xml",
            "<p:sld><a:p><a:r><a:t>Slide</a:t></a:r></a:p></p:sld>",
        )],
    );
}

#[test]
fn damaged_pdf_files_are_refused_or_read_in_part() {
    let text = crate::pdf_read::read(&good_pdf()).expect("read").text();
    assert!(text.contains("Hello") && text.contains("inside"), "{text}");
    try_many("pdf", &good_pdf(), &|bytes| {
        let _ = crate::pdf_read::read(bytes);
    });
}

#[test]
fn damaged_old_office_files_are_refused_or_read_in_part() {
    try_many("xls", &crate::old_office::samples::xls(), &office("xls"));
    try_many("doc", &crate::old_office::samples::doc(), &office("doc"));
    try_many("ppt", &crate::old_office::samples::ppt(), &office("ppt"));
}

#[test]
fn damaged_messages_are_refused_or_read_in_part() {
    try_many("eml", &good_mail(), &read_mail);
    let saved = compound_of(&[
        ("__substg1.0_0037001F", b"s\0u\0b\0".to_vec()),
        (
            "__substg1.0_007D001E",
            b"Date: Mon, 7 Dec 2026 09:15:00 +0100\r\n".to_vec(),
        ),
        ("__substg1.0_1000001E", b"text q-0001".repeat(500)),
        (
            "__attach_version1.0_#00000000/__substg1.0_3704001E",
            b"a.txt".to_vec(),
        ),
        (
            "__attach_version1.0_#00000000/__substg1.0_37010102",
            b"x".repeat(100),
        ),
    ]);
    assert!(crate::msg_read::read(&saved).is_some());
    try_many("msg", &saved, &|bytes| {
        let _ = crate::msg_read::read(bytes);
    });
}

#[test]
fn forms_that_call_themselves_and_endless_maps_stop() {
    let calls = "/X Do ".repeat(300);
    let ranges = "<00000000> <0000FFFF> <0041> ".repeat(3000);
    let widths = "0 65535 500 ".repeat(3000);
    let bomb = pdf_of(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [3 0 R] >>".into(),
        "<< /Type /Page /Contents 4 0 R /Resources << /Font << /F 5 0 R >> /XObject << /X 6 0 R >> >> >>".into(),
        stream("", &calls),
        format!("<< /Subtype /Type0 /DescendantFonts [<< /W [{widths}] >>] /ToUnicode 7 0 R >>"),
        stream("/Subtype /Form", &calls),
        stream("", &format!("3000 beginbfrange {ranges} endbfrange")),
    ]);
    check("pdf that calls itself", 0, &bomb, &|bytes| {
        let _ = crate::pdf_read::read(bytes);
    });
}

#[test]
fn sheets_that_claim_billions_of_cells_are_cut_short() {
    let wide = "<row><c r=\"XFD1\"><v>1</v></c></row>".repeat(20_000);
    let sheet = zip_of(&[
        (
            "xl/workbook.xml",
            "<sheets><sheet name=\"A\" r:id=\"r1\"/></sheets>",
        ),
        (
            "xl/_rels/workbook.xml.rels",
            "<Relationship Id=\"r1\" Target=\"s.xml\"/>",
        ),
        ("xl/s.xml", &wide),
    ]);
    check("wide sheet", 0, &sheet, &office("xlsx"));
    let read = crate::documents::extract_bytes("xlsx", &sheet).expect("read");
    let cells: usize = read.tables.iter().flat_map(|t| &t.rows).map(Vec::len).sum();
    assert!(cells <= crate::documents::MOST_CELLS, "{cells}");
    assert!(
        read.warnings.iter().any(|w| w.contains("too large")),
        "{:?}",
        read.warnings
    );

    let repeated = format!(
        "<table:table>{}</table:table>",
        format!(
            "<table:table-row>{}</table:table-row>",
            "<table:table-cell table:number-columns-repeated=\"1024\"><text:p>v</text:p></table:table-cell>"
                .repeat(100)
        )
        .repeat(200)
    );
    let sheet = zip_of(&[("content.xml", &repeated)]);
    check("repeated cells", 0, &sheet, &office("ods"));
    let read = crate::documents::extract_bytes("ods", &sheet).expect("read");
    let cells: usize = read.tables.iter().flat_map(|t| &t.rows).map(Vec::len).sum();
    assert!(cells <= crate::documents::MOST_CELLS, "{cells}");
}
