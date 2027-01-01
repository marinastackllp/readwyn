use ryn_api::test_book_rows::book_row;
use std::path::PathBuf;

use ryn_api::health::MatchStrength;
use ryn_api::{BookRow, Timestamp};

use super::*;

#[test]
fn a_small_cover_has_fetch_a_cover_and_missing_details_has_fetch_metadata() {
    assert_eq!(
        finding_edits(Check::SmallCover),
        [
            (EditFrom::FetchCover, "Fetch a cover"),
            (EditFrom::Plain, "Edit details")
        ]
    );
    assert_eq!(
        finding_edits(Check::MissingDetails),
        [
            (EditFrom::FetchMetadata, "Fetch details"),
            (EditFrom::Plain, "Edit details")
        ]
    );
    assert_eq!(
        finding_edits(Check::InvalidIsbn),
        [(EditFrom::Plain, "Edit details")]
    );
    assert!(finding_edits(Check::Case).is_empty());
}

pub(super) fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        authors: vec!["Jane Austen".into()],
        date_added: Timestamp::parse_rfc3339("2025-06-14T10:00:00Z").unwrap(),
        ..book_row(id, title)
    }
}

fn found(can_add_to: bool) -> AddMatch {
    AddMatch {
        path: PathBuf::from("/in/Persuasion.epub"),
        title: "Persuasion".into(),
        authors: vec!["Jane Austen".into()],
        format: Format::Epub,
        book: BookRow {
            formats: vec![if can_add_to {
                Format::Mobi
            } else {
                Format::Epub
            }],
            ..row(4, "Persuasion")
        },
        strength: MatchStrength::SameEdition,
        can_add_to,
    }
}

#[test]
fn the_review_offers_add_to_that_book_only_for_a_new_format() {
    let review = AddReview::new(
        vec![found(true), found(false)],
        3,
        LibraryId("home".into()),
        false,
    );
    assert_eq!(review.title(), "2 books look like books you have");
    assert_eq!(
        review.line(),
        "3 other books are in. Choose what to do with each of these files."
    );
    assert_eq!(
        review.actions,
        vec![AddAction::AddTo { book: BookId(4) }, AddAction::Skip]
    );
    assert_eq!(review.summary(), "1 to add · 1 to skip");
    assert_eq!(review.apply_label(), "Add 1 file");
    let labels: Vec<&str> = add_actions(&found(true)).iter().map(|(_, l)| *l).collect();
    assert_eq!(
        labels,
        vec!["Add to that book", "Add as a new book", "Skip"]
    );
    assert_eq!(add_actions(&found(false)).len(), 2);
    assert_eq!(
        add_note(&found(false)).as_deref(),
        Some("That book has an EPUB already, so this file cannot be added to it.")
    );
    assert_eq!(
        match_line(&found(true)),
        "MOBI · added 14\u{a0}Jun\u{a0}2025"
    );
    let skipped = AddReview::new(vec![found(false)], 0, LibraryId("home".into()), false);
    assert_eq!(skipped.title(), "1 book looks like a book you have");
    assert_eq!(skipped.apply_label(), "Done");
}

fn middlemarch() -> DuplicateBook {
    DuplicateBook {
        row: BookRow {
            formats: vec![Format::Epub, Format::Mobi],
            status: Some(ryn_api::ReadingStatus::CurrentlyReading),
            percent_read: Some(42.0),
            shelves: vec!["Classics".into(), "Book club".into()],
            highlights: 22,
            ..row(1, "Middlemarch")
        },
        size: 1_800_000,
    }
}

