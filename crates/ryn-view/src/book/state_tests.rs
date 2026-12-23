use super::super::tests::middlemarch;
use super::*;
use ryn_api::{
    AnnotationKind, FacetValue, Facets, Level, LibraryInfo, LinkState, PageNumber, Target,
};

fn guest(state: &mut ViewState) {
    state.server.connection.target = Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    state.server.connection.state = LinkState::Connected;
    state.server.connection.level = Some(Level::Guest);
}

fn library() -> LibraryId {
    LibraryId("a".into())
}

/// A state whose book screen shows `book` of library "a".
fn shows_book(book: BookId) -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.book.selected = Some(book);
    state
}

/// The audiobook request of `book` of library "a", as the front end makes it.
fn audiobook_of(book: BookId) -> BookTarget {
    BookTarget {
        library: library(),
        book,
    }
}

/// Loads the details of `book` through a request, as the front end does.
fn load(state: &mut ViewState, book: BookId, detail: Option<BookDetail>) -> DetailLoaded {
    state.library.current.get_or_insert_with(library);
    let asked = state.detail_request(book).expect("a library is open");
    state.apply_book_detail(&asked, detail)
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

#[test]
fn highlights_and_review_show_overview_for_a_guest_and_a_comic_has_no_highlights() {
    let mut state = ViewState::default();
    state.book.detail = Some(middlemarch());
    state.book.book_tab = BookTab::Highlights;
    assert_eq!(state.shown_book_tab(), BookTab::Highlights);
    state.book.book_tab = BookTab::Details;
    assert_eq!(state.shown_book_tab(), BookTab::Details);
    let mut comic = middlemarch();
    comic.comic = Some(ryn_api::ComicFacts {
        pages: 24,
        page: 12,
        direction: ryn_api::ReadingDirection::LeftToRight,
    });
    state.book.detail = Some(comic);
    state.book.book_tab = BookTab::Highlights;
    assert_eq!(state.shown_book_tab(), BookTab::Overview);
    state.book.book_tab = BookTab::Review;
    assert_eq!(state.shown_book_tab(), BookTab::Review);
    guest(&mut state);
    assert_eq!(state.shown_book_tab(), BookTab::Overview);
    state.book.book_tab = BookTab::Details;
    assert_eq!(state.shown_book_tab(), BookTab::Details);
}

#[test]
fn the_device_files_belong_to_the_selected_book() {
    let mut state = shows_book(BookId(1));
    let file = DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount: "/Volumes/KOBOeReader".into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: ryn_api::DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: None,
    };
    let asked = |state: &ViewState, book| state.device_files_request(book).expect("a library");
    assert!(state.book.device_files_of(BookId(1)).is_empty());
    // The answer for a book that is no longer selected changes nothing.
    let other = asked(&state, BookId(2));
    state.apply_device_files(&other, vec![file.clone()]);
    assert!(state.book.device_files_of(BookId(2)).is_empty());
    let own = asked(&state, BookId(1));
    state.apply_device_files(&own, vec![file.clone()]);
    assert_eq!(state.book.device_files_of(BookId(1)), &[file][..]);
    assert!(state.book.device_files_of(BookId(2)).is_empty());
}

#[test]
fn closing_the_highlights_goes_back_to_overview_only_from_highlights() {
    let mut book = BookState {
        book_tab: BookTab::Highlights,
        ..BookState::default()
    };
    book.close_highlights();
    assert_eq!(book.book_tab, BookTab::Overview);
    book.book_tab = BookTab::Details;
    book.close_highlights();
    assert_eq!(book.book_tab, BookTab::Details);
}

#[test]
fn the_more_menu_removes_a_book_from_the_device_that_holds_it() {
    use crate::book::MoreAction;
    let mut state = shows_book(BookId(1));
    let detail = middlemarch();
    let mount: std::path::PathBuf = "/Volumes/KOBOeReader".into();
    state.sync.set_devices(vec![ryn_api::DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: mount.clone(),
        ..Default::default()
    }]);
    // Not on the device: only "Send to device".
    let actions = state.book_more_actions(&detail);
    assert!(actions.contains(&MoreAction::SendToDevice));
    assert!(!actions.contains(&MoreAction::RemoveFromDevice));
    let file = DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount,
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: ryn_api::DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: None,
    };
    let asked = state.device_files_request(BookId(1)).expect("a library");
    state.apply_device_files(&asked, vec![file.clone()]);
    let actions = state.book_more_actions(&detail);
    let send = actions.iter().position(|a| *a == MoreAction::SendToDevice);
    let remove = actions
        .iter()
        .position(|a| *a == MoreAction::RemoveFromDevice);
    assert_eq!(remove, send.map(|s| s + 1));
    assert_eq!(state.book_device_file(BookId(1)), Some(&file));
    // A Guest Mac saves no reading data and removes nothing.
    guest(&mut state);
    assert!(
        !state
            .book_more_actions(&detail)
            .contains(&MoreAction::RemoveFromDevice)
    );
}

