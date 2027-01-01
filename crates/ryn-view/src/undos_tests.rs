use super::*;
use crate::book::BookTarget;
use ryn_api::{Annotation, AnnotationKind, BookId, HighlightColor, LibraryId, PageNumber};

fn library() -> LibraryId {
    LibraryId("a".into())
}

fn highlight(id: &str) -> Annotation {
    Annotation {
        id: id.into(),
        source: "kobo".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: id.into(),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: Some(PageNumber::Print("3".into())),
    }
}

fn marked(books: [u64; 2]) -> NotDuplicatesRequest {
    NotDuplicatesRequest {
        library: library(),
        books: books.map(BookId).to_vec(),
    }
}

#[test]
fn each_button_takes_only_an_undo_of_its_own_kind() {
    let (mut state, deleted) = undo_of_a_note();
    assert_eq!(state.undos.take_not_duplicates(), None);
    assert_eq!(state.undos.take_delete(), Some(deleted));

    state.undos.offer(marked([1, 2]), 2);
    assert_eq!(state.undos.take_delete(), None);
    assert_eq!(state.undos.take_not_duplicates(), Some(marked([1, 2])));
}

#[test]
fn undos_of_two_kinds_wait_in_one_order() {
    let (mut state, deleted) = undo_of_a_note();
    state.undos.keep(marked([1, 2]), None);
    assert_eq!(state.undos.take_delete(), Some(deleted));
    state.notices.message = None;
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    assert_eq!(waiting.undo, marked([1, 2]).into());
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Marked as not duplicates.")
    );
}

#[test]
fn the_undo_shows_only_with_its_own_toast_and_is_taken_once() {
    let mut state = ViewState::default();
    assert!(!state.undo_offered(0));
    let target = BookTarget {
        library: library(),
        book: BookId(1),
    };
    let undo = state.apply_delete_annotation(target, highlight("h1"));
    state.undos.offer(undo.clone(), 4);
    assert!(state.undo_offered(4));
    assert!(!state.undo_offered(5));

    state.notices.message = None;
    assert!(!state.undo_offered(4));

    assert_eq!(state.undos.take_delete(), Some(undo));
    assert_eq!(state.undos.take_delete(), None);
}

fn undo_of_a_note() -> (ViewState, UndoDelete) {
    let mut state = ViewState::default();
    let target = BookTarget {
        library: library(),
        book: BookId(1),
    };
    let mut noted = highlight("h1");
    noted.note = Some("Ask about the rain".into());
    let undo = state.apply_delete_annotation(target, noted);
    state.undos.offer(undo.clone(), 1);
    (state, undo)
}

#[test]
fn an_undo_under_an_error_waits_and_shows_with_its_own_message() {
    let (mut state, undo) = undo_of_a_note();
    state.notices.error("Offline.");
    state.undos.toast_replaced(true);
    assert!(!state.undo_offered(2));
    assert_eq!(state.undos.take_delete(), None, "no toast offers it");
    assert_eq!(state.take_waiting_undo(), None, "the error still shows");

    state.notices.message = None;
    state.undos.toast_ended();
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    assert_eq!((waiting.undo, waiting.error), (undo.into(), None));
    assert_eq!(
        (state.notices.message.as_deref(), state.notices.is_error),
        (Some("Highlight and its note deleted."), false)
    );
    assert_eq!(state.take_waiting_undo(), None, "taken once");
}

#[test]
fn an_undo_leaves_the_failure_of_another_step() {
    let (mut state, undo) = undo_of_a_note();
    state.notices.error("The rating was not saved.");
    state.say_undo(&undo.clone().into(), Some("Offline."));
    let both = Some("The rating was not saved. Offline.");
    assert_eq!(state.notices.message.as_deref(), both);
    state.notices.end_for_undo();
    assert!(state.notices.show_covered());
    let rating = Some("The rating was not saved.");
    assert_eq!(state.notices.message.as_deref(), rating);

    state.say_undo(&undo.into(), Some("Offline."));
    state.notices.error("The shelf was not saved.");
    assert_eq!(
        state.notices.message.as_deref(),
        Some("The rating was not saved. The shelf was not saved."),
        "the failed Undo waits with its button"
    );
}

#[test]
fn an_undo_of_a_closed_reader_waits_under_the_toast_that_shows() {
    let (mut state, shown) = undo_of_a_note();
    let kept = UndoDelete {
        annotation: highlight("h2"),
        ..shown.clone()
    };
    state.undos.keep(kept.clone(), Some("Offline.".into()));
    assert!(state.undo_offered(1), "the toast keeps its Undo");
    assert_eq!(state.undos.take_delete(), Some(shown));
    state.notices.message = None;
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    assert_eq!(
        (waiting.undo, waiting.error),
        (kept.into(), Some("Offline.".into()))
    );
}

#[test]
fn a_reader_holds_only_an_undo_that_a_failure_touched() {
    let (mut state, undo) = undo_of_a_note();
    assert!(!state.undos.hold(), "nothing failed");
    assert!(state.undo_offered(1), "the toast keeps its Undo");

    state.notices.error("Offline.");
    state.undos.toast_replaced(true);
    state.notices.message = None;
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    state.undos.offer_again(waiting.undo, waiting.error, 2);
    assert!(state.undos.hold(), "an error covered it");
    assert!(!state.undo_offered(2));
    assert!(!state.undos.hold(), "it waits already");
    state.notices.message = None;
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    assert_eq!((waiting.undo, waiting.error), (undo.into(), None));
}

#[test]
fn a_later_message_ends_an_undo_unless_the_undo_failed_before() {
    let (mut state, undo) = undo_of_a_note();
    state.notices.info("Copied.");
    state.undos.toast_replaced(false);
    assert!(state.undos.is_empty());

    state.notices.error("Offline.");
    state
        .undos
        .offer_again(undo.clone().into(), Some("Offline.".into()), 3);
    state.notices.info("Copied.");
    state.undos.toast_replaced(false);
    state.notices.message = None;
    state.undos.toast_ended();
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    assert_eq!(waiting.undo, undo.clone().into());
    assert_eq!(
        (state.notices.message.as_deref(), state.notices.is_error),
        (Some("Offline."), true)
    );

    state.undos.offer_again(undo.into(), waiting.error, 5);
    state.notices.message = None;
    state.undos.toast_ended();
    assert_eq!(state.take_waiting_undo(), None);
}
