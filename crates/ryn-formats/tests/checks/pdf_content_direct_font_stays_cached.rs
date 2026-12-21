use std::io::Write;
use std::sync::mpsc;
use std::time::Duration;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use ryn_formats::pdf::PdfDocument;

const PROGRAM_SIZE: usize = 16 * 1024 * 1024;
/// The number of `Tf` operators on the page: 64 GiB of inflation without a cache.
const SELECTIONS: usize = 4_000;

/// A font program of spaces only (no `eexec`, no `/Encoding`), compressed with Flate.
fn font_program() -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    let chunk = vec![b' '; 1024 * 1024];
    let mut left = PROGRAM_SIZE;
    while left > 0 {
        let n = left.min(chunk.len());
        encoder.write_all(&chunk[..n]).unwrap();
        left -= n;
    }
    encoder.finish().unwrap()
}

fn pdf() -> Vec<u8> {
    let program = font_program();
    let mut content = String::from("BT\n");
    for _ in 0..SELECTIONS {
        content.push_str("/F 12 Tf\n");
    }
    content.push_str("72 700 Td (a) Tj\nET\n");

    let mut data = Vec::new();
    data.extend_from_slice(b"%PDF-1.4\n");
    data.extend_from_slice(b"1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n");
    data.extend_from_slice(
        b"2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 612 792] >> endobj\n",
    );
    // The font is a direct dictionary in the resources, not a reference.
    data.extend_from_slice(
        b"3 0 obj << /Type /Page /Parent 2 0 R /Contents 4 0 R \
          /Resources << /Font << /F << /Type /Font /Subtype /Type1 /BaseFont /Bomb \
          /FontDescriptor << /Type /FontDescriptor /FontName /Bomb /Flags 32 \
          /FontFile 5 0 R >> >> >> >> >> endobj\n",
    );
    data.extend_from_slice(format!("4 0 obj << /Length {} >>\nstream\n", content.len()).as_bytes());
    data.extend_from_slice(content.as_bytes());
    data.extend_from_slice(b"\nendstream\nendobj\n");
    data.extend_from_slice(
        format!(
            "5 0 obj << /Length {} /Filter /FlateDecode >>\nstream\n",
            program.len()
        )
        .as_bytes(),
    );
    data.extend_from_slice(&program);
    data.extend_from_slice(b"\nendstream\nendobj\n");
    data.extend_from_slice(b"trailer << /Root 1 0 R >>\n%%EOF\n");
    data
}

/// With a cache for direct font dictionaries (or a budget for font programs), the page
/// decodes the 16 MiB program once and finishes at once. Without them, it decodes the
/// program at each of the 4,000 `Tf` operators (64 GiB) and does not finish within 10 s.
#[test]
fn sec_direct_font_dictionary_is_not_reloaded_at_each_tf() {
    let data = pdf();
    assert!(data.len() < 1024 * 1024, "the PDF itself stays small");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let doc = PdfDocument::load(&data).expect("the PDF loads");
        let pages = doc.pages(1);
        let spans = pages.first().map(|p| p.content.spans.len()).unwrap_or(0);
        let _ = tx.send((pages.len(), spans));
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok((pages, _spans)) => assert_eq!(pages, 1, "the PDF has one page"),
        Err(_) => panic!(
            "the layout of one page with {SELECTIONS} `Tf` of one direct font dictionary \
             did not finish within 10 s: each `Tf` loads the font again and decodes its \
             {PROGRAM_SIZE}-byte font program again"
        ),
    }
}
