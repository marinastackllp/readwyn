use std::path::PathBuf;

use ryn_api::health::{
    DetailsChange, FieldPick, FoundDetails, FoundField, FoundValue, MatchStrength,
};
use ryn_api::{AppliedFound, Job, JobId, JobKind, JobState};

use super::fetch::{BulkStart, DetailsJob, FetchDetails, FoundApplied, apply_fetch_started};
use super::*;
use crate::covers::FindCovers;
use crate::many::SelectionTarget;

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
        progress: None,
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
        progress: None,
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
    assert!(state.health.select_check(Check::Case));
    assert!(!state.apply_findings(&small, findings(Check::SmallCover)));
    assert_eq!(state.health.findings, None);
    let Some(case) = state.findings_request() else {
        panic!("a library shows");
    };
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
    assert!(
        matches!(&health.sheet, Some(HealthSheet::Merge(sheet)) if sheet.plan == Some(plan(1)))
    );
    assert!(health.choose_keep(BookId(2)));
    let Some(HealthSheet::Merge(sheet)) = &health.sheet else {
        panic!("the merge sheet shows");
    };
    assert_eq!(sheet.keep, BookId(2));
    assert_eq!(sheet.plan, None);
    assert!(!health.choose_keep(BookId(2)));
}

#[test]
fn another_kept_book_forgets_the_files_that_the_user_chose() {
    let mut health = HealthState {
        sheet: Some(HealthSheet::Merge(merge_sheet(1))),
        ..HealthState::default()
    };
    assert!(health.choose_merge_file(Format::Epub, BookId(1)));
    let files = |health: &HealthState| match &health.sheet {
        Some(HealthSheet::Merge(sheet)) => sheet.merge().files,
        _ => panic!("the merge sheet shows"),
    };
    assert_eq!(files(&health), [(Format::Epub, BookId(1))]);
    assert!(health.choose_keep(BookId(2)));
    assert_eq!(files(&health), []);
}

