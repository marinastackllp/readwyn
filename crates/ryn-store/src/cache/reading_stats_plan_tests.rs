//! The books with reading data come from the indexes of the highlights, not from their
//! rows (`super::WITH_DATA`): the rows of the highlights hold their text and
//! its context, 23 MB in the test library of 10,000 books, and a first read of them took
//! 83 ms in the VM.

use tempfile::TempDir;

use crate::cache::Cache;

fn open() -> (TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let (cache, _) = Cache::open(&dir.path().join("cache.db")).unwrap();
    (dir, cache)
}

fn plan(cache: &Cache, sql: &str) -> String {
    let mut stmt = cache
        .connection()
        .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .unwrap();
    let rows: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(3))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    rows.join("\n")
}

#[test]
fn the_books_with_reading_data_read_no_row_of_the_highlights() {
    let (_dir, cache) = open();
    let plan = plan(&cache, super::WITH_DATA);
    assert!(plan.contains("annotations_dated"), "{plan}");
    assert!(
        !plan.lines().any(|line| line == "SCAN annotations"),
        "{plan}"
    );
}
