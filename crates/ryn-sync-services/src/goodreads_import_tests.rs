use std::collections::HashMap;

use ryn_api::{Format, ReadOutcome, ReadRecord};

use super::*;
use ryn_host::zone::Fixed;

const SCHEME: &str = "goodreads";
const NOW: Timestamp = Timestamp(1_765_000_000_000);
const MARCH_7: Timestamp = Timestamp(1_741_305_600_000);

fn row(id: u64, title: &str, author: &str) -> HealthRow {
    HealthRow {
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        series: None,
        pubdate: None,
        languages: vec!["eng".into()],
        identifiers: HashMap::new(),
        cover: None,
        description: false,
        publisher: false,
        genre: false,
        page_count: None,
        formats: vec![Format::Epub],
        size: 0,
        volume: None,
        print: None,
        cover_height: None,
        cover_chosen: false,
        cover_settled: false,
        added_at: Timestamp(0),
    }
}

fn candidate(book: u64, state: &ReadingState) -> Candidate {
    Candidate {
        book: BookId(book),
        title: format!("Book {book}"),
        remote_id: None,
        isbn: None,
        local: sync::service_state(state, &Fixed(0)),
        changed_at: state.changed_at,
        last_synced: None,
        base: None,
        progress_sent: None,
        status_stays: false,
        last_read_has_no_day: false,
    }
}

fn export_row(id: &str, title: &str, author: &str, state: BookState) -> ExportBook {
    let book = RemoteBook {
        remote_id: id.into(),
        work_id: None,
        review_id: None,
        isbn13: None,
        title: title.into(),
        authors: vec![author.into()],
        state,
        exclusive_shelf: None,
        review_cut: false,
        read_count: 0,
        updated_at: None,
    };
    ExportBook {
        book,
        review_start: None,
    }
}

fn read_with(rating: u8, review: &str) -> BookState {
    BookState {
        status: Some(ReadingStatus::Read),
        rating: Some(rating),
        review: Some(review.into()),
        ..BookState::default()
    }
}

fn found_by(plan: &ImportPlan) -> Vec<(BookId, String, ImportFoundBy)> {
    plan.found
        .iter()
        .map(|f| (f.candidate.book, f.row.book.remote_id.clone(), f.found_by))
        .collect()
}

fn reasons(plan: &ImportPlan) -> Vec<(String, ImportLeftReason)> {
    plan.not_imported
        .iter()
        .map(|n| (n.title.clone(), n.reason))
        .collect()
}

#[test]
fn a_title_loses_its_series_and_keeps_other_brackets() {
    assert_eq!(title_without_series("Dune (Dune, #1)"), "Dune");
    assert_eq!(
        title_without_series("The Fellowship of the Ring (The Lord of the Rings, #1)"),
        "The Fellowship of the Ring"
    );
    assert_eq!(
        title_without_series("Emma (Penguin Classics)"),
        "Emma (Penguin Classics)"
    );
    assert_eq!(title_without_series("(Series, #2)"), "(Series, #2)");
    assert_eq!(
        title_without_series("The Killing Joke (Batman (1940-2011), #1)"),
        "The Killing Joke"
    );
}

