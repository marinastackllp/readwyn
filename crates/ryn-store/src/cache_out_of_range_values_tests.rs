//! A value outside the range of its type, from a damaged cache or a hostile record, must
//! not become another value when the cache stores it or reads it.

use tempfile::TempDir;

use super::*;

/// The SHA-256 hash of `hello`.
const HASH: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

fn open() -> (TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let (cache, _) = Cache::open(&dir.path().join("cache.db")).unwrap();
    (dir, cache)
}

/// Adds a row to `books` with SQL: a damaged cache can hold what no record gives.
fn add_book(cache: &Cache, id: i64) {
    cache
        .connection()
        .execute(
            "INSERT INTO books (id, title, sort_title, search, added_at)
             VALUES (?1, 't', 't', '', 1)",
            [id],
        )
        .unwrap();
}

fn apply(cache: &mut Cache, events: Vec<Event>) {
    let records: Vec<LogRecord> = events
        .into_iter()
        .zip(1u64..)
        .map(|(event, seq)| LogRecord {
            seq,
            ts: Timestamp(1),
            by: "owner".to_owned(),
            event,
        })
        .collect();
    cache.apply(&records, &[]).unwrap();
}

fn book_added(book: u64) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: "t".to_owned(),
        authors: Vec::new(),
        added_at: Timestamp(1),
    }
}

#[test]
fn the_clamps_keep_a_value_inside_the_target() {
    assert_eq!(clamp_i64(u64::MAX), i64::MAX);
    assert_eq!(clamp_i64(7), 7);
    assert_eq!(clamp_u64(-1), 0);
    assert_eq!(clamp_u64(i64::MAX), i64::MAX as u64);
    assert_eq!(clamp_u32(-1), 0);
    assert_eq!(clamp_u32(1 << 40), u32::MAX);
    assert_eq!(clamp_u32(7), 7);
    assert_eq!(clamp_f32(1e39), f32::MAX);
    assert_eq!(clamp_f32(-1e39), f32::MIN);
    assert_eq!(clamp_f32(f64::INFINITY), f32::MAX);
    assert_eq!(clamp_f32(f64::NAN), 0.0);
    assert_eq!(clamp_f32(0.25), 0.25);
}

#[test]
fn a_book_id_above_i64_finds_no_book() {
    let (_dir, cache) = open();
    add_book(&cache, -1);
    assert!(!cache.book_exists(BookId(u64::MAX)).unwrap());
}

#[test]
fn a_negative_book_id_in_the_cache_is_an_error() {
    let (_dir, cache) = open();
    add_book(&cache, -1);
    assert!(matches!(cache.all_book_ids(), Err(StoreError::Cache(_))));
}

#[test]
fn a_negative_book_id_of_a_word_is_an_error_and_no_book_stays_none() {
    let (_dir, cache) = open();
    for (term, book) in [("none", None), ("damaged", Some(-1i64))] {
        cache
            .connection()
            .execute(
                "INSERT INTO words (key, term, library, book, saved_at)
                 VALUES (?1, ?2, NULL, ?3, 1)",
                params![ryn_api::word_key(term), term, book],
            )
            .unwrap();
    }
    assert_eq!(cache.word("none").unwrap().unwrap().book, None);
    assert!(matches!(cache.word("damaged"), Err(StoreError::Cache(_))));
}

#[test]
fn negative_ids_do_not_use_up_the_book_ids() {
    let (_dir, cache) = open();
    add_book(&cache, -5);
    cache
        .connection()
        .execute("INSERT INTO removed_ids (id) VALUES (-3)", [])
        .unwrap();
    assert_eq!(cache.max_book_id().unwrap(), 0);
}

