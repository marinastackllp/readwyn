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

fn shows_book(book: BookId) -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.book.selected = Some(book);
    state
}

fn audiobook_of(book: BookId) -> BookTarget {
    BookTarget {
        library: library(),
        book,
    }
}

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
        other_program: false,
    };
    let asked = |state: &ViewState, book| state.device_files_request(book).expect("a library");
    assert!(state.book.device_files_of(BookId(1)).is_empty());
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
        other_program: false,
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
    use crate::book::MoreAction::*;
    assert_eq!(
        state.book_more_actions(&detail),
        [
            ReadPrivately,
            Listen,
            Rule,
            AvailableOffline,
            CreateAudiobook,
            Rule,
            OpenFile,
            ShowInFinder,
        ]
    );
}

#[test]
fn the_progress_note_names_only_a_device_that_takes_the_progress() {
    use ryn_api::{DeviceContents, DeviceFeature, DeviceInfo, DeviceKind, UnavailableFeature};
    let place =
        "Moves your place without opening the book. The reader opens at the start of that page.";
    let detail = middlemarch();
    assert_eq!(ViewState::default().book_progress_note(&detail), place);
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
        format!("{place} Your Kobo gets it at the next Readwyn → Device sync.")
    );
    let unknown_database = DeviceInfo {
        unavailable: vec![UnavailableFeature {
            feature: DeviceFeature::ProgressToDevice,
            reason: String::new(),
        }],
        ..kobo
    };
    assert_eq!(with(unknown_database), place);
    let kindle = DeviceInfo {
        name: "Kindle".into(),
        kind: DeviceKind::Kindle,
        ..DeviceInfo::default()
    };
    assert_eq!(with(kindle), place);
}