#[test]
fn a_duplicate_book_shows_its_facts() {
    assert_eq!(
        book_facts(&middlemarch()),
        [
            ("Formats", "EPUB, MOBI".to_owned()),
            ("Size", "1.8 MB".to_owned()),
            ("Added", "14\u{a0}Jun\u{a0}2025".to_owned()),
            ("Status", "Reading · 42%".to_owned()),
            ("Highlights", "22".to_owned()),
            ("Shelves", "Classics, Book club".to_owned()),
        ]
    );
    let bare = DuplicateBook {
        row: row(2, "Jane Eyre"),
        size: 1_100_000,
    };
    assert_eq!(
        book_facts(&bare)[3..],
        [
            ("Status", "—".to_owned()),
            ("Highlights", "0".to_owned()),
            ("Shelves", "—".to_owned()),
        ]
    );
}

#[test]
fn a_book_at_0_percent_shows_no_percent() {
    let mut book = middlemarch();
    book.row.percent_read = Some(0.0);
    assert_eq!(book_facts(&book)[3], ("Status", "Reading".to_owned()));
}

#[test]
fn the_books_of_the_merge_sheet_show_what_tells_the_copies_apart() {
    assert_eq!(
        keep_facts(&middlemarch()),
        [
            ("Formats", "EPUB, MOBI".to_owned()),
            ("Added", "14\u{a0}Jun\u{a0}2025".to_owned()),
            ("Highlights", "22".to_owned()),
        ]
    );
}

fn merge_of(copies: u64) -> MergeSheet {
    MergeSheet::new(DuplicateGroup {
        strength: MatchStrength::SameEdition,
        reason: "ISBN 9780141439549".into(),
        books: (1..=copies)
            .map(|id| DuplicateBook {
                row: row(id, "Middlemarch"),
                size: 1_600_000,
            })
            .collect(),
    })
}

#[test]
fn the_merge_sheet_says_how_many_books_go() {
    assert_eq!(merge_of(2).title(), "Combine 2 copies");
    assert_eq!(
        merge_of(2).line(),
        "Middlemarch · Same edition. Choose the book to keep. It gets the files and the reading \
         data of the other book, and the other book is removed."
    );
    assert_eq!(merge_of(4).title(), "Combine 4 copies");
    assert_eq!(
        merge_of(4).line(),
        "Middlemarch · Same edition. Choose the book to keep. It gets the files and the reading \
         data of the other books, and the other books are removed."
    );
}

#[test]
fn the_merge_sheet_ticks_the_first_file_of_each_format_until_the_user_chooses() {
    let format = |format, books: &[u64]| ryn_api::health::MergeFormat {
        format,
        files: books
            .iter()
            .map(|id| ryn_api::health::MergeFile {
                book: BookId(*id),
                size: 1_600_000,
                added: None,
            })
            .collect(),
    };
    let mut sheet = merge_of(2);
    assert_eq!(sheet.chosen(Format::Epub), None, "before the plan loads");
    sheet.plan = Some(MergePlan {
        formats: vec![format(Format::Mobi, &[2]), format(Format::Epub, &[1, 2])],
        ..plan()
    });
    assert_eq!(sheet.chosen(Format::Epub), Some(BookId(1)));
    assert_eq!(sheet.chosen(Format::Mobi), Some(BookId(2)));
    sheet.choose(Format::Epub, BookId(2));
    assert_eq!(sheet.chosen(Format::Epub), Some(BookId(2)));
    assert_eq!(sheet.merge().files, [(Format::Epub, BookId(2))]);
    sheet.choose(Format::Epub, BookId(1));
    assert_eq!(sheet.merge().files, [(Format::Epub, BookId(1))]);
}

