use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use ryn_api::{BookDetail, BookId, Timestamp};
use ryn_fixtures::calibre::{self, CalibreBook, CustomColumn, CustomValue};
use ryn_store::{BlobStore, Event, Store, SystemClock};

static NEXT: AtomicU32 = AtomicU32::new(0);

fn scratch(test: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "ryn-importer-mut-m19-{test}-{}-{}-{nanos}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Imports a library that has only `columns` as custom columns. The books are the
/// standard books without their custom values; `change` gives them new values.
fn import_custom(
    test: &str,
    columns: Vec<CustomColumn>,
    change: impl FnOnce(&mut Vec<CalibreBook>),
) -> (PathBuf, Store) {
    let mut books = calibre::standard_books();
    for book in &mut books {
        book.custom.clear();
    }
    change(&mut books);
    import_books(test, &columns, &books)
}

fn import_books(test: &str, columns: &[CustomColumn], books: &[CalibreBook]) -> (PathBuf, Store) {
    let dir = scratch(test);
    let source = dir.join("Calibre Library");
    calibre::write_library(&source, columns, books);
    let mut store = Store::open(
        &dir.join("data"),
        &dir.join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    ryn_importer::import_library(&source, &mut store).unwrap();
    (dir, store)
}

fn detail(store: &Store, id: u64) -> BookDetail {
    store
        .cache()
        .book(BookId(id), store.blobs())
        .unwrap()
        .unwrap_or_else(|| panic!("book {id} was not imported"))
}

fn set(books: &mut [CalibreBook], id: i64, label: &str, value: CustomValue) {
    let book = books.iter_mut().find(|b| b.id == id).unwrap();
    book.custom.push((label.to_owned(), value));
}

#[test]
fn mut_a_date_shorter_than_ten_characters_is_unknown() {
    // A calibre date shorter than `YYYY-MM-DD` is not a date. The check of the
    // separator after the date must not read past the end of the text.
    assert_eq!(ryn_importer::parse_calibre_datetime("2024-05"), None);
    assert_eq!(ryn_importer::parse_calibre_datetime("2024"), None);
    assert_eq!(ryn_importer::parse_calibre_datetime("x"), None);
}

#[test]
fn mut_a_date_with_a_multibyte_separator_is_unknown() {
    // The character after the date is not a space and takes two bytes. The text is not a
    // calibre date, and the parse must not cut the text inside the character.
    assert_eq!(
        ryn_importer::parse_calibre_datetime("2024-05-01\u{e9}12:00:00+00:00"),
        None
    );
}

#[test]
fn mut_a_bool_column_keeps_true_and_false() {
    let (_dir, store) = import_custom(
        "bool",
        vec![CustomColumn::new("paper", "Paper copy", "bool", false)],
        |books| {
            set(books, 1, "paper", CustomValue::Bool(true));
            set(books, 2, "paper", CustomValue::Bool(false));
        },
    );
    assert_eq!(
        detail(&store, 1).extra.get("#paper").map(String::as_str),
        Some("true")
    );
    assert_eq!(
        detail(&store, 2).extra.get("#paper").map(String::as_str),
        Some("false")
    );
}

#[test]
fn mut_a_single_valued_text_column_holds_one_value() {
    // A single-valued text column holds one value, so a page count in it is a number.
    let (_dir, store) = import_custom(
        "single_text",
        vec![CustomColumn::new("page_count", "Pages", "text", false)],
        |books| set(books, 1, "page_count", CustomValue::Text("412".into())),
    );
    assert_eq!(detail(&store, 1).page_count, Some(412));
}

#[test]
fn mut_a_list_text_column_with_one_value_stays_a_list() {
    // A value of a multi-valued text column is a list, also with one entry. A list is not
    // read as a number.
    let (_dir, store) = import_custom(
        "list_text",
        vec![CustomColumn::new("page_count", "Pages", "text", true)],
        |books| {
            set(
                books,
                1,
                "page_count",
                CustomValue::Texts(vec!["412".into()]),
            )
        },
    );
    assert_eq!(detail(&store, 1).page_count, None);
}

#[test]
fn mut_a_single_valued_text_column_with_two_links_keeps_both() {
    let (_dir, store) = import_custom(
        "two_links",
        vec![CustomColumn::new("genre", "Genre", "text", false)],
        |books| {
            set(
                books,
                1,
                "genre",
                CustomValue::Texts(vec!["Fantasy".into(), "Horror".into()]),
            )
        },
    );
    assert_eq!(
        detail(&store, 1).extra.get("#genre").map(String::as_str),
        Some("Fantasy, Horror")
    );
}

#[test]
fn mut_a_non_text_column_with_two_values_keeps_both() {
    let (_dir, store) = import_custom(
        "enum_two",
        vec![CustomColumn::new("mood", "Mood", "enumeration", false)],
        |books| {
            set(
                books,
                1,
                "mood",
                CustomValue::Texts(vec!["calm".into(), "dark".into()]),
            )
        },
    );
    assert_eq!(
        detail(&store, 1).extra.get("#mood").map(String::as_str),
        Some("calm, dark")
    );
}

#[test]
fn mut_a_non_text_column_with_one_value_is_that_value() {
    // One value of a column that is not text is the value itself, not a list, also if
    // the column is marked as multiple: a word count in it is a number.
    let (_dir, store) = import_custom(
        "enum_one",
        vec![CustomColumn::new(
            "word_count",
            "Words",
            "enumeration",
            true,
        )],
        |books| set(books, 1, "word_count", CustomValue::Text("5000".into())),
    );
    assert_eq!(detail(&store, 1).word_count, Some(5000));
}

#[test]
fn mut_a_kobo_last_read_without_a_percentage_is_an_extra_field() {
    let mut books = calibre::standard_books();
    // Emma has no Kobo percentage.
    set(
        &mut books,
        3,
        "kobo_last_read",
        CustomValue::Datetime("2024-02-03 04:05:06+00:00".into()),
    );
    let (_dir, store) = import_books("last_read", &calibre::standard_columns(), &books);
    let emma = detail(&store, 3);
    assert_eq!(emma.row.percent_read, None);
    assert_eq!(
        emma.extra.get("#kobo_last_read").map(String::as_str),
        Some("2024-02-03 04:05:06+00:00")
    );
    // With a percentage, the date is the time of the progress record, not an extra field.
    let dune = detail(&store, 1);
    assert_eq!(dune.row.percent_read, Some(100.0));
    assert_eq!(dune.extra.get("#kobo_last_read"), None);
}

/// The extra field `key` of a book.
fn extra<'a>(detail: &'a BookDetail, key: &str) -> Option<&'a str> {
    detail.extra.get(key).map(String::as_str)
}

