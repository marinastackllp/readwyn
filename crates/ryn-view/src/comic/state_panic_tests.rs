use super::*;

#[test]
fn a_comic_without_pages_stays_on_its_page_after_a_drag_on_the_track() {
    // A reply of a paired server can give a comic without pages.
    let state = ComicState::new(
        Source::Library(LibraryId("home".into())),
        ComicBook {
            book: BookId(7),
            title: "The Lantern Keeper".into(),
            pages: Vec::new(),
            direction: ReadingDirection::LeftToRight,
            position: None,
            bookmarks: Vec::new(),
            series: None,
        },
        ReaderSettings::default(),
    );
    assert_eq!(state.scrub_target(0.5), 0);
}
