use ryn_api::{BookQueueFault, BookQueueLibrary, BookQueueState, BookQueueStop};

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
        ),
        (
            ended(9, &[DamagedFile; 3]),
            "Added 9 books to Home library. 3 books did not download. The Grammar of Rivers: the file arrived damaged.",
        ),
        (
            ended(0, &[DamagedFile; 12]),
            "None of the 12 books downloaded. The Grammar of Rivers: the file arrived damaged.",
        ),
        (
            ended(0, &[DamagedFile]),
            "The Grammar of Rivers did not download. The file arrived damaged.",
        ),
    ];
    for (end, message) in cases {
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
        assert!(applied.said.is_some());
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
    assert!(user.said.is_some());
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
#[test]
fn the_largest_list_and_a_queue_with_each_of_its_books_stay_quick() {
    const COUNT: usize = ryn_api::MAX_BOOK_LIST_ENTRIES;
    let mut state = page();
    let books = (0..COUNT).map(|n| entry(n, &format!("book-{n}"), "A book", &["Mystery"], 1));
    let seq = state.book_sources.list_request();
    let list = list(ryn_api::BookListState::Fresh, books.collect());
    state.apply_book_list(seq, Ok(list));
    let waits = ryn_api::QueuedBookState::Waiting;
    let mut all = queue(BookQueueState::Running);
    all.books = (0..COUNT)
        .map(|n| queued(&format!("book-{n}"), "A book", waits))
        .collect();
    let mut next = all.clone();
    next.books.remove(0);
    next.libraries[0].added += 1;
    let start = std::time::Instant::now();
    look(&mut state, all);
    assert!(look(&mut state, next).arrived);
    let took = start.elapsed();
    assert!(took.as_secs_f32() < 2.0, "{took:?}");
}