#[test]
fn each_row_finds_its_book_by_the_id_the_isbn_or_the_title_and_the_author() {
    let mut by_id = row(1, "Middlemarch", "George Eliot");
    by_id.identifiers.insert(SCHEME.into(), "19089".into());
    let mut by_isbn = row(2, "Emma", "Jane Austen");
    by_isbn
        .identifiers
        .insert("isbn".into(), "9780141439587".into());
    let by_title = row(3, "Dune", "Frank Herbert");
    let rows = vec![by_id, by_isbn, by_title];
    let state = ReadingState::default();
    let candidates = (1..=3).map(|b| candidate(b, &state)).collect();
    let mut emma = export_row("6969", "Emma", "Jane Austen", read_with(16, "Fine."));
    emma.book.isbn13 = Some("9780141439587".into());
    let export = vec![
        export_row(
            "234225",
            "Dune (Dune, #1)",
            "Frank Herbert",
            read_with(20, "Spice."),
        ),
        emma,
        export_row(
            "19089",
            "Middlemarch",
            "George Eliot",
            read_with(18, "Long."),
        ),
        export_row("1", "Not Here", "Nobody", read_with(4, "No.")),
    ];
    let plan = plan(&rows, candidates, export, SCHEME);
    assert_eq!(
        found_by(&plan),
        vec![
            (BookId(1), "19089".into(), ImportFoundBy::GoodreadsId),
            (BookId(2), "6969".into(), ImportFoundBy::Isbn),
            (BookId(3), "234225".into(), ImportFoundBy::TitleAndAuthor),
        ]
    );
    assert_eq!(
        reasons(&plan),
        vec![("Not Here".into(), ImportLeftReason::NotInLibrary)]
    );
}

#[test]
fn a_row_that_finds_two_books_or_a_taken_book_is_not_imported() {
    let rows = vec![
        row(1, "Dune", "Frank Herbert"),
        row(2, "Dune", "Frank Herbert"),
        row(3, "Emma", "Jane Austen"),
    ];
    let mut rows = rows;
    rows[2].identifiers.insert(SCHEME.into(), "6969".into());
    let state = ReadingState::default();
    let candidates = (1..=3).map(|b| candidate(b, &state)).collect();
    let export = vec![
        export_row("111", "Emma", "Jane Austen", read_with(8, "Other.")),
        export_row(
            "234225",
            "Dune (Dune, #1)",
            "Frank Herbert",
            read_with(20, "Spice."),
        ),
        export_row("6969", "Emma", "Jane Austen", read_with(16, "Fine.")),
    ];
    let plan = plan(&rows, candidates, export, SCHEME);
    assert_eq!(
        found_by(&plan),
        vec![(BookId(3), "6969".into(), ImportFoundBy::GoodreadsId)]
    );
    assert_eq!(
        reasons(&plan),
        vec![
            ("Emma".into(), ImportLeftReason::AnotherEdition),
            ("Dune (Dune, #1)".into(), ImportLeftReason::SeveralBooks(2)),
        ]
    );
}

#[test]
fn an_additional_author_does_not_stop_a_match() {
    let rows = vec![row(1, "The Odyssey", "Homer")];
    let candidates = vec![candidate(1, &ReadingState::default())];
    let mut odyssey = export_row("1381", "The Odyssey", "Homer", read_with(16, "Sea."));
    odyssey.book.authors.push("Robert Fagles".into());
    let plan = plan(&rows, candidates, vec![odyssey], SCHEME);
    assert_eq!(
        found_by(&plan),
        vec![(BookId(1), "1381".into(), ImportFoundBy::TitleAndAuthor)]
    );
}

fn found_titles(books: &[&str], title: &str) -> Match {
    let author = "Brandon Sanderson";
    let rows: Vec<HealthRow> = (1..)
        .zip(books)
        .map(|(id, title)| row(id, title, author))
        .collect();
    let candidates = rows
        .iter()
        .map(|r| candidate(r.id.0, &ReadingState::default()))
        .collect();
    let export = vec![export_row("1", title, author, read_with(12, "Short."))];
    let plan = plan(&rows, candidates, export, SCHEME);
    match plan.found.first() {
        Some(found) => Ok((found.candidate.book, found.found_by)),
        None => Err(plan.not_imported[0].reason),
    }
}