#[test]
fn the_more_menu_of_the_state_reads_the_level_and_the_device() {
    let mut state = ViewState::default();
    let detail = middlemarch();
    assert!(
        state
            .book_more_actions(&detail)
            .contains(&crate::book::MoreAction::Remove)
    );
    assert!(
        !state
            .book_more_actions(&detail)
            .contains(&crate::book::MoreAction::SendToDevice)
    );
    guest(&mut state);
    assert_eq!(
        state.book_more_actions(&detail),
        crate::book::more_actions(
            &detail,
            crate::book::MoreFacts {
                remote: true,
                ..crate::book::MoreFacts::default()
            }
        )
    );
}

/// The progress note names the device only if the next Readwyn → Device sync takes the
/// progress to it: a Kobo does, a Kobo whose database Readwyn does not know does not, and
/// no Kindle does for sure (a Kindle of firmware 5 and later takes no progress, and a
/// classic Kindle takes it only for a book that it opened, `docs/devices/kindle.md`).
#[test]
fn the_progress_note_names_only_a_device_that_takes_the_progress() {
    use ryn_api::{DeviceContents, DeviceFeature, DeviceInfo, DeviceKind, UnavailableFeature};
    let detail = middlemarch();
    let with = |device: DeviceInfo| {
        let mut state = ViewState::default();
        state.sync.set_devices(vec![device]);
        state.sync.device_contents = Some(DeviceContents {
            in_library: vec![detail.row.id],
            ..DeviceContents::default()
        });
        state.book_progress_note(&detail)
    };
    let kobo = DeviceInfo {
        name: "KOBOeReader".into(),
        model: Some("Kobo Clara 2E".into()),
        ..DeviceInfo::default()
    };
    assert_eq!(
        with(kobo.clone()),
        crate::book::progress_note(false, Some("Kobo"))
    );
    let unknown_database = DeviceInfo {
        unavailable: vec![UnavailableFeature {
            feature: DeviceFeature::ProgressToDevice,
            reason: String::new(),
        }],
        ..kobo
    };
    assert_eq!(
        with(unknown_database),
        crate::book::progress_note(false, None)
    );
    let kindle = DeviceInfo {
        name: "Kindle".into(),
        kind: DeviceKind::Kindle,
        ..DeviceInfo::default()
    };
    assert_eq!(with(kindle), crate::book::progress_note(false, None));
}

#[test]
fn the_progress_note_and_the_remove_alert_name_no_device_without_one() {
    let mut state = ViewState::default();
    let detail = middlemarch();
    assert_eq!(state.book_device_label(BookId(1)), None);
    assert_eq!(
        state.book_progress_note(&detail),
        crate::book::progress_note(false, None)
    );
    assert_eq!(state.book_remove_alert(), None);
    state.book.detail = Some(detail.clone());
    assert_eq!(
        state.book_remove_alert(),
        Some(crate::book::remove_alert(&detail, "the library", None))
    );
    state.library.libraries = vec![LibraryInfo {
        id: library(),
        name: "Home library".into(),
        data_folder: "/data".into(),
    }];
    state.library.current = Some(library());
    assert_eq!(
        state.book_remove_alert().map(|(title, _)| title).as_deref(),
        Some("Remove “Middlemarch” from Home library?")
    );
}

#[test]
fn the_shelf_menu_lists_the_library_shelves_then_the_other_shelves_of_the_book() {
    let mut state = ViewState::default();
    state.library.facets = Facets {
        shelves: vec![
            FacetValue {
                value: "Classics".into(),
                count: 3,
            },
            FacetValue {
                value: "Holiday".into(),
                count: 1,
            },
        ],
        ..Facets::default()
    };
    let mut detail = middlemarch();
    detail.row.shelves = vec!["Holiday".into(), "Book club".into()];
    assert_eq!(
        state.book_shelf_choices(&detail),
        vec![
            ("Classics".to_owned(), false),
            ("Holiday".to_owned(), true),
            ("Book club".to_owned(), true),
        ]
    );
}

#[test]
fn show_in_library_turns_the_filter_on_and_never_off() {
    let mut state = ViewState::default();
    state.show_in_library(FacetKind::Author, "George Eliot");
    assert!(
        state
            .library
            .facet_active(FacetKind::Author, "George Eliot")
    );
    state.show_in_library(FacetKind::Author, "George Eliot");
    assert!(
        state
            .library
            .facet_active(FacetKind::Author, "George Eliot")
    );
}