#[test]
fn a_value_that_its_native_field_cannot_take_is_an_extra_field() {
    let labels = [
        "kobo_percent_read",
        "kobo_time_spent_reading",
        "kobo_rest_of_book_estimate",
        "page_count",
        "word_count",
    ];
    let columns = labels.map(|label| CustomColumn::new(label, label, "text", false));
    let texts = ["45%", "3 hours", "20 min", "1,024", "90 000 words"];
    // Each number is out of the range of its field.
    let numbers = [("page_count", "4294967297"), ("word_count", "-1")];
    let (_dir, store) = import_custom("no_native_form", columns.to_vec(), |books| {
        for (label, text) in labels.into_iter().zip(texts) {
            set(books, 1, label, CustomValue::Text(text.into()));
        }
        for (label, number) in numbers {
            set(books, 2, label, CustomValue::Text(number.into()));
        }
    });
    let dune = detail(&store, 1);
    assert_eq!(dune.row.percent_read, None);
    assert_eq!((dune.page_count, dune.word_count), (None, None));
    let kept = labels.map(|label| extra(&dune, &format!("#{label}")));
    assert_eq!(kept, texts.map(Some));
    let second = detail(&store, 2);
    assert_eq!((second.page_count, second.word_count), (None, None));
    for (label, number) in numbers {
        assert_eq!(extra(&second, &format!("#{label}")), Some(number));
    }
}

#[test]
fn a_list_in_a_column_with_a_native_field_is_an_extra_field() {
    let (_dir, store) = import_custom(
        "list_no_native_form",
        vec![CustomColumn::new("page_count", "Pages", "text", true)],
        |books| {
            let pages = CustomValue::Texts(vec!["412".into(), "530".into()]);
            set(books, 1, "page_count", pages);
        },
    );
    let dune = detail(&store, 1);
    assert_eq!(dune.page_count, None);
    assert_eq!(extra(&dune, "#page_count"), Some("412, 530"));
}

