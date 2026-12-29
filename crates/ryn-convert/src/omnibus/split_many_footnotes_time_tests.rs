use super::super::pages_of_the_reading_order_tests::{XHTML, book, page};
use super::*;

const PAGE: &str = "OEBPS/ch1.xhtml";

#[test]
fn sec_many_links_to_footnotes_of_one_page_resolve_in_linear_time() {
    let manifest = format!(r#"<item id="c1" href="ch1.xhtml" media-type="{XHTML}"/>"#);
    let files = [("ch1.xhtml", page("One", "<p>Words.</p>"))];
    let source = Source::read(&book("Notes", &manifest, &["c1"], &[], &files)).unwrap();
    let notes = |size: usize| {
        let ids: Vec<String> = (0..size).map(|n| format!("note{n:06}")).collect();
        let piece = Piece {
            doc: 0,
            starts_at_top: true,
            ids: ids.iter().cloned().collect(),
            html: String::new(),
        };
        (ids, piece)
    };
    ryn_test_rules::cpu::assert_linear(
        "the search of the footnotes of one page",
        1_000,
        notes,
        |(ids, piece)| {
            let in_book = HashMap::from([(PAGE, &piece)]);
            let pages = HashSet::from([PAGE]);
            for id in &ids {
                let target = resolve_in(&source, &in_book, &pages, PAGE, Some(id));
                assert_eq!(target, Target::Keep, "{id}");
            }
        },
    );
}
