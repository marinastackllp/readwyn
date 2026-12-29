use crate::support::{Env, ended_job};
use ryn_api::calls::*;
use ryn_api::{BookId, ImportInto, JobState};

#[test]
fn an_import_counts_each_book_with_problems_once() {
    let env = Env::new();
    let source = env.calibre_books(&[BookId(1), BookId(3)]);
    let dune = source.join("Frank Herbert/Dune (1)");
    std::fs::remove_file(dune.join("Dune - Frank Herbert.epub")).unwrap();
    std::fs::remove_file(dune.join("cover.jpg")).unwrap();
    let job = env
        .core
        .start_import(None, &ImportInto::NewLibrary("Calibre".into()), &[])
        .unwrap();

    let done = ended_job(&env.core, job.id);

    assert_eq!(done.state, JobState::Done, "{done:?}");
    assert_eq!(
        done.warnings.len(),
        2,
        "a warning for the file and a warning for the cover: {:?}",
        done.warnings
    );
    assert_eq!(
        done.problem_books, 1,
        "the two warnings of Dune count as one book with problems: {:?}",
        done.warnings
    );
}