#[test]
fn the_colour_filter_clears_when_the_highlights_of_another_book_open() {
    let mut state = ViewState::default();
    state.notebook.color = Some(HighlightColor::Pink);
    state.show_highlights_of(Some(BookId(1)), BookId(1));
    assert_eq!(state.notebook.color, Some(HighlightColor::Pink));
    state.show_highlights_of(Some(BookId(1)), BookId(2));
    assert_eq!(state.notebook.color, None);
    state.notebook.color = Some(HighlightColor::Pink);
    state.show_highlights_of(None, BookId(2));
    assert_eq!(state.notebook.color, None);
}

#[test]
fn open_in_notebook_shows_the_highlights_of_the_book() {
    let mut state = ViewState::default();
    state.notebook.view = NotebookView::Words;
    state.open_in_notebook(BookId(4));
    assert_eq!(state.notebook.view, NotebookView::Highlights);
    assert_eq!(state.notebook.book, Some(BookId(4)));
}

#[test]
fn a_deleted_highlight_says_so_and_gives_what_the_undo_restores() {
    let mut state = ViewState::default();
    let target = BookTarget {
        library: library(),
        book: BookId(1),
    };
    let undo = state.apply_delete_annotation(target.clone(), highlight("h1"));
    assert_eq!(state.notices.message.as_deref(), Some("Highlight deleted."));
    assert!(!state.notices.is_error);
    assert_eq!(
        undo,
        UndoDelete {
            target,
            annotation: highlight("h1"),
        }
    );
    let mut noted = highlight("h2");
    noted.note = Some("Ask about the tea".into());
    state.apply_delete_annotation(undo.target, noted);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Highlight and its note deleted.")
    );
}

#[test]
fn a_loaded_detail_is_stored_only_for_the_selected_book() {
    let mut state = ViewState::default();
    state.open_book(BookId(1));
    assert_eq!(
        load(&mut state, BookId(2), Some(middlemarch())),
        DetailLoaded::Ignored
    );
    assert!(state.book.detail.is_none());

    assert_eq!(
        load(&mut state, BookId(1), Some(middlemarch())),
        DetailLoaded::Stored { highlights: false }
    );
    assert_eq!(
        state.book.detail.as_ref().map(|d| d.row.id),
        Some(BookId(1))
    );
}

#[test]
fn a_loaded_detail_builds_the_highlights_of_the_tab_of_its_own_book() {
    let mut state = ViewState::default();
    state.open_book(BookId(1));
    state.book.book_tab = BookTab::Highlights;
    assert_eq!(
        load(&mut state, BookId(1), Some(middlemarch())),
        DetailLoaded::Stored { highlights: true }
    );
    state.book.highlights = Some(crate::book::HighlightsDialog::of(&middlemarch()));
    assert_eq!(
        load(&mut state, BookId(1), Some(middlemarch())),
        DetailLoaded::Stored { highlights: true }
    );
    let mut other = middlemarch();
    other.row.id = BookId(2);
    state.book.highlights = Some(crate::book::HighlightsDialog::of(&other));
    assert_eq!(
        load(&mut state, BookId(1), Some(middlemarch())),
        DetailLoaded::Stored { highlights: false }
    );
}

#[test]
fn a_gone_book_goes_back_to_the_library_only_from_its_book_screen() {
    let mut state = ViewState::default();
    state.open_book(BookId(1));
    assert_eq!(
        load(&mut state, BookId(1), None),
        DetailLoaded::BackToLibrary
    );
    assert_eq!(state.book.selected, None);

    assert_eq!(load(&mut state, BookId(1), None), DetailLoaded::Ignored);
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
    state.book.offer_undo(undo.clone(), 4);
    assert!(state.undo_offered(4));
    assert!(!state.undo_offered(5));

    state.notices.message = None;
    assert!(!state.undo_offered(4));

    assert_eq!(state.book.take_undo(), Some(undo));
    assert_eq!(state.book.take_undo(), None);
}

/// A state whose toast 1 offers the Undo of a deleted highlight with a note.
fn undo_of_a_note() -> (ViewState, UndoDelete) {
    let mut state = ViewState::default();
    let target = BookTarget {
        library: library(),
        book: BookId(1),
    };
    let mut noted = highlight("h1");
    noted.note = Some("Ask about the rain".into());
    let undo = state.apply_delete_annotation(target, noted);
    state.book.offer_undo(undo.clone(), 1);
    (state, undo)
}

