use std::path::PathBuf;

use ryn_api::health::KeptDetails;
use ryn_api::{BookId, CoverSize};

use super::*;

fn field(field: DetailField, value: FoundValue) -> FoundField {
    FoundField {
        field,
        value,
        source: "openlibrary".into(),
        source_name: "Open Library".into(),
    }
}

fn change(book: u64, fields: Vec<FoundField>) -> DetailsChange {
    DetailsChange {
        book: BookId(book),
        title: "Frankenstein".into(),
        authors: vec!["Mary Shelley".into()],
        thumb: None,
        fields,
    }
}

fn kept(book: u64, reason: DetailsKept) -> KeptDetails {
    KeptDetails {
        book: BookId(book),
        title: "Walden".into(),
        reason,
    }
}

fn found() -> FoundDetails {
    let text = |t: &str| FoundValue::Text(t.into());
    FoundDetails {
        job: Some(JobId(1)),
        books: 6,
        changes: vec![
            change(
                1,
                vec![
                    field(DetailField::Description, text("A scientist.")),
                    field(DetailField::Isbn, text("9780141439471")),
                ],
            ),
            change(
                2,
                vec![field(
                    DetailField::Cover,
                    FoundValue::Cover {
                        file: PathBuf::from("/cache/found-covers/a.jpg"),
                        size: CoverSize {
                            width: 800,
                            height: 1200,
                        },
                    },
                )],
            ),
            change(
                3,
                vec![
                    field(DetailField::Description, text("A robot.")),
                    field(DetailField::Pages, FoundValue::Number(1307)),
                ],
            ),
            change(
                4,
                vec![
                    field(DetailField::Isbn, text("9780593135204")),
                    field(
                        DetailField::Genre,
                        FoundValue::Names(vec!["Fiction".into(), "Science".into()]),
                    ),
                ],
            ),
        ],
        kept: vec![
            kept(5, DetailsKept::NotFound),
            kept(6, DetailsKept::NoValues),
        ],
    }
}

#[test]
fn only_missing_details_and_small_cover_have_a_bulk_fetch() {
    assert_eq!(
        bulk_label(Check::MissingDetails),
        Some("Fetch missing details…")
    );
    assert_eq!(bulk_label(Check::SmallCover), Some("Find better covers…"));
    for check in Check::ALL {
        if !matches!(check, Check::MissingDetails | Check::SmallCover) {
            assert_eq!(bulk_label(check), None, "{check:?}");
        }
    }
}

#[test]
fn the_notice_counts_the_found_details_and_the_books_that_stay() {
    let job = Job {
        id: JobId(1),
        kind: JobKind::FetchDetails,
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
        "Fetching missing details · 3 of 6 books"
    );
    let found = found();
    assert_eq!(
        found_headline(&found),
        "Found 7 missing details for 4 of 6 books"
    );
    assert_eq!(
        found_detail(&found),
        "No source knows 1 book. No source has the missing fields of 1 book. Nothing changes until you review them."
    );
    let none = FoundDetails {
        changes: Vec::new(),
        ..found.clone()
    };
    assert_eq!(
        none_message(&none),
        "No source has the missing details of these 2 books."
    );
}

#[test]
fn the_review_ticks_every_field_and_saves_the_ticked_ones() {
    let mut run = FetchDetails {
        job: Some(JobId(1)),
        found: Some(found()),
        ..FetchDetails::default()
    };
    let pick = |book, field| FieldPick {
        book: BookId(book),
        field,
    };
    let isbn = pick(1, DetailField::Isbn);
    assert!(run.is_ticked(isbn));
    run.toggle(isbn);
    assert!(!run.is_ticked(isbn));
    assert_eq!(
        run.ticked(),
        [
            pick(1, DetailField::Description),
            pick(2, DetailField::Cover),
            pick(3, DetailField::Description),
            pick(3, DetailField::Pages),
            pick(4, DetailField::Isbn),
            pick(4, DetailField::Genre),
        ]
    );
    run.toggle(isbn);
    assert!(run.is_ticked(isbn));
    assert_eq!(run.ticked().len(), 7);
}

#[test]
fn the_review_says_what_it_saves() {
    assert_eq!(ticked_summary(6, 7), "6 of 7 details ticked");
    assert_eq!(apply_label(6), "Save 6 details");
    assert_eq!(apply_label(1), "Save 1 detail");
    assert_eq!(apply_label(0), "Save details");
    assert_eq!(
        review_subtitle(&found()),
        "7 missing details for 4 books · only the fields that the books have no value in. Nothing changes until you save."
    );
}

