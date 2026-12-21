//! The footer while the player bar shows (`ReaderListening.dc.html`): the line has no pages
//! left, because the player bar gives the time of the voice.

use super::*;
use crate::reader::source::Source;
use std::sync::Arc;

use crate::reader::layout::{ChapterLayout, Page};
use ryn_api::{BookId, LibraryId, ReaderBook, ReaderSettings};

fn model() -> ReaderModel {
    let book = ReaderBook {
        book: BookId(7),
        title: "A book".into(),
        chapters: vec!["c0.xhtml".into(), "c1.xhtml".into()],
        chapter_lengths: vec![100, 100],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
        opened_from_device: None,
    };
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    );
    // Chapter 0 has 15 pages, laid out; the place is on its first page.
    let page = |p: u32| {
        Arc::new(Page {
            lines: vec![],
            images: vec![],
            rules: vec![],
            start: p * 10,
            end: (p + 1) * 10,
            height: 100.0,
        })
    };
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: (0..15).map(page).collect(),
            complete: true,
        }),
    );
    model.pages.counts.insert(0, 15);
    model.pages.counts.insert(1, 3);
    model
}

#[test]
fn the_footer_has_no_pages_left_while_the_player_bar_shows() {
    let mut model = model();
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("14 pages left in chapter"),
        "the pages left of the reading before listening"
    );
    model.listen.open = true;
    assert!(model.listen.bar_shows());
    assert_eq!(
        model.footer_end_text(false),
        None,
        "the player bar gives the only time left"
    );
    // A link address and a kept place still show at the end of the line.
    model.place.link_address = Some("https://example.com/tides".to_owned());
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("https://example.com/tides")
    );
    model.place.link_address = None;
    // The player bar closes: the pages left of the reading come back.
    model.listen.open = false;
    assert_eq!(
        model.footer_end_text(false).as_deref(),
        Some("14 pages left in chapter")
    );
}
