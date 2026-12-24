use std::path::PathBuf;

use ryn_api::health::{FoundDetails, MatchStrength};
use ryn_api::{Job, JobId, JobKind, JobState};

use super::fetch::{DetailsJob, FetchDetails, FoundApplied, apply_fetch_started, starting_busy};
use super::*;
use crate::covers::FindCovers;

fn findings(check: Check) -> Findings {
    Findings {
        check,
        findings: Vec::new(),
        total: 0,
        ignored: 0,
        settled: 0,
        ignored_findings: Vec::new(),
    }
}

fn merge_sheet(keep: u64) -> MergeSheet {
    MergeSheet {
        group: DuplicateGroup {
            strength: MatchStrength::SameEdition,
            reason: "ISBN".into(),
            books: Vec::new(),
        },
        keep: BookId(keep),
        plan: None,
        files: Vec::new(),
    }
}

fn plan(keep: u64) -> MergePlan {
    MergePlan {
        keep: BookId(keep),
        formats: Vec::new(),
        shelves: Vec::new(),
        reads: 0,
        highlights: 0,
        identifiers: Vec::new(),
        reading: Vec::new(),
    }
}

fn job(id: u64, kind: JobKind, state: JobState) -> Job {
    Job {
        id: JobId(id),
        kind,
        library: LibraryId("l".into()),
        state,
        done: 0,
        total: 0,
        percent: 0,
        current: None,
        step: None,
        seconds_left: None,
        message: None,
        warnings: Vec::new(),
        problem_books: 0,
        device: None,
    }
}

fn run(id: u64) -> FetchDetails {
    FetchDetails {
        job: Some(JobId(id)),
        library: Some(LibraryId("l".into())),
        ..FetchDetails::default()
    }
}

#[test]
fn the_files_are_read_only_while_the_panel_shows_and_no_read_runs() {
    let unread = LibraryHealth {
        unchecked: 2,
        ..LibraryHealth::default()
    };
    let mut state = ViewState::default();
    state.library.current = Some(ryn_api::LibraryId("main".into()));
    let load = |state: &mut ViewState| state.health_load_request().expect("the panel loads");
    let asked = load(&mut state);
    assert_eq!(state.apply_health(&asked, unread.clone()), Some(false));
    assert_eq!(state.health.health.as_ref(), Some(&unread));
    state.screen = Screen::Health;
    let asked = load(&mut state);
    assert_eq!(state.apply_health(&asked, unread.clone()), Some(true));
    state.health.begin_check_files();
    let asked = load(&mut state);
    assert_eq!(state.apply_health(&asked, unread), Some(false));
    state.health.checking_files = false;
    let asked = load(&mut state);
    assert_eq!(
        state.apply_health(&asked, LibraryHealth::default()),
        Some(false)
    );
}

#[test]
fn the_panel_loads_again_only_if_files_were_read_on_the_panel() {
    let library = LibraryId("books".into());
    let mut state = ViewState::default();
    state.library.current = Some(library.clone());
    state.health.checking_files = true;
    assert!(!state.apply_check_files(&library, 3));
    assert!(!state.health.checking_files);
    state.screen = Screen::Health;
    assert!(!state.apply_check_files(&library, 0));
    assert!(state.apply_check_files(&library, 1));

    state.health.checking_files = true;
    assert!(!state.apply_check_files(&LibraryId("other".into()), 1));
    assert!(state.health.checking_files);
}

#[test]
fn findings_of_a_check_that_went_are_dropped() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("books".into()));
    state.health.check = Some(Check::SmallCover);
    let Some(small) = state.findings_request() else {
        panic!("a library shows");
    };
    state.health.check = Some(Check::Case);
    let Some(case) = state.findings_request() else {
        panic!("a library shows");
    };
    assert!(!state.apply_findings(&small, findings(Check::SmallCover)));
    assert_eq!(state.health.findings, None);
    assert!(state.apply_findings(&case, findings(Check::Case)));
    assert_eq!(state.health.findings, Some(findings(Check::Case)));
}

