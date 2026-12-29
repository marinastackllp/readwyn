use ryn_api::HighlightColor::Blue;
use ryn_api::calls::*;
use ryn_api::{BookQuery, HighlightChange, Level, ReadingPosition};

use crate::other_computer::highlight_with;
use crate::two_computers::{Computer, small_book};

#[test]
fn each_page_of_a_kept_book_shows_the_changes_that_wait() {
    let (a, b) = (Computer::new(), Computer::new());
    let (library, book) = a.library_with(&small_book("The Long Road"));
    b.pair_with(&a, Level::Reading);
    let client = &b.client;
    client.set_available_offline(&library, book, true).unwrap();
    let made = client.create_highlight(&library, book, &highlight_with(None));
    let made = made.unwrap().id;
    let rows = || client.list_books(&library, &BookQuery::default()).unwrap();
    assert_eq!((rows()[0].highlights, rows()[0].notes), (1, 0));
    assert_eq!(client.book(&library, book).unwrap().bookmarks, []);

    a.server.release();
    let reader = client.open_reader(&library, book).unwrap();
    let mut change = HighlightChange::note(Some("Second thoughts.".into())).over(None);
    change.color = Some(Blue);
    client
        .update_highlight(&library, book, &made, &change)
        .unwrap();
    let place = ReadingPosition {
        chapter: reader.chapters[1].clone(),
        offset: 4,
    };
    let bookmark = client.add_bookmark(&library, book, &place).unwrap();
    assert_eq!(client.pending_changes().unwrap().highlights, 1);

    let detail = client.book(&library, book).unwrap();
    let marks: Vec<&str> = detail.bookmarks.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(marks, [bookmark.id], "the book page");
    let changed = (Some("Second thoughts.".to_owned()), Blue);
    let shown = detail.into_highlight(&made).unwrap();
    assert_eq!((shown.note, shown.color), changed, "the book page");
    let chapter = client.reader_chapter(&library, book, 0).unwrap();
    let shown = &chapter.highlights[0];
    assert_eq!((shown.note.clone(), shown.color), changed, "the reader");
    let row = &rows()[0];
    assert_eq!((row.highlights, row.notes), (1, 1), "the library");
}