#[test]
fn a_hostile_size_stays_in_the_range_of_the_cache() {
    let (_dir, mut cache) = open();
    let blob: BlobRef = format!("{HASH}.epub").parse().unwrap();
    let format_added = |format| Event::FormatAdded {
        book: BookId(1),
        format,
        blob: blob.clone(),
        size: u64::MAX,
        original_name: None,
    };
    apply(
        &mut cache,
        vec![
            book_added(1),
            format_added(Format::Epub),
            format_added(Format::Mobi),
            format_added(Format::Pdf),
        ],
    );
    let formats = cache.formats_of(BookId(1)).unwrap();
    assert_eq!(formats.len(), 3);
    assert!(formats.iter().all(|f| f.size == i64::MAX as u64));
    // The sum of the sizes of a book does not overflow.
    assert_eq!(cache.health_rows().unwrap()[0].size, u64::MAX);
}

#[test]
fn a_hostile_word_count_stays_in_the_range_of_the_cache() {
    let (_dir, mut cache) = open();
    apply(
        &mut cache,
        vec![
            book_added(1),
            Event::WordCountSet {
                book: BookId(1),
                words: Some(u64::MAX),
            },
        ],
    );
    let stored: i64 = cache
        .connection()
        .query_row("SELECT word_count FROM books", [], |r| r.get(0))
        .unwrap();
    assert_eq!(stored, i64::MAX);
}

#[test]
fn a_damaged_figure_is_clamped() {
    let (_dir, cache) = open();
    add_book(&cache, 1);
    cache
        .connection()
        .execute_batch(&format!(
            "UPDATE books SET page_count = 1099511627776, time_spent = -1 WHERE id = 1;
             INSERT INTO formats (book, format, blob, size) VALUES (1, 'epub', '{HASH}.epub', -1);"
        ))
        .unwrap();
    assert_eq!(cache.health_rows().unwrap()[0].page_count, Some(u32::MAX));
    let state = cache.reading_state(BookId(1)).unwrap().unwrap();
    assert_eq!(state.time_spent, Some(0));
    assert_eq!(cache.formats_of(BookId(1)).unwrap()[0].size, 0);
}

#[test]
fn a_damaged_real_above_the_range_of_f32_stays_finite() {
    let (dir, cache) = open();
    add_book(&cache, 1);
    cache
        .connection()
        .execute_batch(
            "UPDATE books SET percent_read = 1e39 WHERE id = 1;
             INSERT INTO annotations (book, id, kind, text, chapter_progress, position, source,
                                      book_position)
             VALUES (1, 'a', 'highlight', 't', 1e39, 'p', 'device', 1e39);",
        )
        .unwrap();

    let annotations = cache.annotations(BookId(1)).unwrap();
    assert_eq!(annotations[0].chapter_progress, f32::MAX);
    let location = annotations[0].location.as_ref().unwrap();
    assert_eq!(location.position, f32::MAX);

    let state = cache.reading_state(BookId(1)).unwrap().unwrap();
    assert_eq!(state.percent_read, Some(f32::MAX));
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let row = cache.book_row(BookId(1), &blobs).unwrap().unwrap();
    assert_eq!(row.percent_read, Some(f32::MAX));
    assert_eq!(
        cache.library_3d_rows().unwrap()[0].percent_read,
        Some(f32::MAX)
    );
}

#[test]
fn a_damaged_value_of_an_exact_column_is_an_error() {
    let (_dir, cache) = open();
    add_book(&cache, 1);
    cache
        .connection()
        .execute_batch(
            "UPDATE books SET rating = 300, voice_rules = 1099511627776 WHERE id = 1;
             INSERT INTO reading_positions (book, chapter, offset, at) VALUES (1, 'c', -1, 0);",
        )
        .unwrap();
    assert!(matches!(
        cache.reading_state(BookId(1)),
        Err(StoreError::Cache(_))
    ));
    assert!(matches!(
        cache.voice_rules(BookId(1)),
        Err(StoreError::Cache(_))
    ));
    assert!(matches!(
        cache.reading_position(BookId(1)),
        Err(StoreError::Cache(_))
    ));
}