#[test]
fn findings_of_an_earlier_load_of_the_same_check_are_dropped() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("books".into()));
    state.health.check = Some(Check::Case);
    let (Some(before), Some(after)) = (state.findings_request(), state.findings_request()) else {
        panic!("a library shows");
    };
    let mut fresh = findings(Check::Case);
    fresh.total = 2;
    assert!(state.apply_findings(&after, fresh.clone()));
    assert!(!state.apply_findings(&before, findings(Check::Case)));
    assert_eq!(state.health.findings, Some(fresh));
}

#[test]
fn a_selected_check_drops_the_findings_of_the_old_check() {
    let mut health = HealthState {
        check: Some(Check::Case),
        findings: Some(findings(Check::Case)),
        ..HealthState::default()
    };
    assert!(!health.select_check(Check::Case));
    assert!(health.findings.is_some());
    assert!(health.select_check(Check::SmallCover));
    assert_eq!(health.findings, None);
    assert_eq!(health.check, Some(Check::SmallCover));
}

#[test]
fn a_merge_plan_of_a_book_that_is_no_longer_kept_is_dropped() {
    let library = LibraryId("books".into());
    let mut state = ViewState::default();
    state.library.current = Some(library.clone());
    state.health.sheet = Some(HealthSheet::Merge(merge_sheet(1)));
    let asked = |keep: u64, library: &LibraryId| MergePlanRequest {
        library: library.clone(),
        keep: BookId(keep),
        others: Vec::new(),
    };
    assert!(!state.apply_merge_plan(&asked(2, &library), plan(2)));
    assert!(!state.apply_merge_plan(&asked(1, &LibraryId("other".into())), plan(1)));
    assert!(state.apply_merge_plan(&asked(1, &library), plan(1)));
    let health = &mut state.health;
    assert!(health.choose_keep(BookId(2)));
    let Some(HealthSheet::Merge(sheet)) = &health.sheet else {
        panic!("the merge sheet shows");
    };
    assert_eq!(sheet.keep, BookId(2));
    assert_eq!(sheet.plan, None);
    assert!(!health.choose_keep(BookId(2)));
}

#[test]
fn a_new_preview_of_a_fix_ticks_every_change() {
    let request = FixRequest::Case { book: None };
    let mut sheet = FixSheet::new(request.clone());
    sheet.toggle(1);
    let library = LibraryId("books".into());
    let mut state = ViewState::default();
    state.library.current = Some(library.clone());
    state.health.sheet = Some(HealthSheet::Fix(sheet));
    let asked = |request: &FixRequest, library: &LibraryId| FixPreviewRequest {
        library: library.clone(),
        request: request.clone(),
    };
    let other = FixRequest::MoveToSeries { book: None };
    assert!(!state.apply_fix_preview(&asked(&other, &library), FixPreview::default()));
    assert!(!state.apply_fix_preview(
        &asked(&request, &LibraryId("other".into())),
        FixPreview::default()
    ));
    assert!(state.apply_fix_preview(&asked(&request, &library), FixPreview::default()));
    let Some(HealthSheet::Fix(sheet)) = &state.health.sheet else {
        panic!("the preview of a fix shows");
    };
    assert_eq!(sheet.preview, Some(FixPreview::default()));
    assert!(sheet.unticked.is_empty());
}

#[test]
fn a_merge_and_a_fix_close_the_sheet_and_say_what_changed() {
    let library = LibraryId("books".into());
    let mut state = ViewState::default();
    state.library.current = Some(library.clone());
    state.health.sheet = Some(HealthSheet::Merge(merge_sheet(1)));
    assert_eq!(
        state.apply_duplicates_merged(&library, "Emma"),
        HealthChanged {
            load_health: true,
            refresh: true,
        }
    );
    assert_eq!(state.health.sheet, None);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Combined the copies of “Emma”.")
    );
    state.health.open_fix(FixRequest::Case { book: None });
    assert_eq!(
        state.apply_fixed(&library, 1),
        HealthChanged {
            load_health: true,
            refresh: true,
        }
    );
    assert_eq!(state.health.sheet, None);
    assert_eq!(state.notices.message.as_deref(), Some("Saved 1 change."));
    state.apply_fixed(&library, 4);
    assert_eq!(state.notices.message.as_deref(), Some("Saved 4 changes."));

    state.health.open_fix(FixRequest::Case { book: None });
    state.apply_duplicates_merged(&LibraryId("other".into()), "Emma");
    state.apply_fixed(&LibraryId("other".into()), 1);
    assert!(state.health.sheet.is_some());
}