#[test]
fn a_kobo_last_read_that_dates_no_progress_is_an_extra_field() {
    let columns = ["kobo_percent_read", "kobo_last_read"]
        .map(|label| CustomColumn::new(label, label, "text", false));
    let date = "2024-02-03 04:05:06+00:00";
    let (_dir, store) = import_custom("last_read_text", columns.to_vec(), |books| {
        for (id, percent, last_read) in
            [(1, "45%", date), (2, "45", "last summer"), (3, "45", date)]
        {
            set(
                books,
                id,
                "kobo_percent_read",
                CustomValue::Text(percent.into()),
            );
            set(
                books,
                id,
                "kobo_last_read",
                CustomValue::Text(last_read.into()),
            );
        }
    });
    // The percentage is no number, so there is no progress record with the date.
    assert_eq!(extra(&detail(&store, 1), "#kobo_last_read"), Some(date));
    // The progress record cannot take a text that is no date.
    let second = detail(&store, 2);
    assert_eq!(second.row.percent_read, Some(45.0));
    assert_eq!(extra(&second, "#kobo_last_read"), Some("last summer"));
    // The date is the time of the progress record.
    assert_eq!(extra(&detail(&store, 3), "#kobo_last_read"), None);
}

/// The documented order of the records of one book: the book, metadata, files, reading
/// data, then extra fields.
fn category(event: &Event) -> u8 {
    match event {
        Event::BookAdded { .. } => 0,
        Event::FormatAdded { .. } | Event::CoverSet { .. } => 2,
        Event::StatusSet { .. }
        | Event::ShelfAdded { .. }
        | Event::ReadSet { .. }
        | Event::ProgressRecorded { .. }
        | Event::TimeSpentRecorded { .. }
        | Event::RestEstimateRecorded { .. }
        | Event::RatingSet { .. }
        | Event::ReviewSet { .. } => 3,
        Event::ExtraSet { .. } => 4,
        _ => 1,
    }
}

fn open_standard(test: &str) -> (PathBuf, ryn_importer::CalibreLibrary) {
    let dir = scratch(test);
    let source = dir.join("Calibre Library");
    calibre::write_standard_library(&source);
    let library = ryn_importer::CalibreLibrary::open(&source).unwrap();
    (dir, library)
}

fn events_of(dir: &Path, library: &ryn_importer::CalibreLibrary, id: u64) -> Vec<Event> {
    let index = library
        .books()
        .iter()
        .position(|b| b.id == BookId(id))
        .unwrap();
    let blobs = BlobStore::new(dir.join("blobs"));
    let mut warnings = Vec::new();
    library
        .book_events(index, &blobs, Timestamp(0), &mut warnings)
        .unwrap()
}

#[test]
fn mut_the_records_of_a_book_go_metadata_files_reading_extras() {
    let (dir, library) = open_standard("order");
    // Dune has metadata, a page and a word count, a file, a cover, reading data, and
    // extra fields.
    let events = events_of(&dir, &library, 1);
    let categories: Vec<u8> = events.iter().map(category).collect();
    assert_eq!(categories[0], 0, "{events:?}");
    for wanted in 1..=4 {
        assert!(
            categories.contains(&wanted),
            "no record of category {wanted}: {events:?}"
        );
    }
    assert!(
        categories.windows(2).all(|w| w[0] <= w[1]),
        "the records are out of order: {categories:?}"
    );
    // The page and word counts are metadata: they come before the files.
    let first_file = events
        .iter()
        .position(|e| matches!(e, Event::FormatAdded { .. }))
        .unwrap();
    let pages = events
        .iter()
        .position(|e| matches!(e, Event::PageCountSet { .. }))
        .unwrap();
    let words = events
        .iter()
        .position(|e| matches!(e, Event::WordCountSet { .. }))
        .unwrap();
    assert!(pages < first_file && words < first_file, "{events:?}");
    // The calibre uuid is an extra field: it comes after the reading data.
    let uuid = events
        .iter()
        .position(|e| matches!(e, Event::ExtraSet { key, .. } if key == ryn_importer::CALIBRE_UUID))
        .unwrap();
    let rating = events
        .iter()
        .position(|e| matches!(e, Event::RatingSet { .. }))
        .unwrap();
    assert!(first_file < rating && rating < uuid, "{events:?}");
}

#[test]
fn mut_the_order_of_records_is_the_same_for_every_book() {
    let (dir, library) = open_standard("order_all");
    for book in library.books() {
        let events = events_of(&dir, &library, book.id.0);
        let categories: Vec<u8> = events.iter().map(category).collect();
        assert_eq!(categories[0], 0, "book {}: {events:?}", book.id.0);
        assert!(
            categories.windows(2).all(|w| w[0] <= w[1]),
            "book {}: the records are out of order: {categories:?}",
            book.id.0
        );
    }
}