#[test]
fn the_toast_says_how_many_details_were_not_saved_and_why() {
    for (saved, changed_since, covers_gone, toast) in [
        (6, 0, 0, "Saved 6 details."),
        (
            5,
            1,
            0,
            "Saved 5 details. 1 detail was not saved: the field already has a value.",
        ),
        (
            4,
            2,
            0,
            "Saved 4 details. 2 details were not saved: the fields already have a value.",
        ),
        (
            5,
            0,
            1,
            "Saved 5 details. 1 cover could not be saved. Fetch it again.",
        ),
        (
            3,
            1,
            2,
            "Saved 3 details. 1 detail was not saved: the field already has a value. 2 covers could not be saved. Fetch them again.",
        ),
    ] {
        let applied = AppliedFound {
            saved,
            changed_since,
            covers_gone,
        };
        assert_eq!(applied_message(applied), toast);
    }
}

#[test]
fn a_found_value_reads_as_the_review_shows_it() {
    let found = found();
    let values: Vec<String> = found
        .changes
        .iter()
        .flat_map(|c| c.fields.iter().map(|f| value_text(&f.value)))
        .collect();
    assert_eq!(
        values,
        [
            "A scientist.",
            "9780141439471",
            "800\u{a0}×\u{a0}1,200",
            "A robot.",
            "1,307",
            "9780593135204",
            "Fiction, Science"
        ]
    );
    assert_eq!(field_label(DetailField::Pages), "Page count");
    assert_eq!(field_label(DetailField::Isbn), "ISBN");
    assert_eq!(field_label(DetailField::Genre), "Genres");
    assert_eq!(field_label(DetailField::Published), "Published date");
    assert_eq!(
        kept_reason(&DetailsKept::NoValues),
        "No source has the missing fields."
    );
    assert_eq!(
        kept_reason(&DetailsKept::NotFound),
        "No source knows this book."
    );
}

fn fetch_job(id: u64, kind: JobKind, state: ryn_api::JobState) -> Job {
    Job {
        id: JobId(id),
        kind,
        library: LibraryId("l".into()),
        state,
        done: 0,
        total: 6,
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

#[test]
fn fetch_missing_details_of_the_selection_waits_for_a_bulk_run_and_starts_the_details_run() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("l".into()));
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(3));
    assert!(state.fetch_details_target().is_some());
    assert_eq!(state.fetch_details_target(), state.selection_target());

    for kind in [JobKind::FindCovers, JobKind::FetchDetails] {
        state.library.extras.jobs = vec![fetch_job(1, kind, ryn_api::JobState::Running)];
        assert_eq!(state.fetch_details_target(), None, "{kind:?}");
    }

    state.library.extras.jobs = Vec::new();
    state.apply_fetch_started(fetch_job(
        2,
        JobKind::FetchDetails,
        ryn_api::JobState::Running,
    ));
    let run = state.details_here().expect("a run");
    assert_eq!(run.job, Some(JobId(2)));
    assert_eq!(run.library, Some(LibraryId("l".into())));
    let jobs = &state.library.extras.jobs;
    let here = state.library.current.as_ref();
    assert_eq!(run.running_in(jobs, here), jobs.first());
    assert_eq!(selection_line(), "From Open Library and Google Books");
}

#[test]
fn the_panel_shows_the_running_fetch_only_on_its_library() {
    let jobs = vec![fetch_job(
        5,
        JobKind::FetchDetails,
        ryn_api::JobState::Running,
    )];
    let run = FetchDetails::started(&jobs[0]);
    let here = LibraryId("l".into());
    assert_eq!(run.running_in(&jobs, Some(&here)), Some(&jobs[0]));
    assert_eq!(run.running_in(&jobs, Some(&LibraryId("m".into()))), None);
    assert_eq!(run.running_in(&jobs, None), None);
}

#[test]
fn a_running_fetch_of_covers_or_details_turns_the_bulk_buttons_off() {
    use ryn_api::JobState::{Done, Running};
    assert!(!bulk_blocked(&[]));
    assert!(bulk_blocked(&[fetch_job(
        1,
        JobKind::FetchDetails,
        Running
    )]));
    assert!(bulk_blocked(&[fetch_job(1, JobKind::FindCovers, Running)]));
    assert!(!bulk_blocked(&[fetch_job(1, JobKind::FindCovers, Done)]));
}

