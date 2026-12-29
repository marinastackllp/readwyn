use crate::book::open;
use ryn_fixtures::plain_book::{epub, package};

const SPINE: usize = 1_000;

/// The spine names one chapter many times, and each entry of the contents goes to the chapter at
/// its end.
fn book(spine: usize) -> Vec<u8> {
    let mut items = vec!["a.xhtml"; spine];
    items.push("b.xhtml");
    let nav = "<li><a href=\"b.xhtml\">Part</a></li>".repeat(20);
    epub(&[
        (
            "nav.xhtml",
            format!("<nav epub:type=\"toc\"><ol>{nav}</ol></nav>"),
        ),
        ("a.xhtml", "<p>A short page.</p>".to_owned()),
        ("b.xhtml", "<p>The last page.</p>".to_owned()),
        ("c.opf", package(["nav.xhtml", "a.xhtml", "b.xhtml"], items)),
    ])
}

/// The open looks up the chapter of each entry of the contents. It takes much more time than its
/// lookups, so the test measures them alone.
#[test]
fn sec_a_lookup_of_a_chapter_does_not_search_a_long_spine() {
    let books = [SPINE, 4 * SPINE].map(|spine| (spine, open(&book(spine)).1));
    for (spine, doc) in &books {
        assert_eq!(doc.toc().len(), 20);
        assert!(
            doc.toc()
                .iter()
                .all(|entry| entry.chapter as usize == *spine)
        );
    }
    ryn_test_rules::cpu::assert_linear(
        "one lookup for each item of a long spine",
        SPINE,
        |size| books.iter().find(|(spine, _)| *spine == size).unwrap(),
        |(spine, doc)| {
            for _ in 0..*spine {
                assert_eq!(doc.chapter_index("b.xhtml"), Some(*spine));
            }
        },
    );
}
