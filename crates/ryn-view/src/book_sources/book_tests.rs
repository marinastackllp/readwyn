use ryn_api::{BookQueue, Connection, LibraryId};

use super::super::fixtures::*;
use super::*;

fn page_of(state: &ViewState, id: &str) -> BookPage {
    let entry = state.book_sources.entry(id).expect("an entry").clone();
    state.source_book_page(&entry)
}

fn label(state: &ViewState, id: &str) -> (String, Option<String>) {
    let entry = state.book_sources.entry(id).expect("an entry");
    let page = page_of(state, id);
    (page.button.label(entry), page.words)
}

fn words(button: &str, words: Option<&str>) -> (String, Option<String>) {
    (button.to_owned(), words.map(str::to_owned))
}

#[test]
fn the_facts_leave_out_what_the_entry_does_not_have() {
    let mut book = entry(1, "a", "A", &[], 1);
    assert_eq!(entry_facts(&book), "1874 · 96,400 words · English");
    book.year = Some(-8);
    book.words = 1;
    assert_eq!(entry_facts(&book), "8 BC · 1 word · English");
    book.year = None;
    book.words = 0;
    assert_eq!(entry_facts(&book), "English");
}

#[test]
fn the_page_of_a_book_names_each_author_and_each_translator() {
    let mut book = entry(1, "a", "A", &[], 1);
    assert_eq!(entry_translators(&book), None);
    book.translators = vec!["Helen Ashdown".to_owned()];
    assert_eq!(
        entry_translators(&book).as_deref(),
        Some("Translated by Helen Ashdown")
    );
    book.translators.push("Ruth Hadley".to_owned());
    assert_eq!(
        entry_translators(&book).as_deref(),
        Some("Translated by Helen Ashdown and Ruth Hadley")
    );
    book.authors = ["Elias Rudd", "Harriet Rudd", "Thomas Ellery Vaughan"]
        .map(str::to_owned)
        .to_vec();
    assert_eq!(
        entry_authors(&book),
        "Elias Rudd, Harriet Rudd and Thomas Ellery Vaughan"
    );
}

#[test]
fn the_page_of_a_book_has_the_button_of_its_state() {
    let mut state = page();
    own(&mut state, &[(3, 9)]);
    let mut running = queue(BookQueueState::Running);
    running.books.push(queued(
        RIVERS,
        "The Grammar of Rivers",
        QueuedBookState::Failed(BookQueueFault::DamagedFile),
    ));
    look(&mut state, running);
    assert_eq!(label(&state, CLOCKS), words("Stop", Some("1.0 of 1.8 MB")));
    assert!(!page_of(&state, CLOCKS).described);
    assert!(!page_of(&state, CLOCKS).button.is_primary());
    assert_eq!(
        label(&state, HARBOUR),
        words("Don’t download", Some("Waits for 1 other book"))
    );
    assert!(!page_of(&state, HARBOUR).button.is_primary());
    assert_eq!(
        label(&state, RIVERS),
        words("Try again", Some("The file arrived damaged."))
    );
    assert!(page_of(&state, RIVERS).is_fault);
    assert_eq!(label(&state, ORCHARDS), words("Read", None));
    assert!(page_of(&state, ORCHARDS).button.is_primary());
    look(
        &mut state,
        one_book(BookQueueState::Running, QueuedBookState::Waiting),
    );
    assert_eq!(label(&state, CLOCKS), words("Don’t download", None));
    look(&mut state, BookQueue::default());
    assert_eq!(label(&state, CLOCKS), words("Download · 1.8 MB", None));
    let entry = state.book_sources.entry(CLOCKS).expect("an entry");
    assert_eq!(
        page_of(&state, CLOCKS).button.spoken(entry),
        "Download The Clocks of Lindau, 1.8 MB"
    );
}

#[test]
fn a_stopped_queue_gives_continue_with_its_reason() {
    let mut state = page();
    look(
        &mut state,
        queue(BookQueueState::Stopped(BookQueueStop::DiskFull)),
    );
    let reason = Some("The disk is full. Make space on the disk.");
    assert_eq!(label(&state, CLOCKS), words("Continue", reason));
    assert!(page_of(&state, CLOCKS).button.is_primary());
    assert!(page_of(&state, CLOCKS).is_fault);
    assert_eq!(page_of(&state, CLOCKS).second, None);
    assert_eq!(label(&state, HARBOUR), words("Continue", reason));
    assert_eq!(
        page_of(&state, HARBOUR).second,
        Some(PageButton::Act(EntryAction::Skip))
    );
    look(
        &mut state,
        queue(BookQueueState::Stopped(BookQueueStop::User)),
    );
    assert_eq!(
        label(&state, CLOCKS),
        words("Continue", Some("9 books wait."))
    );
    assert!(!page_of(&state, CLOCKS).is_fault, "the user stopped it");
    look(
        &mut state,
        one_book(BookQueueState::Stopped(BookQueueStop::User), PART),
    );
    assert_eq!(label(&state, CLOCKS), words("Continue", None));
    look(
        &mut state,
        queue(BookQueueState::Stopped(BookQueueStop::LibraryGone)),
    );
    assert_eq!(
        label(&state, HARBOUR),
        words(
            "Cancel download",
            Some("Home library does not exist any more.")
        )
    );
    assert_eq!(page_of(&state, HARBOUR).second, None);
}

