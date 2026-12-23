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

/// The run of `HealthMissingReview.dc.html`: 7 details for 4 of 6 books.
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
    assert_eq!(run.ticked().len(), 7);
    let isbn = FieldPick {
        book: BookId(1),
        field: DetailField::Isbn,
    };
    run.toggle(isbn);
    assert!(!run.is_ticked(isbn));
    assert_eq!(run.ticked().len(), 6);
    assert_eq!(ticked_summary(6, 7), "6 of 7 details ticked");
    assert_eq!(apply_label(6), "Save 6 details");
    assert_eq!(apply_label(1), "Save 1 detail");
    assert_eq!(apply_label(0), "Save details");
    assert_eq!(
        review_subtitle(run.found.as_ref().unwrap()),
        "7 missing details for 4 books · only the fields that the books have no value in. Nothing changes until you save."
    );
    assert_eq!(applied_message(6, 6), "Saved 6 details.");
    assert_eq!(
        applied_message(5, 6),
        "Saved 5 details. 1 field got a value since the fetch and keeps it."
    );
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

/// "Fetch missing details…" of the "…" menu of the selection bar
/// (`LibrarySelectFetch.dc.html`) takes the selected books of the library. It waits while a
/// run of either bulk fetch goes on in any library, as "Find better covers…": the window
/// keeps one run of each fetch. Its job is the run of "Fetch missing details", with the
/// notice and the review of that run.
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
    assert_eq!(state.fetch_details.job, Some(JobId(2)));
    assert_eq!(state.fetch_details.library, Some(LibraryId("l".into())));
    let jobs = &state.library.extras.jobs;
    let here = state.library.current.as_ref();
    assert_eq!(state.fetch_details.running_in(jobs, here), jobs.first());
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

/// A run of library "l" turns the bulk buttons of library "m" off too, and "m" shows no notice
/// of it: the tooltip of the button names the run and its library. The library of the run
/// shows the notice of the run, so its button has no tooltip.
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

/// `HealthMissingNone.dc.html`: the run found no value, and the notice says why.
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
