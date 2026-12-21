use std::io::Write;
use std::time::Duration;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use ryn_formats::pdf::PdfDocument;

fn stream_object(id: u32, dict: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("{id} 0 obj\n<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream\nendobj\n");
    out
}

/// A PDF of one page. The page resources hold the font `/F` as a direct dictionary,
/// with a ToUnicode CMap that inflates to about 4 MB. The page content selects that
/// font `tf_count` times.
fn crafted_pdf(tf_count: usize) -> Vec<u8> {
    // The CMap: a codespace range, then about 4 MB of number tokens that the parser
    // must read.
    let mut cmap = b"1 begincodespacerange <00> <FF> endcodespacerange\n".to_vec();
    cmap.extend(std::iter::repeat_n(b"0 ".as_slice(), 2 * 1024 * 1024).flatten());
    cmap.extend_from_slice(b"\n1 beginbfchar <41> <0041> endbfchar\n");
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&cmap).expect("the CMap compresses");
    let compressed = encoder.finish().expect("the CMap compresses");

    let mut content = b"BT 10 700 Td ".to_vec();
    for _ in 0..tf_count {
        content.extend_from_slice(b"/F 12 Tf ");
    }
    content.extend_from_slice(b"(A) Tj ET");

    let mut out = b"%PDF-1.4\n".to_vec();
    out.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    out.extend_from_slice(
        b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 612 792] >>\nendobj\n",
    );
    out.extend_from_slice(
        b"3 0 obj\n<< /Type /Page /Parent 2 0 R /Contents 4 0 R /Resources << /Font << /F \
          << /Type /Font /Subtype /Type1 /BaseFont /Helvetica /ToUnicode 5 0 R >> >> >> >>\n\
          endobj\n",
    );
    out.extend(stream_object(4, "", &content));
    out.extend(stream_object(5, "/Filter /FlateDecode", &compressed));
    out.extend_from_slice(b"trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    out
}

/// One load of the font is cheap enough. 4,000 loads of it (one for each `Tf`) take
/// many minutes: each inflates 4 MB and parses 2 million tokens. The page must load the
/// font once. A run under nextest took 1.4 s of CPU time (2026-12-18), so the budget is
/// about ten times that.
#[test]
fn sec_direct_font_dictionary_loads_once_per_page() {
    let bytes = crafted_pdf(4_000);
    let pages = ryn_test_rules::cpu::within(
        Duration::from_secs(15),
        "a page that selects a direct font dictionary 4,000 times",
        move || {
            let document = PdfDocument::load(&bytes).expect("the crafted PDF loads");
            document.pages(1)
        },
    );
    assert_eq!(pages.len(), 1);
    let text: String = pages[0]
        .content
        .spans
        .iter()
        .map(|span| span.text.as_str())
        .collect();
    assert!(text.contains('A'), "the page text is {text:?}");
}
