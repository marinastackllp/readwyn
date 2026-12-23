//! The IDs of the highlights that the read of the device database leaves out for their
//! length: a sync takes none of them as deleted on the Kobo.

use ryn_fixtures::kobo::{KoboBook, KoboHighlight, KoboLayout, write_device_at};

#[test]
fn the_ids_of_long_highlights_leave_out_short_and_hidden_ones() {
    // A database version without `Bookmark.Type`, and one with it.
    for layout in [KoboLayout::new(163), KoboLayout::owners_libra_colour()] {
        let root = tempfile::tempdir().unwrap();
        let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
        book.chapters = vec![("OEBPS/ch1.xhtml".into(), Some("One".into()))];
        let most = "w".repeat(crate::MAX_TEXT_BYTES as usize);
        let long = format!("{most}w");
        let highlight = |id: &str, text: &str, note: Option<&str>| {
            KoboHighlight::new(id, "OEBPS/ch1.xhtml", text, note)
        };
        let mut hidden = highlight("hidden", &long, None);
        hidden.hidden = true;
        book.highlights = vec![
            highlight("most", &most, None),
            highlight("long-text", &long, None),
            highlight("long-note", "Short.", Some(&long)),
            hidden,
        ];
        write_device_at(&root.path().join("KOBOeReader"), &[book], &layout);
        let device = crate::detect(root.path()).remove(0);
        let mut over = device.highlights_over_limit().unwrap();
        over.sort();
        let book = "file:///mnt/onboard/Books/A - B.kepub.epub".to_owned();
        assert_eq!(
            over,
            ["long-note", "long-text"].map(|id| (id.to_owned(), book.clone()))
        );
        let read = device.read_annotations().unwrap();
        let read: Vec<&str> = read.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(read, ["most"]);
    }
}
