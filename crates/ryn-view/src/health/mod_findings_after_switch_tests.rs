//! The late findings of a check of Library health of one library never fill the panel of
//! another library after a switch of the library. The load of the panel has its number
//! (`HealthRequest::seq`), and the findings of a check load with their own call. A finding
//! names a book by its number: "Fetch a cover", "Edit details", "Fix case", "Use one name",
//! and "Ignore" of that finding would act on the book with the same number in the other
//! library.

use super::*;
use ryn_api::health::{CheckCount, Finding};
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

/// A panel whose first check with findings is Small cover.
fn health_with_small_covers() -> LibraryHealth {
    LibraryHealth {
        checks: vec![CheckCount {
            check: Check::SmallCover,
            count: 1,
            ignored: 0,
        }],
        ..LibraryHealth::default()
    }
}

/// The findings of Small cover: one book, by its number in its library.
fn small_cover(book: u64, title: &str) -> Findings {
    Findings {
        check: Check::SmallCover,
        findings: vec![Finding {
            row: row(book, title),
            detail: "320 × 480".into(),
        }],
        total: 1,
        ignored: 0,
        settled: 0,
        ignored_findings: Vec::new(),
    }
}

#[test]
fn findings_of_the_library_before_do_not_show_after_a_switch() {
    let fiction = LibraryId("fiction".into());
    let classics = LibraryId("classics".into());
    let mut state = ViewState::default();
    state.select_library(fiction.clone());
    state.go(Screen::Health);

    // The panel of "Fiction" loads; its first check with findings is Small cover, and the
    // findings of that check start to load (`LibraryWindow::load_findings`). "Fiction" is
    // a large library: the findings take a while.
    let fiction_load = state
        .health_load_request()
        .expect("the panel of Fiction loads");
    state.apply_health(&fiction_load, health_with_small_covers());
    let fiction_findings = state
        .findings_request()
        .expect("the findings of Fiction load");
    assert_eq!(fiction_findings.library, fiction);
    assert_eq!(fiction_findings.check, Check::SmallCover);

    // ⌘2: the window shows Library health of "Classics", a small library. Its panel and
    // its findings of Small cover come back first: book 3, "The Warden".
    state.select_library(classics.clone());
    let classics_load = state
        .health_load_request()
        .expect("the panel of Classics loads");
    state.apply_health(&classics_load, health_with_small_covers());
    let classics_findings = state
        .findings_request()
        .expect("the findings of Classics load");
    assert_eq!(classics_findings.library, classics);
    state.apply_findings(&classics_findings, small_cover(3, "The Warden"));

    // Then the reply of "Fiction" comes: book 5 of Fiction, "Piranesi".
    state.apply_findings(&fiction_findings, small_cover(5, "Piranesi"));

    let shown: Vec<(BookId, String)> = state
        .health
        .findings_of(Check::SmallCover)
        .map(|f| {
            f.findings
                .iter()
                .map(|f| (f.row.id, f.row.title.clone()))
                .collect()
        })
        .unwrap_or_default();
    assert!(
        !shown.contains(&(BookId(5), "Piranesi".to_owned())),
        "the panel of \"Classics\" shows the finding \"Piranesi\" (book 5 of \"Fiction\"): \
         the late findings of the library before the switch filled it. \"Fetch a cover\" on that finding asks \
         with the library \"Classics\" and book 5, so the check of the library in \
         `apply_taller_cover` passes, and Edit details opens for book 5 of \"Classics\" with \
         the cover found for \"Piranesi\"; \"Ignore\" hides book 5 of \"Classics\" from the \
         check. Shown: {shown:?}"
    );
}
