use ryn_api::{
    BookKind, DeviceContents, Format, ImportStep, Job, JobId, JobKind, JobState, LinkState,
    PartialBackend, SeriesRef, SmartShelf, Target, Timestamp,
};

use super::*;

fn library() -> LibraryId {
    LibraryId("calibre".into())
}

fn row(id: u64, title: &str, author: &str, series: Option<&str>) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        series: series.map(|s| SeriesRef {
            name: s.into(),
            index: 1.0,
        }),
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

fn value(value: &str, count: u32) -> FacetValue {
    FacetValue {
        value: value.into(),
        count,
    }
}

fn import(state: JobState, done: u32, total: u32) -> Job {
    Job {
        id: JobId(1),
        kind: JobKind::Import,
        library: library(),
        state,
        done,
        total,
        percent: 0,
        current: None,
        step: Some(ImportStep::Copying),
        seconds_left: None,
        message: None,
        warnings: vec![],
        problem_books: 0,
        device: None,
    }
}

fn searched(query: &str) -> LibraryState {
    let mut state = LibraryState {
        rows: vec![
            row(1, "Klara and the Sun", "Kazuo Ishiguro", None),
            row(2, "The Remains of the Day", "Kazuo Ishiguro", None),
        ],
        facets: Facets {
            authors: vec![value("George Eliot", 4), value("Kazuo Ishiguro", 2)],
            series: vec![value("Ishiguro Stories", 1)],
            ..Facets::default()
        },
        ..LibraryState::default()
    };
    state.set_search(query);
    state.rows_text = state.query.filter.text.clone();
    state
}

#[test]
fn any_series_turns_the_series_filter_off_and_closes_the_list() {
    let mut state = LibraryState::default();
    state.filter_panel.series_open = true;
    state.choose_series(None);
    assert_eq!(state.query.filter.series, None);
    assert!(!state.filter_panel.series_open);

    state.query.filter.series = Some("Barsetshire".into());
    state.filter_panel.series_open = true;
    state.choose_series(None);
    assert_eq!(state.query.filter.series, None);
    assert!(!state.filter_panel.series_open);
}

#[test]
fn a_chosen_series_stays_on_when_it_is_chosen_again() {
    let mut state = LibraryState::default();
    state.choose_series(Some("Barsetshire"));
    assert_eq!(state.query.filter.series.as_deref(), Some("Barsetshire"));

    state.filter_panel.series_open = true;
    state.choose_series(Some("Barsetshire"));
    assert_eq!(state.query.filter.series.as_deref(), Some("Barsetshire"));
    assert!(!state.filter_panel.series_open);

    state.choose_series(Some("Palliser"));
    assert_eq!(state.query.filter.series.as_deref(), Some("Palliser"));
}

#[test]
fn the_format_section_needs_two_kinds_or_a_kind_filter() {
    let mut state = LibraryState::default();
    assert!(!state.shows_format_filter());

    state.facets.kinds = vec![(BookKind::Ebook, 3)];
    assert!(!state.shows_format_filter());

    state.query.filter.kind = Some(BookKind::Ebook);
    assert!(state.shows_format_filter());

    state.query.filter.kind = None;
    state.facets.kinds = vec![(BookKind::Comic, 1), (BookKind::Ebook, 3)];
    assert!(state.shows_format_filter());
}

#[test]
fn a_running_import_shows_at_most_two_empty_tiles_in_the_grid_without_filters() {
    let mut state = LibraryState {
        current: Some(library()),
        ..LibraryState::default()
    };
    assert_eq!(state.import_placeholders(), 0);

    state.extras.jobs = vec![import(JobState::Running, 3, 10)];
    assert_eq!(state.import_placeholders(), 2);

    state.extras.jobs = vec![import(JobState::Running, 9, 10)];
    assert_eq!(state.import_placeholders(), 1);

    state.extras.jobs = vec![import(JobState::Running, 12, 10)];
    assert_eq!(state.import_placeholders(), 0);

    state.extras.jobs = vec![import(JobState::Done, 3, 10)];
    assert_eq!(state.import_placeholders(), 0);

    state.extras.jobs = vec![import(JobState::Running, 3, 10)];
    state.layout = Layout::List;
    assert_eq!(state.import_placeholders(), 0);

    state.layout = Layout::Grid;
    state.query.filter.series = Some("Barsetshire".into());
    assert_eq!(state.import_placeholders(), 0);

    state.query.filter.series = None;
    state.current = Some(LibraryId("other".into()));
    assert_eq!(state.import_placeholders(), 0);
}

