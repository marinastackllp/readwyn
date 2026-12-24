use super::tests::kept;
use super::*;

fn nothing_found(reasons: Vec<CoverKept>) -> FoundCovers {
    FoundCovers {
        job: Some(JobId(1)),
        books: reasons.len() as u32,
        changes: Vec::new(),
        kept: (1..).zip(reasons).map(|(b, r)| kept(b, r)).collect(),
    }
}

fn busy() -> CoverKept {
    CoverKept::Failed("Google Books is busy.".into())
}

#[test]
fn a_run_without_an_answer_does_not_say_that_no_cover_is_better() {
    assert_eq!(
        none_message(&nothing_found(vec![busy(); 5])),
        "The sources did not answer for 5 books."
    );
}

#[test]
fn the_books_without_an_answer_count_apart() {
    let found = nothing_found(vec![
        CoverKept::NotFound,
        CoverKept::NotFound,
        busy(),
        busy(),
        busy(),
    ]);
    assert_eq!(
        none_message(&found),
        "No better covers for these 2 books. The sources did not answer for 3 books."
    );
}