#[test]
fn a_run_of_another_library_turns_the_bulk_buttons_off_with_its_reason() {
    use crate::state::ViewState;
    use ryn_api::JobState::Running;
    let mut state = ViewState::default();
    state.library.libraries = ["l", "m"]
        .iter()
        .zip(["Kids", "Home"])
        .map(|(id, name)| ryn_api::LibraryInfo {
            id: LibraryId((*id).into()),
            name: name.into(),
            data_folder: PathBuf::from(id),
        })
        .collect();
    state.library.current = Some(LibraryId("m".into()));
    assert_eq!(state.bulk_blocked_tip(), None);

    state.library.extras.jobs = vec![fetch_job(1, JobKind::FetchDetails, Running)];
    assert!(bulk_blocked(&state.library.extras.jobs));
    assert_eq!(
        state.bulk_blocked_tip().as_deref(),
        Some("“Kids” is fetching missing details. One search runs at a time: wait until it ends.")
    );
    state.library.extras.jobs = vec![fetch_job(2, JobKind::FindCovers, Running)];
    assert_eq!(
        state.bulk_blocked_tip().as_deref(),
        Some("“Kids” is finding better covers. One search runs at a time: wait until it ends.")
    );

    state.library.current = Some(LibraryId("l".into()));
    assert!(bulk_blocked(&state.library.extras.jobs));
    assert_eq!(state.bulk_blocked_tip(), None);
}

const BUSY: &str = "Google Books is busy. Try again in a few minutes.";

#[test]
fn a_failed_book_names_the_source_and_what_to_do() {
    assert_eq!(kept_reason(&DetailsKept::Failed(BUSY.into())), BUSY);
    let found = FoundDetails {
        kept: vec![
            kept(5, DetailsKept::NotFound),
            kept(6, DetailsKept::Failed(BUSY.into())),
            kept(7, DetailsKept::Failed(BUSY.into())),
        ],
        ..found()
    };
    assert_eq!(
        found_detail(&found),
        format!(
            "No source knows 1 book. The sources did not answer for 2 books. {BUSY} \
             Nothing changes until you review them."
        )
    );
}

#[test]
fn a_run_that_found_nothing_says_why() {
    let not_found = FoundDetails {
        books: 3,
        kept: vec![
            kept(1, DetailsKept::NotFound),
            kept(2, DetailsKept::NotFound),
            kept(3, DetailsKept::Failed(BUSY.into())),
        ],
        ..FoundDetails::default()
    };
    assert_eq!(
        none_message(&not_found),
        "No source has the missing details of these 3 books."
    );
    assert_eq!(
        none_detail(&not_found),
        format!(
            "No source knows 2 books. The sources did not answer for 1 book. {BUSY} \
             Nothing in the library changed."
        )
    );
    let failed = FoundDetails {
        books: 2,
        kept: vec![
            kept(1, DetailsKept::Failed(BUSY.into())),
            kept(2, DetailsKept::Failed(BUSY.into())),
        ],
        ..FoundDetails::default()
    };
    assert_eq!(
        none_message(&failed),
        "The sources did not answer for these 2 books."
    );
    assert_eq!(
        none_detail(&failed),
        format!("{BUSY} Nothing in the library changed.")
    );
    assert_eq!(
        none_message(&FoundDetails::default()),
        "No source has the missing details of these 0 books.",
        "no source failed"
    );
}

#[test]
fn a_found_cover_lower_than_small_cover_has_a_warning() {
    let cover = |height| FoundValue::Cover {
        file: PathBuf::from("/cache/found-covers/a.jpg"),
        size: CoverSize { width: 360, height },
    };
    assert_eq!(
        small_cover_warning(&cover(665)).as_deref(),
        Some("Lower than 870 pixels: Clean up lists it under Small cover.")
    );
    assert_eq!(small_cover_warning(&cover(870)), None);
    assert_eq!(small_cover_warning(&FoundValue::Number(300)), None);
}

fn library(id: &str) -> LibraryId {
    LibraryId(id.into())
}

fn found_covers() -> ryn_api::FoundCovers {
    let size = CoverSize {
        width: 781,
        height: 1200,
    };
    ryn_api::FoundCovers {
        job: Some(JobId(1)),
        books: 1,
        changes: vec![ryn_api::CoverChange {
            book: BookId(1),
            title: "Persuasion".into(),
            authors: vec!["Jane Austen".into()],
            current: None,
            current_size: None,
            found: PathBuf::from("/cache/found-covers/a.jpg"),
            found_size: size,
            source: "openlibrary".into(),
            source_name: "Open Library".into(),
        }],
        kept: Vec::new(),
    }
}