#[test]
fn an_undo_under_an_error_waits_and_shows_with_its_own_message() {
    let (mut state, undo) = undo_of_a_note();
    state.notices.error("Offline.");
    state.book.undo_toast_replaced(true);
    assert!(!state.undo_offered(2));
    assert_eq!(state.book.take_undo(), None, "no toast offers it");
    assert_eq!(state.take_waiting_undo(), None, "the error still shows");

    state.notices.message = None;
    state.book.undo_toast_ended();
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    assert_eq!((waiting.undo, waiting.error), (undo, None));
    assert_eq!(
        (state.notices.message.as_deref(), state.notices.is_error),
        (Some("Highlight and its note deleted."), false)
    );
    assert_eq!(state.take_waiting_undo(), None, "taken once");
}

#[test]
fn an_undo_of_a_closed_reader_waits_under_the_toast_that_shows() {
    let (mut state, shown) = undo_of_a_note();
    let kept = UndoDelete {
        annotation: highlight("h2"),
        ..shown.clone()
    };
    state.book.keep_undo(kept.clone(), Some("Offline.".into()));
    assert!(state.undo_offered(1), "the toast keeps its Undo");
    assert_eq!(state.book.take_undo(), Some(shown));
    state.notices.message = None;
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    assert_eq!(
        (waiting.undo, waiting.error),
        (kept, Some("Offline.".into()))
    );
}

#[test]
fn a_reader_holds_only_an_undo_that_a_failure_touched() {
    let (mut state, undo) = undo_of_a_note();
    assert!(!state.book.hold_undo(), "nothing failed");
    assert!(state.undo_offered(1), "the toast keeps its Undo");

    state.notices.error("Offline.");
    state.book.undo_toast_replaced(true);
    state.notices.message = None;
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    state.book.offer_undo_again(waiting.undo, waiting.error, 2);
    assert!(state.book.hold_undo(), "an error covered it");
    assert!(!state.undo_offered(2));
    assert!(!state.book.hold_undo(), "it waits already");
    state.notices.message = None;
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    assert_eq!((waiting.undo, waiting.error), (undo, None));
}

#[test]
fn a_later_message_ends_an_undo_unless_the_undo_failed_before() {
    let (mut state, undo) = undo_of_a_note();
    state.notices.info("Copied.");
    state.book.undo_toast_replaced(false);
    assert_eq!(state.book.pending_undos, []);

    state.notices.error("Offline.");
    state
        .book
        .offer_undo_again(undo.clone(), Some("Offline.".into()), 3);
    state.notices.info("Copied.");
    state.book.undo_toast_replaced(false);
    state.notices.message = None;
    state.book.undo_toast_ended();
    let waiting = state.take_waiting_undo().expect("the Undo waited");
    assert_eq!(waiting.undo, undo);
    assert_eq!(
        (state.notices.message.as_deref(), state.notices.is_error),
        (Some("Offline."), true)
    );

    // The user closes the toast: the Undo ends.
    state.book.offer_undo_again(undo, waiting.error, 5);
    state.notices.message = None;
    state.book.undo_toast_ended();
    assert_eq!(state.take_waiting_undo(), None);
}

#[test]
fn the_remove_alert_opens_closes_and_ends_in_the_library() {
    let mut state = ViewState::default();
    state.book.ask_removal();
    assert!(state.book.confirm_remove);
    state.book.cancel_removal();
    assert!(!state.book.confirm_remove);

    state.book.ask_removal();
    assert!(state.book.confirm_removal());
    assert!(!state.book.confirm_remove);
    assert_eq!(state.screen_after_removal(), Screen::Library);
}

/// The copy of Middlemarch on a Kobo Clara 2E.
fn kobo_copy() -> DeviceFile {
    DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount: "/Volumes/KOBOeReader".into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: ryn_api::DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: None,
    }
}

/// "Remove from device" asks first: the alert opens and nothing else changes. Cancel
/// closes it, and the copy stays.
#[test]
fn the_alert_of_remove_from_device_opens_and_cancel_closes_it() {
    let mut state = shows_book(BookId(1));
    state.book.device_files = (Some(BookId(1)), vec![kobo_copy()]);
    state.book.ask_device_removal(kobo_copy());
    assert_eq!(state.book.confirm_device_removal, Some(kobo_copy()));
    assert!(state.shows_sheet_over_screen());
    assert_eq!(state.book.device_files_of(BookId(1)), [kobo_copy()]);
    assert_eq!(state.notices.message, None);

    state.book.cancel_device_removal();
    assert_eq!(state.book.confirm_device_removal, None);
    assert!(!state.shows_sheet_over_screen());
    assert_eq!(state.book.take_device_removal(), None);
    assert_eq!(state.book.device_files_of(BookId(1)), [kobo_copy()]);
}