#[test]
fn the_remove_alert_names_the_library_and_no_device_without_one() {
    let mut state = ViewState::default();
    assert_eq!(state.book_remove_alert(), None);
    state.book.detail = Some(middlemarch());
    let text = "Its files, 14 highlights and your review go too. The toast after the removal offers Undo for a few seconds. Then you can’t bring it back. Its data leaves the disk when you free the space of the library.";
    let alert = |title: &str| Some((title.to_owned(), text.to_owned()));
    assert_eq!(
        state.book_remove_alert(),
        alert("Remove “Middlemarch” from the library?")
    );
    state.library.libraries = vec![LibraryInfo {
        id: library(),
        name: "Home library".into(),
        data_folder: "/data".into(),
    }];
    state.library.current = Some(library());
    assert_eq!(
        state.book_remove_alert(),
        alert("Remove “Middlemarch” from Home library?")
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
fn open_in_notebook_shows_the_highlights_of_the_book() {
    let mut state = ViewState::default();
    state.notebook.view = NotebookView::Words;
    state.open_in_notebook(BookId(4));
    assert_eq!(state.notebook.view, NotebookView::Highlights);
    assert_eq!(state.notebook.book, Some(BookId(4)));
}

#[test]
fn open_in_notebook_ends_the_search_of_the_notebook() {
    let mut state = ViewState::default();
    let shown = state.notebook.search.begin("whale").expect("a search runs");
    let hits = |book| {
        vec![ryn_api::HighlightHits {
            book: BookId(book),
            title: "Moby-Dick".into(),
            authors: vec![],
            annotations: vec![highlight("whale")],
        }]
    };
    state.notebook.apply_hits(hits(3), "whale".into(), shown);
    let runs = state
        .notebook
        .search
        .begin("whales")
        .expect("a search runs");

    state.open_in_notebook(BookId(4));
    state.notebook.apply_hits(hits(3), "whales".into(), runs);
    let marks = [highlight("pond")];
    let search = Some((&state.notebook.search, BookId(4)));
    let sections = crate::book::highlight_sections(&marks, search, &state.notebook);
    assert_eq!(sections.placed.len() + sections.unplaced.len(), 1);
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
fn a_loaded_detail_fills_the_notebook_only_if_the_notebook_shows_its_book() {
    for shown in [1, 2] {
        let mut state = ViewState::default();
        state.open_book(BookId(1));
        state.screen = Screen::Notebook;
        state.notebook.book = Some(BookId(shown));
        let its_book = shown == 1;
        assert_eq!(
            load(&mut state, BookId(1), Some(middlemarch())),
            DetailLoaded::Stored {
                highlights: its_book
            },
            "the Notebook shows book {shown}"
        );
        assert_eq!(state.notebook.detail, its_book.then(middlemarch));
    }
}

#[test]
fn a_detail_asked_before_a_change_of_a_highlight_keeps_the_shown_highlights() {
    let with = |id| BookDetail {
        annotations: vec![highlight(id)],
        ..middlemarch()
    };
    let mut state = ViewState::default();
    state.open_book(BookId(1));
    state.book.book_tab = BookTab::Highlights;
    state.notebook.book = Some(BookId(1));
    load(&mut state, BookId(1), Some(with("new")));
    state.build_highlights(&with("new"));
    let older = state.detail_request(BookId(1)).expect("a library is open");
    state.annotations_request().expect("the list shows");

    let loaded = state.apply_book_detail(&older, Some(with("old")));
    assert_eq!(loaded, DetailLoaded::Stored { highlights: false });
    assert_eq!(state.book.detail, Some(with("new")));
    assert_eq!(state.notebook.detail, Some(with("new")));

    let loaded = load(&mut state, BookId(1), Some(with("newest")));
    assert_eq!(loaded, DetailLoaded::Stored { highlights: true });
    assert_eq!(state.book.detail, Some(with("newest")));
}

#[test]
fn a_failed_load_shows_only_if_the_selected_book_has_no_detail() {
    for (book, loaded, shows) in [(1, false, true), (1, true, false), (2, false, false)] {
        let mut state = shows_book(BookId(1));
        if loaded {
            load(&mut state, BookId(1), Some(middlemarch()));
        }
        let asked = state.detail_request(BookId(book)).expect("a library");
        let case = format!("book {book}, a detail before: {loaded}");
        assert_eq!(state.failed_load_left_no_detail(&asked), shows, "{case}");
        assert!(!state.failed_load_left_no_detail(&asked), "{case}, again");
    }
}

#[test]
fn the_name_of_the_chosen_voice_loads_once() {
    let mut book = BookState::default();
    let mut detail = middlemarch();
    assert_eq!(book.voice_name_request(&detail), None, "no choice");
    detail.voice.chosen = Some("en-US".into());
    assert_eq!(book.voice_name_request(&detail), None, "not a voice");
    detail.voice.chosen = Some("natural-heart".into());
    assert_eq!(
        book.voice_name_request(&detail),
        Some(VoiceNameRequest {
            voice: "natural-heart".into(),
            language: "eng".into(),
        })
    );
    book.voice_names
        .insert("natural-heart".into(), "Heart".into());
    assert_eq!(book.voice_name_request(&detail), None, "the name is here");
}

#[test]
fn a_change_of_the_book_gives_a_toast_only_with_words() {
    let mut state = ViewState::default();
    state.apply_book_change(String::new());
    assert_eq!(state.notices.message, None);
    state.apply_book_change("Updated title.".into());
    assert_eq!(state.notices.message.as_deref(), Some("Updated title."));
    assert!(!state.notices.is_error);
}

#[test]
fn a_gone_book_goes_back_to_the_library_only_from_its_book_screen() {
    for (screen, loaded) in [
        (Screen::Book, DetailLoaded::BackToLibrary),
        (Screen::Library, DetailLoaded::Ignored),
    ] {
        let mut state = ViewState::default();
        state.open_book(BookId(1));
        load(&mut state, BookId(1), Some(middlemarch()));
        state.screen = screen;
        assert_eq!(load(&mut state, BookId(1), None), loaded, "{screen:?}");
        assert_eq!(state.book.selected, None, "{screen:?}");
        assert_eq!(state.book.detail, None, "{screen:?}");

        let again = load(&mut state, BookId(1), None);
        assert_eq!(again, DetailLoaded::Ignored, "{screen:?}");
    }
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

fn kobo_copy() -> DeviceFile {
    DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount: "/Volumes/KOBOeReader".into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: ryn_api::DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: None,
        other_program: false,
    }
}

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

#[test]
fn the_alert_of_remove_from_device_gives_its_copy_once() {
    let mut state = shows_book(BookId(1));
    state.book.ask_device_removal(kobo_copy());
    assert_eq!(state.book.take_device_removal(), Some(kobo_copy()));
    assert_eq!(state.book.confirm_device_removal, None);
    assert_eq!(state.book.take_device_removal(), None);
}

#[test]
fn an_alert_of_the_book_closes_with_the_book() {
    type Step = (&'static str, fn(&mut ViewState));
    let alerts: [Step; 5] = [
        ("Remove", |state| state.book.ask_removal()),
        ("Remove from device", |state| {
            state.book.ask_device_removal(kobo_copy());
        }),
        ("Send progress", |state| {
            state.book.send_progress = Some(crate::book::send_progress::SendProgressAsk {
                target: audiobook_of(BookId(1)),
                service: "goodreads".into(),
                name: "Goodreads".into(),
                title: "Middlemarch".into(),
                percent: 43,
                last_sent: None,
            });
        }),
        ("Remove audiobook", |state| {
            state.book.confirm_audiobook_removal = true;
        }),
        ("Voice of the audiobook", |state| {
            state.book.audiobook_voice = Some("natural-heart".into());
        }),
    ];
    let ends: [Step; 4] = [
        ("another library", |state| {
            state.select_library(LibraryId("b".into()));
        }),
        ("another screen", |state| state.go(Screen::Library)),
        ("the menu of another book", |state| {
            state.hold_book_menu(BookId(2));
        }),
        ("the book is gone", |state| {
            load(state, BookId(1), None);
        }),
    ];
    for (alert, ask) in alerts {
        for (end, close) in ends {
            let mut state = shows_book(BookId(1));
            ask(&mut state);
            assert!(state.shows_sheet_over_screen(), "{alert}");
            close(&mut state);
            assert!(!state.shows_sheet_over_screen(), "{alert}, {end}");
        }
        let mut state = shows_book(BookId(1));
        ask(&mut state);
        state.hold_book_menu(BookId(1));
        assert!(state.shows_sheet_over_screen(), "{alert}, the same book");
    }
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
fn a_loaded_book_fills_the_review_field() {
    let mut book = BookState::default();
    for (stored, field, review) in [
        ("Old.", "", Some(ReviewField::Set("Old.".into()))),
        ("Old.", "Old.", None),
        ("Newer.", "Old.", Some(ReviewField::Sync("Newer.".into()))),
    ] {
        let mut detail = middlemarch();
        detail.review = Some(stored.into());
        assert_eq!(
            book.apply_detail_fields(Some(library()), &detail, field),
            DetailFields {
                flush: false,
                save: None,
                review,
            },
            "{stored} over {field:?}"
        );
    }
}

#[test]
fn a_loaded_book_fills_the_progress_field_but_keeps_a_typed_progress_of_the_same_book() {
    let row = middlemarch().row;
    let other = ryn_api::BookRow {
        id: BookId(2),
        ..row.clone()
    };
    for (shown, book, field, filled) in [
        ("a", &row, "22", Some("22")),
        ("a", &row, "4", None),
        ("a", &other, "4", Some("22")),
        ("b", &row, "4", Some("22")),
    ] {
        let mut state = BookState::default();
        let first = state.progress_field(Some(library()), &row, "");
        assert_eq!(first.as_deref(), Some("22"));
        let next = state.progress_field(Some(LibraryId(shown.into())), book, field);
        assert_eq!(
            next.as_deref(),
            filled,
            "{field} before {:?} of the library {shown}",
            book.id
        );
    }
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
    let draft = fields.save.as_ref().expect("a changed review").draft;
    assert_ne!(draft, 0, "0 is no field");
    assert_eq!(
        fields.save,
        Some(ReviewSave {
            target: BookTarget {
                library: library(),
                book: BookId(1),
            },
            draft,
            saved: Some("Old.".into()),
            text: "New.".into(),
            review: Some("New.".into()),
            over: Vec::new(),
            beside: Vec::new(),
        })
    );
    assert_eq!(fields.review, Some(ReviewField::Set(String::new())));
    assert_eq!(book.review.book, Some(BookId(2)));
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
        voice: None,
        automatic: false,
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
    assert_eq!(
        state.apply_audiobook(&audiobook_of(BookId(2)), creating(9)),
        AudiobookApplied::Ignored
    );
    assert_eq!(
        state.apply_audiobook(
            &audiobook_of(BookId(1)),
            ryn_api::AudiobookState::Ready {
                bytes: 9,
                voice: "Heart".into(),
                voice_id: "natural-heart".into(),
                book_voice: None,
                automatic: false
            }
        ),
        AudiobookApplied::Stored
    );
}

#[test]
fn the_end_of_an_audiobook_goes_to_the_toast_while_the_page_does_not_show() {
    let ready = || ryn_api::AudiobookState::Ready {
        bytes: 290_000_000,
        voice: "Heart".into(),
        voice_id: "natural-heart".into(),
        book_voice: None,
        automatic: false,
    };
    let mut state = shows_book(BookId(1));
    state.screen = Screen::Library;
    state.apply_audiobook(
        &audiobook_of(BookId(1)),
        ryn_api::AudiobookState::Creating {
            percent: 40,
            seconds_left: None,
            voice: None,
            automatic: false,
        },
    );
    assert_eq!(state.notices.message, None);
    assert_eq!(
        state.apply_audiobook(&audiobook_of(BookId(1)), ready()),
        AudiobookApplied::Stored
    );
    assert_eq!(
        state.notices.message.as_deref(),
        Some(
            "The audiobook of the whole book is ready: 290 MB. The button Listen in the reader plays it."
        )
    );
    state.notices.message = None;
    state.apply_audiobook(&audiobook_of(BookId(1)), ready());
    assert_eq!(state.notices.message, None);
    let mut state = shows_book(BookId(1));
    state.screen = Screen::Book;
    state.apply_audiobook(
        &audiobook_of(BookId(1)),
        ryn_api::AudiobookState::Creating {
            percent: 40,
            seconds_left: None,
            voice: None,
            automatic: false,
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
        min_words: 0,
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
    state.apply_audiobook(
        &audiobook_of(BookId(1)),
        no_audiobook(&[("natural-heart", "Heart")]),
    );
    assert!(!state.book.ask_audiobook_voice(BookId(1)));
    assert_eq!(state.book.audiobook_voice, None);
    state.apply_audiobook(
        &audiobook_of(BookId(1)),
        no_audiobook(&[("natural-heart", "Heart"), ("standard-cori", "Cori")]),
    );
    assert!(state.book.ask_audiobook_voice(BookId(1)));
    assert_eq!(state.book.audiobook_voice.as_deref(), Some("natural-heart"));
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
    assert_eq!(state.book.take_audiobook_voice(BookId(1)), Some(None));
    assert_eq!(state.book.audiobook_voice, None);
    assert!(state.book.ask_audiobook_voice(BookId(1)));
    state.book.pick_audiobook_voice("standard-cori");
    assert_eq!(
        state.book.take_audiobook_voice(BookId(1)),
        Some(Some("standard-cori".to_owned()))
    );
    assert_eq!(state.book.take_audiobook_voice(BookId(1)), None);
}

fn automatic_heart() -> ryn_api::AudiobookState {
    let heart = ready_voice("natural-heart", "Heart");
    ryn_api::AudiobookState::None {
        voice: Some(heart.clone()),
        voices: vec![heart, ready_voice("standard-cori", "Cori")],
        automatic: true,
        kept: None,
    }
}

#[test]
fn an_audiobook_writes_the_automatic_voice_only_if_a_narration_hides_it() {
    for (narrated, chosen, written) in [
        (true, None, Some("natural-heart")),
        (false, None, None),
        (true, Some("natural-emma"), None),
    ] {
        let mut detail = BookDetail {
            narrated,
            ..middlemarch()
        };
        detail.voice.chosen = chosen.map(str::to_owned);
        let book = detail.row.id;
        let mut state = shows_book(book);
        load(&mut state, book, Some(detail));
        state.apply_audiobook(&audiobook_of(book), automatic_heart());
        let written = written.map(str::to_owned);
        assert_eq!(state.voice_to_write_for_audiobook(book), written);
        assert!(state.book.ask_audiobook_voice(book));
        let picked = state.book.take_audiobook_voice(book);
        assert_eq!(picked, Some(written), "narrated: {narrated}, {chosen:?}");
        guest(&mut state);
        assert_eq!(state.voice_to_write_for_audiobook(book), None);
    }
}

#[test]
fn listen_in_the_reader_asks_for_the_voice_of_the_audiobook_only_over_a_narration() {
    let ready = |automatic| ryn_api::AudiobookState::Ready {
        bytes: 9,
        voice: "Emma".to_owned(),
        voice_id: "natural-emma".to_owned(),
        book_voice: Some(ready_voice("natural-heart", "Heart")),
        automatic,
    };
    for (narrated, audiobook, asked) in [
        (true, ready(true), Some("natural-emma")),
        (true, ready(false), None),
        (false, ready(true), None),
    ] {
        let detail = BookDetail {
            narrated,
            ..middlemarch()
        };
        let book = detail.row.id;
        let mut state = shows_book(book);
        load(&mut state, book, Some(detail));
        state.apply_audiobook(&audiobook_of(book), audiobook);
        let voice = state.book.audiobook_voice_over_narration(book);
        assert_eq!(voice.as_deref(), asked);
    }
}

fn with_epub(hash: &str) -> BookDetail {
    let mut detail = middlemarch();
    detail.files = vec![ryn_api::FileInfo {
        format: ryn_api::Format::Epub,
        path: format!("/books/{hash}.epub").into(),
        content_hash: hash.into(),
        size: 1,
        original_name: None,
        converted_from: None,
        added: None,
    }];
    detail
}

fn claims(feature: &str) -> ryn_api::BookAccessibility {
    ryn_api::BookAccessibility {
        features: vec![feature.into()],
        ..Default::default()
    }
}

#[test]
fn the_accessibility_of_a_book_with_another_epub_loads_again() {
    let book = middlemarch().row.id;
    let mut without = middlemarch();
    without.files.clear();
    for (before, claimed) in [
        (without, ryn_api::BookAccessibility::default()),
        (with_epub("old"), claims("MathML")),
    ] {
        let mut state = shows_book(book);
        load(&mut state, book, Some(before));
        let first = state.accessibility_request().expect("not loaded");
        state.apply_accessibility(first.clone(), claimed.clone());
        assert_eq!(state.accessibility(), Some(&claimed));
        assert_eq!(state.accessibility_request(), None);

        load(&mut state, book, Some(with_epub("new")));
        assert_eq!(state.accessibility(), None);
        let second = state.accessibility_request().expect("another file");
        state.apply_accessibility(second, claims("alternativeText"));
        state.apply_accessibility(first, claimed);
        assert_eq!(state.accessibility(), Some(&claims("alternativeText")));
        assert_eq!(state.accessibility_request(), None);
    }
}

#[test]
fn a_book_that_opens_again_reads_its_accessibility_again() {
    let book = middlemarch().row.id;
    let mut state = shows_book(book);
    load(&mut state, book, Some(with_epub("same")));
    let asked = state.accessibility_request().expect("not loaded");
    state.apply_accessibility(asked.clone(), ryn_api::BookAccessibility::default());
    state.open_book(book);
    assert_eq!(state.accessibility_request(), Some(asked));
}

#[test]
fn the_accessibility_of_the_selected_book_loads_until_it_is_there() {
    let mut state = ViewState::default();
    state.book.selected = Some(BookId(1));
    assert_eq!(state.accessibility_request(), None, "no library is open");
    state.library.current = Some(library());
    let asked = |library: LibraryId, book| AccessibilityRequest {
        target: BookTarget { library, book },
        epub_hash: None,
    };
    let target = asked(library(), BookId(1));
    assert_eq!(state.accessibility_request(), Some(target.clone()));
    assert_eq!(state.accessibility_request(), Some(target.clone()));
    assert_eq!(state.accessibility(), None);
    let claims = claims("MathML");
    let other = asked(library(), BookId(2));
    state.apply_accessibility(other, claims.clone());
    assert_eq!(state.accessibility(), None);
    state.apply_accessibility(target, claims.clone());
    assert_eq!(state.accessibility(), Some(&claims));
    assert_eq!(state.accessibility_request(), None, "it is there");
    state.library.current = Some(LibraryId("b".into()));
    assert_eq!(state.accessibility(), None);
    assert_eq!(
        state.accessibility_request(),
        Some(asked(LibraryId("b".into()), BookId(1)))
    );
    state.library.current = Some(library());
    state.book.selected = Some(BookId(2));
    assert_eq!(state.accessibility(), None);
    assert_eq!(
        state.accessibility_request().map(|asked| asked.target.book),
        Some(BookId(2))
    );
}

#[test]
fn a_waiting_review_is_not_saved_into_the_next_library() {
    let first = LibraryId("first".into());
    let second = LibraryId("second".into());
    let mut state = ViewState::default();
    state.library.current = Some(first.clone());

    let detail = middlemarch();
    let book = detail.row.id;
    state.open_book(book);
    state.book.apply_detail(detail.clone());
    state
        .book
        .apply_detail_fields(state.library.current.clone(), &detail, "");

    let typed = "A review of the book of the first library.";
    assert!(
        state.book.review.edited(typed),
        "the typed review waits for its save"
    );

    state.choose_library(second.clone());
    assert_eq!(state.library.current, Some(second));

    let save = state.book.review.save_request(typed);
    let save = save.expect("the typed review still waits");
    assert_eq!(
        save.target,
        BookTarget {
            library: first,
            book,
        }
    );
}

#[test]
fn show_in_library_shows_the_books_of_that_shelf_alone() {
    let mut state = ViewState::default();
    state.library.toggle_facet(FacetKind::Shelf, "favorites");
    state.library.set_search("dune");
    for time in ["once", "again"] {
        state.show_in_library(FacetKind::Shelf, "owned");
        let active = |shelf| state.library.facet_active(FacetKind::Shelf, shelf);
        assert_eq!(
            (active("owned"), active("favorites")),
            (true, false),
            "{time}"
        );
        assert_eq!(state.library.query.filter.text.as_deref(), Some("dune"));
    }
}

#[test]
fn show_in_library_shows_also_the_books_that_are_not_on_the_e_reader() {
    let mut state = ViewState::default();
    state.library.rows = [1, 2]
        .map(|id| ryn_api::BookRow {
            id: BookId(id),
            ..middlemarch().row
        })
        .into();
    state.sync.device_contents = Some(ryn_api::DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    state.sync.only_on_device = true;
    assert_eq!(state.visible_rows().len(), 1);
    state.show_in_library(FacetKind::Shelf, "owned");
    assert_eq!(state.visible_rows().len(), 2);
}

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