#[test]
fn a_row_does_not_find_a_book_of_its_series_with_another_subtitle() {
    let title = |book| Ok((BookId(book), ImportFoundBy::TitleAndAuthor));
    let secret_history = "Mistborn: Secret History (Mistborn, #3.5)";
    assert_eq!(
        found_titles(&["Mistborn: The Final Empire"], secret_history),
        Err(ImportLeftReason::NotInLibrary)
    );
    assert_eq!(
        found_titles(
            &["Mistborn: The Final Empire", "Mistborn: Secret History"],
            secret_history
        ),
        title(2)
    );
    assert_eq!(
        found_titles(
            &["Mistborn: Secret history (Mistborn Book 3.5)"],
            secret_history
        ),
        title(1)
    );
    let sapiens = "Sapiens: A Brief History of Humankind";
    for library in [
        format!("{sapiens} (English Edition)"),
        format!("{sapiens} (Sapiens, #1) [Illustrated]"),
    ] {
        assert_eq!(found_titles(&[&library], sapiens), title(1), "{library}");
        assert_eq!(found_titles(&[sapiens], &library), title(1), "{library}");
    }
    let year_one = "Batman: Year One";
    let nested = "Batman: Year One (Batman (1940-2011), #404)";
    assert_eq!(found_titles(&[year_one], nested), title(1));
    assert_eq!(found_titles(&[nested], year_one), title(1));
    assert_eq!(found_titles(&["Dune: Deluxe Edition"], "Dune"), title(1));
    assert_eq!(
        found_titles(&["Dune"], "Dune: Deluxe Edition (Dune, #1)"),
        title(1)
    );
}

#[test]
fn a_title_with_an_article_of_its_language_is_found() {
    for (title, author, language) in [
        ("Le Petit Prince", "Antoine de Saint-Exupéry", "fra"),
        ("L'Étranger", "Albert Camus", "fra"),
        ("Der Prozess", "Franz Kafka", "deu"),
    ] {
        let rows = vec![HealthRow {
            languages: vec![language.into()],
            ..row(1, title, author)
        }];
        let candidates = vec![candidate(1, &ReadingState::default())];
        let export = vec![export_row("1", title, author, read_with(16, "Fine."))];
        let plan = plan(&rows, candidates, export, SCHEME);
        assert_eq!(
            found_by(&plan),
            [(BookId(1), "1".into(), ImportFoundBy::TitleAndAuthor)],
            "{title}"
        );
    }
}

#[test]
fn a_comic_is_found_by_its_isbn_and_by_its_title_and_author() {
    let comic = |id, title: &str| HealthRow {
        formats: vec![Format::Cbz],
        ..row(id, title, "Brian K. Vaughan")
    };
    let mut by_isbn = comic(1, "Saga #1");
    by_isbn
        .identifiers
        .insert("isbn".into(), "9781607066019".into());
    let rows = vec![by_isbn, comic(2, "Pride of Baghdad")];
    let candidates = (1..=2)
        .map(|b| candidate(b, &ReadingState::default()))
        .collect();
    let export_row = |id, title| export_row(id, title, "Brian K. Vaughan", read_with(16, "Fine."));
    let mut saga = export_row("15704307", "Saga, Volume 1 (Saga, #1)");
    saga.book.isbn13 = Some("9781607066019".into());
    let export = vec![saga, export_row("105712", "Pride of Baghdad")];
    let plan = plan(&rows, candidates, export, SCHEME);
    assert_eq!(
        found_by(&plan),
        [
            (BookId(1), "15704307".into(), ImportFoundBy::Isbn),
            (BookId(2), "105712".into(), ImportFoundBy::TitleAndAuthor),
        ]
    );
}

#[test]
fn of_a_text_and_a_comic_with_one_title_the_text_is_found() {
    let text = row(1, "Persepolis", "Marjane Satrapi");
    let comic = HealthRow {
        formats: vec![Format::Cbz],
        ..row(2, "Persepolis", "Marjane Satrapi")
    };
    let candidates = (1..=2)
        .map(|b| candidate(b, &ReadingState::default()))
        .collect();
    let export = vec![export_row(
        "9516",
        "Persepolis",
        "Marjane Satrapi",
        read_with(16, "Fine."),
    )];
    let plan = plan(&[text, comic], candidates, export, SCHEME);
    assert_eq!(
        found_by(&plan),
        [(BookId(1), "9516".into(), ImportFoundBy::TitleAndAuthor)]
    );
}