#[test]
fn a_cover_that_no_source_beats_is_said_in_a_toast() {
    let mut state = ViewState::default();
    state.apply_no_taller_cover();
    assert_eq!(state.notices.message.as_deref(), Some(no_taller_cover()));
    assert!(!state.notices.is_error);
}

#[test]
fn the_review_says_what_came_in_and_the_first_file_that_failed() {
    let home = LibraryId("home".into());
    let mut state = ViewState::default();
    state.library.current = Some(home.clone());
    let applied = state.apply_add_review(
        &AddReport {
            added_to: vec![(PathBuf::from("/in/a.epub"), BookId(3))],
            ..AddReport::default()
        },
        &home,
    );
    assert_eq!(
        applied,
        AddReviewApplied {
            clear_search: false,
            refresh: true,
        }
    );
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Added 1 file to its book.")
    );
    assert!(state.library.extras.added.is_none());

    state.apply_add_review(
        &AddReport {
            added: vec![BookId(1), BookId(2)],
            added_to: vec![
                (PathBuf::from("/in/a.epub"), BookId(3)),
                (PathBuf::from("/in/b.epub"), BookId(4)),
            ],
            ..AddReport::default()
        },
        &home,
    );
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Added 2 books, added 2 files to their books.")
    );
    assert!(state.library.extras.added.is_some());

    state.apply_add_review(
        &AddReport {
            failed: vec![(PathBuf::from("/in/c.epub"), "broken".into())],
            ..AddReport::default()
        },
        &home,
    );
    assert_eq!(
        state.notices.message.as_deref(),
        Some("c.epub failed: broken")
    );
    assert!(state.notices.is_error);
}

#[test]
fn the_review_says_what_came_in_beside_the_files_that_did_not() {
    let file = |name: &str| PathBuf::from("/in").join(name);
    let failed = vec![
        (file("b.epub"), "the file is damaged.".into()),
        (file("c.epub"), "the file is damaged.".into()),
    ];
    let home = LibraryId("home".into());
    let mut state = ViewState::default();
    state.library.current = Some(home.clone());
    let applied = state.apply_add_review(
        &AddReport {
            added_to: vec![(file("a.epub"), BookId(3))],
            failed: failed.clone(),
            ..AddReport::default()
        },
        &home,
    );
    assert!(!applied.clear_search);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Added 1 file to its book. b.epub failed: the file is damaged. 1 more failed.")
    );
    assert!(state.notices.is_error);

    let applied = state.apply_add_review(
        &AddReport {
            added: vec![BookId(1)],
            failed,
            ..AddReport::default()
        },
        &home,
    );
    assert!(
        applied.clear_search,
        "the search goes as after \"Add books\""
    );
    assert_eq!(state.just_added(), Some(&[BookId(1)][..]));
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Added 1 book. b.epub failed: the file is damaged. 1 more failed.")
    );
    assert!(!state.notices.is_error);

    state.apply_add_review(
        &AddReport {
            duplicates: vec![(file("d.epub"), BookId(4))],
            skipped: vec![(file("e.cbz"), ryn_api::SkipReason::NoPages)],
            ..AddReport::default()
        },
        &home,
    );
    assert_eq!(
        state.notices.message.as_deref(),
        Some("1 already in the library. Skipped “e.cbz”: it has no page images.")
    );
    assert!(!state.notices.is_error);
}

#[test]
fn a_review_of_only_skips_adds_nothing() {
    let choice = |action| AddChoice {
        path: PathBuf::from("/in/a.epub"),
        action,
    };
    assert!(only_skips(&[]));
    assert!(only_skips(&[choice(AddAction::Skip)]));
    assert!(!only_skips(&[
        choice(AddAction::Skip),
        choice(AddAction::NewBook)
    ]));
}

#[test]
fn a_finished_job_of_another_run_changes_nothing() {
    let mut details = run(1);
    assert_eq!(
        details.job_finished(job(2, JobKind::FetchDetails, JobState::Failed)),
        DetailsJob::Other
    );
    assert_eq!(details, run(1));
}