/// The button of the alert takes the copy once: a second press removes nothing.
#[test]
fn the_alert_of_remove_from_device_gives_its_copy_once() {
    let mut state = shows_book(BookId(1));
    state.book.ask_device_removal(kobo_copy());
    assert_eq!(state.book.take_device_removal(), Some(kobo_copy()));
    assert_eq!(state.book.confirm_device_removal, None);
    assert_eq!(state.book.take_device_removal(), None);
}

/// A switch of the library, or a move to another place, closes the alert: its copy belongs
/// to a book of the library before.
#[test]
fn a_switch_of_the_library_closes_the_alert_of_remove_from_device() {
    let mut state = shows_book(BookId(1));
    state.book.ask_device_removal(kobo_copy());
    state.select_library(LibraryId("b".into()));
    assert_eq!(state.book.confirm_device_removal, None);
    assert!(!state.shows_sheet_over_screen());

    let mut state = shows_book(BookId(1));
    state.book.ask_device_removal(kobo_copy());
    state.go(Screen::Library);
    assert_eq!(state.book.confirm_device_removal, None);
}

#[test]
fn a_removal_from_a_device_says_so_and_loads_the_device_again() {
    let mut state = ViewState::default();
    let loads = state.apply_removed_from_device("Kobo Clara 2E", BookId(3));
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Removed the book from Kobo Clara 2E.")
    );
    assert_eq!(
        loads,
        RemovedFromDevice {
            device_contents: true,
            device_files: Some(BookId(3)),
        }
    );
}

#[test]
fn a_loaded_book_fills_the_review_and_the_progress_fields() {
    let mut book = BookState::default();
    let mut detail = middlemarch();
    detail.review = Some("Old.".into());
    let fields = book.apply_detail_fields(Some(library()), &detail, "");
    assert_eq!(
        fields,
        DetailFields {
            flush: false,
            save: None,
            review: Some(ReviewField::Set("Old.".into())),
            progress: "22".into(),
        }
    );
    // The reload after the save of the same text keeps the field and its caret.
    let fields = book.apply_detail_fields(Some(library()), &detail, "Old.");
    assert_eq!(fields.review, None);
    // Another Mac changed the review of the same book: the caret stays.
    detail.review = Some("Newer.".into());
    let fields = book.apply_detail_fields(Some(library()), &detail, "Old.");
    assert_eq!(fields.review, Some(ReviewField::Sync("Newer.".into())));
}

#[test]
fn a_loaded_book_first_saves_the_waiting_review_of_another_book() {
    let mut book = BookState::default();
    let mut first = middlemarch();
    first.review = Some("Old.".into());
    book.apply_detail_fields(Some(library()), &first, "");
    assert!(book.review.edited("New."));
    let mut second = middlemarch();
    second.row.id = BookId(2);
    second.review = None;
    let fields = book.apply_detail_fields(Some(library()), &second, "New.");
    assert!(fields.flush);
    assert_eq!(
        fields.save,
        Some(ReviewSave {
            target: BookTarget {
                library: library(),
                book: BookId(1),
            },
            text: "New.".into(),
            review: Some("New.".into()),
        })
    );
    assert_eq!(fields.review, Some(ReviewField::Set(String::new())));
    assert_eq!(book.review.book, Some(BookId(2)));
    // Without a library the wait still stops, and nothing is sent.
    book.apply_detail_fields(None, &first, "");
    book.review.edited("Changed.");
    let fields = book.apply_detail_fields(None, &second, "Changed.");
    assert!(fields.flush);
    assert_eq!(fields.save, None);
}

#[test]
fn the_saved_review_updates_the_draft_and_the_detail_of_its_book() {
    let mut book = BookState {
        detail: Some(middlemarch()),
        ..BookState::default()
    };
    let detail = middlemarch();
    book.apply_detail_fields(Some(library()), &detail, "");
    book.review.edited("Saved.");
    book.apply_review_saved(
        &BookTarget {
            library: library(),
            book: BookId(1),
        },
        "Saved.",
        "Saved. More",
    );
    assert_eq!(book.review.saved, "Saved.");
    assert!(book.review.dirty, "the field changed after the save");
    assert_eq!(
        book.detail.as_ref().and_then(|d| d.review.as_deref()),
        Some("Saved.")
    );
    book.apply_review_saved(
        &BookTarget {
            library: library(),
            book: BookId(2),
        },
        "Other.",
        "Other.",
    );
    assert_eq!(book.review.saved, "Saved.");
    // The save of book 1 of another library changes neither the draft nor the detail.
    let other = LibraryId("other".into());
    book.apply_review_saved(
        &BookTarget {
            library: other,
            book: BookId(1),
        },
        "Elsewhere.",
        "Elsewhere.",
    );
    assert_eq!(book.review.saved, "Saved.");
    assert_eq!(
        book.detail.as_ref().and_then(|d| d.review.as_deref()),
        Some("Saved.")
    );
}

