use std::path::PathBuf;

use ryn_api::KeptCover;

use super::*;

fn size(width: u32, height: u32) -> CoverSize {
    CoverSize { width, height }
}

fn change(book: u64, now: Option<CoverSize>) -> CoverChange {
    CoverChange {
        book: BookId(book),
        title: "Persuasion".into(),
        authors: vec!["Jane Austen".into()],
        current: None,
        current_size: now,
        found: PathBuf::from("/cache/found-covers/a.jpg"),
        found_size: size(781, 1200),
        source: "openlibrary".into(),
        source_name: "Open Library".into(),
    }
}

pub(super) fn kept(book: u64, reason: CoverKept) -> KeptCover {
    KeptCover {
        book: BookId(book),
        title: "Jane Eyre".into(),
        reason,
    }
}

fn found() -> FoundCovers {
    FoundCovers {
        job: Some(JobId(1)),
        books: 6,
        changes: (1..=4).map(|b| change(b, Some(size(326, 500)))).collect(),
        kept: vec![kept(5, CoverKept::Chosen), kept(6, CoverKept::NoTaller)],
    }
}

#[test]
fn a_stopped_run_counts_the_books_that_it_looked_at_and_each_reason() {
    let found = FoundCovers {
        job: Some(JobId(1)),
        books: 6,
        changes: (1..=2).map(|b| change(b, Some(size(326, 500)))).collect(),
        kept: vec![
            kept(3, CoverKept::NotFound),
            kept(4, CoverKept::Failed("HTTP 503".into())),
        ],
    };
    assert_eq!(found_headline(&found), "Found 2 better covers for 4 books");
    assert_eq!(
        found_detail(&found),
        "No source knows 1 book. The sources did not answer for 1 book. No cover changes until you review them."
    );
    assert!(review_subtitle(&found).starts_with("2 better covers for 4 books"));
}

#[test]
fn the_sizes_of_a_fetched_cover_name_both_covers() {
    let (found, now) = sizes(size(882, 1200), Some(size(320, 500)));
    assert_eq!(found, "882\u{a0}×\u{a0}1,200");
    assert_eq!(now, ", now\u{a0}320\u{a0}×\u{a0}500");
    assert_eq!(sizes(size(60, 90), None).1, ", now\u{a0}no\u{a0}cover");
    assert_eq!(
        smaller_warning(size(320, 500), Some(size(882, 1200))),
        Some("Smaller than the current cover.")
    );
    assert_eq!(smaller_warning(size(882, 1200), Some(size(320, 500))), None);
    assert_eq!(smaller_warning(size(60, 90), None), None);
}

#[test]
fn the_notices_count_the_books_and_the_covers() {
    let job = Job {
        id: JobId(1),
        kind: JobKind::FindCovers,
        library: LibraryId("l".into()),
        state: ryn_api::JobState::Running,
        done: 3,
        total: 6,
        percent: 50,
        current: Some("Klara and the Sun".into()),
        step: None,
        seconds_left: None,
        message: None,
        warnings: Vec::new(),
        problem_books: 0,
        device: None,
    };
    assert_eq!(
        running_headline(&job),
        "Finding better covers · 3 of 6 books"
    );
    let found = found();
    assert_eq!(found_headline(&found), "Found 4 better covers for 6 books");
    assert_eq!(
        found_detail(&found),
        "1 cover that you chose stays. 1 book has no taller cover. No cover changes until you review them."
    );
    assert_eq!(
        review_subtitle(&found),
        "4 better covers for 6 books · tick what to replace. No cover changes until you replace."
    );
}

#[test]
fn a_run_without_a_taller_cover_says_so_in_a_toast() {
    let mut found = found();
    found.changes.clear();
    found
        .kept
        .extend((1..=4).map(|b| kept(b, CoverKept::NoTaller)));
    assert_eq!(
        none_message(&found),
        "No better covers for these 6 books. 1 cover that you chose stays."
    );
    found.books = 1;
    found.kept = vec![kept(1, CoverKept::NoTaller)];
    assert_eq!(none_message(&found), "No better covers for this book.");
}

#[test]
fn the_review_ticks_every_change_until_the_user_unticks_one() {
    let mut run = FindCovers {
        found: Some(found()),
        ..FindCovers::default()
    };
    assert_eq!(run.ticked().len(), 4);
    run.toggle(BookId(4));
    assert!(!run.is_ticked(BookId(4)));
    assert_eq!(run.ticked(), [BookId(1), BookId(2), BookId(3)]);
    assert_eq!(ticked_summary(3, 4), "3 of 4 covers ticked");
    assert_eq!(apply_label(3), "Replace 3 covers");
    assert_eq!(apply_label(1), "Replace 1 cover");
    assert_eq!(apply_label(0), "Replace covers");
    run.toggle(BookId(4));
    assert!(run.is_ticked(BookId(4)));
}

