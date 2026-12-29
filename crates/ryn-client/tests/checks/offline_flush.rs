use ryn_api::calls::*;
use ryn_api::{ErrorKind, HighlightChange, HighlightColor, PendingChanges, ReadingPosition};
use ryn_client::offline::{OpenReading, Queued};

use crate::other_computer::{Calls, Fault, OtherComputer, highlight_with};

#[test]
fn a_highlight_made_offline_is_made_once_after_a_fault_at_its_send() {
    for fault in [Fault::AnswerLost, Fault::AppStops] {
        let (other, book) = OtherComputer::with_a_book();
        let library = &other.library;
        let offline = other.offline();
        other.keep(&offline, book);
        offline.open_reader(library, book).unwrap();
        let made = offline
            .queue_highlight(library, book, &highlight_with(None))
            .unwrap();
        let change = HighlightChange::both(Some("A note".into()), HighlightColor::Blue);
        offline
            .queue_update(library, book, &made.id, &change)
            .unwrap();
        offline.close_reader(library, book);

        let is_highlight = |change: &Queued| matches!(change, Queued::Highlight { .. });
        let call = offline.queued().iter().position(is_highlight).unwrap();
        let first = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            other
                .offline()
                .flush(&Calls::with(&other.core, call, fault))
                .map_err(|error| error.kind)
        }));
        match fault {
            Fault::AnswerLost => assert_eq!(first.unwrap(), Err(ErrorKind::Network)),
            Fault::AppStops => assert!(first.is_err()),
        }
        let on_the_server = || other.core.book(library, book).unwrap().annotations;
        assert_eq!(on_the_server().len(), 1, "{fault:?}: the call came");
        let offline = other.offline();
        offline.flush(&Calls::to(&other.core)).unwrap();

        assert!(offline.queued().is_empty(), "{fault:?}");
        let notes = on_the_server();
        let shown: Vec<_> = notes
            .iter()
            .map(|a| (a.text.as_str(), a.note.as_deref(), a.color))
            .collect();
        let once = (made.text.as_str(), Some("A note"), HighlightColor::Blue);
        assert_eq!(shown, [once], "{fault:?}");
    }
}

#[test]
fn a_reading_that_did_not_open_again_opens_at_the_next_flush() {
    let (other, book) = OtherComputer::with_a_book();
    let offline = other.offline();
    let reader = other.core.open_reader(&other.library, book).unwrap();
    let ebook = OpenReading {
        comic: false,
        private: false,
        chapter_lengths: Vec::new(),
    };
    offline.opened_on_server(&other.library, book, ebook, None);
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 4,
    };
    offline
        .queue_position(&other.library, book, &position)
        .unwrap();

    // Call 2 is the open again, after the close (0) and the page (1).
    let first = Calls::with(&other.core, 2, Fault::AnswerLost);
    offline.flush(&first).unwrap();
    assert_eq!(first.count(), 3);
    let second = Calls::to(&other.core);
    offline.flush(&second).unwrap();
    assert_eq!(second.count(), 1, "the second flush opens the reading");
    let third = Calls::to(&other.core);
    offline.flush(&third).unwrap();
    assert_eq!(third.count(), 0);
}

#[test]
fn a_bookmark_made_offline_reaches_the_server_once() {
    let (other, book) = OtherComputer::with_a_book();
    let library = &other.library;
    let offline = other.offline();
    other.keep(&offline, book);
    let reader = offline.open_reader(library, book).unwrap();
    let bookmark_at = |offset| {
        let position = ReadingPosition {
            chapter: reader.chapters[0].clone(),
            offset,
        };
        offline.queue_bookmark(library, book, &position).unwrap()
    };
    let (made, gone) = (bookmark_at(0), bookmark_at(1));
    offline
        .queue_bookmark_removal(library, book, &gone.id)
        .unwrap();
    assert_eq!(offline.pending().bookmarks, 1);
    offline.close_reader(library, book);
    let again = offline.open_reader(library, book).unwrap();
    assert_eq!(
        again.bookmarks,
        std::slice::from_ref(&made),
        "the copy shows it"
    );
    offline.close_reader(library, book);

    let is_bookmark = |change: &Queued| matches!(change, Queued::Bookmark { .. });
    let call = offline.queued().iter().position(is_bookmark).unwrap();
    let first = Calls::with(&other.core, call, Fault::AnswerLost);
    assert_eq!(offline.flush(&first).unwrap_err().kind, ErrorKind::Network);
    let on_the_server = || other.core.book(library, book).unwrap().bookmarks;
    assert_eq!(on_the_server(), std::slice::from_ref(&made));
    offline.flush(&Calls::to(&other.core)).unwrap();
    assert_eq!(on_the_server(), [made]);
    assert_eq!(offline.pending(), PendingChanges::default());
}