#[test]
fn the_arrows_move_through_the_search_results_and_stop_at_the_ends() {
    let mut state = searched("ishi");
    assert_eq!(state.search_results().len(), 4);

    assert!(state.move_search(1));
    assert!(state.extras.search_open);
    assert_eq!(state.extras.search_index, 1);

    assert!(state.move_search(5));
    assert_eq!(state.extras.search_index, 3);

    assert!(state.move_search(-9));
    assert_eq!(state.extras.search_index, 0);

    let mut empty = searched("zzz");
    empty.rows.clear();
    empty.extras.search_index = 2;
    assert!(!empty.move_search(1));
    assert!(!empty.extras.search_open);
    assert_eq!(empty.extras.search_index, 2);
}

#[test]
fn an_empty_list_says_no_book_matches_unless_the_search_line_shows() {
    let mut state = ViewState::default();
    state.library.set_search("ishi");
    assert_eq!(state.empty_books_message(), Some("Loading…"));
    state.library.loaded = true;
    assert_eq!(state.empty_books_message(), None);
    state.library.clear_search();
    assert_eq!(state.empty_books_message(), Some("No books match."));
    state.library.set_search("ishi");
    state.server.connection.state = LinkState::Unreachable;
    assert_eq!(state.empty_books_message(), Some("No books match."));
    state.sync.only_on_device = true;
    assert_eq!(
        state.empty_books_message(),
        Some("No book of this list is on the device.")
    );
}

#[test]
fn a_cleared_search_turns_off_and_closes_its_results() {
    let mut state = searched("ishi");
    state.extras.search_open = true;
    state.clear_search();
    assert_eq!(state.query.filter.text, None);
    assert!(!state.extras.search_open);
}

#[test]
fn return_with_the_results_closed_keeps_the_search() {
    let mut state = searching("ishi");
    assert_eq!(state.apply_search_entry(None), None);
    assert_eq!(state.library.query.filter.text.as_deref(), Some("ishi"));
}

fn searching(query: &str) -> ViewState {
    ViewState {
        library: searched(query),
        ..ViewState::default()
    }
}

fn library_before_a_search() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.library.rows = vec![
        row(1, "Emma", "Jane Austen", None),
        row(2, "Piranesi", "Susanna Clarke", None),
    ];
    state
}

fn answer(rows: Vec<BookRow>) -> RefreshReply {
    RefreshReply {
        tab_books: None,
        rows,
        facets: Facets::default(),
        query_facets: Facets::default(),
        notebook_counts: None,
        offline: Vec::new(),
    }
}

fn found() -> RefreshReply {
    answer(vec![row(2, "Piranesi", "Susanna Clarke", None)])
}

#[test]
fn return_before_the_books_of_the_letters_come_opens_the_first_of_them() {
    let mut state = library_before_a_search();
    state.type_search("piranesi");
    let request = state.refresh_request().expect("a library is open");
    assert_eq!(state.apply_search_entry(None), None);
    assert_eq!(state.library.chosen_search_book(), None);

    let follow = state.apply_refresh(found(), request.generation);
    assert!(follow.open_search_result);
    assert_eq!(
        state.apply_search_entry(None),
        Some(SearchPicked::Book(BookId(2)))
    );
    let request = state.refresh_request().expect("a library is open");
    let again = state.apply_refresh(found(), request.generation);
    assert!(!again.open_search_result, "one Return opens one book");
}

#[test]
fn a_loaded_list_brings_the_kept_books_and_the_counts_of_the_notebook() {
    let counts = Some(ryn_api::NotebookCounts {
        highlights: 31,
        notes: 4,
        books: 2,
        words: 7,
    });
    let mut state = library_before_a_search();
    let request = state.refresh_request().expect("a library is open");
    let reply = RefreshReply {
        offline: vec![BookId(2)],
        notebook_counts: counts,
        ..found()
    };
    state.apply_refresh(reply, request.generation);
    assert!(state.library.offline.contains(&BookId(2)));
    assert!(!state.library.offline.contains(&BookId(1)));
    assert_eq!(state.notebook.counts, counts);
}

