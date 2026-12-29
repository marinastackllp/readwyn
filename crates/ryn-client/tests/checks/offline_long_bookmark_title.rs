use ryn_api::ReadingPosition;
use ryn_api::calls::*;

use crate::other_computer::OtherComputer;
use crate::two_computers::small_book;

/// `MAX_BOOKMARK_TEXT` of `ryn-reading`: the server cuts a longer title.
const LIMIT: usize = 4096;

#[test]
fn a_queued_bookmark_with_a_long_entry_title_reaches_the_other_mac() {
    let other = OtherComputer::new();
    let library = &other.library;
    let mut spec = small_book("The Long Road");
    spec.toc = vec![(0, "the long road ".repeat(LIMIT / 10))];
    let book = other.add(&spec);
    let offline = other.offline();
    other.keep(&offline, book);

    let reader = offline.open_reader(library, book).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: reader.toc[0].offset,
    };
    let made = offline.queue_bookmark(library, book, &position).unwrap();
    assert!(made.title.is_some_and(|title| title.len() > LIMIT));
    offline.close_reader(library, book);
    let again = offline.open_reader(library, book).unwrap();
    assert_eq!(again.bookmarks.len(), 1, "the copy shows it");
    offline.close_reader(library, book);

    offline.flush(&*other.core).unwrap();
    assert!(offline.queued().is_empty());
    let bookmarks = other.core.book(library, book).unwrap().bookmarks;
    let ids: Vec<&str> = bookmarks.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, [made.id]);
}
