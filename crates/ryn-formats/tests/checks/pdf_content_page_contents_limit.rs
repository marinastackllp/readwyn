use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use ryn_formats::pdf::PdfDocument;

/// The cap of one decoded stream in the reader (`MAX_STREAM_SIZE`). The reader caps
/// the joined content of one page at this size too.
const PAGE_CAP: usize = 256 * 1024 * 1024;
const STREAM_SIZE: usize = 32 * 1024 * 1024;
/// The number of references to that stream in `/Contents`: 768 MiB in total.
const REFERENCES: usize = 24;

/// A content stream that draws one horizontal rule and then holds only spaces, up to
/// `STREAM_SIZE` bytes, compressed with Flate.
fn bomb() -> Vec<u8> {
    let head = b"0 0 100 1 re f\n";
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(head).unwrap();
    let chunk = vec![b' '; 1024 * 1024];
    let mut left = STREAM_SIZE - head.len();
    while left > 0 {
        let n = left.min(chunk.len());
        encoder.write_all(&chunk[..n]).unwrap();
        left -= n;
    }
    encoder.finish().unwrap()
}

fn pdf() -> Vec<u8> {
    let stream = bomb();
    let refs = vec!["5 0 R"; REFERENCES].join(" ");
    let mut data = Vec::new();
    data.extend_from_slice(b"%PDF-1.4\n");
    data.extend_from_slice(b"1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n");
    data.extend_from_slice(
        b"2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >> endobj\n",
    );
    data.extend_from_slice(
        format!("3 0 obj << /Type /Page /Parent 2 0 R /Contents [{refs}] >> endobj\n").as_bytes(),
    );
    data.extend_from_slice(
        format!(
            "5 0 obj << /Length {} /Filter /FlateDecode >>\nstream\n",
            stream.len()
        )
        .as_bytes(),
    );
    data.extend_from_slice(&stream);
    data.extend_from_slice(b"\nendstream\nendobj\n");
    data.extend_from_slice(b"trailer << /Root 1 0 R >>\n%%EOF\n");
    data
}

/// Each copy of the stream draws one rule, so the number of rules counts the copies
/// that the page content ran. Without a cap, all 24 copies (768 MiB) run. With the joined
/// content capped at 256 MiB, at most 9 copies run (8 whole copies and the start of one
/// more). Without a cap, 200 references of a 256 MiB stream (50 GB) abort the app.
#[test]
fn sec_page_contents_total_is_capped() {
    let data = pdf();
    assert!(data.len() < 1024 * 1024, "the PDF itself stays small");
    let doc = PdfDocument::load(&data).expect("the PDF loads");
    let pages = doc.pages(1);
    assert_eq!(pages.len(), 1);
    let rules = pages[0].content.rules.len();
    assert!(rules >= 1, "the first copy of the content runs");
    let allowed = PAGE_CAP / STREAM_SIZE + 1;
    assert!(
        rules <= allowed,
        "the page ran {rules} copies of one {STREAM_SIZE}-byte stream \
         ({} bytes of content); a page must not run more than {PAGE_CAP} bytes",
        rules * STREAM_SIZE
    );
}
