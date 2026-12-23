//! The import gives one warning for each problem of a book: each missing file, each
//! skipped format, the cover (`crates/ryn-importer/src/lib.rs:954-1028`), and each file
//! that does not convert (`crates/ryn-core/src/jobs.rs:297-304`). The toast at the end of
//! the import counts the books with problems, not the warnings.

use ryn_api::{Job, JobId, JobKind, JobState, LibraryId};
use ryn_view::library::job_message;

#[test]
fn the_toast_of_an_import_counts_the_books_with_problems_not_the_problems() {
    // The warnings of one calibre book (ID 3), as the importer writes them for a book
    // whose EPUB file and MOBI file are missing and whose cover is missing.
    let job = Job {
        id: JobId(1),
        kind: JobKind::Import,
        library: LibraryId("calibre".into()),
        state: JobState::Done,
        done: 10,
        total: 10,
        percent: 100,
        current: None,
        step: None,
        seconds_left: None,
        message: None,
        warnings: vec![
            "Emma (3): file /Users/me/Calibre Library/Jane Austen/Emma (3)/Emma - Jane Austen.epub is missing".into(),
            "Emma (3): file /Users/me/Calibre Library/Jane Austen/Emma (3)/Emma - Jane Austen.mobi is missing".into(),
            "Emma (3): cover.jpg is missing".into(),
        ],
        problem_books: 1,
        device: None,
    };
    let (message, _) = job_message(&job, "Kids");
    assert_eq!(
        message, "Imported 10 books into Kids. 1 book had problems.",
        "the toast counts the warnings of one book as books with problems"
    );
}