#[test]
fn a_list_keeps_its_place_until_another_list_shows() {
    let mut state = library_before_a_search();
    let mut start_after_a_load = |step: fn(&mut ViewState)| {
        step(&mut state);
        let request = state.refresh_request().expect("a library is open");
        state.apply_refresh(found(), request.generation);
        state.library.rows_start
    };
    let first = start_after_a_load(|_| {});
    assert_eq!(start_after_a_load(|_| {}), first, "the same list again");
    let searched = start_after_a_load(|state| state.type_search("piranesi"));
    assert_ne!(searched, first, "the list of the search starts at its top");
    assert_eq!(start_after_a_load(|_| {}), searched);
}

#[test]
fn a_later_step_of_the_user_ends_a_return_that_waits() {
    let after = |step: fn(&mut ViewState)| {
        let mut state = library_before_a_search();
        state.type_search("piranesi");
        assert_eq!(state.apply_search_entry(None), None);
        step(&mut state);
        let request = state.refresh_request().expect("a library is open");
        state
            .apply_refresh(found(), request.generation)
            .open_search_result
    };
    assert!(after(|_| {}));
    assert!(!after(|state| state.type_search("piranesi c")));
    assert!(!after(|state| {
        state.type_search("piranes");
        state.type_search("piranesi");
    }));
    assert!(!after(|state| state.library.extras.search_open = false));
    assert!(!after(|state| state.library.clear_search()));
    assert!(!after(|state| {
        state.library.move_search(1);
    }));
    assert!(!after(|state| state.go(Screen::Notebook)));
}

#[test]
fn a_failed_list_ends_the_return_that_waits_for_it() {
    let mut state = library_before_a_search();
    state.type_search("piranes");
    let before = state.refresh_request().expect("a library is open");
    state.type_search("piranesi");
    let asked = state.refresh_request().expect("a library is open");
    assert_eq!(state.apply_search_entry(None), None);

    state.refresh_failed(before.generation);
    assert!(state.library.extras.return_waits_for.is_some());
    state.refresh_failed(asked.generation);
    let next = state.refresh_request().expect("a library is open");
    let follow = state.apply_refresh(found(), next.generation);
    assert!(!follow.open_search_result);
}

#[test]
fn return_opens_the_result_that_the_user_moved_to() {
    let mut state = library_before_a_search();
    state.type_search("e");
    assert!(state.library.move_search(1));
    assert_eq!(
        state.apply_search_entry(None),
        Some(SearchPicked::Book(BookId(2)))
    );
}

#[test]
fn a_book_result_keeps_the_search_and_closes_the_results() {
    let mut state = searching("ishi");
    state.library.extras.search_open = true;
    state.library.extras.search_index = 1;
    assert_eq!(
        state.apply_search_entry(None),
        Some(SearchPicked::Book(BookId(2)))
    );
    assert!(!state.library.extras.search_open);
    assert_eq!(state.library.query.filter.text.as_deref(), Some("ishi"));
}

#[test]
fn an_author_or_a_series_result_shows_only_its_books() {
    for (index, kind, value) in [
        (2, FacetKind::Author, "Kazuo Ishiguro"),
        (3, FacetKind::Series, "Ishiguro Stories"),
        (9, FacetKind::Series, "Ishiguro Stories"),
    ] {
        for (filter, already_on) in [
            ((FacetKind::Author, "Jane Austen"), false),
            ((kind, value), true),
        ] {
            let mut state = searching("ishi");
            state.library.extras.search_open = true;
            state.library.toggle_facet(filter.0, filter.1);
            state.library.toggle_facet(FacetKind::Shelf, "Short books");
            state
                .library
                .set_status_tab(Some(StatusFilter::Is(ReadingStatus::Read)));
            state.sync.only_on_device = true;

            let picked = state.apply_search_entry(Some(index));

            let case = format!("result {index}, its filter is on before: {already_on}");
            assert_eq!(picked, Some(SearchPicked::Filter), "{case}");
            let mut only = ryn_api::Filter::default();
            only.toggle_facet(kind, value);
            assert_eq!(state.library.query.filter, only, "{case}");
            assert!(!state.sync.only_on_device, "{case}");
            assert!(!state.library.extras.search_open, "{case}");
        }
    }
}