#[test]
fn a_failed_run_gives_its_error_or_the_default_error_and_waits_for_what_it_found() {
    let mut details = run(1);
    let mut failed = job(1, JobKind::FetchDetails, JobState::Failed);
    failed.message = Some("no network".into());
    assert_eq!(
        details.job_finished(failed),
        DetailsJob::Failed("no network".into())
    );
    assert_eq!(details, run(1));

    let mut details = run(1);
    assert_eq!(
        details.job_finished(job(1, JobKind::FetchDetails, JobState::Failed)),
        DetailsJob::Failed("The search for details stopped before its end. Start it again.".into())
    );
}

#[test]
fn a_finished_run_keeps_its_job_until_its_details_arrive() {
    let mut details = run(1);
    assert_eq!(
        details.job_finished(job(1, JobKind::FetchDetails, JobState::Done)),
        DetailsJob::Finished
    );
    assert_eq!(details, run(1));
}

#[test]
fn found_details_of_a_run_that_went_are_dropped() {
    let mut details = run(1);
    assert_eq!(
        details.apply_found(FoundDetails::default(), JobId(2)),
        FoundApplied::Stale
    );
    assert_eq!(details, run(1));
}

#[test]
fn a_run_that_found_nothing_keeps_its_notice_with_the_reasons() {
    let mut details = run(1);
    let found = FoundDetails::default();
    assert_eq!(
        details.apply_found(found.clone(), JobId(1)),
        FoundApplied::Shown
    );
    assert_eq!(details.found, Some(found));
    assert!(details.found_nothing());
    assert!(details.shows_found(Some(&LibraryId("l".into()))));
    assert_eq!(details.save_request(), None);
}

#[test]
fn a_save_needs_a_run_and_a_ticked_field() {
    assert_eq!(FetchDetails::default().save_request(), None);
    assert_eq!(run(1).save_request(), None);
}

#[test]
fn a_saved_review_ends_the_run_and_says_what_was_saved() {
    let mut details = run(1);
    assert_eq!(
        details.apply_saved_details(JobId(1), Ok(2), 2),
        Ok(ReviewSaved {
            toast: "Saved 2 details.".into(),
            refresh: true,
            load_health: true,
        })
    );
    assert_eq!(details, FetchDetails::default());
}

#[test]
fn a_started_fetch_replaces_the_old_copy_of_its_job() {
    let mut details = FetchDetails::default();
    let mut covers = FindCovers::default();
    let mut old = job(1, JobKind::FetchDetails, JobState::Running);
    old.percent = 50;
    let mut jobs = vec![old];
    apply_fetch_started(
        &mut details,
        &mut covers,
        &mut jobs,
        job(1, JobKind::FetchDetails, JobState::Running),
    );
    assert_eq!(details.job, Some(JobId(1)));
    assert_eq!(covers.job, None);
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].percent, 0);

    apply_fetch_started(
        &mut details,
        &mut covers,
        &mut jobs,
        job(2, JobKind::FindCovers, JobState::Running),
    );
    assert_eq!(covers.job, Some(JobId(2)));
    assert_eq!(details.job, Some(JobId(1)));
    assert_eq!(jobs.len(), 2);
}

#[test]
fn the_busy_line_names_what_the_fetch_looks_for() {
    assert_eq!(
        starting_busy(Check::SmallCover),
        "Starting the search for covers"
    );
    assert_eq!(
        starting_busy(Check::MissingDetails),
        "Starting the search for details"
    );
}

fn cover(origin: CoverOrigin) -> CoverImage {
    CoverImage {
        bytes: vec![1],
        extension: "jpg".into(),
        width: 600,
        height: 900,
        origin,
        replaces: None,
    }
}

#[test]
fn a_taller_cover_opens_edit_and_no_cover_loads_the_panel_again() {
    let home = LibraryId("home".into());
    let mut state = ViewState::default();
    state.library.current = Some(home.clone());
    let image = cover(CoverOrigin::Fetched("openlibrary".into()));
    assert_eq!(
        state.apply_taller_cover(&home, Some(image.clone())),
        TallerCover::Edit {
            from: taller_cover_source(&image),
            image,
        }
    );
    assert_eq!(state.notices.message, None);
    assert_eq!(
        state.apply_taller_cover(&home, None),
        TallerCover::LoadHealth
    );
    assert_eq!(state.notices.message.as_deref(), Some(no_taller_cover()));
}