fn ended_runs_in_l() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library("l"));
    let ended = |kind| fetch_job(1, kind, ryn_api::JobState::Done);
    *state.details_of(&library("l")) = FetchDetails {
        found: Some(found()),
        ..FetchDetails::started(&ended(JobKind::FetchDetails))
    };
    *state.covers_of(&library("l")) = FindCovers {
        found: Some(found_covers()),
        ..FindCovers::started(&ended(JobKind::FindCovers))
    };
    state
}

#[test]
fn a_run_of_another_library_leaves_what_this_library_found() {
    for kind in [JobKind::FetchDetails, JobKind::FindCovers] {
        let running = Job {
            library: library("m"),
            ..fetch_job(2, kind, ryn_api::JobState::Running)
        };
        let mut state = ended_runs_in_l();
        state.apply_fetch_started(running.clone());
        assert_eq!(state.details_here().unwrap().found, Some(found()));
        assert_eq!(state.covers_here().unwrap().found, Some(found_covers()));

        let _ = state.choose_library(library("m"));
        let jobs = std::slice::from_ref(&running);
        let here = library("m");
        let shown = match kind {
            JobKind::FindCovers => state.covers_here().unwrap().running_in(jobs, Some(&here)),
            _ => state.details_here().unwrap().running_in(jobs, Some(&here)),
        };
        assert_eq!(shown, Some(&running));
        assert!(!state.details_here().unwrap().shows_found(Some(&here)));

        let _ = state.choose_library(library("l"));
        let here = library("l");
        assert!(state.details_here().unwrap().shows_found(Some(&here)));
        assert!(state.covers_here().unwrap().shows_found(Some(&here)));
    }
}

#[test]
fn each_start_asks_before_it_replaces_what_the_same_library_found() {
    let target = |id: &str| SelectionTarget {
        library: library(id),
        books: vec![BookId(1)],
    };
    let details = "Replace the details that you did not review?";
    let covers = "Replace the covers that you did not review?";
    for (start, title) in [
        (
            BulkStart::Check(library("l"), Check::MissingDetails),
            details,
        ),
        (BulkStart::Details(target("l")), details),
        (BulkStart::Check(library("l"), Check::SmallCover), covers),
        (BulkStart::Covers(target("l")), covers),
    ] {
        let mut state = ended_runs_in_l();
        assert_eq!(state.begin_bulk(start.clone()), None, "{start:?}");
        let asked = state.replace_found.as_ref().expect("a question");
        assert_eq!(asked.title(), title);
        assert!(state.shows_sheet_over_screen());
        assert_eq!(state.confirm_replace_found(), Some(start));
        assert_eq!(state.replace_found, None);
    }

    let mut state = ended_runs_in_l();
    state.begin_bulk(BulkStart::Details(target("l")));
    assert_eq!(
        state.replace_found.as_ref().map(ReplaceFound::text),
        Some(
            "The last search found 7 missing details that are not in the library yet. \
             If you search again, you can no longer review them."
                .to_owned()
        )
    );
    let _ = state.choose_library(library("m"));
    assert_eq!(state.replace_found, None, "a switch of the library");
    state.begin_bulk(BulkStart::Covers(target("l")));
    assert_eq!(
        state.replace_found.as_ref().map(ReplaceFound::text),
        Some(
            "The last search found 1 better cover that is not in the library yet. \
             If you search again, you can no longer review it."
                .to_owned()
        )
    );
}

#[test]
fn a_start_that_replaces_nothing_asks_nothing() {
    let mut state = ended_runs_in_l();
    let elsewhere = BulkStart::Check(library("m"), Check::MissingDetails);
    assert_eq!(state.begin_bulk(elsewhere.clone()), Some(elsewhere));

    *state.details_of(&library("l")) = FetchDetails {
        found: Some(FoundDetails::default()),
        ..FetchDetails::default()
    };
    *state.covers_of(&library("l")) = FindCovers::default();
    for check in [Check::MissingDetails, Check::SmallCover] {
        let start = BulkStart::Check(library("l"), check);
        assert_eq!(state.begin_bulk(start.clone()), Some(start));
    }
    assert_eq!(state.replace_found, None);
}
