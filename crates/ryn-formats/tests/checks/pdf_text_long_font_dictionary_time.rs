//! Each `Tf` (and `Do`) operator of a PDF content stream looks its name up in a resource
//! dictionary of the page. A large dictionary has a map of its keys, made once in the
//! document, and a name that the page does not have shares one default font, so a page
//! with a long `Font` dictionary and many `Tf` operators reads in linear time
//! (`docs/security.md`).

use std::fmt::Write as _;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// The entries of the `Font` dictionary of the page (about 1.5 MB).
const FONTS: usize = 100_000;
/// The `Tf` operators of the content stream (about 4.2 MB), each with a name that the
/// dictionary does not have, of the same length as its keys.
const TF_COUNT: usize = 300_000;

fn object(out: &mut Vec<u8>, id: u32, body: &[u8]) {
    out.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
    out.extend_from_slice(body);
    out.extend_from_slice(b"\nendobj\n");
}

fn build_pdf() -> Vec<u8> {
    let mut fonts = String::from("<< ");
    for i in 0..FONTS {
        write!(fonts, "/F{i:06} 9 0 R ").unwrap();
    }
    fonts.push_str(">>");
    let mut content = b"BT ".to_vec();
    for _ in 0..TF_COUNT {
        content.extend_from_slice(b"/G000000 12 Tf ");
    }
    content.extend_from_slice(b"(A) Tj ET");

    let mut pdf = b"%PDF-1.4\n".to_vec();
    object(&mut pdf, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
    object(&mut pdf, 2, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    object(
        &mut pdf,
        3,
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
             /Resources << /Font {fonts} >> /Contents 4 0 R >>"
        )
        .as_bytes(),
    );
    let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    stream.extend_from_slice(&content);
    stream.extend_from_slice(b"\nendstream");
    object(&mut pdf, 4, &stream);
    pdf.extend_from_slice(b"trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    pdf
}

#[test]
fn sec_many_tf_operators_with_a_long_font_dictionary_read_in_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("many-fonts.pdf");
    std::fs::write(&path, build_pdf()).unwrap();

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(ryn_formats::pdf::extract_text(&path).map_err(|e| e.to_string()));
    });
    match rx.recv_timeout(Duration::from_secs(30)) {
        Ok(Ok(_)) => {}
        Ok(Err(error)) => panic!("the test PDF did not read: {error}"),
        Err(RecvTimeoutError::Timeout) => panic!(
            "the text of a PDF page with {TF_COUNT} `Tf` operators and a `Font` dictionary \
             of {FONTS} entries did not end in 30 s: each operator walks the whole \
             dictionary, operators times entries"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the text thread panicked"),
    }
    drop(dir);
}

#[test]
fn sec_many_tf_operators_with_a_long_font_dictionary_lay_out_in_time() {
    let bytes = build_pdf();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let document = ryn_formats::pdf::PdfDocument::load(&bytes).map_err(|e| e.to_string());
        let _ = tx.send(document.map(|document| document.pages(1).len()));
    });
    match rx.recv_timeout(Duration::from_secs(30)) {
        Ok(Ok(pages)) => assert_eq!(pages, 1),
        Ok(Err(error)) => panic!("the test PDF did not load: {error}"),
        Err(RecvTimeoutError::Timeout) => panic!(
            "the layout of a PDF page with {TF_COUNT} `Tf` operators and a `Font` dictionary \
             of {FONTS} entries did not end in 30 s: each operator walks the whole \
             dictionary, operators times entries"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the layout thread panicked"),
    }
}
