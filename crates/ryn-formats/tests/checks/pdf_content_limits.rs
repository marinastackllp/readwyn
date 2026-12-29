use std::time::Duration;

use crate::common::write_temp;
use ryn_formats::pdf::{PdfDocument, extract_text};

fn pdf(objects: &[(u32, String)]) -> Vec<u8> {
    let mut out = b"%PDF-1.4\n".to_vec();
    for (id, body) in objects {
        out.extend_from_slice(format!("{id} 0 obj {body} endobj\n").as_bytes());
    }
    out.extend_from_slice(b"trailer << /Root 1 0 R >>\n%%EOF\n");
    out
}

fn stream(dict: &str, data: &str) -> String {
    format!(
        "<< {dict} /Length {} >>\nstream\n{data}\nendstream",
        data.len()
    )
}

#[test]
fn fuzz_the_text_ends_for_a_font_whose_cmap_has_an_empty_code() {
    let cmap = "1 begincodespacerange <> <> endcodespacerange \
                1 beginbfchar <> <0041> endbfchar 1 beginbfrange <42> <42> <005A> endbfrange";
    let bytes = pdf(&[
        (1, "<< /Type /Catalog /Pages 2 0 R >>".into()),
        (
            2,
            "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >>".into(),
        ),
        (
            3,
            "<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 5 0 R >> >> \
             /Contents 4 0 R >>"
                .into(),
        ),
        (4, stream("", "BT /F1 12 Tf 72 700 Td (AB) Tj ET")),
        (
            5,
            "<< /Type /Font /Subtype /Type0 /BaseFont /X /Encoding /UniJIS-UTF16-H \
             /ToUnicode 6 0 R >>"
                .into(),
        ),
        (6, stream("", cmap)),
    ]);
    let (_dir, path) = write_temp("empty-code.pdf", &bytes);
    let (text, page) = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        "the text and the layout of two letters",
        move || {
            let page = PdfDocument::load(&bytes).unwrap().pages(1).remove(0);
            (extract_text(&path).unwrap(), page)
        },
    );
    let shown = &page.content.spans[0].text;
    assert!(
        text.ends_with('Z') && shown.ends_with('Z'),
        "the letter with a code: {text:?} and {shown:?}"
    );
}

#[test]
fn fuzz_repeated_forms_place_at_most_the_images_of_the_limit() {
    const LIMIT: usize = 10_000;
    const RUNS: usize = 101;
    let bytes = pdf(&[
        (1, "<< /Type /Catalog /Pages 2 0 R >>".into()),
        (
            2,
            "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >>".into(),
        ),
        (
            3,
            "<< /Type /Page /Parent 2 0 R /Resources << /XObject << /F 4 0 R >> >> \
             /Contents [6 0 R 6 0 R] >>"
                .into(),
        ),
        (
            4,
            stream(
                "/Type /XObject /Subtype /Form /Resources << /XObject << /I 5 0 R >> >>",
                &"/I Do\n".repeat(LIMIT / 2 / RUNS + 1),
            ),
        ),
        (
            5,
            stream("/Type /XObject /Subtype /Image /Width 1 /Height 1", "x"),
        ),
        (6, stream("", &"/F Do\n".repeat(RUNS))),
    ]);
    let pages = PdfDocument::load(&bytes).unwrap().pages(1);
    assert_eq!(pages[0].content.images.len(), LIMIT);
}
