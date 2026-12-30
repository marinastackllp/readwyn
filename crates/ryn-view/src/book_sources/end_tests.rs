use std::cell::RefCell;

use ryn_api::{
    BookEntry, BookId, BookQueueFault, BookQueueLibrary, BookQueueState, BookQueueStop, FileHash,
    SourceFile,
};

use super::super::EntryState;
use super::super::fixtures::*;
use super::*;

fn info(message: &str) -> QueueEnd {
    QueueEnd {
        message: message.to_owned(),
        is_error: false,
    }
}

#[test]
fn a_second_toast_waits_for_the_first() {
    let mut notices = crate::state::Notices::default();
    assert!(notices.info_after("one"));
    assert!(!notices.info_after("two"));
    assert_eq!(notices.message.as_deref(), Some("one"));
    notices.message = None;
    assert!(notices.show_covered());
    assert_eq!(notices.message.as_deref(), Some("two"));
}

#[test]
fn each_library_gets_one_toast_at_the_end() {
    let mut state = page();
    look(&mut state, queue(BookQueueState::Running));
    let mut end = ended(12, &[]);
    end.libraries.push(BookQueueLibrary {
        id: work(),
        name: "Work library".to_owned(),
        ..library(1)
    });
    end.libraries.push(library(0));
    let applied = look(&mut state, end.clone());
    assert_eq!(
        applied.ends,
        [
            info("Added 12 books to Home library."),
            info("Added 1 book to Work library.")
        ]
    );
    assert!(applied.end_shown);
    assert_eq!(applied.said, None);
    let again = look(&mut state, end);
    assert_eq!(again, QueueApplied::default());
}

#[test]
fn a_fault_shows_a_toast_only_without_the_notice() {
    use BookQueueFault::*;
    let cases = [
        (
            ended(11, &[DamagedFile]),
            "Added 11 books to Home library. 1 book did not download. The Grammar of Rivers: the file arrived damaged.",
            "1 of 12 books did not download. The Grammar of Rivers: the file arrived damaged. The other 11 books are in Home library.",
        ),
        (
            ended(9, &[DamagedFile; 3]),
            "Added 9 books to Home library. 3 books did not download. The Grammar of Rivers: the file arrived damaged.",
            "3 of 12 books did not download. The Grammar of Rivers: the file arrived damaged. The other 9 books are in Home library.",
        ),
        (
            ended(0, &[DamagedFile; 12]),
            "None of the 12 books downloaded. The Grammar of Rivers: the file arrived damaged.",
            "None of the 12 books downloaded. The Grammar of Rivers: the file arrived damaged.",
        ),
        (
            ended(0, &[DamagedFile]),
            "The Grammar of Rivers did not download. The file arrived damaged.",
            "The Grammar of Rivers did not download. The file arrived damaged.",
        ),
    ];
    for (end, message, said) in cases {
        let mut state = page();
        elsewhere(&mut state);
        let applied = look(&mut state, end.clone());
        assert_eq!(
            applied.ends,
            [QueueEnd {
                message: message.to_owned(),
                is_error: true
            }]
        );
        assert!(applied.end_shown);

        let mut state = page();
        let applied = look(&mut state, end);
        assert_eq!(applied.ends, []);
        assert!(applied.end_shown);
        assert_eq!(applied.said.as_deref(), Some(said));
    }
}

#[test]
fn the_end_waits_while_a_reader_is_open() {
    let mut state = page();
    let seq = state.book_sources.ask_queue();
    let covered = state.apply_book_queue(seq, ended(2, &[]), true);
    assert_eq!((covered.ends.len(), covered.end_shown), (0, false));
    let applied = look(&mut state, ended(2, &[]));
    assert_eq!(applied.ends, [info("Added 2 books to Home library.")]);
}

#[test]
fn a_start_and_a_stop_are_said_once() {
    let mut state = page();
    let start = look(&mut state, queue(BookQueueState::Running));
    assert_eq!(start.said.as_deref(), Some("Downloading 4 of 12 books"));
    let mut more = queue(BookQueueState::Running);
    more.done += 1_000_000;
    let step = look(&mut state, more);
    assert!(step.changed);
    assert_eq!((step.said, step.fault), (None, None));
    let user = look(
        &mut state,
        queue(BookQueueState::Stopped(BookQueueStop::User)),
    );
    assert_eq!(user.fault, None);
    assert_eq!(
        user.said.as_deref(),
        Some("The download stopped. 3 of 12 books are in Home library. 9 books wait.")
    );
    look(&mut state, queue(BookQueueState::Running));
    let full = queue(BookQueueState::Stopped(BookQueueStop::DiskFull));
    let words = "The download stopped: the disk is full. Make space on the disk. 3 of 12 books are in Home library.";
    let fault = look(&mut state, full);
    assert_eq!(fault.fault.as_deref(), Some(words));
    assert_eq!(fault.said.as_deref(), Some(words));
}

#[test]
fn an_answer_of_an_earlier_look_changes_nothing() {
    let mut state = page();
    let early = state.book_sources.ask_queue();
    look(&mut state, queue(BookQueueState::Running));
    let applied = state.apply_book_queue(early, Default::default(), false);
    assert_eq!(applied, QueueApplied::default());
    assert!(state.queue_runs());
}