#[test]
fn a_change_names_its_sizes_and_its_source() {
    let (found, rest) = change_sizes(&change(1, Some(size(326, 500))));
    assert_eq!(found, "781\u{a0}×\u{a0}1,200");
    assert_eq!(rest, ", now\u{a0}326\u{a0}×\u{a0}500 · Open Library");
    assert_eq!(
        kept_reason(&CoverKept::Chosen),
        "You chose this cover. Change it in Edit details."
    );
    assert_eq!(
        kept_reason(&CoverKept::NoTaller),
        "No source has a taller cover."
    );
    let busy = "Google Books is busy. Try again in a few minutes.";
    assert_eq!(kept_reason(&CoverKept::Failed(busy.into())), busy);
}

pub(super) fn job(id: u64, state: JobState, message: Option<&str>) -> Job {
    Job {
        id: JobId(id),
        kind: JobKind::FindCovers,
        library: LibraryId("l".into()),
        state,
        done: 0,
        total: 6,
        percent: 0,
        current: None,
        step: None,
        seconds_left: None,
        message: message.map(str::to_owned),
        warnings: Vec::new(),
        problem_books: 0,
        device: None,
    }
}

pub(super) fn reviewing_run() -> FindCovers {
    FindCovers {
        job: Some(JobId(1)),
        library: Some(LibraryId("l".into())),
        found: Some(found()),
        reviewing: true,
        replacing: false,
        unticked: HashSet::from([BookId(1)]),
    }
}

#[test]
fn a_started_run_replaces_the_old_run_and_the_old_entry_of_its_job() {
    let mut run = reviewing_run();
    let other = job(2, JobState::Running, None);
    let mut jobs = vec![job(7, JobState::Done, Some("old")), other.clone()];
    let started = job(7, JobState::Running, None);
    run.apply_started(started.clone(), &mut jobs);
    assert_eq!(
        run,
        FindCovers {
            job: Some(JobId(7)),
            library: Some(LibraryId("l".into())),
            found: None,
            reviewing: false,
            replacing: false,
            unticked: HashSet::new(),
        }
    );
    assert_eq!(jobs, [other, started]);
}

#[test]
fn the_end_of_another_job_changes_nothing() {
    let mut run = reviewing_run();
    let mut notices = Notices::default();
    assert_eq!(
        run.apply_finished_job(job(2, JobState::Failed, None), &mut notices),
        CoversJobEnd::Other
    );
    assert_eq!(run, reviewing_run());
    assert_eq!(notices.message, None);
}

#[test]
fn a_failed_run_waits_for_what_it_found_and_the_toast_holds_its_error() {
    let mut run = reviewing_run();
    let mut notices = Notices::default();
    assert_eq!(
        run.apply_finished_job(job(1, JobState::Failed, Some("Disk full.")), &mut notices),
        CoversJobEnd::Failed(JobId(1))
    );
    assert_eq!(run, reviewing_run());
    let said = "The search for covers stopped. Disk full.";
    assert_eq!(notices.message.as_deref(), Some(said));
    assert!(notices.is_error);

    let mut run = reviewing_run();
    let mut notices = Notices::default();
    run.apply_finished_job(job(1, JobState::Failed, None), &mut notices);
    assert_eq!(
        notices.message.as_deref(),
        Some("The search for covers stopped before its end. Start it again.")
    );
}

#[test]
fn a_run_that_ended_or_stopped_asks_for_what_it_found() {
    for state in [JobState::Done, JobState::Stopped] {
        let mut run = reviewing_run();
        let mut notices = Notices::default();
        assert_eq!(
            run.apply_finished_job(job(1, state, Some("Ignored.")), &mut notices),
            CoversJobEnd::Ended(JobId(1))
        );
        assert_eq!(run, reviewing_run());
        assert_eq!(notices.message, None);
    }
}

#[test]
fn a_run_with_changes_keeps_them_and_a_run_without_changes_ends_with_a_toast() {
    let mut run = FindCovers {
        job: Some(JobId(1)),
        ..FindCovers::default()
    };
    assert_eq!(
        run.apply_found(JobId(1), found()),
        CoversFound {
            load_health: true,
            toast: None,
        }
    );
    assert_eq!(run.job, Some(JobId(1)));
    assert_eq!(run.found, Some(found()));

    let mut empty = found();
    empty.changes.clear();
    let toast = "No better covers for these 2 books. 1 cover that you chose stays.";
    assert_eq!(
        run.apply_found(JobId(1), empty),
        CoversFound {
            load_health: true,
            toast: Some(toast.into()),
        }
    );
    assert_eq!(run, FindCovers::default());
}

