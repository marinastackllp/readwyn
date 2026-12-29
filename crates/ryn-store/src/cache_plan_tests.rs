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

fn steps(cache: &Cache, sql: &str) -> Vec<(i64, i64, String)> {
    let mut stmt = cache
        .conn
        .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .unwrap();
    // The plan needs no values for the parameters.
    stmt.raw_query()
        .mapped(|r| Ok((r.get(0)?, r.get(1)?, r.get(3)?)))
        .collect::<Result<_, _>>()
        .unwrap()
}

fn plan(cache: &Cache, sql: &str) -> Vec<String> {
    steps(cache, sql).into_iter().map(|(.., s)| s).collect()
}

fn whole_reads_for_each_row(cache: &Cache, sql: &str) -> Vec<String> {
    let steps = steps(cache, sql);
    let correlated = |mut parent: i64| {
        while let Some((_, above, step)) = steps.iter().find(|(id, ..)| *id == parent) {
            if step.contains("CORRELATED") {
                return true;
            }
            parent = *above;
        }
        false
    };
    // In a query plan, a scan with the same parent as an earlier scan runs inside the loop of that
    // scan.
    let mut loops = Vec::new();
    let mut found = Vec::new();
    for (_, parent, step) in steps.iter().filter(|(.., step)| step.starts_with("SCAN")) {
        if correlated(*parent) || loops.contains(parent) {
            found.push(step.clone());
        }
        loops.push(*parent);
    }
    found
}

#[test]
fn a_list_reads_no_whole_table_for_each_book() {
    let dir = tempfile::tempdir().unwrap();
    let (cache, _) = Cache::open(&dir.path().join("index.db")).unwrap();
    let filter = Filter::default;
    let filters = [
        ("no filter", filter()),
        (
            "status",
            Filter {
                status: Some(StatusFilter::NoStatus),
                ..filter()
            },
        ),
        (
            "shelf",
            Filter {
                shelf: Some("owned".into()),
                ..filter()
            },
        ),
        (
            "author",
            Filter {
                author: Some("Jane Austen".into()),
                ..filter()
            },
        ),
        (
            "tag",
            Filter {
                tags: vec!["classics".into()],
                ..filter()
            },
        ),
        (
            "series",
            Filter {
                series: Some("Dune".into()),
                ..filter()
            },
        ),
        (
            "language",
            Filter {
                language: Some("deu".into()),
                ..filter()
            },
        ),
        (
            "kind",
            Filter {
                kind: Some(BookKind::Comic),
                ..filter()
            },
        ),
        (
            "words",
            Filter {
                text: Some("jane emma".into()),
                ..filter()
            },
        ),
        (
            "highlighted",
            Filter {
                highlighted: true,
                ..filter()
            },
        ),
    ];
    for (name, filter) in filters {
        for sort in SortKey::ALL {
            let query = BookQuery {
                sort,
                filter: filter.clone(),
                ..BookQuery::default()
            };
            let (sql, _) = list_sql(BOOK_COLUMNS, &query, None, &BookScope::default());
            let found = whole_reads_for_each_row(&cache, &sql);
            assert!(found.is_empty(), "{name}, {sort:?}: {found:?}");
        }
    }
}

#[test]
fn the_3d_library_reads_no_whole_table_for_each_book() {
    let dir = tempfile::tempdir().unwrap();
    let (cache, _) = Cache::open(&dir.path().join("index.db")).unwrap();
    let found = whole_reads_for_each_row(&cache, LIBRARY_3D_ROWS);
    assert!(found.is_empty(), "{found:?}");
}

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
    let plan = plan(store.cache(), BOOK_WITH_BLOB).join("\n");
    assert!(plan.contains("formats_blob"), "{plan}");
    assert!(plan.contains("conversions_blob"), "{plan}");
    assert!(!plan.contains("SCAN"), "{plan}");
}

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

    let (long, short) = (note_counts_sql("1"), note_counts_sql("book IN (1)"));
    for sql in [long.as_str(), short.as_str(), HIGHLIGHT_COUNTS] {
        let details = plan(cache, sql);
        assert!(
            details
                .iter()
                .any(|d| d.contains("USING COVERING INDEX annotations_noted")),
            "{sql}: {details:?}"
        );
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
                undated: false,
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
