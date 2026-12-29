use ryn_api::calls::*;
use ryn_api::{
    Annotation, BookId, Bookmark, HighlightChange, NewHighlight, PlacedHighlight, ReadingPosition,
};
use ryn_client::offline::Offline;

use crate::other_computer::{OtherComputer, highlight_with};

const LATER: &str = "Second thoughts, written on the train.";

fn kept_with_a_note() -> (OtherComputer, BookId, Annotation, Offline) {
    let (other, book) = OtherComputer::with_a_book();
    let new = highlight_with(Some("First thoughts."));
    let made = other.core.create_highlight(&other.library, book, &new);
    let offline = other.offline();
    other.keep(&offline, book);
    (other, book, made.unwrap(), offline)
}

fn page_of_the_copy(
    other: &OtherComputer,
    offline: &Offline,
    book: BookId,
) -> (Vec<PlacedHighlight>, Vec<Bookmark>) {
    let reader = offline.open_reader(&other.library, book).unwrap();
    let chapter = offline.reader_chapter(&other.library, book, 0).unwrap();
    offline.close_reader(&other.library, book);
    (chapter.highlights, reader.bookmarks)
}

fn send(other: &OtherComputer, offline: &Offline) {
    offline.flush(&*other.core).unwrap();
    assert!(offline.queued().is_empty());
}

#[test]
fn a_note_sent_from_the_kept_copy_stays_in_the_copy() {
    let (other, book, made, offline) = kept_with_a_note();
    offline.open_reader(&other.library, book).unwrap();
    let change = HighlightChange::note(Some(LATER.into())).over(made.note.as_deref());
    offline
        .queue_update(&other.library, book, &made.id, &change)
        .unwrap();
    offline.close_reader(&other.library, book);

    let is_shown = |when: &str| {
        let (shown, _) = page_of_the_copy(&other, &offline, book);
        let shown: Vec<_> = shown.iter().map(|h| h.note.as_deref()).collect();
        assert_eq!(shown, [Some(LATER)], "{when}, the page");
        let details = offline.detail_with_queue(&other.library, book).unwrap();
        let details = details.into_highlight(&made.id).unwrap();
        assert_eq!(details.note.as_deref(), Some(LATER), "{when}, the details");
    };
    is_shown("before the send");
    send(&other, &offline);
    let stored = other.core.book(&other.library, book).unwrap();
    let stored = stored.into_highlight(&made.id).unwrap();
    assert_eq!(stored.note.as_deref(), Some(LATER), "the other computer");
    is_shown("after the send");
}

#[test]
fn the_open_page_shows_the_note_that_a_send_joined_with_the_note_of_the_other_mac() {
    const THERE: &str = "Written on the other computer.";
    let (other, book, made, offline) = kept_with_a_note();
    let library = &other.library;
    let change = |note: &str| HighlightChange::note(Some(note.into())).over(made.note.as_deref());
    other
        .core
        .update_highlight(library, book, &made.id, &change(THERE))
        .unwrap();
    offline.open_reader(library, book).unwrap();
    offline
        .queue_update(library, book, &made.id, &change(LATER))
        .unwrap();
    send(&other, &offline);

    let chapter = offline.reader_chapter(library, book, 0).unwrap();
    let shown = chapter.highlights[0].note.clone().unwrap();
    assert!(shown.contains(THERE) && shown.contains(LATER), "{shown}");
    let stored = other.core.book(library, book).unwrap();
    let stored = stored.into_highlight(&made.id).unwrap();
    assert_eq!(stored.note, Some(shown), "the other computer");
}

#[test]
fn highlights_and_bookmarks_sent_from_the_kept_copy_stay_in_the_copy() {
    let (other, book, made, offline) = kept_with_a_note();
    let library = &other.library;
    let reader = offline.open_reader(library, book).unwrap();
    let new = NewHighlight {
        end: 10,
        ..highlight_with(Some("A new one."))
    };
    let new = offline.queue_highlight(library, book, &new).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 0,
    };
    let bookmark = offline.queue_bookmark(library, book, &position).unwrap();
    offline.queue_delete(library, book, &made.id).unwrap();
    offline.close_reader(library, book);
    send(&other, &offline);

    let shown = || {
        let (highlights, bookmarks) = page_of_the_copy(&other, &offline, book);
        let highlights: Vec<String> = highlights.into_iter().map(|h| h.id).collect();
        let bookmarks: Vec<String> = bookmarks.into_iter().map(|b| b.id).collect();
        (highlights, bookmarks)
    };
    assert_eq!(shown(), (vec![new.id.clone()], vec![bookmark.id.clone()]));

    offline.open_reader(library, book).unwrap();
    offline
        .queue_bookmark_removal(library, book, &bookmark.id)
        .unwrap();
    offline.close_reader(library, book);
    send(&other, &offline);
    assert_eq!(shown(), (vec![new.id], vec![]));
}

#[test]
fn a_copy_that_was_read_before_a_note_was_sent_keeps_the_note() {
    let (other, book, made, offline) = kept_with_a_note();
    let library = &other.library;
    let seen = offline.changes_of(library, book);
    let read = other.core.book(library, book).unwrap();
    let change = HighlightChange::note(Some(LATER.into())).over(made.note.as_deref());
    offline
        .queue_update(library, book, &made.id, &change)
        .unwrap();
    send(&other, &offline);

    let note = || {
        let kept = offline.copy_detail(library, book).unwrap();
        kept.into_highlight(&made.id).unwrap().note
    };
    let file = other.core.book_file(library, book).unwrap();
    offline
        .keep_book(library, (&read, seen), &file, false)
        .unwrap();
    assert_eq!(note().as_deref(), Some(LATER), "a keep");
    offline.remember_detail(library, (&read, seen));
    assert_eq!(note().as_deref(), Some(LATER), "a read of the details");
}
