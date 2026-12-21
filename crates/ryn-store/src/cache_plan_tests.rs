use std::sync::Arc;

use super::*;
use crate::{Store, SystemClock};

fn highlight(book: u64, id: &str, note: Option<&str>) -> Event {
    Event::AnnotationSet {
        book: BookId(book),
        id: id.into(),
        kind: if note.is_some() {
            AnnotationKind::Note
        } else {
            AnnotationKind::Highlight
        },
        text: format!("Text of {id}"),
        note: note.map(str::to_owned),
        chapter_title: None,
        chapter_index: Some(1),
        chapter_progress: 0.5,
        position: "span#kobo.1.1:0-span#kobo.1.2:5".into(),
        created: Some(Timestamp(10)),
        modified: Some(Timestamp(10)),
        source: "kobo".into(),
        color: HighlightColor::default(),
        context: None,
        anchor: None,
        location: None,
    }
}

fn plan(cache: &Cache, sql: &str) -> Vec<String> {
    let mut stmt = cache
        .conn
        .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .unwrap();
    stmt.query_map([], |r| r.get::<_, String>(3))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// "Which book has this file?" seeks the file: a double click on a file reads no list
/// of the books of a library.
#[test]
fn the_book_of_a_file_comes_from_the_indexes_of_the_blobs() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    let plan = plan(
        store.cache(),
        "SELECT f.book FROM formats f JOIN books b ON b.id = f.book
             WHERE f.blob = 'x' AND b.removed = 0
             UNION ALL
             SELECT c.book FROM conversions c JOIN books b ON b.id = c.book
             WHERE c.blob = 'x' AND b.removed = 0
             LIMIT 1",
    )
    .join("\n");
    assert!(plan.contains("formats_blob"), "{plan}");
    assert!(plan.contains("conversions_blob"), "{plan}");
    assert!(!plan.contains("SCAN"), "{plan}");
}

/// The count of notes reads only the partial index `annotations_noted`: a list of
/// books and the counts of the Notebook never seek the rows of the annotations.
#[test]
fn the_counts_of_notes_read_the_covering_index_of_noted_annotations() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    store
        .append(vec![
            Event::BookAdded {
                book: BookId(1),
                title: "Dune".into(),
                authors: vec!["Frank Herbert".into()],
                added_at: Timestamp(5),
            },
            highlight(1, "a", Some("Litany")),
            highlight(1, "b", None),
            highlight(1, "c", Some("   ")),
        ])
        .unwrap();
    let cache = store.cache();

    // The counts of a long list and of a short one (`fill_lists`).
    let (long, short) = (note_counts_sql("1"), note_counts_sql("book IN (1)"));
    for sql in [long.as_str(), short.as_str(), HIGHLIGHT_COUNTS] {
        let details = plan(cache, sql);
        assert!(
            details
                .iter()
                .any(|d| d.contains("USING COVERING INDEX annotations_noted")),
            "{sql}: {details:?}"
        );
        // No step seeks the rows of the annotations table.
        assert!(
            !details.iter().any(|d| d.contains(" n USING INDEX")),
            "{sql}: {details:?}"
        );
    }

    let rows = cache
        .list_books(&BookQuery::default(), store.blobs())
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].highlights, rows[0].notes), (3, 1));
    assert_eq!(cache.highlight_counts().unwrap(), (3, 1, 1));
}

/// The list of all books in the orders that the library opens with (Date added and
/// Recent, the latest first) and in the order of the titles walks an index: SQLite sorts
/// no rows. In the two first orders, the query of the IDs of the kept rows reads the
/// index only (`crates/ryn-store/src/cache.rs`, module doc, "The first read of a library").
#[test]
fn the_list_in_its_first_orders_walks_an_index() {
    let dir = tempfile::tempdir().unwrap();
    let (cache, _) = Cache::open(&dir.path().join("index.db")).unwrap();
    let scope = BookScope::default();
    for (sort, descending) in [
        (SortKey::DateAdded, true),
        (SortKey::Recent, true),
        (SortKey::Title, false),
    ] {
        let query = BookQuery {
            sort,
            descending,
            ..BookQuery::default()
        };
        let (rows, _) = list_sql(BOOK_COLUMNS, &query, None, &scope);
        let rows = plan(&cache, &rows);
        assert!(
            !rows.iter().any(|step| step.contains("TEMP B-TREE")),
            "{sort:?}: {rows:?}"
        );
        let (ids, _) = list_sql("b.id", &query, None, &scope);
        let ids = plan(&cache, &ids);
        assert!(
            !ids.iter().any(|step| step.contains("TEMP B-TREE")),
            "{sort:?}: {ids:?}"
        );
        if sort != SortKey::Title {
            assert!(
                ids.iter().any(|step| step.contains("COVERING INDEX")),
                "{sort:?}: {ids:?}"
            );
        }
    }
}

/// A column that is never NULL sorts the same without its order of the NULLs: the list
/// keeps its order (`list_sql`).
#[test]
fn the_list_without_the_order_of_the_nulls_keeps_its_order() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    let added = |book: u64, title: &str, at: i64| Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec!["Someone".into()],
        added_at: Timestamp(at),
    };
    store
        .append(vec![
            added(1, "Cosmos", 30),
            added(2, "Beloved", 30),
            added(3, "Atlas", 10),
            added(4, "Beloved", 20),
            added(5, "Dune", 40),
            Event::ProgressRecorded {
                book: BookId(3),
                percent: 10.0,
                source: None,
                at: Timestamp(50),
            },
            Event::BookRemoved { book: BookId(5) },
        ])
        .unwrap();
    let ids = |sort, descending| {
        let query = BookQuery {
            sort,
            descending,
            ..BookQuery::default()
        };
        store
            .cache()
            .list_book_ids_scoped(&query, &BookScope::default())
            .unwrap()
            .into_iter()
            .map(|id| id.0)
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(SortKey::DateAdded, true), [2, 1, 4, 3]);
    assert_eq!(ids(SortKey::DateAdded, false), [3, 4, 2, 1]);
    assert_eq!(ids(SortKey::Recent, true), [3, 2, 1, 4]);
    assert_eq!(ids(SortKey::Title, false), [3, 2, 4, 1]);
    assert_eq!(ids(SortKey::Title, true), [1, 2, 4, 3]);
}