#[test]
fn a_tile_says_its_state_without_a_percent() {
    let mut state = page();
    own(&mut state, &[(3, 9)]);
    look(&mut state, queue(BookQueueState::Running));
    let said = |state: &ViewState, id| state.entry_described(id);
    assert_eq!(said(&state, CLOCKS).as_deref(), Some("downloading"));
    assert_eq!(said(&state, HARBOUR).as_deref(), Some("waits"));
    assert_eq!(said(&state, ORCHARDS).as_deref(), Some("in Home library"));
    assert_eq!(said(&state, RIVERS), None);
    look(
        &mut state,
        queue(BookQueueState::Stopped(BookQueueStop::User)),
    );
    assert_eq!(said(&state, CLOCKS).as_deref(), Some("waits"));
}

#[test]
fn a_tile_shows_only_the_library_of_the_window() {
    let mut state = page();
    look(&mut state, queue(BookQueueState::Running));
    own(&mut state, &[(3, 9)]);
    assert_eq!(state.entry_state(ORCHARDS), EntryState::Owned(BookId(9)));
    state.select_library(work());
    assert_eq!(state.screen, crate::state::Screen::BookSources);
    assert_eq!(state.entry_state(CLOCKS), EntryState::Rest);
    assert_eq!(state.entry_state(ORCHARDS), EntryState::Rest);
    state.select_library(home());
    assert!(matches!(
        state.entry_state(CLOCKS),
        EntryState::Present { .. }
    ));
}

#[test]
fn the_menu_has_the_action_of_the_state() {
    let mut state = page();
    look(&mut state, queue(BookQueueState::Running));
    let labels = |state: &ViewState, id| {
        let items = state.entry_menu(id).into_iter();
        items.map(EntryMenuItem::label).collect::<Vec<_>>()
    };
    assert_eq!(labels(&state, RIVERS), ["Open", "Download", "Select"]);
    assert_eq!(
        labels(&state, HARBOUR),
        ["Open", "Don’t download", "Select"]
    );
    assert_eq!(labels(&state, CLOCKS), ["Open", "Stop", "Select"]);
    state.book_sources.selection.toggle(CLOCKS.to_owned());
    look(
        &mut state,
        queue(BookQueueState::Stopped(BookQueueStop::User)),
    );
    assert_eq!(labels(&state, CLOCKS), ["Open", "Continue", "Deselect"]);
}

#[test]
fn a_book_of_the_queue_asks_with_its_key_and_another_one_starts() {
    let mut state = page();
    let mut end = ended(1, &[BookQueueFault::DamagedFile]);
    end.books.push(QueuedBook {
        library: LibraryId("work".to_owned()),
        ..queued(HARBOUR, "The Harbour at Wexley", QueuedBookState::Waiting)
    });
    look(&mut state, end.clone());
    assert_eq!(
        state.entry_request(RIVERS, EntryAction::TryAgain),
        Some(QueueRequest::Control(BookQueueControl::TryAgain(
            end.books[0].key()
        )))
    );
    state.dismiss_queue();
    look(&mut state, BookQueue::default());
    let again = state.entry_request(RIVERS, EntryAction::TryAgain);
    let Some(QueueRequest::Start { books, library, .. }) = again else {
        panic!("a new download: {again:?}");
    };
    assert_eq!((books.len(), library), (1, home()));
    look(&mut state, BookQueue::default());
    look(&mut state, queue(BookQueueState::Running));
    assert!(matches!(
        state.entry_request(HARBOUR, EntryAction::Skip),
        Some(QueueRequest::Control(BookQueueControl::Dismiss(_)))
    ));
    assert_eq!(state.entry_request(RIVERS, EntryAction::Skip), None);
}

#[test]
fn a_second_try_of_a_start_has_the_step_of_the_first_one_and_another_start_does_not() {
    let here = Connection::this_mac("Study");
    let start = |ids: &[usize], library: LibraryId| QueueRequest::Start {
        source: "classics".into(),
        books: ids.iter().map(|at| entries()[*at].clone()).collect(),
        library,
    };
    let again = |id: &str| {
        let book = queued(id, id, QueuedBookState::Waiting);
        QueueRequest::Control(BookQueueControl::TryAgain(book.key()))
    };
    let starts = [
        start(&[0, 1], home()),
        start(&[0], home()),
        start(&[0, 1], work()),
        again("emma"),
        again("middlemarch"),
        QueueRequest::Control(BookQueueControl::TryAgainAll),
        QueueRequest::Control(BookQueueControl::Continue),
    ];
    let steps = starts.each_ref().map(|start| start.start_step(&here));
    for (at, step) in steps.iter().enumerate() {
        assert!(step.is_some());
        let equal = steps.iter().filter(|other| *other == step).count();
        assert_eq!(equal, 1, "{at}");
    }
    assert_eq!(start(&[1, 0], home()).start_step(&here), steps[0]);
    let stop = QueueRequest::Control(BookQueueControl::Stop);
    assert_eq!(stop.start_step(&here), None);
}