#[test]
fn a_search_without_results_opens_nothing() {
    let mut state = searching("zzz");
    state.library.rows.clear();
    state.library.extras.search_open = true;
    assert_eq!(state.apply_search_entry(Some(0)), None);
    assert!(state.library.extras.search_open);
}

#[test]
fn only_a_book_available_offline_on_another_mac_shows_as_kept() {
    let mut state = ViewState::default();
    state.library.offline.insert(BookId(1));
    assert!(!state.book_kept(BookId(1)));

    state.server.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Connected,
        ..Connection::this_mac("Sid's iMac")
    };
    assert!(state.book_kept(BookId(1)));
    assert!(!state.book_kept(BookId(2)));
}

#[test]
fn the_connection_of_the_libraries_opens_pairing_by_the_connection_seen_before() {
    let mut state = ViewState::default();
    let same = state.server.connection.clone();
    assert_eq!(state.apply_connection(same), ConnectionLoaded::default());
    assert!(state.server.connection_seen, "the same connection is seen");

    let mut state = ViewState::default();
    let must_pair = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::NeedsPairing,
        ..Connection::this_mac("Sid's iMac")
    };
    assert_eq!(
        state.apply_connection(must_pair.clone()),
        ConnectionLoaded {
            changed: true,
            open_pairing: true,
        }
    );
    assert_eq!(state.server.connection, must_pair);
    assert!(state.server.connection_seen);
    assert_eq!(
        state.apply_connection(Connection::this_mac("Mac")),
        ConnectionLoaded {
            changed: true,
            open_pairing: false,
        }
    );
}

#[test]
fn a_conversion_loads_the_list_again_only_if_a_book_changed() {
    let mut state = ViewState::default();
    assert!(!state.apply_convert(Ok(ConversionReport::default())));
    assert!(state.apply_convert(Ok(ConversionReport {
        converted: vec![BookId(3)],
        failed: Vec::new(),
    })));
}

#[test]
fn a_conversion_with_a_fault_shows_it_and_loads_the_list_with_the_other_books_again() {
    let mut state = ViewState::default();
    let fault = ryn_api::fault::Fault::FileGone;
    assert!(state.apply_convert(Err(fault.error())));
    assert_eq!(state.notices.message, Some(fault.message()));
}

#[test]
fn the_language_and_format_chips_name_the_value_and_its_count() {
    let state = LibraryState {
        facets: Facets {
            languages: vec![value("fra", 1200), value("xx", 3)],
            kinds: vec![(BookKind::Comic, 12), (BookKind::Ebook, 1000)],
            ..Facets::default()
        },
        ..LibraryState::default()
    };
    let labels: Vec<(String, String)> = state
        .filter_language_rows()
        .into_iter()
        .map(|chip| (chip.value, chip.label))
        .collect();
    assert_eq!(
        labels,
        vec![
            ("fra".to_owned(), "Français 1,200".to_owned()),
            ("xx".to_owned(), "xx 3".to_owned()),
        ]
    );
    let formats: Vec<(BookKind, String)> = state
        .filter_format_rows()
        .into_iter()
        .map(|(kind, chip)| (kind, chip.label))
        .collect();
    assert_eq!(
        formats,
        vec![
            (BookKind::Comic, "Comics 12".to_owned()),
            (BookKind::Ebook, "Ebooks 1,000".to_owned()),
        ]
    );
}

#[test]
fn a_chip_of_the_filter_panel_says_what_its_count_counts() {
    let state = LibraryState {
        facets: Facets {
            languages: vec![value("eng", 18), value("tam", 2)],
            kinds: vec![(BookKind::Comic, 2), (BookKind::Ebook, 19)],
            ..Facets::default()
        },
        ..LibraryState::default()
    };
    let languages: Vec<String> = state
        .filter_language_rows()
        .into_iter()
        .map(|chip| chip.spoken)
        .collect();
    assert_eq!(languages, vec!["English, 18 books", "Tamil, தமிழ், 2 books"]);
    let formats = state.filter_format_rows();
    assert_eq!(formats[0].1.spoken, "Comics, 2 books");
    assert_eq!(formats[0].1.label, "Comics 2");
}

