use super::*;

use std::sync::mpsc;
use std::time::Duration;

#[test]
fn sec_targets_inside_a_long_run_of_page_breaks_share_one_place_in_time() {
    const BREAKS: usize = 100_000;
    const BREAK: &[u8] = b"<mbp:pagebreak/>";
    let text = BREAK.repeat(BREAKS);
    let targets: BTreeSet<usize> = (12..12 + BREAKS).collect();
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("sec_page_break_run".into())
        .spawn(move || {
            let _ = tx.send(insert_anchors(&text, &targets));
        })
        .expect("a worker thread");
    let out = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("insert_anchors in a run of 100,000 page breaks did not end in 10 s");
    let run = BREAKS * BREAK.len();
    assert!(
        out.get(..run) == Some(&BREAK.repeat(BREAKS)[..]),
        "the page breaks stay as they are, before every anchor"
    );
    let mut anchors = String::new();
    for t in 12..12 + BREAKS {
        anchors.push_str(&format!("<a id=\"{ANCHOR}{t}\"></a>"));
    }
    assert!(
        out.get(run..) == Some(anchors.as_bytes()),
        "each anchor goes after the run, in the order of its offset"
    );
}

#[test]
fn targets_after_a_shared_place_get_their_own_place() {
    let text = b"<mbp:pagebreak/><mbp:pagebreak/><p>abc</p>";
    let out = insert_anchors(text, &[1, 20, 33, 35, 37].into_iter().collect());
    assert_eq!(
        String::from_utf8_lossy(&out),
        "<mbp:pagebreak/><mbp:pagebreak/><a id=\"ryn-fp1\"></a><a id=\"ryn-fp20\"></a>\
         <a id=\"ryn-fp33\"></a><p><a id=\"ryn-fp35\"></a>ab<a id=\"ryn-fp37\"></a>c</p>"
    );
}
