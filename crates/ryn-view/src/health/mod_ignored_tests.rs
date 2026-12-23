//! The ignored findings of a check ("Show N ignored", "Show again") and the Undo of "Not
//! duplicates" in the toast (`HealthChecksIgnored.dc.html`, `HealthNotDuplicatesUndo.dc.html`).

use super::*;
use ryn_api::health::Finding;
use ryn_api::{BookRow, Timestamp};

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec![],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec![],
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

/// The findings of Missing details: one that shows, and `ignored` ignored ones.
fn missing(ignored: u64) -> Findings {
    let finding = |id: u64| Finding {
        row: row(id, "Emma"),
        detail: "No ISBN".into(),
    };
    Findings {
        check: Check::MissingDetails,
        findings: vec![finding(1)],
        total: 1,
        ignored: ignored as u32,
        settled: 0,
        ignored_findings: (0..ignored).map(|i| finding(10 + i)).collect(),
    }
}

fn showing(findings: Findings) -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("books".into()));
    state.health.check = Some(findings.check);
    let Some(asked) = state.findings_request() else {
        panic!("a library shows");
    };
    assert!(state.apply_findings(&asked, findings));
    state
}

#[test]
fn show_n_ignored_opens_the_ignored_findings_and_another_check_closes_them() {
    let mut state = showing(missing(2));
    assert_eq!(
        state.ignored_toggle(Check::MissingDetails).as_deref(),
        Some("Show 2 ignored")
    );
    assert!(state.shown_ignored(Check::MissingDetails).is_empty());
    state.health.toggle_ignored();
    assert_eq!(
        state.ignored_toggle(Check::MissingDetails).as_deref(),
        Some("Hide ignored")
    );
    let shown: Vec<BookId> = state
        .shown_ignored(Check::MissingDetails)
        .iter()
        .map(|f| f.row.id)
        .collect();
    assert_eq!(shown, vec![BookId(10), BookId(11)]);
    state.health.toggle_ignored();
    assert!(state.shown_ignored(Check::MissingDetails).is_empty());

    state.health.toggle_ignored();
    assert!(state.health.select_check(Check::Case));
    assert!(!state.health.show_ignored, "another check starts closed");
}

#[test]
fn a_check_without_ignored_findings_has_no_show_ignored() {
    let state = showing(missing(0));
    assert_eq!(state.ignored_toggle(Check::MissingDetails), None);
    // The findings of another check are not loaded yet.
    assert_eq!(state.ignored_toggle(Check::Case), None);
}

#[test]
fn not_duplicates_says_so_in_a_toast_whose_undo_is_offered_once() {
    let mut state = ViewState::default();
    let request = NotDuplicatesRequest {
        library: LibraryId("books".into()),
        books: vec![BookId(1), BookId(2)],
    };
    state.apply_marked_not_duplicates();
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Marked as not duplicates.")
    );
    assert!(!state.notices.is_error);
    state.health.offer_undo(request.clone(), 7);
    assert!(state.health_undo_offered(7));
    // A later toast hides the Undo.
    assert!(!state.health_undo_offered(8));
    assert_eq!(state.health.take_undo(), Some(request));
    assert_eq!(state.health.take_undo(), None);
    assert!(!state.health_undo_offered(7));
}

#[test]
fn the_undo_is_not_offered_once_the_toast_is_gone() {
    let mut state = ViewState::default();
    state.apply_marked_not_duplicates();
    state.health.offer_undo(
        NotDuplicatesRequest {
            library: LibraryId("books".into()),
            books: vec![BookId(1), BookId(2)],
        },
        3,
    );
    state.notices.message = None;
    assert!(!state.health_undo_offered(3));
}
