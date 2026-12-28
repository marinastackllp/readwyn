use ryn_api::{BookId, LibraryId};

use super::*;

fn target() -> BookTarget {
    BookTarget {
        library: LibraryId("home".into()),
        book: BookId(4),
    }
}

fn file(offset: Option<u32>) -> FileContent {
    FileContent::Book(ReaderBook {
        book: BookId(0),
        title: "Frankenstein".into(),
        chapters: vec!["c.xhtml".into()],
        chapter_lengths: vec![100],
        toc: Vec::new(),
        position: offset.map(|offset| ReadingPosition {
            chapter: "c.xhtml".into(),
            offset,
        }),
        language: None,
        bookmarks: Vec::new(),
        opened_from_device: None,
    })
}

fn started(stores_place: bool) -> PlaceOfAdd {
    let place = PlaceOfAdd::default();
    place.begin(stores_place);
    place
}

fn offset(place: Option<PlaceInAddedBook>) -> Option<u32> {
    let place = place?.place;
    assert_eq!((place.library, place.book), (target().library, BookId(4)));
    Some(place.position.offset)
}

#[test]
fn the_later_of_the_close_and_the_add_gives_the_place_one_time() {
    let place = started(true);
    assert_eq!(offset(place.leave(file(Some(30)))), None);
    assert_eq!(offset(place.added(target())), Some(30));
    assert_eq!(offset(place.leave(file(Some(30)))), None);

    let place = started(true);
    assert_eq!(offset(place.added(target())), None, "the file shows");
    assert_eq!(offset(place.leave(file(Some(30)))), Some(30));
    assert_eq!(offset(place.leave(file(Some(30)))), None);
}

#[test]
fn an_add_for_private_reading_gives_no_place() {
    let place = started(false);
    assert_eq!(offset(place.leave(file(Some(30)))), None);
    assert_eq!(offset(place.added(target())), None);
}

#[test]
fn a_file_that_shows_again_gives_its_last_place() {
    for (last, stored) in [(Some(50), 50), (None, 30)] {
        let place = started(true);
        place.leave(file(Some(30)));
        assert_eq!(place.show(), Some(file(Some(30))));
        assert_eq!(offset(place.added(target())), None, "the file shows");
        assert_eq!(offset(place.leave(file(last))), Some(stored));
    }
}

#[test]
fn a_new_add_forgets_the_book_and_the_place_of_the_add_before() {
    let place = started(true);
    place.added(target());
    place.begin(true);
    assert_eq!(offset(place.leave(file(Some(30)))), None);
    place.begin(true);
    assert_eq!(offset(place.leave(file(None))), None);
    assert_eq!(offset(place.added(target())), None);
}
