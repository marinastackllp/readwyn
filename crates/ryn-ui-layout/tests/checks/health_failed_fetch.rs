//! A bulk fetch of Library health that a fault of the network ends: the error shows, and
//! the notice offers the review of what the run found before the fault
//! (`docs/library/health.md`, "Bulk fetches"). The window dropped the run with the error, so
//! a search of an hour started again from the first book.

use crate::common;

use std::time::Duration;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::health::Check;
use ryn_api::*;
use ryn_ui::LibraryWindow;

use crate::health::{checks_of, found_details, missing_details, small_cover};

const LOST: &str = "The connection was lost.";

/// The run of `check` starts in the panel over `fake`, and then fails with [`LOST`].
fn failed_run(
    cx: &mut TestAppContext,
    fake: Fake,
    check: Check,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let jobs = fake.jobs.clone();
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    checks_of(&view, vcx, check);
    let running = Job {
        id: JobId(7),
        kind: match check {
            Check::SmallCover => JobKind::FindCovers,
            _ => JobKind::FetchDetails,
        },
        library: LibraryId("home".into()),
        state: JobState::Running,
        done: 2,
        total: 6,
        percent: 33,
        current: None,
        step: None,
        seconds_left: None,
        message: None,
        warnings: Vec::new(),
        problem_books: 0,
        device: None,
    };
    *jobs.lock().unwrap() = vec![running.clone()];
    update(&view, vcx, |v, _, cx| v.start_health_fetch(check, cx));
    *jobs.lock().unwrap() = vec![Job {
        state: JobState::Failed,
        message: Some(LOST.into()),
        ..running
    }];
    vcx.executor().advance_clock(Duration::from_secs(60));
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.library.extras.jobs[0].state, JobState::Failed);
        assert_eq!(v.state.notices.message.as_deref(), Some(LOST));
        assert!(v.state.notices.is_error);
    });
    (view, vcx)
}

#[test]
fn a_failed_fetch_of_details_offers_the_review_of_what_it_found() {
    let mut cx = TestAppContext::single();
    let mut fake = missing_details();
    fake.found_details = found_details().found;
    let (view, vcx) = failed_run(&mut cx, fake, Check::MissingDetails);
    assert!(
        vcx.debug_bounds("details-found-notice").is_some(),
        "no notice offers the review of the found details"
    );
    view.read_with(vcx, |v, _| {
        let request = v.fetch_details().save_request().expect("a review to save");
        assert_eq!((request.job, request.picks.len()), (JobId(7), 2));
    });
}

#[test]
fn a_failed_search_for_covers_offers_the_review_of_what_it_found() {
    let mut cx = TestAppContext::single();
    let mut fake = small_cover();
    let size = |width, height| CoverSize { width, height };
    fake.found_covers = Some(FoundCovers {
        job: Some(JobId(7)),
        books: 6,
        changes: vec![CoverChange {
            book: BookId(1),
            title: "Middlemarch".into(),
            authors: vec!["George Eliot".into()],
            current: None,
            current_size: Some(size(326, 500)),
            found: "/cache/found-covers/a.jpg".into(),
            found_size: size(781, 1200),
            source: "openlibrary".into(),
            source_name: "Open Library".into(),
        }],
        kept: Vec::new(),
    });
    let (view, vcx) = failed_run(&mut cx, fake, Check::SmallCover);
    assert!(
        vcx.debug_bounds("covers-found-notice").is_some(),
        "no notice offers the review of the found covers"
    );
    view.read_with(vcx, |v, _| {
        let request = v.state.find_covers.apply_covers_request();
        assert_eq!(request.map(|r| r.books), Some(vec![BookId(1)]));
    });
}