#[test]
fn a_value_that_the_library_lacks_starts_with_a_tick() {
    let state = ReadingState::default();
    let mut export = read_with(17, "A whole review.");
    export.review_spoilers = true;
    export.shelves = vec!["favorites".into()];
    export.read_at = Some(MARCH_7);
    let row = export_row("1", "Dune", "Frank Herbert", export);
    let change = change_of(&candidate(1, &state), &row).unwrap();
    let after = &change.from_service.as_ref().unwrap().after;
    assert_eq!(after.status, Some(ReadingStatus::Read));
    assert_eq!(after.shelves, vec!["favorites".to_owned()]);
    assert_eq!(after.rating, Some(17));
    assert_eq!(after.read_at, Some(MARCH_7));
    assert!(after.review_spoilers);
    assert!(change.unpicked.is_empty(), "{:?}", change.unpicked);
    assert_eq!(change.links.len(), 2, "{:?}", change.links);
}

#[test]
fn a_value_that_the_library_has_otherwise_starts_without_a_tick() {
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        rating: Some(12),
        review: Some("My own words.".into()),
        ..ReadingState::default()
    };
    let mut export = read_with(17, "Other words.");
    export.review_spoilers = true;
    export.read_at = Some(MARCH_7);
    let row = export_row("1", "Dune", "Frank Herbert", export);
    let change = change_of(&candidate(1, &state), &row).unwrap();
    let mut unticked: Vec<ServiceField> = change.unpicked.iter().map(|(_, f)| f.clone()).collect();
    unticked.sort();
    assert_eq!(
        unticked,
        vec![
            ServiceField::Status,
            ServiceField::Rating,
            ServiceField::Review,
            ServiceField::Spoilers,
            ServiceField::DateRead,
        ]
    );
}

fn change_of_review(library: &str, cell: &str) -> ServiceChange {
    let state = ReadingState {
        status: Some(ReadingStatus::Read),
        review: Some(library.into()),
        ..ReadingState::default()
    };
    let cell = cell.replace('"', "\"\"");
    let csv = format!("Book Id,Title,Exclusive Shelf,My Review\n1,Dune,read,\"{cell}\"\n");
    let rows = read(&csv).unwrap();
    let change = change_of(&candidate(1, &state), &rows[0]).unwrap();
    assert_eq!(
        change.fields(ServiceDirection::FromService),
        vec![ServiceField::Review]
    );
    change
}

#[test]
fn the_whole_review_of_a_cut_review_starts_with_a_tick() {
    let link = "<a href=\"https://www.goodreads.com/book/show/234225.Dune\">Dune</a>";
    for whole in [
        "word ".repeat(120),
        format!("I read {link}. {}", "word ".repeat(120)),
    ] {
        let start = ryn_api::details::description_text(&whole[..300]);
        let change = change_of_review(&start, &whole);
        assert!(change.unpicked.is_empty(), "{start}");
    }
}

#[test]
fn a_short_review_that_is_longer_in_the_export_starts_without_a_tick() {
    for (short, rest) in [
        ("Loved it.", " The end was weak.".to_owned()),
        ("Loved it.", " word".repeat(120)),
        ("I <3 this book.", " word".repeat(120)),
    ] {
        let change = change_of_review(short, &format!("{short}{rest}"));
        assert_eq!(
            change.unpicked,
            vec![(ServiceDirection::FromService, ServiceField::Review)],
            "{short}{rest}"
        );
    }
}

