use std::path::PathBuf;
use std::time::Duration;

use ryn_formats::pdf::{PdfDocument, extract_text};

/// A PDF of numbered objects: each `(id, body)` becomes `id 0 obj body endobj`. The
/// trailer names object 1 as the catalog.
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

/// Writes `bytes` to a file in the temporary folder. The file stays; a later run
/// overwrites it.
fn temp_file(name: &str, bytes: &[u8]) -> PathBuf {
    let path = std::env::temp_dir().join(format!("ryn-hardening-{}-{name}", std::process::id()));
    std::fs::write(&path, bytes).expect("the file writes");
    path
}

/// Runs `work` within the budget of CPU time of these tests (`ryn_test_rules::cpu`). The
/// works took 1 ms to 0.91 s under nextest on 2026-12-18, so the budget is about ten times
/// the most.
fn finishes<T: Send + 'static>(what: &str, work: impl FnOnce() -> T + Send + 'static) -> T {
    ryn_test_rules::cpu::within(Duration::from_secs(10), what, work)
}

#[test]
fn fuzz_extract_text_ends_for_a_composite_font_whose_cmap_has_an_empty_code() {
    // A ToUnicode CMap without codespace ranges and with a bfrange of empty codes:
    // the code length of every string is 0, so the decoder of `pdf/text.rs` must
    // still move forward.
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
        (4, stream("", "BT /F1 12 Tf (AB) Tj ET")),
        (
            5,
            "<< /Type /Font /Subtype /Type0 /BaseFont /X /Encoding /Identity-H \
             /ToUnicode 6 0 R >>"
                .into(),
        ),
        (6, stream("", "1 beginbfrange <> <> [] endbfrange")),
    ]);
    let path = temp_file("pdf_content_empty_code.pdf", &bytes);
    let _ = finishes("extract_text", move || extract_text(&path).is_ok());
}

#[test]
fn fuzz_page_links_with_page_number_destinations_finish_in_bounded_time() {
    // 2,000 pages share one Annots array of 3,000 links. Each link names a page by a
    // number that no page has. A link must not search all pages: 2,000 × 3,000 ×
    // 2,000 steps do not finish.
    const PAGES: u32 = 2000;
    const LINKS: usize = 3000;
    let kids: Vec<String> = (0..PAGES).map(|i| format!("{} 0 R", 10 + i)).collect();
    let mut objects = vec![
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (
            2,
            format!(
                "<< /Type /Pages /Kids [{}] /Count {PAGES} /MediaBox [0 0 600 800] >>",
                kids.join(" ")
            ),
        ),
        (
            8,
            "<< /Type /Annot /Subtype /Link /Rect [0 0 10 10] /Dest [999999 /Fit] >>".to_owned(),
        ),
        (9, format!("[{}]", vec!["8 0 R"; LINKS].join(" "))),
    ];
    for i in 0..PAGES {
        objects.push((10 + i, "<< /Type /Page /Annots 9 0 R >>".to_owned()));
    }
    let bytes = pdf(&objects);
    let count = finishes("PdfDocument::pages", move || {
        let doc = PdfDocument::load(&bytes).expect("the PDF loads");
        doc.pages(1).len()
    });
    assert_eq!(count, PAGES as usize);
}

#[test]
fn fuzz_repeated_form_xobjects_do_not_multiply_placed_images_without_a_limit() {
    // A form places one image 200 times; the page runs the form 2,000 times. The page
    // must not record 400,000 images: with a form that a flate stream inflates to
    // megabytes, the same file asks for gigabytes.
    let bytes = pdf(&[
        (1, "<< /Type /Catalog /Pages 2 0 R >>".into()),
        (
            2,
            "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >>".into(),
        ),
        (
            3,
            "<< /Type /Page /Parent 2 0 R /Resources << /XObject << /F 4 0 R >> >> \
             /Contents 6 0 R >>"
                .into(),
        ),
        (
            4,
            stream(
                "/Type /XObject /Subtype /Form /Resources << /XObject << /I 5 0 R >> >>",
                &"/I Do\n".repeat(200),
            ),
        ),
        (
            5,
            stream("/Type /XObject /Subtype /Image /Width 1 /Height 1", "x"),
        ),
        (6, stream("", &"/F Do\n".repeat(2000))),
    ]);
    let doc = PdfDocument::load(&bytes).expect("the PDF loads");
    let pages = doc.pages(1);
    assert_eq!(pages.len(), 1);
    let images = pages[0].content.images.len();
    assert!(
        images <= 100_000,
        "one page recorded {images} placed images"
    );
}

#[test]
fn fuzz_repeated_contents_references_do_not_multiply_the_page_content_without_a_limit() {
    // The Contents array of the page names the same stream 2,000 times. The page
    // must not run it 2,000 times into 400,000 placed images: with a stream that a
    // flate filter inflates to 256 MB, the same file asks for terabytes.
    let contents = vec!["6 0 R"; 2000].join(" ");
    let bytes = pdf(&[
        (1, "<< /Type /Catalog /Pages 2 0 R >>".into()),
        (
            2,
            "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >>".into(),
        ),
        (
            3,
            format!(
                "<< /Type /Page /Parent 2 0 R /Resources << /XObject << /I 5 0 R >> >> \
                 /Contents [{contents}] >>"
            ),
        ),
        (
            5,
            stream("/Type /XObject /Subtype /Image /Width 1 /Height 1", "x"),
        ),
        (6, stream("", &"/I Do\n".repeat(200))),
    ]);
    let doc = PdfDocument::load(&bytes).expect("the PDF loads");
    let pages = doc.pages(1);
    assert_eq!(pages.len(), 1);
    let images = pages[0].content.images.len();
    assert!(
        images <= 100_000,
        "one page recorded {images} placed images"
    );
}