#[test]
fn the_chip_row_shows_the_filters_then_the_device() {
    let mut state = ViewState::default();
    assert!(state.shown_filters().is_empty());

    state.sync.only_on_device = true;
    assert_eq!(
        state.shown_filters(),
        vec![ShownFilter::OnDevice("On the device".into())]
    );

    state
        .library
        .toggle_facet(FacetKind::Author, "George Eliot");
    let shown = state.shown_filters();
    assert_eq!(shown.len(), 2);
    assert!(matches!(
        &shown[0],
        ShownFilter::Facet(chip) if chip.label == "Author: George Eliot"
    ));
    assert_eq!(shown[1], ShownFilter::OnDevice("On the device".into()));
    assert_eq!(shown.len() as u32, state.filter_count());

    state.library.facets.smart_shelves = vec![SmartShelf {
        id: "s1".into(),
        name: "Long books".into(),
        ..SmartShelf::default()
    }];
    state.library.toggle_facet(FacetKind::SmartShelf, "s1");
    let shown = state.shown_filters();
    assert!(
        matches!(
            &shown[0],
            ShownFilter::Facet(chip)
                if chip.label == "Shelf: Long books" && chip.spoken == "Shelf: Long books"
        ),
        "{shown:?}"
    );
}

#[test]
fn a_row_filter_that_goes_off_loads_the_list_again_only_with_group_series() {
    let mut state = ViewState::default();
    assert!(state.toggle_only_on_device());
    assert!(state.sync.only_on_device);
    assert!(!state.toggle_only_on_device());
    assert!(!state.sync.only_on_device);
    assert!(!state.set_only_offline(true));
    assert!(state.library.extras.only_offline);

    state.appearance.group_series = true;
    assert!(state.toggle_only_on_device());
    assert!(state.toggle_only_on_device());
    assert!(!state.sync.only_on_device);
    assert!(state.set_only_offline(false));
    assert!(!state.library.extras.only_offline);
}

struct ThreeBooks(Vec<BookRow>);

impl ThreeBooks {
    fn new() -> ThreeBooks {
        let read = Some(ReadingStatus::Read);
        let reading = Some(ReadingStatus::CurrentlyReading);
        ThreeBooks(
            [(1, "Emma", read), (2, "Dune", read), (3, "Walden", reading)]
                .into_iter()
                .map(|(id, title, status)| BookRow {
                    status,
                    ..row(id, title, "", None)
                })
                .collect(),
        )
    }
}

impl PartialBackend for ThreeBooks {
    fn list_books(&self, _: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        let shows = |row: &&BookRow| match query.filter.status {
            Some(StatusFilter::Is(status)) => row.status == Some(status),
            _ => true,
        };
        Ok(self.0.iter().filter(shows).cloned().collect())
    }

    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets {
            total: 3,
            statuses: vec![
                (ReadingStatus::Read, 2),
                (ReadingStatus::CurrentlyReading, 1),
            ],
            ..Facets::default()
        })
    }

    fn facets_for(&self, library: &LibraryId, _: &ryn_api::Filter) -> ApiResult<Facets> {
        self.facets(library)
    }
}

fn load(state: &mut ViewState) {
    let request = state.refresh_request().expect("a library is open");
    let reply =
        crate::library::actions::refresh_then(&ThreeBooks::new(), &request).expect("a list");
    state.apply_refresh(reply, request.generation);
}

