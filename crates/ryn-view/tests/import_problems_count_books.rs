use ryn_api::{Job, JobId, JobKind, JobState, LibraryId};
use ryn_view::library::job_message;

#[test]
fn the_toast_of_an_import_counts_the_books_with_problems_not_the_problems() {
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
