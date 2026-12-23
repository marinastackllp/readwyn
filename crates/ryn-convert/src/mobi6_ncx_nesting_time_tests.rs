use super::*;

use std::sync::mpsc;
use std::time::Duration;

#[test]
fn sec_nest_of_many_ncx_children_ends_in_time() {
    const COUNT: usize = 400_000;
    let entry = |label: String| {
        Some(TocEntry {
            label,
            href: String::new(),
            children: Vec::new(),
        })
    };
    let mut entries: Vec<(Option<TocEntry>, u64, Option<usize>)> = Vec::with_capacity(COUNT);
    entries.push((entry("0".to_owned()), 0, None));
    for i in 1..COUNT {
        entries.push((entry(i.to_string()), 1, Some(0)));
    }
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("sec_s05_2".into())
        .spawn(move || {
            let toc = nest(entries);
            let roots = toc.len();
            let children: Vec<String> = toc
                .first()
                .map(|r| r.children.iter().take(3).map(|c| c.label.clone()).collect())
                .unwrap_or_default();
            let _ = tx.send((roots, children));
        })
        .expect("a worker thread");
    let (roots, children) = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("nest of 400,000 NCX entries with one parent did not end in 10 s");
    assert_eq!(
        roots, 1,
        "every entry after the first is a child of the first"
    );
    assert_eq!(
        children,
        vec!["1".to_owned(), "2".to_owned(), "3".to_owned()],
        "the children keep the order of the index"
    );
}