#[test]
fn the_import_takes_a_value_and_never_removes_one() {
    let state = ReadingState {
        status: Some(ReadingStatus::Read),
        rating: Some(16),
        review: Some("Mine.".into()),
        review_spoilers: true,
        shelves: vec!["classics".into()],
        reads: vec![ReadRecord {
            number: 1,
            started: None,
            finished: Some(MARCH_7),
            outcome: ReadOutcome::Finished,
            rating: None,
        }],
        ..ReadingState::default()
    };
    let export = BookState {
        status: Some(ReadingStatus::Read),
        read_at: Some(MARCH_7),
        ..BookState::default()
    };
    let row = export_row("1", "Dune", "Frank Herbert", export);
    assert_eq!(change_of(&candidate(1, &state), &row), None);
}

fn found(state: &ReadingState, export: BookState) -> Found {
    let candidate = candidate(1, state);
    let row = export_row("234225", "Dune", "Frank Herbert", export);
    let change = change_of(&candidate, &row);
    Found {
        candidate,
        row,
        found_by: ImportFoundBy::TitleAndAuthor,
        change,
    }
}

fn read_sets(events: &[Event]) -> Vec<(Option<Timestamp>, Option<Timestamp>, ReadOutcome)> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::ReadSet {
                started,
                finished,
                outcome,
                ..
            } => Some((*started, *finished, *outcome)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_read_book_without_a_date_read_gets_a_finish_without_a_day() {
    let state = ReadingState::default();
    let found = found(&state, read_with(16, "Fine."));
    let fields = found
        .change
        .as_ref()
        .unwrap()
        .fields(ServiceDirection::FromService);
    let events = import_events(&found, &fields, &state, SCHEME, SCHEME, NOW, &Fixed(0)).unwrap();
    assert_eq!(
        read_sets(&events),
        vec![(None, None, ReadOutcome::Finished)]
    );
    assert!(events.iter().any(|e| matches!(
        e,
        Event::IdentifierSet { scheme, value: Some(v), .. } if scheme == SCHEME && v == "234225"
    )));
    assert!(events.iter().any(|e| matches!(e, Event::ReviewSet { .. })));
}

#[test]
fn a_read_without_a_day_leaves_the_day_of_the_progress() {
    let progress = |state: &ReadingState| -> Vec<(f32, Timestamp)> {
        let found = found(state, read_with(16, "Fine."));
        import_events(
            &found,
            &[ServiceField::Status],
            state,
            SCHEME,
            SCHEME,
            NOW,
            &Fixed(0),
        )
        .unwrap()
        .iter()
        .filter_map(|e| match e {
            Event::ProgressRecorded { percent, at, .. } => Some((*percent, *at)),
            _ => None,
        })
        .collect()
    };
    assert_eq!(progress(&ReadingState::default()), []);
    let begun = ReadingState {
        percent_read: Some(42.0),
        progress_at: Some(MARCH_7),
        ..ReadingState::default()
    };
    assert_eq!(progress(&begun), [(100.0, MARCH_7)]);
}

#[test]
fn a_date_read_finishes_the_read_on_its_day() {
    let state = ReadingState::default();
    let mut export = read_with(16, "Fine.");
    export.read_at = Some(MARCH_7);
    let found = found(&state, export);
    let fields = found
        .change
        .as_ref()
        .unwrap()
        .fields(ServiceDirection::FromService);
    let events = import_events(&found, &fields, &state, SCHEME, SCHEME, NOW, &Fixed(0)).unwrap();
    assert_eq!(
        read_sets(&events),
        vec![(None, Some(MARCH_7), ReadOutcome::Finished)]
    );
}

#[test]
fn a_book_with_a_base_keeps_the_imported_values_as_the_values_of_goodreads() {
    let state = ReadingState {
        status: Some(ReadingStatus::Read),
        review: Some("Start".into()),
        ..ReadingState::default()
    };
    let mut found = found(&state, read_with(16, "Start and the rest."));
    found.candidate.remote_id = Some("234225".into());
    let base = ServiceBookState {
        status: Some(ReadingStatus::Read),
        review: Some("Start".into()),
        ..ServiceBookState::default()
    };
    found.candidate.base = Some(ryn_store::ServiceBase::new("4242", base));
    let events = import_events(
        &found,
        &[ServiceField::Review],
        &state,
        SCHEME,
        SCHEME,
        NOW,
        &Fixed(0),
    )
    .unwrap();
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::IdentifierSet { .. }))
    );
    let Some(Event::ServiceBaseSet {
        account,
        review,
        rating,
        ..
    }) = events
        .iter()
        .find(|e| matches!(e, Event::ServiceBaseSet { .. }))
    else {
        panic!("no base: {events:?}");
    };
    assert_eq!(account.as_deref(), Some("4242"));
    assert_eq!(review.as_deref(), Some("Start and the rest."));
    assert_eq!(*rating, None);
}

