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

fn row(id: u64, title: &str, formats: Vec<Format>) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec!["Jane Austen".into()],
        series: None,
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp::parse_rfc3339("2025-06-14T10:00:00Z").unwrap(),
        languages: Vec::new(),
        formats,
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 22,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

fn found(can_add_to: bool) -> AddMatch {
    AddMatch {
        path: PathBuf::from("/in/Persuasion.epub"),
        title: "Persuasion".into(),
        authors: vec!["Jane Austen".into()],
        format: Format::Epub,
        book: row(
            4,
            "Persuasion",
            if can_add_to {
                vec![Format::Mobi]
            } else {
                vec![Format::Epub]
            },
        ),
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

#[test]
fn a_duplicate_book_shows_its_facts() {
    let mut book = DuplicateBook {
        row: row(1, "Middlemarch", vec![Format::Epub, Format::Mobi]),
        size: 1_800_000,
    };
    book.row.status = Some(ryn_api::ReadingStatus::CurrentlyReading);
    book.row.percent_read = Some(42.0);
    book.row.shelves = vec!["Classics".into(), "Book club".into()];
    let facts = book_facts(&book);
    assert_eq!(
        facts,
        vec![
            ("Formats", "EPUB, MOBI".to_owned()),
            ("Size", "1.8 MB".to_owned()),
            ("Added", "14\u{a0}Jun\u{a0}2025".to_owned()),
            ("Status", "Reading · 42%".to_owned()),
            ("Highlights", "22".to_owned()),
            ("Shelves", "Classics, Book club".to_owned()),
        ]
    );
}

#[test]
fn the_checks_come_in_their_groups() {
    let groups = check_groups();
    let names: Vec<&str> = groups.iter().map(|(g, _)| g.label()).collect();
    assert_eq!(names, vec!["Details", "Series", "Names", "Files"]);
    assert_eq!(groups[1].1.len(), 4);
}

#[test]
fn a_fix_counts_its_ticked_changes() {
    let change = |field| FixChange {
        book: BookId(1),
        title: "MIDDLEMARCH".into(),
        field,
        before: "MIDDLEMARCH".into(),
        after: "Middlemarch".into(),
        authors: Vec::new(),
        series: None,
    };
    let mut sheet = FixSheet::new(FixRequest::Case { book: None });
    sheet.preview = Some(FixPreview {
        changes: vec![
            change(ryn_api::health::FixField::Title),
            change(ryn_api::health::FixField::Authors),
        ],
        ..FixPreview::default()
    });
    sheet.toggle(1);
    assert_eq!(sheet.ticked().len(), 1);
    assert_eq!(save_label(sheet.ticked().len()), "Save 1 change");
    assert_eq!(fix_heading(&sheet.request).0, "Fix case");
    assert_eq!(
        toggle_field(&DetailField::DEFAULT, DetailField::Cover),
        vec![
            DetailField::Description,
            DetailField::Isbn,
            DetailField::Genre,
            DetailField::Pages
        ]
    );
}

#[test]
fn the_line_of_small_cover_counts_the_books_without_a_taller_cover() {
    let findings = |total: u32, ignored, settled| Findings {
        check: Check::SmallCover,
        findings: (0..total)
            .map(|i| ryn_api::health::Finding {
                row: row(u64::from(i), "Emma", vec![Format::Epub]),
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

/// While files are not read, a check that reads the files and found nothing never says
/// "Nothing to fix.": the files that it did not read can still have findings
/// (`HealthChecksNotRead.dc.html`).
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
    // A check that reads no files says "Nothing to fix." while files are not read.
    for check in [Check::DidNotConvert, Check::Case, Check::MissingDetails] {
        assert_eq!(
            findings_line(check, &none(check), 66),
            "Nothing to fix.",
            "{check:?}"
        );
    }
    // The ignored findings and the settled covers still follow.
    let mut ignored = none(Check::SmallCover);
    ignored.ignored = 2;
    ignored.settled = 1;
    assert_eq!(
        findings_line(Check::SmallCover, &ignored, 66),
        "Nothing found in the files read so far. 2 ignored. 1 book has no taller cover."
    );
    // A check with findings counts them, whatever is not read.
    let mut found = none(Check::BrokenEpub);
    found.total = 3;
    let line = findings_line(Check::BrokenEpub, &found, 66);
    assert!(line.starts_with("3 findings."), "{line}");
}

#[test]
fn fetch_a_cover_without_a_taller_cover_says_that_the_book_leaves_the_check() {
    assert_eq!(
        no_taller_cover(),
        "No taller cover on Open Library or Google Books. This book leaves Small cover until its cover changes."
    );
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

#[test]
fn the_kept_book_gets_the_reading_data_that_the_plan_names() {
    let plan = MergePlan {
        keep: BookId(1),
        formats: Vec::new(),
        shelves: Vec::new(),
        reads: 0,
        highlights: 0,
        identifiers: Vec::new(),
        reading: vec![ReadingData::Rating, ReadingData::Review],
    };
    assert_eq!(
        plan_rows(&plan),
        [("Reading data", "Rating, Review".to_owned())]
    );
}
