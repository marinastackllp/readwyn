// The expected marks of one place are a list of one range.
#![allow(clippy::single_range_in_vec_init)]

use super::*;
use ryn_api::{FacetValue, Format, Level, SeriesRef, Timestamp};
use std::path::Path;

fn group(books: u64, size: Option<u32>, read: Option<u32>) -> SeriesGroup {
    SeriesGroup {
        name: "Chronicles of Barsetshire".into(),
        rows: (1..=books).map(|i| row(i, "Book", "A", None)).collect(),
        size,
        read,
    }
}

#[test]
fn the_tile_of_a_series_says_what_it_counts() {
    assert_eq!(
        series_tile_line(&group(5, Some(6), Some(2))),
        "5 of 6 · 2 read"
    );
    assert_eq!(
        series_tile_line(&group(6, Some(6), Some(3))),
        "6 of 6 · 3 read"
    );
    assert_eq!(series_tile_line(&group(5, Some(6), Some(0))), "5 of 6");
    // A Guest Mac gets no reading values.
    assert_eq!(series_tile_line(&group(5, Some(6), None)), "5 of 6");
    assert_eq!(
        series_tile_line(&group(2, None, Some(1))),
        "2 books · 1 read"
    );
}

#[test]
fn the_line_of_the_page_of_a_series_names_the_authors_and_the_counts() {
    let page = SeriesPage {
        authors: vec!["Anthony Trollope".into()],
        books: 5,
        size: Some(6),
        read: Some(2),
        ..SeriesPage::default()
    };
    assert_eq!(
        series_page_line(&page),
        "Anthony Trollope · 5 of 6 books here · 2 read"
    );
    let none = SeriesPage {
        authors: Vec::new(),
        books: 2,
        size: None,
        read: Some(0),
        ..SeriesPage::default()
    };
    assert_eq!(series_page_line(&none), "2 books here");
}

#[test]
fn the_button_of_a_series_says_what_it_does() {
    let next = |step| SeriesNext {
        step,
        book: BookId(1),
        title: "Doctor Thorne".into(),
    };
    assert_eq!(
        series_next_label(&next(SeriesStep::Continue)),
        "Continue Doctor Thorne"
    );
    assert_eq!(
        series_next_label(&next(SeriesStep::Start)),
        "Start Doctor Thorne"
    );
    assert_eq!(
        series_next_label(&next(SeriesStep::ReadAgain)),
        "Read Doctor Thorne again"
    );
}

#[test]
fn numbers_and_empty_places_read_as_on_the_boards() {
    assert_eq!(series_number(1.0), "1");
    assert_eq!(series_number(1.5), "1.5");
    assert_eq!(series_gap_labels(4, 4), ("4".into(), "Book 4".into()));
    assert_eq!(
        series_gap_labels(4, 9),
        ("4–9".into(), "Books 4 to 9".into())
    );
}

#[test]
fn the_search_results_list_the_books_of_a_series_row() {
    let mut head = row(2, "Barchester Towers", "Anthony Trollope", None);
    head.series_group = Some(Box::new(SeriesGroup {
        rows: vec![
            row(1, "The Warden", "Anthony Trollope", None),
            row(2, "Barchester Towers", "Anthony Trollope", None),
        ],
        ..group(0, None, None)
    }));
    let results = search_results(&[head], &Facets::default(), "trollope");
    assert_eq!(results.books.len(), 2);
    assert_eq!(results.books[0].title, "The Warden");
}