#[test]
fn an_older_detail_of_the_same_book_changes_nothing() {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.open_book(BookId(1));
    let older = state.detail_request(BookId(1)).expect("a library is open");
    let newer = state.detail_request(BookId(1)).expect("a library is open");
    assert!(newer.seq > older.seq);
    assert_eq!(newer.target.book, BookId(1));

    let mut renamed = middlemarch();
    renamed.row.title = "Renamed".into();
    assert_eq!(
        state.apply_book_detail(&newer, Some(renamed)),
        DetailLoaded::Stored { highlights: false }
    );
    assert_eq!(
        state.apply_book_detail(&older, Some(middlemarch())),
        DetailLoaded::Ignored
    );
    assert_eq!(state.apply_book_detail(&older, None), DetailLoaded::Ignored);
    assert_eq!(
        state.book.detail.as_ref().map(|d| d.row.title.as_str()),
        Some("Renamed")
    );
    assert_eq!(state.book.selected, Some(BookId(1)));
    // A reply that applied once does not apply again.
    assert_eq!(
        state.apply_book_detail(&newer, Some(middlemarch())),
        DetailLoaded::Ignored
    );
}

#[test]
fn a_load_of_another_book_keeps_the_load_of_the_selected_book() {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.open_book(BookId(1));
    let selected = state.detail_request(BookId(1)).expect("a library is open");
    let other = state.detail_request(BookId(2)).expect("a library is open");
    assert_eq!(
        state.apply_book_detail(&other, Some(middlemarch())),
        DetailLoaded::Ignored
    );
    assert_eq!(
        state.apply_book_detail(&selected, Some(middlemarch())),
        DetailLoaded::Stored { highlights: false }
    );
}

#[test]
fn a_loaded_detail_gives_the_open_dialog_of_its_book_the_new_title() {
    let mut state = ViewState::default();
    state.open_book(BookId(1));
    state.build_highlights(&middlemarch());
    let mut renamed = middlemarch();
    renamed.row.title = "Renamed".into();
    renamed.row.authors = vec!["Mary Ann Evans".into()];
    load(&mut state, BookId(1), Some(renamed));
    let dialog = state.book.highlights.as_ref().expect("the dialog is open");
    assert_eq!(dialog.title, "Renamed");
    assert_eq!(dialog.authors, vec!["Mary Ann Evans".to_owned()]);
}

#[test]
fn the_device_files_request_asks_the_other_mac_while_the_app_shows_it() {
    let mut state = ViewState::default();
    assert_eq!(state.device_files_request(BookId(1)), None);
    state.library.current = Some(library());
    let local = state
        .device_files_request(BookId(1))
        .expect("a library is open");
    assert_eq!(
        local,
        DeviceFilesRequest {
            target: BookTarget {
                library: library(),
                book: BookId(1),
            },
            remote: false,
        }
    );
    guest(&mut state);
    assert!(
        state
            .device_files_request(BookId(1))
            .is_some_and(|r| r.remote)
    );
}

#[test]
fn the_audiobook_belongs_to_the_selected_book_and_creating_asks_again() {
    let mut state = shows_book(BookId(1));
    let creating = |percent| ryn_api::AudiobookState::Creating {
        percent,
        seconds_left: None,
    };
    assert_eq!(
        state.apply_audiobook(&audiobook_of(BookId(1)), creating(3)),
        AudiobookApplied::Creating
    );
    assert!(matches!(
        state.book.audiobook_of(BookId(1)),
        Some(ryn_api::AudiobookState::Creating { percent: 3, .. })
    ));
    assert!(state.book.audiobook_of(BookId(2)).is_none());
    // A reply for a book that is not selected changes nothing, and the screen keeps
    // asking for the selected book.
    assert_eq!(
        state.apply_audiobook(&audiobook_of(BookId(2)), creating(9)),
        AudiobookApplied::Ignored
    );
    assert_eq!(
        state.apply_audiobook(
            &audiobook_of(BookId(1)),
            ryn_api::AudiobookState::Ready {
                bytes: 9,
                voice: "Heart".into()
            }
        ),
        AudiobookApplied::Stored
    );
}

