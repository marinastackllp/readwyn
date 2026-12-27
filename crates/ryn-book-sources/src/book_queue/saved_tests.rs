use super::*;
use crate::support::{SOURCE, entry};

fn saved_book(n: u8) -> SavedBook {
    let entry = entry(n);
    SavedBook {
        source: SOURCE.to_owned(),
        entry: entry.id,
        title: entry.title,
        epub: entry.epub,
        library: LibraryId("home".to_owned()),
        state: SavedBookState::Waiting,
    }
}

pub(crate) fn asked(books: &[u8]) -> Change {
    Change::Asked {
        place: LibraryPlace {
            id: LibraryId("home".to_owned()),
            name: "Home library".to_owned(),
            computer: Some(LibraryComputer {
                id: "server".to_owned(),
                name: "The other computer".to_owned(),
            }),
        },
        books: books.iter().map(|n| saved_book(*n)).collect(),
    }
}

fn after(changes: Vec<Change>) -> Saved {
    let mut saved = Saved::default();
    for change in changes {
        // Each change goes through the file.
        let json = serde_json::to_string(&change).unwrap();
        let read: Change = serde_json::from_str(&json).unwrap();
        assert!(read.is_valid(), "{json}");
        assert_eq!(read, change);
        saved.apply(read);
        let whole = serde_json::to_string(&Change::Whole(saved.clone())).unwrap();
        let Change::Whole(read) = serde_json::from_str(&whole).unwrap() else {
            panic!("{whole}");
        };
        assert_eq!(read, saved);
    }
    saved
}

fn failed(book: Serial) -> Change {
    Change::Failed {
        books: vec![book],
        fault: BookQueueFault::DamagedFile,
    }
}

#[test]
fn the_queue_tells_the_place_of_the_present_book_and_the_bytes() {
    let saved = after(vec![asked(&[1, 2, 3, 4]), Change::Added(1), failed(2)]);
    let state = QueuedBookState::Downloading { done: 0, total: 1 };
    let queue = saved.shown(Some((3, state)));
    assert_eq!(queue.added(), 1);
    assert_eq!(queue.failed().count(), 1);
    assert_eq!(queue.books.len(), 3);
    assert_eq!(queue.present().unwrap().entry, entry(3).id);
    assert_eq!((queue.done, queue.total), (1, 3));
    let library = queue.library(&LibraryId("home".to_owned())).unwrap();
    assert_eq!(library.computer.as_deref(), Some("The other computer"));
}

#[test]
fn the_result_stays_until_the_window_showed_it() {
    let all_added = vec![asked(&[1]), Change::Added(1)];
    assert_eq!(
        after(all_added.clone()).state(),
        BookQueueState::Ended { shown: false }
    );
    assert_eq!(
        after([all_added, vec![Change::EndShown]].concat()),
        Saved::default()
    );
    let one_failed = vec![asked(&[1, 2]), Change::Added(1), failed(2)];
    let shown = [one_failed, vec![Change::EndShown]].concat();
    let ended = after(shown.clone());
    assert_eq!(ended.state(), BookQueueState::Ended { shown: true });
    let dismissed = [shown, vec![Change::TakenOut(2)]].concat();
    assert_eq!(after(dismissed), Saved::default());
}

#[test]
fn a_new_download_after_the_result_counts_from_0_and_keeps_the_failed_book() {
    let saved = after(vec![
        asked(&[1, 2]),
        Change::Added(1),
        failed(2),
        Change::EndShown,
        asked(&[3]),
    ]);
    let queue = saved.shown(None);
    assert_eq!((queue.added(), queue.done, queue.total), (0, 0, 1));
    assert_eq!(queue.failed().count(), 1);
    assert_eq!(queue.state, BookQueueState::Running);
}

#[test]
fn a_queue_without_a_waiting_book_never_waits() {
    let taken_out = after(vec![
        asked(&[1]),
        Change::Stopped(BookQueueStop::User),
        Change::TakenOut(1),
    ]);
    assert_eq!(taken_out, Saved::default());
    let some_added = after(vec![
        asked(&[1, 2]),
        Change::Added(1),
        Change::Stopped(BookQueueStop::User),
        Change::TakenOut(2),
    ]);
    assert_eq!(some_added.state(), BookQueueState::Ended { shown: false });
}

#[test]
fn a_failed_book_that_gets_a_new_try_goes_to_the_end() {
    let saved = after(vec![asked(&[1, 2]), failed(1), Change::Again(vec![1])]);
    let order: Vec<String> = saved.unfinished().map(|(_, b)| b.entry.clone()).collect();
    assert_eq!(order, [entry(2).id, entry(1).id]);
}
