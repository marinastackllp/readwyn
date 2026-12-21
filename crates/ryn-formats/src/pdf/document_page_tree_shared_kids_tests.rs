//! The walk of the page tree visits each node and each `Kids` array once, also a node
//! that is a direct dictionary.

use std::sync::mpsc;
use std::time::Duration;

use super::*;

/// The page tree of the root names array 9, and array 9 holds three direct
/// dictionaries: two page tree nodes whose `Kids` is array 9 again, and one page.
const SHARED_KIDS: &str = "%PDF-1.4\n\
    1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
    2 0 obj << /Type /Pages /Kids 9 0 R /Count 1 >> endobj\n\
    9 0 obj [<< /Type /Pages /Kids 9 0 R /Count 1 >> << /Type /Pages /Kids 9 0 R /Count 1 >> \
    << /Type /Page /MediaBox [0 0 612 792] >>] endobj\n\
    trailer << /Root 1 0 R >>\n";

#[test]
fn sec_page_tree_of_direct_nodes_that_share_their_kids_gives_one_page() {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let doc = Document::load(SHARED_KIDS.as_bytes()).unwrap();
        let _ = sender.send(doc.pages().len());
    });
    let pages = receiver.recv_timeout(Duration::from_secs(10)).expect(
        "the walk of a page tree of three direct nodes did not finish in 10 s: each level \
         doubles the nodes, because a direct node has no number to remember",
    );
    assert_eq!(pages, 1);
}

#[test]
fn page_tree_with_direct_pages_keeps_each_page() {
    // Direct page dictionaries in a Kids array are each a page, also the first one,
    // whose address can be the address of the array.
    let source = "%PDF-1.4\n\
        1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Kids [<< /Type /Page /Rotate 90 >> << /Type /Page >> 3 0 R] \
        /Count 3 /MediaBox [0 0 612 792] >> endobj\n\
        3 0 obj << /Type /Page >> endobj\n\
        trailer << /Root 1 0 R >>\n";
    let doc = Document::load(source.as_bytes()).unwrap();
    let pages = doc.pages();
    assert_eq!(pages.len(), 3);
    assert_eq!(pages[0].rotate, 90);
    assert_eq!(pages[2].id, Some(3));
}