#[test]
fn a_ticked_change_that_differs_now_is_left_out() {
    let state = ReadingState::default();
    let plan = ImportPlan {
        found: vec![found(&state, read_with(16, "Fine."))],
        not_imported: Vec::new(),
    };
    let mut ticked = plan.found[0].change.clone().unwrap();
    ticked.from_service.as_mut().unwrap().after.rating = Some(4);
    let mut applied = Vec::new();
    let report = import(&plan, &[ticked], |found, fields| {
        applied.push((found.candidate.book, fields.to_vec()));
        Ok(true)
    })
    .unwrap();
    assert_eq!(
        applied,
        vec![(BookId(1), vec![ServiceField::Status, ServiceField::Review])]
    );
    assert_eq!(report.pulled, vec![BookId(1)]);
    assert_eq!(report.left_out.len(), 1);
    assert_eq!(report.left_out[0].reason, ServiceLeftReason::Changed);
    assert_eq!(
        report.left_out[0]
            .change
            .fields(ServiceDirection::FromService),
        vec![ServiceField::Rating]
    );
}

#[test]
fn a_change_without_a_tick_counts_as_unticked() {
    let state = ReadingState::default();
    let plan = ImportPlan {
        found: vec![found(&state, read_with(16, "Fine."))],
        not_imported: Vec::new(),
    };
    let ticked = plan.found[0]
        .change
        .as_ref()
        .unwrap()
        .only(&[], &[ServiceField::Rating])
        .unwrap();
    let report = import(&plan, &[ticked], |_, _| Ok(true)).unwrap();
    assert_eq!(report.unticked, 1);
    assert_eq!(report.done.len(), 1);
    let all = plan.found[0].change.clone().unwrap();
    let report = import(&plan, &[all], |_, _| Ok(true)).unwrap();
    assert_eq!(report.unticked, 0);
}

#[test]
fn the_preview_counts_the_books_that_have_each_value() {
    let state = ReadingState {
        status: Some(ReadingStatus::Read),
        rating: Some(16),
        review: Some("Fine.".into()),
        ..ReadingState::default()
    };
    let plan = ImportPlan {
        found: vec![found(&state, read_with(16, "Fine."))],
        not_imported: Vec::new(),
    };
    let preview = plan.preview();
    assert!(preview.changes.is_empty());
    assert_eq!(preview.same, 1);
}

#[test]
fn another_date_read_is_offered_without_a_tick() {
    let march_8 = Timestamp(MARCH_7.0 + 86_400_000);
    let state = ReadingState {
        status: Some(ReadingStatus::Read),
        rating: Some(16),
        review: Some("Fine.".into()),
        reads: vec![ReadRecord {
            number: 1,
            started: None,
            finished: Some(MARCH_7),
            outcome: ReadOutcome::Finished,
            rating: Some(16),
        }],
        ..ReadingState::default()
    };
    let export = BookState {
        read_at: Some(march_8),
        ..read_with(16, "Fine.")
    };
    let plan = ImportPlan {
        found: vec![found(&state, export)],
        not_imported: Vec::new(),
    };
    let preview = plan.preview();
    assert_eq!(preview.same, 0);
    assert_eq!(preview.changes.len(), 1);
    let date = (ServiceDirection::FromService, ServiceField::DateRead);
    assert_eq!(preview.changes[0].unpicked, [date]);
    let fields = preview.changes[0].fields(ServiceDirection::FromService);
    assert_eq!(fields, [ServiceField::DateRead]);
    let found = &plan.found[0];
    let events = import_events(found, &fields, &state, SCHEME, SCHEME, NOW, &Fixed(0)).unwrap();
    assert_eq!(
        read_sets(&events),
        [(None, Some(march_8), ReadOutcome::Finished)]
    );
}