/// The words of "herbert dune" mark "Dune" in the title and "Herbert" in the author line.
#[test]
fn each_word_of_the_search_marks_its_field() {
    let mut dune = row(1, "Dune", "Frank Herbert", Some("Dune Chronicles"));
    dune.authors.insert(0, "Ann Editor".into());
    let facets = Facets {
        authors: vec![value("Frank Herbert", 6), value("Brian Herbert", 4)],
        series: vec![value("Dune Chronicles", 6)],
        ..Facets::default()
    };
    let results = search_results(&[dune], &facets, "herbert dune");
    assert_eq!(results.books[0].title_marks, [0..4]);
    // The author line shows the first author that has a mark.
    assert_eq!(results.books[0].sub, "Frank Herbert");
    assert_eq!(results.books[0].sub_marks, [6..13]);
    // No author or series holds both words.
    assert!(results.authors.is_empty());
    assert!(results.series.is_empty());
    let rows = [row(1, "Dune", "Frank Herbert", None)];
    let results = search_results(&rows, &facets, "frank herbert");
    assert_eq!(
        results.authors,
        vec![SearchName {
            name: "Frank Herbert".into(),
            marks: vec![0..13],
            books: 6,
        }]
    );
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

fn job(state: JobState, done: u32, total: u32) -> Job {
    Job {
        id: ryn_api::JobId(1),
        kind: JobKind::Import,
        library: LibraryId("calibre".into()),
        state,
        done,
        total,
        percent: (done * 100 / total.max(1)) as u8,
        current: Some("Middlemarch".into()),
        step: Some(ImportStep::Converting(Format::Mobi)),
        seconds_left: Some(600),
        message: None,
        warnings: vec![],
        problem_books: 0,
        device: None,
    }
}

#[test]
fn the_search_results_group_books_authors_and_series() {
    let rows = vec![
        row(1, "Klara and the Sun", "Kazuo Ishiguro", None),
        row(2, "The Remains of the Day", "Kazuo Ishiguro", None),
    ];
    let facets = Facets {
        authors: vec![value("George Eliot", 4), value("Kazuo Ishiguro", 2)],
        ..Facets::default()
    };
    let results = search_results(&rows, &facets, "ishi");
    assert_eq!(results.books.len(), 2);
    assert_eq!(results.books[0].sub, "Kazuo Ishiguro");
    assert_eq!(results.books[0].sub_marks, [6..10]);
    assert!(results.books[0].title_marks.is_empty());
    assert_eq!(
        results.authors,
        vec![SearchName {
            name: "Kazuo Ishiguro".into(),
            marks: vec![6..10],
            books: 2,
        }]
    );
    assert!(results.series.is_empty());
    assert_eq!(results.len(), 3);
    assert_eq!(results.entry(0), Some(SearchEntry::Book(BookId(1))));
    assert_eq!(
        results.entry(2),
        Some(SearchEntry::Author("Kazuo Ishiguro".into()))
    );
    assert_eq!(results.entry(3), None);
}

#[test]
fn a_book_that_matches_by_its_series_shows_the_series() {
    let rows = vec![row(
        1,
        "Leviathan Wakes",
        "James S. A. Corey",
        Some("The Expanse"),
    )];
    let facets = Facets {
        series: vec![value("The Expanse", 9)],
        ..Facets::default()
    };
    let results = search_results(&rows, &facets, "expanse");
    assert_eq!(results.books[0].sub, "The Expanse");
    assert_eq!(results.books[0].sub_marks, [4..11]);
    assert_eq!(results.series[0].books, 9);
    assert_eq!(
        results.entry(1),
        Some(SearchEntry::Series("The Expanse".into()))
    );
}

#[test]
fn the_search_results_show_at_most_five_books_and_three_names() {
    let rows: Vec<BookRow> = (0..8)
        .map(|i| row(i, &format!("Book {i}"), &format!("Author {i}"), None))
        .collect();
    let facets = Facets {
        authors: (0..8).map(|i| value(&format!("Author {i}"), 1)).collect(),
        ..Facets::default()
    };
    let results = search_results(&rows, &facets, "o");
    assert_eq!(results.books.len(), SEARCH_BOOKS);
    assert_eq!(results.authors.len(), SEARCH_NAMES);
}

#[test]
fn the_search_line_counts_the_matching_books() {
    assert_eq!(
        search_line(2, "ishi"),
        "2 books match “ishi” in titles, authors and series"
    );
    assert_eq!(
        search_line(1, "piranesi"),
        "1 book matches “piranesi” in titles, authors and series"
    );
    assert_eq!(
        search_line(0, "zzz"),
        "No books match “zzz” in titles, authors and series"
    );
}

#[test]
fn an_empty_search_shows_only_its_line() {
    assert_eq!(empty_books_text(true, false, true), None);
    assert_eq!(
        empty_books_text(true, false, false),
        Some("No books match.")
    );
    assert_eq!(empty_books_text(false, false, true), Some("Loading…"));
    assert_eq!(
        empty_books_text(true, true, true),
        Some("No book of this list is on the device.")
    );
}

#[test]
fn the_import_sheet_words_the_scan() {
    let scan = CalibreScan {
        source: PathBuf::from("/Users/sid/Calibre Library"),
        books: 1206,
        bytes: 3_400_000_000,
        seconds: 900,
        list: Vec::new(),
    };
    assert_eq!(scan_line(&scan), "Found 1,206 books, 3.4 GB");
    assert_eq!(import_label(Some(&scan)), "Import 1,206 books");
    assert_eq!(import_label(None), "Import");
    let one = CalibreScan {
        books: 1,
        bytes: 900_000,
        ..scan.clone()
    };
    assert_eq!(scan_line(&one), "Found 1 book, 0.9 MB");
    assert_eq!(import_label(Some(&one)), "Import 1 book");
    let none = CalibreScan { books: 0, ..scan };
    assert_eq!(scan_line(&none), "Found no books");
    assert_eq!(import_label(Some(&none)), "Import");
    assert_eq!(
        ryn_api::import_library_name(Path::new("/Users/sid/Calibre Library")),
        "Calibre Library"
    );
}

#[test]
fn the_estimate_rounds_to_minutes_or_hours() {
    assert_eq!(estimate_line(30), "Less than a minute for this library.");
    assert_eq!(estimate_line(60), "About 1 minute for this library.");
    assert_eq!(estimate_line(900), "About 15 minutes for this library.");
    assert_eq!(estimate_line(7200), "About 2 hours for this library.");
    assert_eq!(
        estimate_line(4800),
        "About 1 hour 20 minutes for this library."
    );
}

#[test]
fn an_import_words_its_progress() {
    let job = job(JobState::Running, 412, 1206);
    assert_eq!(import_headline(&job), "Importing 412 of 1,206 books");
    assert_eq!(
        import_now(&job).as_deref(),
        Some("now: Middlemarch, converting the MOBI to EPUB\u{a0}3")
    );
    let copying = Job {
        step: Some(ImportStep::Copying),
        ..job.clone()
    };
    assert_eq!(
        import_now(&copying).as_deref(),
        Some("now: Middlemarch, copying")
    );
    assert_eq!(import_card_line(&job), "About 10 min left");
    assert_eq!(import_stack_line(&job), "412 of 1,206 · 10 min left");
    assert_eq!(import_switcher_line(&job), "Importing · 412 of 1,206");
    let unknown = Job {
        seconds_left: None,
        ..job
    };
    assert_eq!(import_card_line(&unknown), "412 of 1,206");
    assert_eq!(import_stack_line(&unknown), "412 of 1,206");
}

#[test]
fn the_time_left_rounds_up_to_minutes() {
    assert_eq!(time_left(20), "Less than a minute left");
    assert_eq!(time_left(330), "About 6 min left");
    assert_eq!(time_left(600), "About 10 min left");
    assert_eq!(time_left(4800), "About 1 h 20 min left");
    assert_eq!(time_left(7200), "About 2 h left");
}

/// The time left goes on after "·" of the stack line in small letters (AD2).
#[test]
fn the_stack_line_goes_on_after_its_dot_in_small_letters() {
    let line = |seconds| {
        import_stack_line(&Job {
            seconds_left: Some(seconds),
            ..job(JobState::Running, 412, 1206)
        })
    };
    assert_eq!(line(20), "412 of 1,206 · less than a minute left");
    assert_eq!(line(330), "412 of 1,206 · 6 min left");
    assert_eq!(line(7200), "412 of 1,206 · 2 h left");
}

#[test]
fn a_finished_job_has_a_toast() {
    let before = vec![job(JobState::Running, 1200, 1206)];
    let done = vec![job(JobState::Done, 1206, 1206)];
    let finished = finished_jobs(&before, &done);
    assert_eq!(finished.len(), 1);
    assert!(finished_jobs(&done, &done).is_empty());
    assert_eq!(
        job_message(finished[0], "Calibre Library"),
        (
            "Imported 1,206 books into Calibre Library.".to_owned(),
            false
        )
    );
    let stopped = job(JobState::Stopped, 412, 1206);
    assert_eq!(
        job_message(&stopped, "Calibre Library"),
        (
            "Import stopped. 412 of 1,206 books are in Calibre Library.".to_owned(),
            false
        )
    );
    let failed = Job {
        message: Some("The folder is not a calibre library.".into()),
        ..job(JobState::Failed, 0, 0)
    };
    assert_eq!(
        job_message(&failed, "Calibre Library"),
        (
            "The import from calibre stopped. The folder is not a calibre library.".to_owned(),
            true
        )
    );
    let warned = Job {
        warnings: vec!["a".into(), "b".into()],
        problem_books: 2,
        device: None,
        ..job(JobState::Done, 10, 10)
    };
    assert_eq!(
        job_message(&warned, "Kids").0,
        "Imported 10 books into Kids. 2 books had problems."
    );
}

#[test]
fn the_notice_of_an_import_that_ended_lists_its_first_problems() {
    let warned = Job {
        warnings: (1..=7)
            .map(|n| format!("Book {n} ({n}): cover.jpg is missing"))
            .collect(),
        problem_books: 7,
        device: None,
        ..job(JobState::Done, 1204, 1206)
    };
    let done = import_done(&warned, "Calibre Library");
    assert_eq!(done.library, LibraryId("calibre".into()));
    assert_eq!(done.headline, "Imported 1,204 books into Calibre Library.");
    assert_eq!(done.problems.as_deref(), Some("7 books had problems."));
    assert_eq!(done.warnings.len(), IMPORT_DONE_WARNINGS);
    assert_eq!(done.warnings[0], "Book 1 (1): cover.jpg is missing");
    assert_eq!(done.more.as_deref(), Some("2 more books had problems."));

    let clean = import_done(&job(JobState::Stopped, 412, 1206), "Calibre Library");
    assert_eq!(
        clean.headline,
        "Import stopped. 412 of 1,206 books are in Calibre Library."
    );
    assert_eq!(clean.problems, None);
    assert!(clean.warnings.is_empty());
    assert_eq!(clean.more, None);
}

#[test]
fn the_changes_sent_count_from_the_most_that_waited() {
    let waiting = |books, highlights| PendingChanges {
        books,
        highlights,
        bookmarks: 0,
        words: 0,
    };
    assert_eq!(pending_peak(0, &waiting(1, 4)), 5);
    assert_eq!(pending_peak(5, &waiting(1, 2)), 5);
    assert_eq!(pending_peak(5, &waiting(0, 0)), 0);
    assert_eq!(
        sending_line(&waiting(1, 2), 5),
        "2 of 5 changes from offline"
    );
    assert_eq!(
        sending_line(&waiting(1, 0), 1),
        "0 of 1 change from offline"
    );
}

#[test]
fn an_access_request_names_both_levels() {
    let request = AccessRequest {
        id: "air".into(),
        name: "Sid’s MacBook Air".into(),
        current: Level::Reading,
        level: Level::Admin,
        at: Timestamp(0),
    };
    assert_eq!(
        access_line(&request),
        "Asks for Admin access. It has Read now."
    );
}

#[test]
fn the_sidebar_names_the_device_and_the_level_of_a_pairing_request() {
    assert_eq!(libraries_on("Sid's iMac"), "Libraries on Sid's iMac");
    assert_eq!(connection_to("Sid's iMac"), "Connection to Sid's iMac…");
    assert_eq!(
        pair_request_line(Level::Reading),
        "Asks to open your libraries. It gets Read; you can change it in Settings."
    );
}

#[test]
fn the_search_and_the_filter_panel_count_books_and_filters() {
    assert_eq!(search_name_line(1), "1 book · show only these");
    assert_eq!(search_name_line(1200), "1,200 books · show only these");
    assert_eq!(filters_on(3), "3 on");
}

#[test]
fn the_remote_switcher_counts_libraries_and_offline_books() {
    assert_eq!(this_mac_line(0), "No libraries yet");
    assert_eq!(this_mac_line(1), "1 library");
    assert_eq!(this_mac_line(3), "3 libraries");
    assert_eq!(
        remote_library_line(Some(412), true, 12),
        ("412 books".to_owned(), Some("12 offline".to_owned()))
    );
    assert_eq!(
        remote_library_line(Some(58), true, 0),
        ("58 books".to_owned(), None)
    );
    assert_eq!(remote_library_line(None, false, 0), (String::new(), None));
}

#[test]
fn the_notice_of_a_mac_that_cannot_be_reached_names_it() {
    let (title, text) = unreachable_notice("Sid’s iMac");
    assert_eq!(title, "Can’t reach Sid’s iMac.");
    assert_eq!(
        text,
        "The books available offline still open. Your progress and highlights go to Sid’s iMac when it is back. Readwyn tries again every 30 seconds."
    );
}

#[test]
fn a_list_row_shows_a_bar_while_reading_and_a_dash_without_a_value() {
    let mut book = row(1, "Middlemarch", "George Eliot", None);
    assert_eq!(
        list_cells(&book),
        ListCells {
            progress: ProgressCell::Text("–".into()),
            rating: None,
        }
    );

    book.percent_read = Some(22.7);
    book.rating = Some(7);
    assert_eq!(
        list_cells(&book),
        ListCells {
            progress: ProgressCell::Bar {
                percent: 22.7,
                text: "22%".into(),
            },
            rating: Some(7),
        }
    );

    // A book that the reader gave up has its percent, without the bar.
    book.status = Some(ReadingStatus::DidNotFinish);
    book.rating = Some(0);
    assert_eq!(
        list_cells(&book),
        ListCells {
            progress: ProgressCell::Text("22%".into()),
            rating: None,
        }
    );

    book.status = Some(ReadingStatus::Read);
    book.percent_read = Some(100.0);
    assert_eq!(
        list_cells(&book).progress,
        ProgressCell::Text("100%".into())
    );
}

#[test]
fn a_screen_reader_hears_the_chosen_search_result_and_its_place() {
    let rows = vec![
        row(1, "Klara and the Sun", "Kazuo Ishiguro", None),
        row(2, "The Remains of the Day", "Kazuo Ishiguro", None),
    ];
    let facets = Facets {
        authors: vec![value("Kazuo Ishiguro", 2)],
        ..Facets::default()
    };
    let results = search_results(&rows, &facets, "ishi");
    assert_eq!(
        results.spoken(0),
        "Klara and the Sun, Kazuo Ishiguro, book, no reading status, result 1 of 3"
    );
    assert_eq!(
        results.spoken(2),
        "Kazuo Ishiguro, author, 2 books, result 3 of 3"
    );
    assert_eq!(results.spoken(9), "");
}

/// The status of the search says "result 1 of 1" and, on the first result, the keys that
/// the foot of the results shows.
#[test]
fn the_first_search_result_says_the_keys_of_the_results() {
    let rows = vec![
        row(1, "Klara and the Sun", "Kazuo Ishiguro", None),
        row(2, "The Remains of the Day", "Kazuo Ishiguro", None),
    ];
    let facets = Facets {
        authors: vec![value("Kazuo Ishiguro", 2)],
        ..Facets::default()
    };
    let results = search_results(&rows, &facets, "ishi");
    assert_eq!(
        results.said(0),
        "Klara and the Sun, Kazuo Ishiguro, book, no reading status, result 1 of 3. \
         Down and Up move through the results, Return opens its page"
    );
    assert_eq!(results.said(1), results.spoken(1));
    assert_eq!(results.said(9), "");
}

/// A book says that Return opens its page, and an author or a series that Return shows only
/// its books. "Return opens" alone does not say what Return opens.
#[test]
fn the_first_search_result_says_what_return_does() {
    let rows = vec![row(1, "Klara and the Sun", "Kazuo Ishiguro", None)];
    let facets = Facets {
        authors: vec![value("Kazuo Ishiguro", 2)],
        ..Facets::default()
    };
    let books = search_results(&rows, &facets, "klara");
    assert!(
        books.said(0).ends_with("Return opens its page"),
        "{}",
        books.said(0)
    );
    let authors = search_results(&[], &facets, "ishi");
    assert_eq!(
        authors.said(0),
        "Kazuo Ishiguro, author, 2 books, result 1 of 1. \
         Down and Up move through the results, Return shows only these books"
    );
}

/// A book of the search says its title, its author, and the status and the progress that
/// its button in the grid says.
#[test]
fn a_book_of_the_search_says_its_status_and_its_progress() {
    let mut pride = row(1, "Pride and Prejudice", "Jane Austen", None);
    pride.status = Some(ReadingStatus::CurrentlyReading);
    pride.percent_read = Some(28.0);
    let results = search_results(&[pride], &Facets::default(), "pride");
    assert_eq!(
        results.spoken(0),
        format!(
            "Pride and Prejudice, Jane Austen, book, status {}, 28 %, result 1 of 1",
            ReadingStatus::CurrentlyReading.label()
        )
    );
}

/// The tile of a series has a name of its own that says "series" and its place. The place
/// says "position" and does not count the tiles as books ("1 of 20 books shown" in a
/// library of 21 books): "books shown" sounds like a count of the filters. A series says
/// what it counts.
#[test]
fn a_series_says_that_it_is_a_series_and_its_place_counts_items() {
    let mut head = row(10, "Dune", "Frank Herbert", Some("Dune"));
    head.series_group = Some(Box::new(SeriesGroup {
        name: "Dune".into(),
        rows: vec![
            row(10, "Dune", "Frank Herbert", Some("Dune")),
            row(11, "Dune Messiah", "Frank Herbert", Some("Dune")),
        ],
        size: Some(3),
        read: Some(1),
    }));
    let item = BookItem {
        place: (2, 20),
        selected: false,
        series: true,
        list_at: None,
        guest: false,
        kept: false,
        only_on: None,
        audiobook: None,
    };
    let words = book_item_description(&head, item);
    assert_eq!(
        words,
        "2 of its 3 books here, 1 read, position 2 of 20, Return opens the page of the series"
    );
    assert!(!words.contains("books shown"), "{words}");
    if let Some(group) = head.series_group.as_mut() {
        group.size = None;
        group.read = Some(0);
    }
    assert_eq!(
        book_item_description(&head, item),
        "2 books, position 2 of 20, Return opens the page of the series"
    );
}

/// The facts of a book say its series and its number. The series is named as a series,
/// after its number: "Dune, book 3, in English, book 1 of 2" uses "book" for two numbers, and
/// "selected, Dune, book 3" sounds like the book Dune.
#[test]
fn the_facts_of_a_book_say_its_series_and_its_number() {
    let mut great = row(
        1,
        "Great Expectations",
        "Charles Dickens",
        Some("Dickens Novels"),
    );
    if let Some(series) = great.series.as_mut() {
        series.index = 2.0;
    }
    assert_eq!(
        book_description(&great),
        "number 2 in the series Dickens Novels"
    );
    let mut half = great.clone();
    if let Some(series) = half.series.as_mut() {
        series.index = 1.5;
    }
    half.status = Some(ryn_api::ReadingStatus::ToRead);
    assert_eq!(
        book_description(&half),
        "number 1.5 in the series Dickens Novels"
    );
}

/// The name always says the status, and the description says "in English", so that books do
/// not say their status in different places and a language alone does not say only
/// "English". A missing status says "no reading status": a bare "No status" does not say
/// which status, and sounds like the name of another button.
#[test]
fn a_book_says_its_status_in_its_name_and_its_language_as_a_fact() {
    let mut emma = row(1, "Emma", "Jane Austen", None);
    emma.languages = vec!["eng".into(), "en".into()];
    assert_eq!(
        book_name("Emma", &emma),
        "Emma, by Jane Austen, no reading status"
    );
    assert_eq!(book_description(&emma), "in English");
    emma.percent_read = Some(28.0);
    assert_eq!(
        book_name("Emma", &emma),
        "Emma, by Jane Austen, no reading status, 28 %"
    );
    emma.status = Some(ryn_api::ReadingStatus::ToRead);
    emma.rating = Some(16);
    assert_eq!(
        book_name("Emma", &emma),
        "Emma, by Jane Austen, status To read, 28 %"
    );
    assert_eq!(book_description(&emma), "4 of 5 stars, in English");
}

/// The status in the name of a book has the word "status": "Walden, by Thoreau, Henry
/// David, Next up" says the status after the authors with no word that it is a status.
#[test]
fn the_status_in_the_name_of_a_book_says_that_it_is_a_status() {
    let mut walden = row(1, "Walden", "Thoreau, Henry David", None);
    walden.status = Some(ryn_api::ReadingStatus::NextUp);
    assert_eq!(
        book_name("Walden", &walden),
        "Walden, by Thoreau, Henry David, status Next up"
    );
}

/// A book is a push button, and Orca 46 says neither the place nor the selected state of a
/// push button. The description says both: "selected" first, then the place. The
/// description ends with the words that Return opens the page of the book.
#[test]
fn a_book_says_its_place_and_whether_it_is_selected() {
    let mut emma = row(1, "Emma", "Jane Austen", None);
    emma.languages = vec!["eng".into()];
    let item = BookItem {
        place: (1, 2),
        selected: false,
        series: false,
        list_at: None,
        guest: false,
        kept: false,
        only_on: None,
        audiobook: None,
    };
    assert_eq!(
        book_item_description(&emma, item),
        "in English, position 1 of 2, Return opens its page"
    );
    let picked = BookItem {
        selected: true,
        ..item
    };
    assert_eq!(
        book_item_description(&emma, picked),
        "selected, in English, position 1 of 2, Return opens its page"
    );
    // The row of a series says no facts of one book, and that Return opens the page of
    // the series.
    let series = BookItem {
        series: true,
        ..item
    };
    assert_eq!(
        book_item_description(&emma, series),
        "position 1 of 2, Return opens the page of the series"
    );
    let alone = BookItem {
        place: (1, 1),
        ..series
    };
    assert_eq!(
        book_item_description(&emma, alone),
        "position 1 of 1, Return opens the page of the series"
    );
}

/// The number in the series and the place of the book say different words, and the series
/// does not come first: "selected, Dune, book 3, in English, book 1 of 2" sounds like the
/// book Dune.
#[test]
fn the_number_in_the_series_and_the_place_say_different_words() {
    let mut children = row(1, "Children of Dune", "Frank Herbert", Some("Dune"));
    children.languages = vec!["eng".into()];
    if let Some(series) = children.series.as_mut() {
        series.index = 3.0;
    }
    let item = BookItem {
        place: (1, 2),
        selected: true,
        series: false,
        list_at: None,
        guest: false,
        kept: false,
        only_on: None,
        audiobook: None,
    };
    let words = book_item_description(&children, item);
    assert_eq!(
        words,
        "selected, number 3 in the series Dune, in English, position 1 of 2, \
         Return opens its page"
    );
    assert!(!words.contains("book 1 of 2"), "{words}");
    assert!(!words.starts_with("selected, Dune,"), "{words}");
}

/// A kept book says that it is kept, as its icon shows. A book says its audiobook while it
/// is being made and once it is ready.
#[test]
fn a_book_says_that_it_is_kept_and_its_audiobook() {
    let emma = row(1, "Emma", "Jane Austen", None);
    let item = BookItem {
        place: (1, 2),
        selected: false,
        series: false,
        list_at: None,
        guest: false,
        kept: true,
        only_on: None,
        audiobook: None,
    };
    assert_eq!(
        book_item_description(&emma, item),
        "available offline, position 1 of 2, Return opens its page"
    );
    let making = BookItem {
        kept: false,
        audiobook: BookAudiobook::of(&ryn_api::AudiobookState::Creating {
            percent: 34,
            seconds_left: None,
        }),
        ..item
    };
    assert_eq!(
        book_item_description(&emma, making),
        "audiobook being made, position 1 of 2, Return opens its page"
    );
    let ready = BookItem {
        audiobook: BookAudiobook::of(&ryn_api::AudiobookState::Ready {
            bytes: 1,
            voice: "natural-heart".into(),
        }),
        ..making
    };
    assert_eq!(
        book_item_description(&emma, ready),
        "audiobook ready, position 1 of 2, Return opens its page"
    );
    let failed = ryn_api::AudiobookState::Failed {
        message: "no voice".into(),
    };
    assert_eq!(BookAudiobook::of(&failed), None);
}

/// A row of the list says its title, author, status, language, and the dates of its columns
/// Last read and Added.
#[test]
fn a_row_of_the_list_says_its_dates() {
    let now = Timestamp(1_790_000_000_000);
    let mut emma = row(1, "Emma", "Jane Austen", None);
    emma.last_read = Some(now);
    emma.date_added = Timestamp(now.0 - 86_400_000);
    let item = BookItem {
        place: (3, 21),
        selected: false,
        series: false,
        list_at: Some(now),
        guest: false,
        kept: false,
        only_on: None,
        audiobook: None,
    };
    assert_eq!(
        book_item_description(&emma, item),
        "Last read Today, Added Yesterday, position 3 of 21, Return opens its page"
    );
    emma.last_read = None;
    assert_eq!(
        book_item_description(&emma, item),
        "Not read yet, Added Yesterday, position 3 of 21, Return opens its page"
    );
    // A Guest device does not know if the book was read.
    let on_a_guest = BookItem {
        guest: true,
        ..item
    };
    assert_eq!(
        book_item_description(&emma, on_a_guest),
        "Added Yesterday, position 3 of 21, Return opens its page"
    );
    // A tile of the grid has no dates.
    let tile = BookItem {
        list_at: None,
        ..item
    };
    assert_eq!(
        book_item_description(&emma, tile),
        "position 3 of 21, Return opens its page"
    );
}

/// "Showing 0 of 21 books:" ended in its colon: the spoken line names the filters after it.
#[test]
fn the_line_of_the_filters_names_them_after_its_colon() {
    let line = "Showing 2 of 21 books:";
    assert_eq!(showing_spoken(line, &[]), line);
    assert_eq!(
        showing_spoken(line, &["Language: Tamil".into(), "Shelf: Comics".into()]),
        "Showing 2 of 21 books: Language: Tamil, Shelf: Comics"
    );
}

/// "All 1 page tab": the count after the name of a status tab sounded like a page. It
/// says what it counts, and that the filters limit it.
#[test]
fn a_status_tab_says_that_it_counts_books() {
    assert_eq!(status_tab_spoken("All", Some(21), false), "All, 21 books");
    assert_eq!(
        status_tab_spoken("Reading", Some(1), false),
        "Reading, 1 book"
    );
    assert_eq!(
        status_tab_spoken("All", Some(5), true),
        "All, 5 books with the filters"
    );
    assert_eq!(status_tab_spoken("All", None, false), "All");
}

/// "Filter 1 push button": the badge of Filter said a bare number.
#[test]
fn the_filter_button_says_what_its_badge_counts() {
    assert_eq!(filter_button_spoken(0), "Filter");
    assert_eq!(filter_button_spoken(1), "Filter, 1 filter on");
    assert_eq!(filter_button_spoken(3), "Filter, 3 filters on");
}

/// The name of a series says that it is a series, without the status of one of its books
/// ("Dune, by Frank Herbert, status Reading, 45 %" is the name of a book). Return says
/// which page it opens.
#[test]
fn a_series_says_that_it_is_a_series_in_its_name() {
    let mut head = row(10, "Dune", "Frank Herbert", Some("Dune"));
    head.status = Some(ReadingStatus::CurrentlyReading);
    head.percent_read = Some(45.0);
    let name = series_name("Dune", &head);
    assert_eq!(name, "Dune series, by Frank Herbert");
    assert!(!name.contains("status"), "{name}");
}

/// The description of a book of another computer that this computer does not keep names the
/// other computer.
#[test]
fn a_book_that_only_another_computer_has_says_so() {
    let mut odyssey = row(2, "The Odyssey", "Homer", None);
    odyssey.languages = vec!["eng".into()];
    let item = BookItem {
        place: (2, 2),
        selected: false,
        series: false,
        list_at: None,
        guest: false,
        kept: false,
        only_on: Some("readwyn-robots"),
        audiobook: None,
    };
    assert_eq!(
        book_item_description(&odyssey, item),
        "in English, only on readwyn-robots, position 2 of 2, Return opens its page"
    );
}

/// The spoken line names a chosen status tab first, because the tab also narrows the books:
/// "Showing 0 of 21 books: Shelf: favorites" in the tab Reading sounds like an empty shelf.
/// All is not named.
#[test]
fn the_line_of_the_filters_names_the_chosen_status_tab() {
    let line = "Showing 0 of 21 books:";
    let shelf = vec!["Shelf: favorites".to_owned()];
    assert_eq!(
        showing_spoken_in_tab(line, Some("Reading"), &shelf),
        "Showing 0 of 21 books: Reading tab, Shelf: favorites"
    );
    assert_eq!(
        showing_spoken_in_tab(line, None, &shelf),
        "Showing 0 of 21 books: Shelf: favorites"
    );
}

/// The tabs do not show during a search, but the status tab still narrows it: the words of
/// a search that matches nothing name the tab, and the books that match in All. "No books
/// match “Meditations” in titles, authors and series" alone is wrong for a book of the
/// library.
#[test]
fn a_search_that_matches_nothing_names_the_hidden_status_tab() {
    let line = search_line(0, "Meditations");
    assert_eq!(search_none_spoken(&line, None, 1), line);
    assert_eq!(
        search_none_spoken(&line, Some("Did not finish"), 1),
        "No books match “Meditations” in titles, authors and series, in the tab Did not \
         finish. 1 book matches in All."
    );
    assert_eq!(
        search_none_spoken(&line, Some("Did not finish"), 0),
        "No books match “Meditations” in titles, authors and series, in the tab Did not \
         finish. No books match in All either."
    );
}

#[test]
fn a_tile_names_every_author_of_the_book() {
    // `ComicImportError.dc.html`, `ComicLibraryFilter.dc.html`: "Mira Okafor, Tomas
    // Lindqvist" under the cover; the tile cuts the line with "…" if it is too long.
    let mut comic = row(1, "The Lantern Keeper", "Mira Okafor", None);
    comic.authors.push("Tomas Lindqvist".into());
    assert_eq!(tile_authors(&comic), "Mira Okafor, Tomas Lindqvist");
    assert_eq!(
        tile_authors(&row(2, "Middlemarch", "George Eliot", None)),
        "George Eliot"
    );
    comic.authors.clear();
    assert_eq!(tile_authors(&comic), "");
}
