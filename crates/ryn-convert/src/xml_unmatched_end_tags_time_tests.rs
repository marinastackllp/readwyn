use super::*;

use std::sync::mpsc;
use std::time::Duration;

#[test]
fn sec_unmatched_end_tags_parse_in_time() {
    let mut src = "<a>".repeat(40_000);
    src.push_str(&"</b>".repeat(40_000));
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("sec_s05_1".into())
        .stack_size(256 * 1024 * 1024)
        .spawn(move || {
            let doc = parse(&src);
            let open = doc.descendants().len();
            // The tree is 40,000 levels deep: do not drop it, so that only the time
            // is checked.
            std::mem::forget(doc);
            let _ = tx.send(open);
        })
        .expect("a worker thread");
    let open = rx.recv_timeout(Duration::from_secs(10)).expect(
        "xml::parse of 40,000 open elements and 40,000 unmatched end tags did not end in 10 s",
    );
    assert_eq!(open, 40_000, "every start tag is an element of the tree");
}