#[test]
fn a_reread_that_the_export_finishes_without_a_date_does_not_take_the_day_of_the_last_read() {
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        reads: vec![
            ReadRecord {
                number: 1,
                started: None,
                finished: Some(MARCH_7),
                outcome: ReadOutcome::Finished,
                rating: None,
            },
            ReadRecord {
                number: 2,
                started: Some(Timestamp(MARCH_7.0 + 30 * 86_400_000)),
                finished: None,
                outcome: ReadOutcome::InProgress,
                rating: None,
            },
        ],
        ..ReadingState::default()
    };
    let found = found(
        &state,
        BookState {
            status: Some(ReadingStatus::Read),
            ..BookState::default()
        },
    );
    let events = import_events(
        &found,
        &[ServiceField::Status],
        &state,
        SCHEME,
        SCHEME,
        NOW,
        &Fixed(0),
    )
    .unwrap();
    assert_eq!(
        read_sets(&events),
        vec![(
            Some(Timestamp(MARCH_7.0 + 30 * 86_400_000)),
            None,
            ReadOutcome::Finished
        )]
    );
}

#[test]
fn a_date_read_before_the_open_read_comes_in_as_a_read_of_its_own() {
    let opened = Some(Timestamp(MARCH_7.0 + 30 * 86_400_000));
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        reads: vec![ReadRecord {
            number: 1,
            started: opened,
            finished: None,
            outcome: ReadOutcome::InProgress,
            rating: None,
        }],
        ..ReadingState::default()
    };
    let found = found(
        &state,
        BookState {
            status: Some(ReadingStatus::Read),
            read_at: Some(MARCH_7),
            ..BookState::default()
        },
    );
    let events = import_events(
        &found,
        &[ServiceField::Status, ServiceField::DateRead],
        &state,
        SCHEME,
        SCHEME,
        NOW,
        &Fixed(0),
    )
    .unwrap();
    assert_eq!(
        read_sets(&events),
        vec![
            (opened, None, ReadOutcome::Finished),
            (None, Some(MARCH_7), ReadOutcome::Finished)
        ]
    );
}

#[test]
fn an_import_without_the_date_read_leaves_the_day_of_a_finished_read() {
    let state = ReadingState {
        status: Some(ReadingStatus::Read),
        reads: vec![ReadRecord {
            number: 1,
            started: None,
            finished: Some(MARCH_7),
            outcome: ReadOutcome::Finished,
            rating: None,
        }],
        ..ReadingState::default()
    };
    let found = found(&state, read_with(16, "Fine."));
    let fields = [ServiceField::Rating];
    let events = import_events(&found, &fields, &state, SCHEME, SCHEME, NOW, &Fixed(0)).unwrap();
    assert_eq!(
        read_sets(&events),
        vec![(None, Some(MARCH_7), ReadOutcome::Finished)]
    );
}

#[test]
fn a_shelf_of_the_export_in_another_unicode_form_is_the_shelf_of_the_library() {
    let on = |shelf: &str| vec![shelf.to_owned()];
    let state = ReadingState {
        shelves: on("caf\u{e9}"),
        ..ReadingState::default()
    };
    let exported = BookState {
        shelves: on("cafe\u{301}"),
        ..BookState::default()
    };
    let row = export_row("1", "Book 1", "A", exported);
    assert_eq!(change_of(&candidate(1, &state), &row), None);
}