#[test]
fn the_list_and_the_line_of_the_merge_sheet_follow_the_choice_of_the_progress() {
    let (kept, other) = (BookId(1), BookId(2));
    let of = |book, percent| ryn_api::health::BookProgress { book, percent };
    let mut sheet = merge_of(2);
    assert_eq!(sheet.chosen_progress(), None, "before the plan loads");
    sheet.plan = Some(MergePlan {
        reading: vec![ReadingData::Progress, ReadingData::TimeRead],
        ..plan()
    });
    sheet.progress = Some(other);
    assert_eq!(sheet.merge().progress, None, "a plan without the choice");

    sheet.progress = None;
    let plan = sheet.plan.as_mut().unwrap();
    plan.progress = Some(ryn_api::health::ProgressChoice {
        books: vec![of(kept, 0.4), of(other, 59.9)],
        likely: other,
    });
    let plan = plan.clone();
    let shown = |sheet: &MergeSheet| {
        let chosen = sheet.chosen_progress();
        assert_eq!(sheet.merge().progress, chosen);
        let rows = plan_rows(&plan, chosen);
        (chosen, rows[0].1.clone(), stay_line(&plan, chosen))
    };
    let other_line = "The status, the rating, and the review of the kept book stay.";
    let of_other = (Some(other), "Progress, Time read".to_owned(), other_line);
    assert_eq!(shown(&sheet), of_other, "the likely one is selected first");
    sheet.progress = Some(kept);
    let own_line = "The status, the progress, the rating, and the review of the kept book stay.";
    let own = (Some(kept), "Time read".to_owned(), own_line);
    assert_eq!(shown(&sheet), own);
    sheet.progress = Some(other);
    assert_eq!(shown(&sheet), of_other);

    assert_eq!(progress_name(0.4), "Progress: 0%");
    assert_eq!(progress_name(59.9), "Progress: 59%");
    assert_eq!(
        progress_line(0.4),
        "The kept book is at 0%, and another book is further. Choose the progress to keep."
    );
}

#[test]
fn a_file_of_the_merge_sheet_shows_its_size_and_its_day() {
    let added = Timestamp::parse_rfc3339("2026-10-03T10:00:00Z").unwrap();
    assert_eq!(
        file_line(1_800_000, Some(added)),
        "1.8 MB · added 3\u{a0}Oct\u{a0}2026"
    );
    assert_eq!(file_line(1_800_000, None), "1.8 MB");
}

#[test]
fn the_duplicates_say_when_the_list_is_cut() {
    let health = |duplicate_count, shown| LibraryHealth {
        duplicate_count,
        duplicates: (0..shown).map(|_| merge_of(2).group).collect(),
        ..LibraryHealth::default()
    };
    assert_eq!(
        duplicates_intro(&health(0, 0)),
        "No books look like the same book."
    );
    let all = "These books look like the same book. Combine them into one, or mark them as not \
               duplicates.";
    assert_eq!(duplicates_intro(&health(3, 3)), all);
    assert_eq!(
        duplicates_intro(&health(1204, 3)),
        format!("{all} The first 3 of 1,204 groups show.")
    );
}

#[test]
fn the_checks_come_in_their_groups() {
    let groups: Vec<(&str, Vec<&str>)> = check_groups()
        .into_iter()
        .map(|(group, checks)| {
            (
                group.label(),
                checks.into_iter().map(Check::label).collect(),
            )
        })
        .collect();
    assert_eq!(
        groups,
        [
            (
                "Details",
                vec!["Missing details", "Small cover", "Invalid ISBN"]
            ),
            (
                "Series",
                vec![
                    "Gap in a series",
                    "Same number twice",
                    "Series order",
                    "Series in the title"
                ]
            ),
            ("Names", vec!["Capitalisation", "One author, two spellings"]),
            (
                "Files",
                vec!["Did not convert", "Converted in part", "Broken EPUB", "DRM"]
            ),
        ]
    );
}

fn change(field: ryn_api::health::FixField, before: &str, after: &str) -> FixChange {
    FixChange {
        book: BookId(1),
        title: "The Hobbit".into(),
        field,
        before: before.into(),
        after: after.into(),
        authors: Vec::new(),
        series: None,
    }
}