/// An audiobook that the menu of a book of the library started can end while its page does
/// not show, and the page says the end only as it shows. While the page does not show, the
/// end goes to the toast; while it shows, the page says it.
#[test]
fn the_end_of_an_audiobook_goes_to_the_toast_while_the_page_does_not_show() {
    let ready = || ryn_api::AudiobookState::Ready {
        bytes: 9,
        voice: "Heart".into(),
    };
    let mut state = shows_book(BookId(1));
    state.screen = Screen::Library;
    state.apply_audiobook(
        &audiobook_of(BookId(1)),
        ryn_api::AudiobookState::Creating {
            percent: 40,
            seconds_left: None,
        },
    );
    assert_eq!(state.notices.message, None);
    assert_eq!(
        state.apply_audiobook(&audiobook_of(BookId(1)), ready()),
        AudiobookApplied::Stored
    );
    assert_eq!(
        state.notices.message,
        crate::listen::model::spoken_audiobook(&ready())
    );
    assert!(
        state
            .notices
            .message
            .as_deref()
            .is_some_and(|m| m.starts_with("The audiobook of the whole book is ready"))
    );
    // A state that was not being created says nothing: the page loaded it.
    state.notices.message = None;
    state.apply_audiobook(&audiobook_of(BookId(1)), ready());
    assert_eq!(state.notices.message, None);
    // The page shows: it says the end itself.
    let mut state = shows_book(BookId(1));
    state.screen = Screen::Book;
    state.apply_audiobook(
        &audiobook_of(BookId(1)),
        ryn_api::AudiobookState::Creating {
            percent: 40,
            seconds_left: None,
        },
    );
    state.apply_audiobook(&audiobook_of(BookId(1)), ready());
    assert_eq!(state.notices.message, None);
}

fn ready_voice(id: &str, name: &str) -> ryn_api::VoiceOption {
    ryn_api::VoiceOption {
        id: id.to_owned(),
        name: name.to_owned(),
        tag: "en-US".to_owned(),
        accent: "American".to_owned(),
        quality: ryn_api::VoiceQuality::Natural,
        pack: "natural".to_owned(),
        ready: true,
        prepares_ahead: false,
    }
}

fn no_audiobook(voices: &[(&str, &str)]) -> ryn_api::AudiobookState {
    let voices: Vec<_> = voices.iter().map(|(id, n)| ready_voice(id, n)).collect();
    ryn_api::AudiobookState::None {
        voice: voices.first().cloned(),
        voices,
        automatic: false,
        kept: None,
    }
}

#[test]
fn create_audiobook_asks_for_the_voice_only_when_there_is_a_choice() {
    let mut state = shows_book(BookId(1));
    // One ready voice: no question; the audiobook starts in that voice.
    state.apply_audiobook(
        &audiobook_of(BookId(1)),
        no_audiobook(&[("natural-heart", "Heart")]),
    );
    assert!(!state.book.ask_audiobook_voice(BookId(1)));
    assert_eq!(state.book.audiobook_voice, None);
    // Several: the sheet opens on the voice that the book uses now.
    state.apply_audiobook(
        &audiobook_of(BookId(1)),
        no_audiobook(&[("natural-heart", "Heart"), ("standard-cori", "Cori")]),
    );
    assert!(state.book.ask_audiobook_voice(BookId(1)));
    assert_eq!(state.book.audiobook_voice.as_deref(), Some("natural-heart"));
    // Cancel closes it.
    state.book.close_audiobook_voice();
    assert_eq!(state.book.audiobook_voice, None);
}

#[test]
fn the_picked_voice_is_written_only_if_it_is_not_the_voice_of_the_book() {
    let mut state = shows_book(BookId(1));
    state.apply_audiobook(
        &audiobook_of(BookId(1)),
        no_audiobook(&[("natural-heart", "Heart"), ("standard-cori", "Cori")]),
    );
    assert!(state.book.ask_audiobook_voice(BookId(1)));
    // Create with the voice of the book: nothing to write.
    assert_eq!(state.book.take_audiobook_voice(BookId(1)), Some(None));
    assert_eq!(state.book.audiobook_voice, None);
    assert!(state.book.ask_audiobook_voice(BookId(1)));
    state.book.pick_audiobook_voice("standard-cori");
    assert_eq!(
        state.book.take_audiobook_voice(BookId(1)),
        Some(Some("standard-cori".to_owned()))
    );
    // Without an open sheet there is nothing to create.
    assert_eq!(state.book.take_audiobook_voice(BookId(1)), None);
}