#[test]
fn edit_details_opens_only_while_the_panel_shows_and_no_edit_shows() {
    let home = LibraryId("home".into());
    let mut state = ViewState::default();
    state.library.current = Some(home.clone());
    assert!(!state.apply_edit_for(&home, false));
    state.screen = Screen::Health;
    assert!(state.apply_edit_for(&home, false));
    assert!(!state.apply_edit_for(&home, true));
}

#[test]
fn the_head_of_the_findings_shows_the_buttons_only_to_an_admin_with_findings() {
    let mut state = ViewState::default();
    let head = state.findings_head(Check::Case);
    assert_eq!(head.subtitle, Check::Case.description());
    assert_eq!(head.fix_all, None);
    assert!(!head.bulk);

    state.health.findings = Some(findings(Check::Case));
    let head = state.findings_head(Check::Case);
    assert_eq!(
        head.subtitle,
        findings_line(Check::Case, &findings(Check::Case), 0)
    );
    assert!(!head.bulk);

    let mut some = findings(Check::Case);
    some.total = 2;
    state.health.findings = Some(some.clone());
    let head = state.findings_head(Check::Case);
    assert_eq!(head.subtitle, findings_line(Check::Case, &some, 0));
    assert_eq!(
        head.fix_all,
        Some(("Fix case…", FixRequest::Case { book: None }))
    );
    assert!(head.bulk);
    let other = state.findings_head(Check::SmallCover);
    assert_eq!(other.subtitle, Check::SmallCover.description());
    assert!(!other.bulk);

    state.server.connection = ryn_api::Connection {
        target: ryn_api::Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: ryn_api::LinkState::Connected,
        level: Some(ryn_api::Level::Guest),
        ..ryn_api::Connection::this_mac("Sid's iMac")
    };
    let head = state.findings_head(Check::Case);
    assert_eq!(head.fix_all, None);
    assert!(!head.bulk);
}

#[test]
fn the_head_of_a_check_of_files_counts_the_files_that_are_not_read() {
    let mut state = ViewState::default();
    state.server.connection = ryn_api::Connection {
        target: ryn_api::Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: ryn_api::LinkState::Connected,
        level: Some(ryn_api::Level::Reading),
        ..ryn_api::Connection::this_mac("Sid's iMac")
    };
    state.health.health = Some(LibraryHealth {
        unchecked: 66,
        ..LibraryHealth::default()
    });
    state.health.findings = Some(findings(Check::BrokenEpub));
    let head = state.findings_head(Check::BrokenEpub);
    assert_eq!(head.subtitle, "Nothing found in the files read so far.");
    assert_eq!(head.fix_all, None);
    assert!(!head.bulk);
    state.health.health = Some(LibraryHealth::default());
    let head = state.findings_head(Check::BrokenEpub);
    assert_eq!(head.subtitle, "Nothing to fix.");
}

#[test]
fn the_files_read_leave_the_count_of_the_files_that_are_not_read() {
    let library = LibraryId("books".into());
    let mut state = ViewState::default();
    state.library.current = Some(library.clone());
    state.screen = Screen::Health;
    state.health.health = Some(LibraryHealth {
        unchecked: 66,
        ..LibraryHealth::default()
    });
    state.health.checking_files = true;
    assert!(state.apply_check_files(&library, 60));
    assert_eq!(state.health.unchecked(), 6);
    state.health.checking_files = true;
    assert!(state.apply_check_files(&library, 60));
    assert_eq!(state.health.unchecked(), 0);
    assert_eq!(state.files_note(), None);
    state.health.health = Some(LibraryHealth {
        unchecked: 66,
        ..LibraryHealth::default()
    });
    assert!(!state.apply_check_files(&LibraryId("other".into()), 60));
    assert_eq!(state.health.unchecked(), 66);
}

#[test]
fn the_findings_show_only_for_their_own_check() {
    let mut health = HealthState::default();
    assert_eq!(health.findings_of(Check::SmallCover), None);
    health.findings = Some(findings(Check::SmallCover));
    assert_eq!(
        health.findings_of(Check::SmallCover),
        Some(&findings(Check::SmallCover))
    );
    assert_eq!(health.findings_of(Check::MissingDetails), None);
}
