use super::*;

#[test]
fn standard_library_has_books_files_and_custom_columns() {
    let folder = tempfile::tempdir().unwrap();
    let dir = folder.path();
    let books = write_standard_library(dir);
    let conn = Connection::open(dir.join("metadata.db")).unwrap();
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM books", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, books.len() as i64);
    let shelves: String = conn
        .query_row(
            "SELECT group_concat(v.value) FROM books_custom_column_6_link l
                 JOIN custom_column_6 v ON v.id = l.value WHERE l.book = 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(shelves.contains("favorites"));
    assert!(
        dir.join("jeymooknnn/arrm (9)/arrm - jeymooknnn.mobi")
            .is_file()
    );
    assert!(dir.join("Frank Herbert/Dune (1)/cover.jpg").is_file());
}

/// The task `finding-04` of `tools/linux-driver/speech/tasks.json` goes on reading this book and
/// needs pages after its start.
#[test]
fn the_book_in_progress_has_several_chapters_of_text() {
    let books = standard_books();
    let children = books
        .iter()
        .find(|b| b.spec.title == "Children of Dune")
        .unwrap();
    assert!(children.spec.chapters.len() >= 3);
    assert!(children.spec.word_count() > 3000);
}