#[test]
fn a_fix_saves_only_its_ticked_changes() {
    use ryn_api::health::FixField::{Authors, Title};
    let title = change(Title, "THE HOBBIT", "The Hobbit");
    let author = change(Authors, "J.R.R. TOLKIEN", "J.R.R. Tolkien");
    let mut sheet = FixSheet::new(FixRequest::Case { book: None });
    assert_eq!((sheet.count(), sheet.ticked()), (0, Vec::new()));
    sheet.preview = Some(FixPreview {
        changes: vec![title.clone(), author.clone()],
        ..FixPreview::default()
    });
    assert_eq!(sheet.ticked(), [title.clone(), author.clone()]);
    sheet.toggle(1);
    assert_eq!(sheet.ticked(), std::slice::from_ref(&title));
    assert_eq!(sheet.count(), 2, "the line still counts every change");
    sheet.toggle(1);
    assert_eq!(sheet.ticked(), [title, author]);
    assert_eq!(save_label(2), "Save 2 changes");
    assert_eq!(save_label(1), "Save 1 change");
    assert_eq!(save_label(0), "Save");
}

#[test]
fn save_does_not_send_the_change_that_the_user_took_out() {
    use ryn_api::health::FixField::Title;
    let changes = vec![
        change(Title, "THE HOBBIT", "The Hobbit"),
        change(Title, "DUNE", "Dune"),
    ];
    let mut state = ViewState::default();
    assert!(!state.health.toggle_fix_change(0), "no fix shows");
    state.library.current = Some(LibraryId("home".into()));
    let mut sheet = FixSheet::new(FixRequest::Case { book: None });
    sheet.preview = Some(FixPreview {
        changes: changes.clone(),
        ..FixPreview::default()
    });
    state.health.sheet = Some(HealthSheet::Fix(sheet));
    assert!(state.health.toggle_fix_change(0));
    let save = state.apply_fix_request().expect("Save sends the preview");
    assert_eq!(save.changes, changes[1..]);
}

#[test]
fn a_change_names_its_field_and_a_change_to_one_name_names_its_book() {
    use ryn_api::health::FixField::Authors;
    let author = change(Authors, "Tolkien, J.R.R.", "J. R. R. Tolkien");
    let case = FixRequest::Case { book: None };
    let one_name = FixRequest::OneName {
        book: BookId(1),
        keep: None,
    };
    assert_eq!(change_kind(&case, &author), "Author");
    assert_eq!(change_kind(&one_name, &author), "The Hobbit");
    assert_eq!(fix_heading(&case).0, "Fix case");
    assert_eq!(fix_heading(&one_name).0, "Use one name");
    let series = FixRequest::MoveToSeries { book: None };
    assert_eq!(fix_heading(&series).0, "Move to series");
}

#[test]
fn a_click_on_a_field_that_counts_takes_it_out_or_puts_it_in_its_place() {
    use DetailField::{Cover, Description, Isbn, Pages};
    assert_eq!(
        toggle_field(&[Cover, Description, Pages], Cover),
        [Description, Pages]
    );
    assert_eq!(
        toggle_field(&[Cover, Pages], Isbn),
        [Cover, Isbn, Pages],
        "in the order of the panel"
    );
}

#[test]
fn the_line_of_small_cover_counts_the_books_without_a_taller_cover() {
    let findings = |total: u32, ignored, settled| Findings {
        check: Check::SmallCover,
        findings: (0..total)
            .map(|i| ryn_api::health::Finding {
                row: row(u64::from(i), "Emma"),
                detail: "The cover is 500 pixels high".into(),
            })
            .collect(),
        total,
        ignored,
        settled,
        ignored_findings: Vec::new(),
    };
    assert_eq!(
        findings_line(Check::SmallCover, &findings(12, 2, 3), 0),
        "12 findings. 2 ignored. 3 books have no taller cover."
    );
    assert_eq!(
        findings_line(Check::SmallCover, &findings(0, 0, 1), 0),
        "Nothing to fix. 1 book has no taller cover."
    );
    assert_eq!(
        findings_line(Check::SmallCover, &findings(2, 0, 0), 0),
        "2 findings."
    );
    let cut = Findings {
        total: 1204,
        ..findings(12, 0, 0)
    };
    assert_eq!(
        findings_line(Check::SmallCover, &cut, 0),
        "1,204 findings. The first 12 show."
    );
    assert_eq!(
        findings_line(Check::MissingDetails, &findings(6, 2, 0), 0),
        "6 books have no value in a field that counts. 2 ignored."
    );
}

