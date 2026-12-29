use ryn_api::ApiError;

use super::*;

const RUN: JobId = JobId(1);

const LOADS: CoversFound = CoversFound {
    load_health: true,
    toast: None,
};

fn run() -> FindCovers {
    FindCovers {
        job: Some(RUN),
        library: Some(LibraryId("home".into())),
        ..FindCovers::default()
    }
}

fn found() -> FoundCovers {
    let size = |width, height| CoverSize { width, height };
    FoundCovers {
        job: Some(RUN),
        books: 6,
        changes: vec![CoverChange {
            book: BookId(1),
            title: "Persuasion".into(),
            authors: vec!["Jane Austen".into()],
            current: None,
            current_size: Some(size(326, 500)),
            found: "/cache/found-covers/a.jpg".into(),
            found_size: size(781, 1200),
            source: "openlibrary".into(),
            source_name: "Open Library".into(),
        }],
        kept: Vec::new(),
    }
}

#[test]
fn a_failed_run_shows_what_it_found_for_the_review() {
    let [home, work] = ["home", "work"].map(|id| LibraryId(id.into()));
    let mut run = run();
    assert!(!run.shows_found(Some(&home)), "nothing is found");
    assert_eq!(run.apply_found_of_failed(RUN, Ok(found())), LOADS);
    assert!(run.shows_found(Some(&home)));
    assert!(!run.shows_found(Some(&work)));
    let request = run.apply_covers_request().expect("a review to save");
    assert_eq!((request.job, request.books), (RUN, vec![BookId(1)]));
}

#[test]
fn a_failed_run_without_a_better_cover_ends_and_its_error_stays() {
    let nothing = FoundCovers {
        changes: Vec::new(),
        ..found()
    };
    for reply in [Ok(nothing), Err(ApiError::not_found("no such run"))] {
        let mut run = run();
        assert_eq!(run.apply_found_of_failed(RUN, reply), LOADS);
        assert_eq!(run, FindCovers::default());
    }
}

#[test]
fn the_reply_of_an_older_failed_run_changes_nothing() {
    for reply in [Ok(found()), Err(ApiError::not_found("no such run"))] {
        let mut run = run();
        assert_eq!(
            run.apply_found_of_failed(JobId(2), reply),
            CoversFound::default()
        );
        assert_eq!(run, self::run());
    }
}
