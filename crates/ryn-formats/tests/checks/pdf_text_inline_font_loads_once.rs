use std::io::Write;
use std::time::Duration;

use flate2::Compression;
use flate2::write::ZlibEncoder;

/// The number of `Tf` operators in the content stream (about 160 KB).
const TF_COUNT: usize = 20_000;
/// The number of filler tokens `1 ` in the ToUnicode CMap (8 MB inflated).
const FILLER_TOKENS: usize = 4_000_000;

fn object(out: &mut Vec<u8>, id: u32, body: &[u8]) {
    out.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
    out.extend_from_slice(body);
    out.extend_from_slice(b"\nendobj\n");
}

fn stream_object(out: &mut Vec<u8>, id: u32, extra: &str, data: &[u8]) {
    let mut body = format!("<< /Length {}{extra} >>\nstream\n", data.len()).into_bytes();
    body.extend_from_slice(data);
    body.extend_from_slice(b"\nendstream");
    object(out, id, &body);
}

fn build_pdf() -> Vec<u8> {
    let mut cmap = b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap \
        1 begincodespacerange <0000> <FFFF> endcodespacerange \
        1 beginbfchar <0041> <0041> endbfchar\n"
        .to_vec();
    for _ in 0..FILLER_TOKENS {
        cmap.extend_from_slice(b"1 ");
    }
    cmap.extend_from_slice(b"\nendcmap end end\n");
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&cmap).unwrap();
    let to_unicode = encoder.finish().unwrap();

    let mut content = b"BT ".to_vec();
    for _ in 0..TF_COUNT {
        content.extend_from_slice(b"/F 1 Tf ");
    }
    content.extend_from_slice(b"<0041> Tj ET");

    let mut pdf = b"%PDF-1.4\n".to_vec();
    object(&mut pdf, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
    object(&mut pdf, 2, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    object(
        &mut pdf,
        3,
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
          /Resources << /Font << /F << /Type /Font /Subtype /Type0 \
          /BaseFont /Inline /ToUnicode 5 0 R >> >> >> /Contents 4 0 R >>",
    );
    stream_object(&mut pdf, 4, "", &content);
    stream_object(&mut pdf, 5, " /Filter /FlateDecode", &to_unicode);
    pdf.extend_from_slice(b"trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    pdf
}

#[test]
fn sec_inline_font_is_loaded_once_per_page() {
    let dir = std::env::temp_dir().join(format!(
        "ryn-hardening-sec_s17_4-{}-inline_font",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("inline-font.pdf");
    std::fs::write(&path, build_pdf()).unwrap();

    // A work over the budget is `Extractor::font` that reloads the inline font and its
    // ToUnicode stream at every `Tf`. A run under nextest took 2.7 s to 3.0 s of CPU time
    // (2026-12-18), and 10.7 s under load, so the budget is about ten times a run.
    let text = ryn_test_rules::cpu::within(
        Duration::from_secs(30),
        &format!("extract_text of {TF_COUNT} `Tf` operators on an inline font"),
        move || ryn_formats::pdf::extract_text(&path),
    )
    .unwrap_or_else(|error| panic!("extract_text failed on the test PDF: {error}"));
    assert!(
        text.contains('A'),
        "the test PDF did not exercise the inline Type0 font: text {text:?}"
    );
}