#[test]
fn another_kept_book_forgets_the_progress_that_the_user_chose() {
    let mut health = HealthState {
        sheet: Some(HealthSheet::Merge(merge_sheet(1))),
        ..HealthState::default()
    };
    assert!(health.choose_merge_progress(BookId(1)));
    let chosen = |health: &HealthState| match &health.sheet {
        Some(HealthSheet::Merge(sheet)) => sheet.progress,
        _ => panic!("the merge sheet shows"),
    };
    assert_eq!(chosen(&health), Some(BookId(1)));
    assert!(health.choose_keep(BookId(2)));
    assert_eq!(chosen(&health), None);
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
fn a_merge_closes_its_sheet_says_what_changed_and_lets_the_next_merge_start() {
    let library = LibraryId("books".into());
    let mut state = ViewState::default();
    state.library.current = Some(library.clone());
    let open = |state: &mut ViewState| {
        let mut sheet = merge_sheet(1);
        sheet.group.books = vec![DuplicateBook {
            row: super::tests::row(1, "Emma"),
            size: 1,
        }];
        state.health.sheet = Some(HealthSheet::Merge(sheet));
    };
    open(&mut state);
    assert!(state.duplicate_merge_request().is_some());
    assert!(state.duplicate_merge_request().is_none(), "a second click");

    state.apply_duplicates_merged(&LibraryId("other".into()), "Emma");
    assert!(state.health.sheet.is_some(), "a merge of another library");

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
    open(&mut state);
    assert!(state.duplicate_merge_request().is_some());
}

#[test]
fn a_fix_closes_its_sheet_says_what_changed_and_lets_the_next_fix_start() {
    let library = LibraryId("books".into());
    let mut state = ViewState::default();
    state.library.current = Some(library.clone());
    let open = |state: &mut ViewState| {
        state.health.open_fix(FixRequest::Case { book: None });
        let asked = state.fix_preview_request().expect("the fix shows");
        assert!(state.apply_fix_preview(&asked, FixPreview::default()));
    };
    open(&mut state);
    assert!(state.apply_fix_request().is_some());
    assert!(state.apply_fix_request().is_none(), "a second click");

    state.apply_fixed(&LibraryId("other".into()), 1);
    assert!(state.health.sheet.is_some(), "a fix of another library");

    assert_eq!(
        state.apply_fixed(&library, 1),
        HealthChanged {
            load_health: true,
            refresh: true,
        }
    );
    assert_eq!(state.health.sheet, None);
    assert_eq!(state.notices.message.as_deref(), Some("Saved 1 change."));
    open(&mut state);
    assert!(state.apply_fix_request().is_some());
    state.apply_fixed(&library, 4);
    assert_eq!(state.notices.message.as_deref(), Some("Saved 4 changes."));
}

#[test]
fn the_review_says_what_came_in_and_the_first_file_that_failed() {
    let home = LibraryId("home".into());
    let mut state = ViewState::default();
    state.library.current = Some(home.clone());
    state.library.extras.search_open = true;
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
    assert!(state.library.extras.search_open, "no new book to show");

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
    assert!(!state.library.extras.search_open);

    state.apply_add_review(
        &AddReport {
            failed: vec![(
                PathBuf::from("/in/c.epub"),
                ryn_api::ApiError::other("broken"),
            )],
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
        (
            file("b.epub"),
            ryn_api::ApiError::other("the file is damaged."),
        ),
        (
            file("c.epub"),
            ryn_api::ApiError::other("the file is damaged."),
        ),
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
        DetailsJob::Failed("The search for details stopped. no network".into())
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
    let isbn = FieldPick {
        book: BookId(1),
        field: DetailField::Isbn,
    };
    let mut details = FetchDetails {
        found: Some(FoundDetails {
            changes: vec![DetailsChange {
                book: isbn.book,
                title: "Emma".into(),
                authors: Vec::new(),
                thumb: None,
                fields: vec![FoundField {
                    field: isbn.field,
                    value: FoundValue::Text("9780141439587".into()),
                    source: "openlibrary".into(),
                    source_name: "Open Library".into(),
                }],
            }],
            ..FoundDetails::default()
        }),
        ..run(1)
    };
    let request = details.save_request().expect("a ticked field of a run");
    assert_eq!((request.job, request.picks), (JobId(1), vec![isbn]));
    details.toggle(isbn);
    assert_eq!(details.save_request(), None, "no field has a tick");
    details.toggle(isbn);
    details.job = None;
    assert_eq!(details.save_request(), None, "no run");
}

#[test]
fn a_saved_review_ends_the_run_and_says_what_was_saved() {
    let mut details = run(1);
    let applied = AppliedFound {
        saved: 2,
        ..AppliedFound::default()
    };
    assert_eq!(
        details.apply_saved_details(JobId(1), Ok(applied)),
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
    let library = LibraryId("l".into());
    let target = SelectionTarget {
        library: library.clone(),
        books: vec![BookId(1)],
    };
    let covers = "Starting the search for covers";
    let details = "Starting the search for details";
    for (start, busy) in [
        (BulkStart::Check(library.clone(), Check::SmallCover), covers),
        (BulkStart::Covers(target.clone()), covers),
        (BulkStart::Check(library, Check::MissingDetails), details),
        (BulkStart::Details(target), details),
    ] {
        assert_eq!(start.busy(), busy, "{start:?}");
    }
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
            from: Some("Open Library".into()),
            image,
        }
    );
    assert_eq!(state.notices.message, None);
    assert_eq!(
        state.apply_taller_cover(&home, None),
        TallerCover::LoadHealth
    );
    assert_eq!(
        state.notices.message.as_deref(),
        Some(
            "No taller cover on Open Library or Google Books. This book leaves Small cover until \
             its cover changes."
        )
    );
    assert!(!state.notices.is_error);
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
    let case = "A title or an author is all in capitals or all in lower case.";
    let head = state.findings_head(Check::Case);
    assert_eq!(head.subtitle, case, "before the findings load");
    assert_eq!(head.fix_all, None);
    assert!(!head.bulk);

    state.health.findings = Some(findings(Check::Case));
    let head = state.findings_head(Check::Case);
    assert_eq!(head.subtitle, "Nothing to fix.");
    assert!(!head.bulk);

    let mut some = findings(Check::Case);
    some.total = 2;
    some.findings = [(1, "EMMA"), (2, "persuasion")]
        .map(|(id, title)| ryn_api::health::Finding {
            row: super::tests::row(id, title),
            detail: String::new(),
        })
        .to_vec();
    state.health.findings = Some(some);
    let head = state.findings_head(Check::Case);
    assert_eq!(head.subtitle, "2 findings.");
    assert_eq!(
        head.fix_all,
        Some(("Fix case…", FixRequest::Case { book: None }))
    );
    assert!(head.bulk);
    let other = state.findings_head(Check::SmallCover);
    assert_eq!(
        other.subtitle, "The cover is less than 870 pixels high.",
        "the findings are of another check"
    );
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
fn another_library_ends_the_panel_and_keeps_the_tab_and_the_reviews() {
    let books = LibraryId("books".into());
    let review = AddReview::new(Vec::new(), 1, books.clone(), false);
    let mut state = ViewState::default();
    state.library.current = Some(books);
    state.health = HealthState {
        check: Some(Check::Case),
        tab: HealthTab::Checks,
        health: Some(LibraryHealth::default()),
        findings: Some(findings(Check::Case)),
        sheet: Some(HealthSheet::Merge(merge_sheet(1))),
        review: Some(review.clone()),
        waiting_reviews: vec![review.clone()],
        ..HealthState::default()
    };
    state.select_library(LibraryId("other".into()));
    let health = &state.health;
    assert_eq!(
        (&health.health, &health.findings, &health.sheet),
        (&None, &None, &None)
    );
    assert_eq!(health.tab, HealthTab::Checks);
    assert_eq!(health.review, Some(review.clone()));
    assert_eq!(health.waiting_reviews, [review]);
}

#[test]
fn a_reply_from_before_a_switch_and_back_is_dropped() {
    let books = LibraryId("books".into());
    let mut state = ViewState::default();
    state.library.current = Some(books.clone());
    state.health.check = Some(Check::Case);
    let health = state.health_load_request().expect("a library shows");
    let found = state.findings_request().expect("a library shows");
    state.select_library(LibraryId("other".into()));
    state.select_library(books);
    state.health.check = Some(Check::Case);
    let mut drops_both = |when: &str| {
        let old = state.apply_health(&health, LibraryHealth::default());
        assert_eq!(old, None, "{when}");
        assert!(
            !state.apply_findings(&found, findings(Check::Case)),
            "{when}"
        );
        assert!(state.health_load_request().is_some());
        assert!(state.findings_request().is_some());
    };
    drops_both("before the panel loads again");
    drops_both("after the panel asked again");
}
