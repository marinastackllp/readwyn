// If the walk of the name tree remembers only the nodes that are references, the four
// inline kids that point to the same array give about 4^33 visits, and
// `PdfDocument::outline` never returns.

use std::sync::mpsc;
use std::time::Duration;

use ryn_formats::pdf::PdfDocument;

const SHARED_KIDS: &str = "%PDF-1.4\n\
    1 0 obj << /Type /Catalog /Pages 2 0 R /Names << /Dests << /Kids 7 0 R >> >> >> endobj\n\
    2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >> endobj\n\
    3 0 obj << /Type /Page /Parent 2 0 R >> endobj\n\
    7 0 obj [<< /Kids 7 0 R >> << /Kids 7 0 R >> << /Kids 7 0 R >> << /Kids 7 0 R >>] endobj\n\
    trailer << /Root 1 0 R >>\n%%EOF\n";

#[test]
fn sec_shared_name_tree_kids_do_not_hang_the_outline() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let doc = PdfDocument::load(SHARED_KIDS.as_bytes()).expect("the PDF loads");
        let outline = doc.outline();
        let _ = tx.send(outline.len());
    });
    let result = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        result.is_ok(),
        "PdfDocument::outline did not return within 10 s: the walk of the name tree \
         revisits a shared Kids array of inline nodes ({result:?})"
    );
}