#[test]
fn a_book_that_arrived_shows_no_download_before_the_answer_about_the_files() {
    let mut state = page();
    look(&mut state, queue(BookQueueState::Running));
    let mut next = queue(BookQueueState::Running);
    next.books.remove(0);
    next.libraries[0].added = 4;
    let applied = look(&mut state, next);
    assert!(applied.arrived);
    assert_eq!(
        state.entry_state(CLOCKS),
        EntryState::Present { share: 1.0 }
    );
    own(&mut state, &[(1, 7)]);
    assert_eq!(
        state.entry_state(CLOCKS),
        EntryState::Owned(ryn_api::BookId(7))
    );
    own(&mut state, &[]);
    assert_eq!(
        state.entry_state(CLOCKS),
        EntryState::Rest,
        "the library does not have the file any more"
    );
}

#[test]
fn a_book_that_the_user_took_out_is_at_rest_at_once() {
    let mut state = page();
    look(&mut state, queue(BookQueueState::Running));
    let mut next = queue(BookQueueState::Running);
    next.books.remove(1);
    let applied = look(&mut state, next);
    assert!(!applied.arrived);
    assert_eq!(state.entry_state(HARBOUR), EntryState::Rest);
}

#[test]
fn another_library_shows_no_book_that_failed_or_arrived_in_the_one_before() {
    let mut state = page();
    look(&mut state, queue(BookQueueState::Running));
    look(&mut state, ended(4, &[BookQueueFault::DamagedFile]));
    state.dismiss_queue();
    look(&mut state, BookQueue::default());
    let failed = EntryState::Failed(BookQueueFault::DamagedFile);
    assert_eq!(state.entry_state(RIVERS), failed);
    let arrived = EntryState::Present { share: 1.0 };
    assert_eq!(state.entry_state(CLOCKS), arrived);
    state.select_library(work());
    assert_eq!(state.entry_state(RIVERS), EntryState::Rest);
    assert_eq!(state.entry_state(CLOCKS), EntryState::Rest);
}

#[test]
fn an_answer_from_before_the_arrival_does_not_offer_the_book_again() {
    let mut state = page();
    look(&mut state, queue(BookQueueState::Running));
    let early = state.source_files_request().expect("a request");
    let mut next = queue(BookQueueState::Running);
    next.books.remove(0);
    next.libraries[0].added = 4;
    look(&mut state, next);
    assert!(!state.apply_source_files(&early, Default::default()));
    assert_eq!(
        state.entry_state(CLOCKS),
        EntryState::Present { share: 1.0 }
    );
}

/// The window does these steps on its own thread, twice in each second of a download.
/// A queue of `count` books, and the queue after the first one came into the library.
fn one_arrives(count: usize) -> [BookQueue; 2] {
    let any = queued("", "A book", QueuedBookState::Waiting);
    let mut all = queue(BookQueueState::Running);
    all.books = (0..count)
        .map(|n| QueuedBook {
            entry: format!("book-{n}"),
            ..any.clone()
        })
        .collect();
    let mut next = all.clone();
    next.books.remove(0);
    next.libraries[0].added += 1;
    [all, next]
}

#[test]
fn a_book_that_leaves_a_large_queue_costs_a_look_up_of_each_book() {
    let state = RefCell::new(page());
    ryn_test_rules::cpu::assert_linear(
        "the books that left the queue",
        400,
        one_arrives,
        |[all, next]| {
            let state = &mut state.borrow_mut();
            state.book_sources.queue = next;
            assert!(state.take_arrived(&all));
        },
    );
}

#[test]
fn a_large_list_and_a_queue_with_each_of_its_books_stay_quick() {
    const COUNT: usize = 140;
    let hashes: Vec<FileHash> = (0..4 * COUNT).map(hash).collect();
    let sides = |count: usize| {
        let mut state = page();
        // A clone is cheaper than the hashes of a new entry.
        let any = entry(0, "", "A book", &["Mystery"], 1);
        let hashes = &hashes[..count];
        let books = hashes.iter().enumerate().map(|(n, hash)| BookEntry {
            id: format!("book-{n}"),
            epub: SourceFile {
                sha256: hash.clone(),
                size: 1,
            },
            ..any.clone()
        });
        let seq = state.book_sources.list_request();
        let list = list(ryn_api::BookListState::Fresh, books.collect());
        state.apply_book_list(seq, Ok(list));
        let request = state.source_files_request().expect("a list and a library");
        let owned = hashes.iter().cloned().zip((0..).map(BookId)).collect();
        assert!(state.apply_source_files(&request, owned));
        (RefCell::new(state), one_arrives(count))
    };
    let (small, large) = (sides(COUNT), sides(4 * COUNT));
    ryn_test_rules::cpu::assert_linear(
        "a queue with each book of the list",
        COUNT,
        |count| {
            let (state, queues) = if count == COUNT { &small } else { &large };
            (state, queues.clone())
        },
        |(state, [all, next])| {
            let state = &mut state.borrow_mut();
            look(state, all);
            assert!(look(state, next).arrived);
        },
    );
}