#[test]
fn the_status_tabs_count_only_the_books_on_the_device() {
    let read = Some(StatusFilter::Is(ReadingStatus::Read));
    let reading = Some(StatusFilter::Is(ReadingStatus::CurrentlyReading));
    let counts = |state: &ViewState| {
        [None, read, reading].map(|status| state.status_tab_shown_count(status))
    };
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.sync.device_contents = Some(DeviceContents {
        in_library: vec![BookId(3)],
        ..DeviceContents::default()
    });
    load(&mut state);
    assert_eq!(counts(&state), [Some(3), Some(2), Some(1)]);

    let loads_again = state.toggle_only_on_device();
    load(&mut state);
    assert_eq!(counts(&state), [Some(1), Some(0), Some(1)]);
    assert!(state.status_tab_shows(None));
    assert!(state.status_tab_shows(reading));
    assert!(!state.status_tab_shows(read));
    assert!(loads_again);

    state.library.set_status_tab(read);
    load(&mut state);
    assert_eq!(counts(&state), [Some(1), Some(0), Some(1)]);
    assert!(state.status_tab_shows(read), "the chosen tab stays");

    state.pend_removal(library(), vec![BookId(3)]);
    assert_eq!(counts(&state), [Some(0), Some(0), Some(0)]);
    load(&mut state);
    assert_eq!(counts(&state), [Some(0), Some(0), Some(0)]);

    state.toggle_only_on_device();
    assert_eq!(counts(&state)[1], Some(2));
}

fn library_info(id: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: id.into(),
        data_folder: std::path::PathBuf::from(id),
    }
}

#[test]
fn the_libraries_load_the_list_then_convert_only_a_changed_library() {
    let mut state = ViewState::default();
    let loads = state.apply_libraries(
        vec![library_info("main")],
        Ok(Vec::new()),
        Ok(DeviceOptions::default()),
    );
    assert_eq!(
        loads,
        LibraryLoads {
            device_contents: true,
            review_card: true,
            notebook_books: true,
            convert: true,
            health: false,
            words: false,
            open_urls: true,
        }
    );

    let again = state.apply_libraries(
        vec![library_info("main")],
        Ok(Vec::new()),
        Ok(DeviceOptions::default()),
    );
    assert!(!again.convert);
    assert!(again.open_urls);
}

#[test]
fn a_new_version_loads_the_words_and_the_findings_only_while_they_show() {
    let mut state = ViewState::default();
    let mut loads = |screen, view| {
        state.screen = screen;
        state.notebook.view = view;
        let loads = state.apply_libraries(
            vec![library_info("main")],
            Ok(Vec::new()),
            Ok(DeviceOptions::default()),
        );
        (loads.words, loads.health)
    };
    assert_eq!(loads(Screen::Library, NotebookView::Words), (false, false));
    assert_eq!(
        loads(Screen::Notebook, NotebookView::Highlights),
        (false, false)
    );
    assert_eq!(loads(Screen::Notebook, NotebookView::Words), (true, false));
    assert_eq!(loads(Screen::Health, NotebookView::Words), (false, true));
}

#[test]
fn a_chosen_library_loads_its_list_then_converts_and_counts_its_health() {
    let mut state = ViewState::default();
    state.set_libraries(vec![library_info("main"), library_info("work")]);
    let loads = state.choose_library(LibraryId("work".into()));
    assert_eq!(state.library.current, Some(LibraryId("work".into())));
    assert_eq!(
        loads,
        LibraryLoads {
            device_contents: true,
            review_card: true,
            notebook_books: true,
            convert: true,
            health: true,
            words: false,
            open_urls: false,
        }
    );
}

#[test]
fn down_leaves_the_search_for_the_books_after_the_last_result() {
    let mut state = searched("ishi");
    assert!(!state.search_down_leaves(), "Down opens the results first");
    assert!(state.move_search(1));
    assert!(!state.search_down_leaves());
    assert!(state.move_search(9));
    assert!(state.search_down_leaves());
    assert!(!state.extras.search_open, "the results close");

    let mut one = searched("klara");
    one.rows.truncate(1);
    assert!(one.move_search(1));
    assert_eq!(one.chosen_search_book(), Some(BookId(1)));
    assert!(one.search_down_leaves());

    let mut empty = searched("zzz");
    empty.rows.clear();
    assert!(empty.search_down_leaves());
    assert!(searched("").search_down_leaves(), "no letters");
}

#[test]
fn the_rows_answer_the_filters_once_their_list_came() {
    let mut state = library_before_a_search();
    assert!(!state.library.rows_answer_filters());
    let list_comes = |state: &mut ViewState| {
        let request = state.refresh_request().expect("a library is open");
        state.apply_refresh(found(), request.generation);
    };
    list_comes(&mut state);
    assert!(state.library.rows_answer_filters());
    state.library.toggle_facet(FacetKind::Shelf, "Short books");
    assert!(!state.library.rows_answer_filters());
    list_comes(&mut state);
    assert!(state.library.rows_answer_filters());
}

