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
fn only_a_stop_about_a_library_ends_when_the_user_takes_out_its_last_book() {
    let mut other = saved_book(2);
    other.library = LibraryId("other".to_owned());
    let place = LibraryPlace {
        id: other.library.clone(),
        name: "Other library".to_owned(),
        computer: None,
    };
    let books = vec![other];
    let asked_other = Change::Asked { place, books };
    let cases = [
        (BookQueueStop::LibraryOutOfReach, false),
        (BookQueueStop::LibraryDiskFull, false),
        (BookQueueStop::NotAllowed, false),
        (BookQueueStop::LibraryGone, false),
        (BookQueueStop::User, true),
        (BookQueueStop::DiskFull, true),
        (BookQueueStop::DiskError, true),
        (BookQueueStop::NoNetwork, true),
    ];
    for (reason, stays) in cases {
        let saved = after(vec![
            asked(&[1]),
            asked_other.clone(),
            Change::Stopped(reason),
            Change::TakenOut(1),
        ]);
        let expected = if stays {
            BookQueueState::Stopped(reason)
        } else {
            BookQueueState::Running
        };
        assert_eq!(saved.state(), expected, "{reason:?}");
    }
}

#[test]
fn another_file_or_library_or_book_is_another_download() {
    let book = saved_book(1);
    let changed = |change: fn(&mut SavedBook)| {
        let mut other = saved_book(1);
        change(&mut other);
        book.is_same_download(&other)
    };
    assert!(changed(|book| book.title = "Another title".to_owned()));
    assert!(!changed(|book| book.epub = entry(2).epub));
    assert!(!changed(|book| book.library = LibraryId("other".to_owned())));
    assert!(!changed(|book| book.entry = "sample-2".to_owned()));
    assert!(!changed(|book| book.source = "other".to_owned()));
}

#[test]
fn sec_a_line_with_a_value_that_the_app_never_writes_does_not_count() {
    type Break = fn(&mut LibraryPlace, &mut SavedBook);
    let is_valid = |change: Break| {
        let Change::Asked { mut place, .. } = asked(&[1]) else {
            unreachable!()
        };
        let mut book = saved_book(1);
        change(&mut place, &mut book);
        let mut saved = Saved::default();
        saved.libraries.push(SavedLibrary {
            place: place.clone(),
            added: 0,
        });
        saved.insert(1, book.clone());
        let books = vec![book];
        let asked = Change::Asked { place, books };
        [asked.is_valid(), Change::Whole(saved).is_valid()]
    };
    let valid: [(&str, Break); 2] = [
        ("as the app writes it", |_, _| {}),
        ("the longest name", |place, _| {
            place.name = "a".repeat(2_000)
        }),
    ];
    for (what, change) in valid {
        assert_eq!(is_valid(change), [true, true], "{what}");
    }
    let hostile: [(&str, Break); 10] = [
        ("the source", |_, book| book.source = "../a".to_owned()),
        ("the entry", |_, book| book.entry = "../a".to_owned()),
        ("the title", |_, book| book.title = "a\u{202e}b".to_owned()),
        ("the size", |_, book| book.epub.size = 0),
        ("the library of the book", |_, book| {
            book.library.0 = "other".to_owned();
        }),
        ("the ID of the library", |place, book| {
            place.id.0 = "a\nb".to_owned();
            book.library = place.id.clone();
        }),
        ("the name", |place, _| place.name = "a\u{202e}b".to_owned()),
        ("the length of the name", |place, _| {
            place.name = "a".repeat(2_001);
        }),
        ("the ID of the computer", |place, _| {
            place.computer.as_mut().unwrap().id = String::new();
        }),
        ("the name of the computer", |place, _| {
            place.computer.as_mut().unwrap().name = "a\nb".to_owned();
        }),
    ];
    for (what, change) in hostile {
        assert_eq!(is_valid(change), [false, false], "{what}");
    }
}

#[test]
fn sec_a_queue_has_at_most_256_libraries() {
    let first = LibraryId("home".to_owned());
    let new = LibraryId("new".to_owned());
    let mut saved = Saved::default();
    saved.apply(asked(&[1]));
    let library = saved.libraries[0].clone();
    for (libraries, takes_new, is_valid) in
        [(255, true, true), (256, false, true), (257, false, false)]
    {
        while saved.libraries.len() < libraries {
            let mut library = library.clone();
            library.place.id.0 = format!("library-{}", saved.libraries.len());
            saved.libraries.push(library);
        }
        assert_eq!(saved.takes_library(&new), takes_new, "{libraries}");
        assert!(saved.takes_library(&first), "{libraries}");
        let whole = Change::Whole(saved.clone());
        assert_eq!(whole.is_valid(), is_valid, "{libraries}");
    }
}

#[test]
fn a_failed_book_that_gets_a_new_try_goes_to_the_end() {
    let saved = after(vec![asked(&[1, 2]), failed(1), Change::Again(vec![1])]);
    let order: Vec<String> = saved.unfinished().map(|(_, b)| b.entry.clone()).collect();
    assert_eq!(order, [entry(2).id, entry(1).id]);
}