fn none(check: Check) -> Findings {
    Findings {
        check,
        findings: Vec::new(),
        total: 0,
        ignored: 0,
        settled: 0,
        ignored_findings: Vec::new(),
    }
}

#[test]
fn a_check_of_files_without_findings_says_nothing_to_fix_only_once_every_file_is_read() {
    for check in [Check::SmallCover, Check::BrokenEpub, Check::Drm] {
        assert_eq!(
            findings_line(check, &none(check), 66),
            "Nothing found in the files read so far.",
            "{check:?}"
        );
        assert_eq!(
            findings_line(check, &none(check), 0),
            "Nothing to fix.",
            "{check:?}"
        );
    }
    for check in [Check::DidNotConvert, Check::Case, Check::MissingDetails] {
        assert_eq!(
            findings_line(check, &none(check), 66),
            "Nothing to fix.",
            "{check:?}"
        );
    }
    let mut ignored = none(Check::SmallCover);
    ignored.ignored = 2;
    ignored.settled = 1;
    assert_eq!(
        findings_line(Check::SmallCover, &ignored, 66),
        "Nothing found in the files read so far. 2 ignored. 1 book has no taller cover."
    );
    let mut found = none(Check::BrokenEpub);
    found.total = 3;
    let line = findings_line(Check::BrokenEpub, &found, 66);
    assert!(line.starts_with("3 findings."), "{line}");
}

#[test]
fn a_file_of_the_review_names_its_title_its_format_and_the_authors_of_its_match() {
    let mut m = found(true);
    m.book.authors = vec!["Jane Austen".into(), "Ann Radcliffe".into()];
    assert_eq!(match_title(&m), "“Persuasion”");
    assert_eq!(match_format(&m), "· EPUB · looks like a book you have:");
    assert_eq!(match_authors(&m), "by Jane Austen, Ann Radcliffe");
    assert_eq!(
        authors_text(&["Jane Austen".into(), "Ann Radcliffe".into()]),
        "Jane Austen, Ann Radcliffe"
    );
    assert_eq!(authors_text(&[]), "");
}

fn plan() -> MergePlan {
    MergePlan {
        keep: BookId(1),
        formats: Vec::new(),
        shelves: Vec::new(),
        reads: 0,
        highlights: 0,
        identifiers: Vec::new(),
        reading: Vec::new(),
        progress: None,
    }
}

#[test]
fn the_merge_sheet_names_only_what_the_kept_book_gets() {
    assert_eq!(plan_rows(&plan(), None), []);
    let everything = MergePlan {
        shelves: vec!["Victorian".into(), "Favourites".into()],
        reads: 1,
        highlights: 3,
        identifiers: ["isbn", "goodreads", "openlibrary", "google", "uri"]
            .map(str::to_owned)
            .to_vec(),
        reading: vec![
            ReadingData::Status,
            ReadingData::Progress,
            ReadingData::Rating,
            ReadingData::Review,
            ReadingData::Bookmarks,
            ReadingData::TimeRead,
        ],
        ..plan()
    };
    let rows = |rows: &[(&'static str, &str)]| -> Vec<(&'static str, String)> {
        rows.iter().map(|(l, v)| (*l, (*v).to_owned())).collect()
    };
    assert_eq!(
        plan_rows(&everything, None),
        rows(&[
            ("Shelves", "Victorian, Favourites"),
            ("Reads", "1 read"),
            ("Highlights", "3 highlights and notes"),
            (
                "Identifiers",
                "ISBN, Goodreads, Open Library, Google Books, uri"
            ),
            (
                "Reading data",
                "Status, Progress, Rating, Review, Bookmarks, Time read"
            ),
        ])
    );
}