#[test]
fn the_found_covers_of_an_older_run_change_nothing() {
    let mut run = reviewing_run();
    assert!(run.waits_for(JobId(1)));
    assert!(!run.waits_for(JobId(2)));
    let mut empty = found();
    empty.changes.clear();
    assert_eq!(run.apply_found(JobId(2), empty), CoversFound::default());
    assert_eq!(run, reviewing_run());
    assert_eq!(
        FindCovers::default().apply_found(JobId(1), found()),
        CoversFound::default()
    );
}

#[test]
fn replace_needs_a_run_and_a_ticked_book() {
    assert_eq!(FindCovers::default().apply_covers_request(), None);
    let no_job = FindCovers {
        found: Some(found()),
        ..FindCovers::default()
    };
    assert_eq!(no_job.apply_covers_request(), None);

    let mut run = reviewing_run();
    assert_eq!(
        run.apply_covers_request(),
        Some(ApplyCoversRequest {
            job: JobId(1),
            books: vec![BookId(2), BookId(3), BookId(4)],
        })
    );
    for book in [2, 3, 4] {
        run.toggle(BookId(book));
    }
    assert_eq!(run.apply_covers_request(), None);
}

#[test]
fn a_replace_ends_the_run_and_counts_the_covers_that_stayed() {
    for (saved, changed_since, covers_gone, toast) in [
        (3, 0, 0, "Replaced 3 covers."),
        (
            2,
            1,
            0,
            "Replaced 2 covers. 1 cover changed since the search and stays.",
        ),
        (
            2,
            0,
            1,
            "Replaced 2 covers. 1 cover could not be saved. Fetch it again.",
        ),
        (
            1,
            1,
            2,
            "Replaced 1 cover. 1 cover changed since the search and stays. 2 covers could not be saved. Fetch them again.",
        ),
    ] {
        let applied = AppliedFound {
            saved,
            changed_since,
            covers_gone,
        };
        let mut run = reviewing_run();
        assert_eq!(
            run.apply_replaced(JobId(1), Ok(applied)),
            Ok(ReviewSaved {
                toast: toast.into(),
                refresh: true,
                load_health: true,
            })
        );
        assert_eq!(run, FindCovers::default());
    }
}

#[test]
fn the_notice_shows_the_running_job_only_on_its_library() {
    let jobs = vec![job(4, JobState::Running, None)];
    let run = FindCovers::started(&jobs[0]);
    let here = LibraryId("l".into());
    let there = LibraryId("m".into());
    assert_eq!(run.running_in(&jobs, Some(&here)), Some(&jobs[0]));
    assert_eq!(run.running_in(&jobs, Some(&there)), None);
    assert_eq!(run.running_in(&jobs, None), None);
    let done = vec![job(4, JobState::Done, None)];
    assert_eq!(run.running_in(&done, Some(&here)), None);
}

#[test]
fn a_running_fetch_names_the_book_that_it_looks_up_now() {
    let mut running = job(1, JobState::Running, None);
    assert_eq!(running_now(&running), None);
    running.current = Some("Klara and the Sun".into());
    assert_eq!(
        running_now(&running).as_deref(),
        Some("· now: Klara and the Sun")
    );
}

#[test]
fn find_better_covers_of_the_selection_waits_for_the_run_of_any_library() {
    use crate::state::ViewState;
    let mut state = ViewState::default();
    state.library.libraries = [("l", "Kids"), ("m", "Home")]
        .into_iter()
        .map(|(id, name)| ryn_api::LibraryInfo {
            id: LibraryId(id.into()),
            name: name.into(),
            data_folder: PathBuf::from(id),
        })
        .collect();
    state.library.current = Some(LibraryId("m".into()));
    state.selection.toggle(BookId(1));
    assert!(state.find_covers_target().is_some());

    state.library.extras.jobs = vec![job(1, JobState::Running, None)];
    assert_eq!(state.find_covers_target(), None);
    assert_eq!(
        state.bulk_blocked_tip().as_deref(),
        Some("“Kids” is finding better covers. One search runs at a time: wait until it ends.")
    );
    let mut details = job(2, JobState::Running, None);
    details.kind = JobKind::FetchDetails;
    state.library.extras.jobs = vec![details];
    assert_eq!(state.find_covers_target(), None);

    state.library.extras.jobs = vec![job(1, JobState::Done, None)];
    assert!(state.find_covers_target().is_some());
}
