use super::*;

use std::io::Write as _;
use std::time::Duration;

#[test]
fn sec_repeated_form_xobject_does_not_multiply_the_page_text() {
    // Form X is a FlateDecode stream that inflates to one literal string of 128 KB and
    // `Tj`. The compressed stream is a few hundred bytes. The page runs `/X Do` 1000
    // times. If every run decodes the form again and appends all of its text, one page
    // gives 128 MB of text from a file of about 6 KB. (A hostile file uses a string of
    // 256 MB: about 256 GB of text for one page.)
    let string_len = 128 * 1024usize;
    let runs = 1000usize;
    let what = format!("the text of one page with {runs} runs of one form XObject");
    // The bound of the text below is the check of the fault. The budget catches only a work
    // without an end. A quiet run takes 2.3-2.4 s of CPU time: 128 runs of the form fill the
    // 16 MB of `MAX_PAGE_TEXT` in code without optimization. A budget of 10 s failed once in
    // a full gate on a loaded host: there the caches and the cores are shared, and the same
    // work takes more CPU time. A budget of 30 s is about 12 times a quiet run.
    let (file_len, text_len) = ryn_test_rules::cpu::within(
        Duration::from_secs(30),
        &what,
        move || {
            let mut form = Vec::with_capacity(string_len + 16);
            form.extend_from_slice(b"BT (");
            form.extend(std::iter::repeat_n(b'a', string_len));
            form.extend_from_slice(b") Tj ET");
            let mut encoder =
                flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
            encoder.write_all(&form).unwrap();
            let compressed = encoder.finish().unwrap();

            let mut pdf = Vec::new();
            pdf.extend_from_slice(b"%PDF-1.4\n");
            pdf.extend_from_slice(
            format!(
                "1 0 obj << /Type /XObject /Subtype /Form /Filter /FlateDecode /Length {} >>\nstream\n",
                compressed.len()
            )
            .as_bytes(),
        );
            pdf.extend_from_slice(&compressed);
            pdf.extend_from_slice(b"\nendstream endobj\n");
            pdf.extend_from_slice(b"2 0 obj << /XObject << /X 1 0 R >> >> endobj\n");
            let file_len = pdf.len();

            let doc = Document::load(&pdf).unwrap();
            let resources = doc.resolve(&Object::Ref(2, 0)).as_dict();
            let content = "/X Do ".repeat(runs);
            let text = page_text(&doc, content.as_bytes(), resources);
            (file_len, text.len())
        },
    );
    // A real page has at most some hundred KB of text. 32 MB is a generous bound.
    assert!(
        text_len <= 32 * 1024 * 1024,
        "a PDF of {file_len} bytes gave {text_len} bytes of text for one page: the form \
         XObject ran {runs} times with no limit on the output"
    );
}