#[test]
fn the_line_of_the_filters_is_said_once_for_its_words() {
    let mut state = LibraryState::default();
    let line = "Showing 2 of 21 books: Shelf: favorites";
    assert_eq!(state.showing_speech(line, line), ShowingSpeech::New);
    assert_eq!(state.showing_speech(line, line), ShowingSpeech::Saying);
    state.showing_heard("Showing 3 of 21 books: Shelf: Comics");
    assert_eq!(state.showing_speech(line, line), ShowingSpeech::Saying);
    state.showing_heard(line);
    assert_eq!(state.showing_speech(line, line), ShowingSpeech::Said);
    let other = "Showing 3 of 21 books: Shelf: Comics";
    assert_eq!(state.showing_speech(other, other), ShowingSpeech::New);
    state.showing_heard(other);
    state.forget_showing();
    assert_eq!(state.showing_speech(other, other), ShowingSpeech::New);
}

#[test]
fn a_change_of_the_status_tab_alone_keeps_the_live_line() {
    let mut state = LibraryState::default();
    let key = "Showing 1 of 43 books: Author: Marcus Aurelius";
    let read = "Showing 1 of 43 books: Read tab, Author: Marcus Aurelius";
    assert_eq!(state.showing_speech(key, read), ShowingSpeech::New);
    let all = key;
    assert_eq!(state.showing_speech(key, all), ShowingSpeech::Saying);
    let live = state
        .showing_live()
        .map(|s| (s.key.as_str(), s.words.as_str()));
    assert_eq!(live, Some((key, read)));
    state.showing_heard(key);
    assert_eq!(state.showing_live(), None);
    assert_eq!(state.showing_speech(key, all), ShowingSpeech::Said);
}

#[test]
fn the_chosen_status_tab_has_its_label() {
    let mut state = LibraryState::default();
    assert_eq!(state.chosen_status_tab(), None);
    state.set_status_tab(Some(ryn_api::StatusFilter::Is(
        ReadingStatus::CurrentlyReading,
    )));
    assert_eq!(state.chosen_status_tab(), Some("Reading"));
    state.set_search("Emma");
    assert_eq!(
        state.chosen_status_tab(),
        None,
        "a search looks in every tab"
    );
}

#[test]
fn a_search_looks_in_every_status_tab_and_leaves_the_chosen_tab() {
    let reading = Some(StatusFilter::Is(ReadingStatus::CurrentlyReading));
    let mut state = ViewState::default();
    state.library.set_status_tab(reading);
    state.library.toggle_facet(FacetKind::Shelf, "favorites");
    state.type_search("Meditations");
    let searched = state.list_query().filter;
    assert_eq!(searched.status, None);
    assert_eq!(searched.chosen_shelves(), ["favorites"]);
    state.type_search("");
    assert_eq!(state.list_query().filter.status, reading);
    assert!(state.library.status_tab_on(reading));
}

#[test]
fn a_book_that_is_not_kept_is_only_on_the_other_device() {
    let mut state = ViewState::default();
    assert_eq!(state.book_only_on(BookId(1)), None);
    state.server.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7461".into(),
        },
        state: LinkState::Connected,
        name: "readwyn-robots".into(),
        ..Connection::default()
    };
    assert_eq!(state.book_only_on(BookId(1)), Some("readwyn-robots"));
    state.library.offline.insert(BookId(1));
    assert_eq!(state.book_only_on(BookId(1)), None);
}

#[test]
fn a_language_says_its_name_in_the_language_of_the_app_too() {
    assert_eq!(language_spoken("tam"), "Tamil, தமிழ்");
    assert_eq!(language_spoken("eng"), "English");
    let mut state = LibraryState::default();
    state.toggle_facet(FacetKind::Language, "tam");
    let chip = &state.filter_chips()[0];
    assert_eq!(chip.label, "Language: தமிழ்");
    assert_eq!(chip.spoken, "Language: Tamil, தமிழ்");
}

