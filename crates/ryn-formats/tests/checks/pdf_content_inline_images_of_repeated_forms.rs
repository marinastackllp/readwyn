use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use ryn_formats::pdf::PdfDocument;

/// The cap of one decoded PDF stream (`MAX_STREAM_SIZE` of `pdf/document.rs`). The
/// inline images that one page holds must not take more than one stream may hold.
const PAGE_INLINE_BUDGET: usize = 256 * 1024 * 1024;

const IMAGE_BYTES: usize = 200 * 1024;

/// The number of times that the page runs the form (`MAX_FORM_RUNS` of
/// `pdf/content.rs`).
const RUNS: usize = 2000;

/// A PDF of numbered objects: each `(id, dictionary, stream data)` becomes an indirect
/// object. The trailer names object 1 as the catalog.
fn pdf(objects: &[(u32, String, Option<Vec<u8>>)]) -> Vec<u8> {
    let mut out = b"%PDF-1.4\n".to_vec();
    for (id, dict, data) in objects {
        match data {
            Some(data) => {
                out.extend_from_slice(
                    format!("{id} 0 obj\n<< {dict} /Length {} >>\nstream\n", data.len()).as_bytes(),
                );
                out.extend_from_slice(data);
                out.extend_from_slice(b"\nendstream\nendobj\n");
            }
            None => out.extend_from_slice(format!("{id} 0 obj {dict} endobj\n").as_bytes()),
        }
    }
    out.extend_from_slice(b"trailer << /Root 1 0 R >>\n%%EOF\n");
    out
}

fn deflate(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(data).expect("the data compresses");
    encoder.finish().expect("the data compresses")
}

#[test]
fn sec_form_runs_do_not_multiply_inline_image_data() {
    // The form: one inline image of 200 KiB of zero bytes. Flate makes it a few
    // hundred bytes in the file.
    let mut form = b"BI /W 1 /H 1 /BPC 8 /CS /G ID ".to_vec();
    form.extend(std::iter::repeat_n(0u8, IMAGE_BYTES));
    form.extend_from_slice(b" EI\n");
    let form = deflate(&form);
    let contents = "/Fm Do\n".repeat(RUNS).into_bytes();
    let bytes = pdf(&[
        (1, "<< /Type /Catalog /Pages 2 0 R >>".into(), None),
        (
            2,
            "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >>".into(),
            None,
        ),
        (
            3,
            "<< /Type /Page /Parent 2 0 R /Resources << /XObject << /Fm 5 0 R >> >> \
             /Contents 4 0 R >>"
                .into(),
            None,
        ),
        (4, String::new(), Some(contents)),
        (
            5,
            "/Type /XObject /Subtype /Form /BBox [0 0 10 10] /Filter /FlateDecode".into(),
            Some(form),
        ),
    ]);
    assert!(
        bytes.len() < 64 * 1024,
        "the file is small: {} bytes",
        bytes.len()
    );

    let doc = PdfDocument::load(&bytes).expect("the PDF loads");
    let pages = doc.pages(1);
    assert_eq!(pages.len(), 1);
    let held: usize = pages[0]
        .content
        .inline_images
        .iter()
        .map(|(_, data)| data.len())
        .sum();
    assert!(
        held <= PAGE_INLINE_BUDGET,
        "a file of {} bytes made one page hold {} inline images with {held} bytes of \
         data: each run of the form copies the decoded image again, without a limit",
        bytes.len(),
        pages[0].content.inline_images.len(),
    );
}
