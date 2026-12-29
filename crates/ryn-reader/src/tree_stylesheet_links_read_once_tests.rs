use super::*;
use crate::test_tree::{resolver, runs, texts};

#[test]
fn sec_duplicate_stylesheet_links_are_read_and_added_once() {
    let reads = Cell::new(0);
    let style_sheet = |href: &str| {
        assert_eq!(href, "s.css");
        reads.set(reads.get() + 1);
        Some("p { font-style: italic }".to_owned())
    };
    let link = r#"<link rel="stylesheet" type="text/css" href="s.css"/>"#.repeat(40);
    let built = build_chapter(
        &format!("<html><head><title>T</title>{link}</head><body><p>Text</p></body></html>"),
        &Resolver {
            style_sheet: &style_sheet,
            ..resolver()
        },
    );
    assert!(runs(texts(&built.blocks)[0])[0].style.italic);
    assert_eq!(
        reads.get(),
        1,
        "40 links to one sheet read it {reads:?} times"
    );
}