#[test]
fn the_filter_panel_shows_two_shelves_or_each_chosen_shelf() {
    let mut state = LibraryState::default();
    assert_eq!(state.filter_shelves_shown(), 2);
    state.toggle_facet(FacetKind::Shelf, "a");
    state.toggle_facet(FacetKind::Shelf, "b");
    assert_eq!(state.filter_shelves_shown(), 2);
    state.toggle_facet(FacetKind::SmartShelf, "s1");
    assert_eq!(state.filter_shelves_shown(), 3);
}

#[test]
fn a_library_opened_from_settings_says_its_place_once_its_books_come() {
    let mut state = ViewState::default();
    state.library.libraries = vec![
        LibraryInfo {
            id: library(),
            name: "My library".into(),
            data_folder: "/libraries/calibre".into(),
        },
        LibraryInfo {
            id: LibraryId("comics".into()),
            name: "Comics".into(),
            data_folder: "/libraries/comics".into(),
        },
    ];
    state.library.current = Some(library());
    state.library.loaded = true;
    let comics = LibraryId("comics".into());
    state.choose_library(comics.clone());
    let opened_at = state.library.rows_version;
    assert_eq!(
        state.library.opened_library_spoken(&comics, opened_at),
        None,
        "the list of the books of Comics has not come"
    );
    state.set_rows(Vec::new(), Facets::default());
    assert_eq!(
        state
            .library
            .opened_library_spoken(&comics, opened_at)
            .as_deref(),
        Some("The window now shows Comics, No books yet.")
    );
    assert_eq!(
        state.library.opened_library_spoken(&library(), opened_at),
        None,
        "the window shows Comics"
    );
}

struct TwoLibraries;

impl PartialBackend for TwoLibraries {
    fn library_stats(&self, library: &LibraryId) -> ApiResult<ryn_api::LibraryStats> {
        let books = match library.0.as_str() {
            "main" => 412,
            "empty" => 0,
            _ => return Err(ryn_api::ApiError::other("The disk is not connected.")),
        };
        Ok(ryn_api::LibraryStats {
            books,
            had_books: true,
            ..ryn_api::LibraryStats::default()
        })
    }

    fn offline_books(&self, library: &LibraryId) -> ApiResult<Vec<BookId>> {
        let kept = if library.0 == "main" { 12 } else { 0 };
        Ok((0..kept).map(BookId).collect())
    }

    fn this_mac_libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library_info("main"), library_info("work")])
    }
}

#[test]
fn the_switcher_counts_the_books_of_each_library() {
    let another_mac = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        ..Connection::this_mac("Sid's iMac")
    };
    let both = |books: &str, offline: Option<&str>| (books.to_owned(), offline.map(str::to_owned));
    for (connection, main, this_mac) in [
        (Connection::this_mac("Mac"), both("412 books", None), None),
        (another_mac, both("412 books", Some("12 offline")), Some(2)),
    ] {
        let mut state = ViewState::default();
        state.server.connection = connection;
        state.library.libraries = ["main", "empty", "gone"].map(library_info).into();

        let request = state.library_books_request();
        let reply = crate::library::actions::load_library_books(&TwoLibraries, request).unwrap();
        state.library.apply_library_books(reply);

        let row = |id: &str| state.library_menu_row(&LibraryId(id.into()));
        assert_eq!(row("main"), main);
        assert_eq!(row("empty"), both("No books", None));
        assert_eq!(row("gone"), both("", None));
        assert_eq!(state.library.extras.this_mac_libraries, this_mac);
    }
}

#[test]
fn the_tag_and_author_sections_say_that_more_stay_hidden() {
    let mut state = LibraryState {
        facets: Facets {
            tags: (0..41).map(|n| value(&format!("tag {n}"), 1)).collect(),
            authors: vec![
                value("George Eliot", 4),
                value("Jane Austen", 6),
                value("Kazuo Ishiguro", 2),
            ],
            ..Facets::default()
        },
        ..LibraryState::default()
    };
    assert_eq!(
        state.filter_tags_more().as_deref(),
        Some("3 of 41 tags · type to find more")
    );
    assert_eq!(state.filter_authors_more(), None);
    state.facets.authors.push(value("Mary Shelley", 1));
    assert_eq!(
        state.filter_authors_more().as_deref(),
        Some("3 of 4 authors · type to find more")
    );
    state.filter_panel.tag_find = "tag 1".into();
    assert_eq!(state.filter_tags_more(), None);
}