#[test]
fn the_accessibility_of_the_selected_book_loads_until_it_is_there() {
    let mut state = ViewState::default();
    state.book.selected = Some(BookId(1));
    assert_eq!(state.accessibility_request(), None, "no library is open");
    state.library.current = Some(library());
    let target = BookTarget {
        library: library(),
        book: BookId(1),
    };
    assert_eq!(state.accessibility_request(), Some(target.clone()));
    // A request that failed leaves nothing: the next look asks again.
    assert_eq!(state.accessibility_request(), Some(target.clone()));
    assert_eq!(state.accessibility(), None);
    let claims = ryn_api::BookAccessibility {
        features: vec!["MathML".into()],
        ..Default::default()
    };
    // The answer for a book that is no longer selected changes nothing.
    let other = BookTarget {
        library: library(),
        book: BookId(2),
    };
    state.apply_accessibility(other, claims.clone());
    assert_eq!(state.accessibility(), None);
    state.apply_accessibility(target, claims.clone());
    assert_eq!(state.accessibility(), Some(&claims));
    assert_eq!(state.accessibility_request(), None, "it is there");
    // Book 1 of another library is another book.
    state.library.current = Some(LibraryId("b".into()));
    assert_eq!(state.accessibility(), None);
    assert_eq!(
        state.accessibility_request(),
        Some(BookTarget {
            library: LibraryId("b".into()),
            book: BookId(1),
        })
    );
    state.library.current = Some(library());
    state.book.selected = Some(BookId(2));
    assert_eq!(state.accessibility(), None);
    assert_eq!(
        state.accessibility_request().map(|t| t.book),
        Some(BookId(2))
    );
}

#[test]
fn a_waiting_review_is_not_saved_into_the_next_library() {
    let first = LibraryId("first".into());
    let second = LibraryId("second".into());
    let mut state = ViewState::default();
    state.library.current = Some(first.clone());

    // The reader opens book 1 of the first library, and the review field takes its review.
    let detail = middlemarch();
    let book = detail.row.id;
    state.open_book(book);
    state.book.apply_detail(detail.clone());
    state
        .book
        .apply_detail_fields(state.library.current.clone(), &detail, "");

    // The reader types a review. The save waits one second for more typing.
    let typed = "A review of the book of the first library.";
    assert!(
        state.book.review.edited(typed),
        "the typed review waits for its save"
    );

    // Within that second, the reader switches to the second library, which has a book
    // with the same ID.
    state.choose_library(second.clone());
    assert_eq!(state.library.current, Some(second.clone()));

    // The wait ends: the front end asks for the save while the second library shows.
    let save = state.book.review.save_request(typed);

    if let Some(save) = save {
        assert_eq!(
            save.target,
            BookTarget {
                library: first.clone(),
                book,
            },
            "the review typed for book {book:?} of library {first:?} is saved as the review \
             of book {book:?} of library {second:?}"
        );
    }
}

/// The shelf of a page said that it shows the books of its shelf, but it added the shelf
/// to the filters that were on: the library showed the books of two shelves.
#[test]
fn show_in_library_shows_the_books_of_that_shelf_alone() {
    let mut state = ViewState::default();
    state.library.toggle_facet(FacetKind::Shelf, "favorites");
    state.library.set_search("dune");
    state.show_in_library(FacetKind::Shelf, "owned");
    assert!(state.library.facet_active(FacetKind::Shelf, "owned"));
    assert!(!state.library.facet_active(FacetKind::Shelf, "favorites"));
    assert_eq!(state.library.query.filter.text.as_deref(), Some("dune"));
}

/// A send that the e-reader stopped names the fault with one full stop: the message of
/// the fault ends with its own, and "Not copied" puts no second one after it. A reason that
/// is a clause gets the full stop of the message.
#[test]
fn a_send_that_failed_has_one_full_stop_after_its_reason() {
    let mut state = ViewState::default();
    let mut gone = ryn_api::SendReport::default();
    gone.skipped
        .push((BookId(1), ryn_text::text!("fault-device-gone").to_owned()));
    state.apply_send_to_device(gone);
    let message = state.notices.message.clone().unwrap_or_default();
    assert!(!message.contains(".."), "{message}");
    assert_eq!(
        message,
        "Not copied: The e-reader was disconnected. Connect it again, then try again. The device did not change."
    );
    let mut clause = ryn_api::SendReport::default();
    clause
        .skipped
        .push((BookId(1), "a Kindle does not read comics".to_owned()));
    state.apply_send_to_device(clause);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Not copied: a Kindle does not read comics. The device did not change.")
    );
    // A reason that ends a sentence in another way keeps its end: a question, an ellipsis,
    // a closing quote mark, and the full-width full stop.
    for (reason, shown) in [
        (
            "Is it full?",
            "Not copied: Is it full? The device did not change.",
        ),
        (
            "It stopped…",
            "Not copied: It stopped… The device did not change.",
        ),
        (
            "It said “No.”",
            "Not copied: It said “No.” The device did not change.",
        ),
        (
            "満杯です．",
            "Not copied: 満杯です． The device did not change.",
        ),
    ] {
        let mut report = ryn_api::SendReport::default();
        report.skipped.push((BookId(1), reason.to_owned()));
        state.apply_send_to_device(report);
        assert_eq!(state.notices.message.as_deref(), Some(shown), "{reason}");
    }
}
