//! Library health: the review of "Add books", the duplicates panel, the merge, and the
//! fixes.

#[path = "../support/mod.rs"]
mod support;

use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::health::{
    AddAction, AddChoice, BookMerge, Check, FixField, FixRequest, MatchStrength, ReadingData,
};
use ryn_api::{
    BookEdit, BookId, BookQuery, ErrorKind, Format, HighlightColor, LibraryId, NewHighlight,
    ReadingStatus,
};
use ryn_fixtures::books::{self, BookSpec, MobiCompression};
use support::Env;

/// A text of `count` words that does not repeat in runs.
fn prose(seed: u64, count: usize) -> Vec<String> {
    const WORDS: [&str; 24] = [
        "river", "lamp", "stone", "quiet", "window", "harbour", "letter", "winter", "garden",
        "violin", "orchard", "silver", "candle", "meadow", "anchor", "thread", "mirror", "lantern",
        "valley", "feather", "copper", "willow", "ember", "compass",
    ];
    let mut state = seed;
    let words: Vec<&str> = (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            WORDS[(state >> 33) as usize % WORDS.len()]
        })
        .collect();
    words.chunks(100).map(|c| c.join(" ")).collect()
}

fn spec(title: &str, author: &str, seed: u64) -> BookSpec {
    let mut spec = BookSpec::new(title, author);
    let body = prose(seed, 6_000);
    spec.chapters = body.chunks(10).map(<[String]>::to_vec).collect();
    spec
}

fn library(env: &Env) -> LibraryId {
    env.core.create_library("Home").unwrap().id
}

fn add(env: &Env, lib: &LibraryId, name: &str, bytes: &[u8]) -> ryn_api::AddReport {
    let path = env.file(name, bytes);
    env.core.add_books(lib, &[path]).unwrap()
}

fn added(env: &Env, lib: &LibraryId, name: &str, spec: &BookSpec) -> BookId {
    let report = add(env, lib, name, &books::epub(spec));
    assert!(report.review.is_empty(), "{report:?}");
    report.added[0]
}

fn count(env: &Env, lib: &LibraryId) -> usize {
    env.core
        .list_books(lib, &BookQuery::default())
        .unwrap()
        .len()
}

#[test]
fn an_epub_whose_isbn_matches_a_stored_book_waits_for_the_review_as_same_edition() {
    let env = Env::new();
    let lib = library(&env);
    let mut dune = spec("Dune", "Frank Herbert", 1);
    dune.isbn = Some("9780441013593".into());
    let stored = added(&env, &lib, "dune.epub", &dune);
    let mut other = spec("Dune (40th Anniversary Edition)", "Herbert, Frank", 2);
    other.isbn = Some("978-0-441-01359-3".into());
    let report = add(&env, &lib, "dune-40th.epub", &books::epub(&other));
    assert!(report.added.is_empty(), "the file waits for the review");
    assert_eq!(report.review.len(), 1);
    let review = &report.review[0];
    assert_eq!(review.strength, MatchStrength::SameEdition);
    assert_eq!(review.strength.label(), "Same edition");
    assert_eq!(review.book.id, stored);
    assert_eq!(review.book.title, "Dune");
    assert_eq!(review.title, "Dune (40th Anniversary Edition)");
    assert_eq!(review.format, Format::Epub);
    assert!(!review.can_add_to, "the book has an EPUB already");
    assert_eq!(count(&env, &lib), 1);
    let report = env
        .core
        .add_reviewed(
            &lib,
            &[AddChoice {
                path: review.path.clone(),
                action: AddAction::NewBook,
            }],
        )
        .unwrap();
    assert_eq!(report.added.len(), 1);
    assert!(report.review.is_empty());
    assert_eq!(count(&env, &lib), 2);
}

#[test]
fn a_mobi_of_a_stored_book_can_be_added_to_that_book() {
    let env = Env::new();
    let lib = library(&env);
    let mut dune = spec("Dune", "Frank Herbert", 1);
    dune.isbn = Some("9780441013593".into());
    let stored = added(&env, &lib, "dune.epub", &dune);
    let report = add(
        &env,
        &lib,
        "dune.mobi",
        &books::mobi(&dune, MobiCompression::PalmDoc),
    );
    let review = &report.review[0];
    assert_eq!(review.strength, MatchStrength::SameEdition);
    assert!(review.can_add_to);
    let path: PathBuf = review.path.clone();
    let report = env
        .core
        .add_reviewed(
            &lib,
            &[AddChoice {
                path,
                action: AddAction::AddTo { book: stored },
            }],
        )
        .unwrap();
    assert!(report.added.is_empty());
    assert_eq!(count(&env, &lib), 1);
    let detail = env.core.book(&lib, stored).unwrap();
    assert_eq!(detail.row.formats, vec![Format::Epub, Format::Mobi]);
}

#[test]
fn the_same_text_with_a_new_preface_matches_as_same_text() {
    let env = Env::new();
    let lib = library(&env);
    let first = spec("Middlemarch", "George Eliot", 5);
    added(&env, &lib, "middlemarch.epub", &first);
    let mut second = spec("A Study of Provincial Life", "Mary Ann Evans", 5);
    second.chapters.insert(0, prose(77, 900));
    let report = add(&env, &lib, "study.epub", &books::epub(&second));
    assert_eq!(report.review.len(), 1, "{report:?}");
    assert_eq!(report.review[0].strength, MatchStrength::SameText);
    let report = env
        .core
        .add_reviewed(
            &lib,
            &[AddChoice {
                path: report.review[0].path.clone(),
                action: AddAction::Skip,
            }],
        )
        .unwrap();
    assert!(report.added.is_empty());
    assert_eq!(count(&env, &lib), 1);
}

#[test]
fn the_same_title_and_authors_are_the_same_book_in_another_edition() {
    let env = Env::new();
    let lib = library(&env);
    added(
        &env,
        &lib,
        "hobbit.epub",
        &BookSpec::new("The Hobbit", "J. R. R. Tolkien"),
    );
    let report = add(
        &env,
        &lib,
        "hobbit-2.epub",
        &books::epub(&BookSpec::new(
            "Hobbit: or There and Back Again",
            "Tolkien, J.R.R.",
        )),
    );
    assert_eq!(report.review[0].strength, MatchStrength::OtherEdition);
    assert_eq!(
        report.review[0].strength.label(),
        "Same book, other edition"
    );
    let report = add(
        &env,
        &lib,
        "silmarillion.epub",
        &books::epub(&BookSpec::new("The Silmarillion", "J. R. R. Tolkien")),
    );
    assert_eq!(report.added.len(), 1);
    assert!(report.review.is_empty());
}

#[test]
fn the_same_file_is_skipped_as_before() {
    let env = Env::new();
    let lib = library(&env);
    let bytes = books::epub(&spec("Dune", "Frank Herbert", 1));
    add(&env, &lib, "dune.epub", &bytes);
    let report = add(&env, &lib, "copy.epub", &bytes);
    assert_eq!(report.duplicates.len(), 1);
    assert!(report.review.is_empty());
}

fn highlight(env: &Env, lib: &LibraryId, book: BookId, words: usize) {
    let reader = env.core.open_reader(lib, book).unwrap();
    let path = env.core.book(lib, book).unwrap();
    let epub = path.reading_epub().unwrap().path.clone();
    let text = ryn_formats::BookText::open(&epub)
        .unwrap()
        .chapter(&reader.chapters[0])
        .unwrap()
        .text();
    let end: usize = text
        .split(' ')
        .take(words)
        .map(|w| w.chars().count() + 1)
        .sum::<usize>()
        - 1;
    env.core
        .create_highlight(
            lib,
            book,
            &NewHighlight {
                chapter: 0,
                start: 0,
                end: end as u32,
                color: HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
}

#[test]
fn a_merge_gives_the_kept_book_the_shelves_the_reads_and_the_highlights_of_both() {
    let env = Env::new();
    let lib = library(&env);
    let kept = added(
        &env,
        &lib,
        "middlemarch.epub",
        &spec("Middlemarch", "George Eliot", 5),
    );
    let other_spec = spec("Middlemarch (Penguin)", "Mary Ann Evans", 6);
    let report = add(
        &env,
        &lib,
        "other.mobi",
        &books::mobi(&other_spec, MobiCompression::PalmDoc),
    );
    let other = report.added[0];
    env.core.set_shelf(&lib, kept, "Classics", true).unwrap();
    env.core.set_shelf(&lib, other, "Victorian", true).unwrap();
    env.core
        .set_status(&lib, kept, Some(ReadingStatus::Read))
        .unwrap();
    env.core
        .set_status(&lib, other, Some(ReadingStatus::Read))
        .unwrap();
    highlight(&env, &lib, kept, 3);
    highlight(&env, &lib, other, 4);
    let reader = env.core.open_reader(&lib, other).unwrap();
    let position = ryn_api::ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 0,
    };
    let mark = env.core.add_bookmark(&lib, other, &position).unwrap();
    env.core.close_reader(&lib, other).unwrap();
    env.core
        .edit_details(
            &lib,
            other,
            &BookEdit {
                identifiers: [("goodreads".to_owned(), Some("19089".to_owned()))].into(),
                ..BookEdit::default()
            },
        )
        .unwrap();
    let plan = env.core.merge_plan(&lib, kept, &[other]).unwrap();
    assert_eq!(plan.shelves, vec!["Victorian".to_owned()]);
    assert_eq!(plan.reads, 1);
    assert_eq!(plan.highlights, 1);
    assert_eq!(plan.identifiers, vec!["goodreads".to_owned()]);
    let formats: Vec<Format> = plan.formats.iter().map(|f| f.format).collect();
    assert_eq!(formats, vec![Format::Epub, Format::Mobi]);
    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: kept,
                others: vec![other],
                files: Vec::new(),
            },
        )
        .unwrap();
    assert_eq!(count(&env, &lib), 1);
    let detail = env.core.book(&lib, kept).unwrap();
    let mut shelves = detail.row.shelves.clone();
    shelves.sort();
    assert_eq!(shelves, vec!["Classics".to_owned(), "Victorian".to_owned()]);
    assert_eq!(detail.reads.len(), 2);
    assert_eq!(detail.bookmarks, vec![mark]);
    assert_eq!(detail.annotations.len(), 2);
    assert_eq!(detail.row.formats, vec![Format::Epub, Format::Mobi]);
    assert_eq!(
        detail.identifiers.get("goodreads").map(String::as_str),
        Some("19089")
    );
    assert_eq!(
        detail.row.title, "Middlemarch",
        "the details of the kept book stay"
    );
}

/// The other copy has reading data, but no read, no highlight, and no shelf: the plan of the
/// sheet names each value that the merge brings, and no value that the kept book has.
#[test]
fn the_plan_of_a_merge_names_the_reading_data_that_the_kept_book_gets() {
    let env = Env::new();
    let lib = library(&env);
    let kept = added(&env, &lib, "a.epub", &spec("Persuasion", "Jane Austen", 11));
    let other = added(
        &env,
        &lib,
        "b.epub",
        &spec("Persuasion (1818)", "Anne Elliot", 12),
    );
    let plan = || env.core.merge_plan(&lib, kept, &[other]).unwrap().reading;
    assert_eq!(plan(), Vec::new());

    env.core.set_rating(&lib, other, Some(16)).unwrap();
    env.core
        .set_review(&lib, other, Some("A second chance.".into()))
        .unwrap();
    let reader = env.core.open_reader(&lib, other).unwrap();
    let position = ryn_api::ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: 0,
    };
    let mark = env.core.add_bookmark(&lib, other, &position).unwrap();
    env.core.close_reader(&lib, other).unwrap();
    assert_eq!(
        plan(),
        [
            ReadingData::Rating,
            ReadingData::Review,
            ReadingData::Bookmarks
        ]
    );

    env.core
        .set_status(&lib, other, Some(ReadingStatus::ToRead))
        .unwrap();
    env.core.set_rating(&lib, kept, Some(12)).unwrap();
    assert_eq!(
        plan(),
        [
            ReadingData::Status,
            ReadingData::Review,
            ReadingData::Bookmarks
        ]
    );
    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: kept,
                others: vec![other],
                files: Vec::new(),
            },
        )
        .unwrap();
    let detail = env.core.book(&lib, kept).unwrap();
    assert_eq!(detail.row.status, Some(ReadingStatus::ToRead));
    assert_eq!(detail.row.rating, Some(12));
    assert_eq!(detail.review.as_deref(), Some("A second chance."));
    assert_eq!(detail.bookmarks.len(), 1);
    assert_eq!(detail.bookmarks[0].id, mark.id);
}

#[test]
fn a_merge_of_two_files_of_one_format_keeps_the_chosen_file() {
    let env = Env::new();
    let lib = library(&env);
    let kept = added(&env, &lib, "a.epub", &spec("Persuasion", "Jane Austen", 11));
    let other = added(
        &env,
        &lib,
        "b.epub",
        &spec("Persuasion (1818)", "Anne Elliot", 12),
    );
    let chosen = env.core.book(&lib, other).unwrap().files[0]
        .content_hash
        .clone();
    let plan = env.core.merge_plan(&lib, kept, &[other]).unwrap();
    assert_eq!(plan.formats.len(), 1);
    assert_eq!(plan.formats[0].files.len(), 2, "the user chooses the file");
    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: kept,
                others: vec![other],
                files: vec![(Format::Epub, other)],
            },
        )
        .unwrap();
    let detail = env.core.book(&lib, kept).unwrap();
    let original = detail
        .files
        .iter()
        .find(|f| f.converted_from.is_none())
        .unwrap();
    assert_eq!(original.content_hash, chosen);
}

/// The kept book has only a PDF, and the other book has the only EPUB. A merge that takes the
/// EPUB from the kept book is an error, and nothing changes.
#[test]
fn a_merge_that_takes_a_file_from_a_kept_book_without_it_is_refused() {
    let env = Env::new();
    let lib = library(&env);
    let persuasion = spec("Persuasion", "Jane Austen", 11);
    let kept = add(&env, &lib, "a.pdf", &books::pdf(&persuasion)).added[0];
    let other = added(&env, &lib, "b.epub", &spec("Emma", "Jane Austen", 12));
    for (format, book) in [
        (Format::Epub, kept),
        (Format::Pdf, other),
        (Format::Epub, BookId(999)),
    ] {
        let merge = BookMerge {
            keep: kept,
            others: vec![other],
            files: vec![(format, book)],
        };
        let result = env.core.merge_duplicates(&lib, &merge);
        assert_eq!(count(&env, &lib), 2, "{merge:?} removed a book");
        let error = result.expect_err("the merge has no such file");
        assert_eq!(error.kind, ErrorKind::Invalid, "{merge:?}: {error}");
    }
}

fn calibre_twins(env: &Env) -> PathBuf {
    use ryn_fixtures::calibre::{FileFormat, standard_books, standard_columns, write_library};
    let root = env.home().join("Calibre Library");
    let dune = standard_books().into_iter().next().unwrap();
    let mut twin = dune.clone();
    twin.id = 2;
    twin.path = "Frank Herbert/Dune (2)".into();
    twin.formats = vec![FileFormat::Mobi];
    twin.custom = Vec::new();
    write_library(&root, &standard_columns(), &[dune, twin]);
    root
}

#[test]
fn the_panel_lists_the_duplicates_of_a_calibre_import_until_they_are_not_duplicates() {
    let env = Env::new();
    let root = calibre_twins(&env);
    let lib = env.core.import_calibre(Some(root)).unwrap().library.id;
    assert_eq!(count(&env, &lib), 2, "the importer does not ask");
    let health = env.core.library_health(&lib).unwrap();
    assert_eq!(health.duplicate_count, 1);
    let group = &health.duplicates[0];
    assert_eq!(group.strength, MatchStrength::SameEdition);
    assert_eq!(group.reason, "ISBN 9780441013593");
    let ids: Vec<BookId> = group.books.iter().map(|b| b.row.id).collect();
    assert_eq!(ids, vec![BookId(1), BookId(2)]);
    assert!(group.books.iter().all(|b| b.size > 0));
    env.core.set_not_duplicates(&lib, &ids).unwrap();
    let health = env.core.library_health(&lib).unwrap();
    assert_eq!(health.duplicate_count, 0);
    assert!(health.duplicates.is_empty());
}

#[test]
fn fix_case_previews_each_change_and_saves_the_ticked_ones() {
    let env = Env::new();
    let lib = library(&env);
    let shouting = added(
        &env,
        &lib,
        "a.epub",
        &BookSpec::new("MIDDLEMARCH", "George Eliot"),
    );
    let quiet = added(
        &env,
        &lib,
        "b.epub",
        &BookSpec::new("the remains of the day", "KAZUO ISHIGURO"),
    );
    let findings = env.core.health_findings(&lib, Check::Case).unwrap();
    assert_eq!(findings.total, 2);
    let preview = env
        .core
        .preview_fix(&lib, &FixRequest::Case { book: None })
        .unwrap();
    let rows: Vec<(BookId, FixField, &str, &str)> = preview
        .changes
        .iter()
        .map(|c| (c.book, c.field, c.before.as_str(), c.after.as_str()))
        .collect();
    assert_eq!(
        rows,
        vec![
            (shouting, FixField::Title, "MIDDLEMARCH", "Middlemarch"),
            (
                quiet,
                FixField::Title,
                "the remains of the day",
                "The Remains of the Day"
            ),
            (quiet, FixField::Authors, "KAZUO ISHIGURO", "Kazuo Ishiguro"),
        ]
    );
    env.core.apply_fix(&lib, &preview.changes[..2]).unwrap();
    assert_eq!(
        env.core.book(&lib, shouting).unwrap().row.title,
        "Middlemarch"
    );
    let detail = env.core.book(&lib, quiet).unwrap();
    assert_eq!(detail.row.title, "The Remains of the Day");
    assert_eq!(detail.row.authors, vec!["KAZUO ISHIGURO".to_owned()]);
    assert_eq!(
        env.core.health_findings(&lib, Check::Case).unwrap().total,
        1
    );
    assert!(env.core.apply_fix(&lib, &preview.changes[..1]).is_err());
}

#[test]
fn use_one_name_gives_every_book_the_chosen_spelling() {
    let env = Env::new();
    let lib = library(&env);
    let a = added(
        &env,
        &lib,
        "a.epub",
        &BookSpec::new("The Hobbit", "J. R. R. Tolkien"),
    );
    added(
        &env,
        &lib,
        "b.epub",
        &BookSpec::new("The Silmarillion", "J. R. R. Tolkien"),
    );
    let c = added(
        &env,
        &lib,
        "c.epub",
        &BookSpec::new("Unfinished Tales", "Tolkien, J.R.R."),
    );
    // "Add books" stores a name "Last, First" of a file first name first, and Edit details
    // keeps a typed name as it is: the book gets its sort-form spelling back.
    let sort_form = BookEdit {
        authors: Some(vec!["Tolkien, J.R.R.".to_owned()]),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, c, &sort_form).unwrap();
    let findings = env
        .core
        .health_findings(&lib, Check::AuthorSpellings)
        .unwrap();
    assert_eq!(findings.total, 1);
    assert_eq!(
        findings.findings[0].row.id, c,
        "the spelling of fewer books"
    );
    let preview = env
        .core
        .preview_fix(
            &lib,
            &FixRequest::OneName {
                book: c,
                keep: None,
            },
        )
        .unwrap();
    assert_eq!(preview.keep.as_deref(), Some("J. R. R. Tolkien"));
    assert_eq!(preview.spellings.len(), 2);
    assert_eq!(
        (preview.spellings[0].books, preview.spellings[1].books),
        (2, 1)
    );
    assert_eq!(preview.changes.len(), 1);
    assert_eq!(preview.changes[0].after, "J. R. R. Tolkien");
    let other = env
        .core
        .preview_fix(
            &lib,
            &FixRequest::OneName {
                book: c,
                keep: Some("Tolkien, J.R.R.".into()),
            },
        )
        .unwrap();
    assert_eq!(other.changes.len(), 2);
    env.core.apply_fix(&lib, &preview.changes).unwrap();
    assert_eq!(
        env.core.book(&lib, c).unwrap().row.authors,
        env.core.book(&lib, a).unwrap().row.authors
    );
    assert_eq!(
        env.core
            .health_findings(&lib, Check::AuthorSpellings)
            .unwrap()
            .total,
        0
    );
}

#[test]
fn move_to_series_takes_the_series_out_of_the_title() {
    let env = Env::new();
    let lib = library(&env);
    let book = added(
        &env,
        &lib,
        "a.epub",
        &BookSpec::new("Leviathan Wakes (The Expanse, Book 1)", "James S. A. Corey"),
    );
    let preview = env
        .core
        .preview_fix(&lib, &FixRequest::MoveToSeries { book: Some(book) })
        .unwrap();
    let fields: Vec<(FixField, &str, &str)> = preview
        .changes
        .iter()
        .map(|c| (c.field, c.before.as_str(), c.after.as_str()))
        .collect();
    assert_eq!(
        fields,
        vec![
            (
                FixField::Title,
                "Leviathan Wakes (The Expanse, Book 1)",
                "Leviathan Wakes"
            ),
            (FixField::Series, "", "The Expanse, book 1"),
        ]
    );
    env.core.apply_fix(&lib, &preview.changes).unwrap();
    let row = env.core.book(&lib, book).unwrap().row;
    assert_eq!(row.title, "Leviathan Wakes");
    let series = row.series.unwrap();
    assert_eq!((series.name.as_str(), series.index), ("The Expanse", 1.0));
}

#[test]
fn ignore_for_this_book_hides_a_finding_until_it_shows_again() {
    let env = Env::new();
    let lib = library(&env);
    let book = added(
        &env,
        &lib,
        "a.epub",
        &BookSpec::new("MIDDLEMARCH", "George Eliot"),
    );
    assert_eq!(env.core.library_health(&lib).unwrap().count(Check::Case), 1);
    env.core
        .ignore_finding(&lib, book, Check::Case, true)
        .unwrap();
    let health = env.core.library_health(&lib).unwrap();
    assert_eq!(health.count(Check::Case), 0);
    let findings = env.core.health_findings(&lib, Check::Case).unwrap();
    assert_eq!((findings.total, findings.ignored), (0, 1));
    env.core
        .ignore_finding(&lib, book, Check::Case, false)
        .unwrap();
    assert_eq!(env.core.library_health(&lib).unwrap().count(Check::Case), 1);
}

#[test]
fn the_findings_of_a_check_list_its_ignored_findings_for_show_again() {
    let env = Env::new();
    let lib = library(&env);
    let book = added(
        &env,
        &lib,
        "a.epub",
        &BookSpec::new("MIDDLEMARCH", "George Eliot"),
    );
    let findings = env.core.health_findings(&lib, Check::Case).unwrap();
    assert!(findings.ignored_findings.is_empty());
    env.core
        .ignore_finding(&lib, book, Check::Case, true)
        .unwrap();
    let findings = env.core.health_findings(&lib, Check::Case).unwrap();
    assert!(findings.findings.is_empty());
    let ignored: Vec<(BookId, &str)> = findings
        .ignored_findings
        .iter()
        .map(|f| (f.row.id, f.detail.as_str()))
        .collect();
    assert_eq!(ignored.len(), 1);
    assert_eq!(ignored[0].0, book);
    assert!(
        !ignored[0].1.is_empty(),
        "the ignored finding keeps its detail"
    );
    // "Show again".
    env.core
        .ignore_finding(&lib, book, Check::Case, false)
        .unwrap();
    let findings = env.core.health_findings(&lib, Check::Case).unwrap();
    assert!(findings.ignored_findings.is_empty());
    assert_eq!(findings.findings.len(), 1);
}

#[test]
fn undo_of_not_duplicates_shows_the_group_again() {
    let env = Env::new();
    let root = calibre_twins(&env);
    let lib = env.core.import_calibre(Some(root)).unwrap().library.id;
    let health = env.core.library_health(&lib).unwrap();
    let ids: Vec<BookId> = health.duplicates[0]
        .books
        .iter()
        .map(|b| b.row.id)
        .collect();
    env.core.set_not_duplicates(&lib, &ids).unwrap();
    assert_eq!(env.core.library_health(&lib).unwrap().duplicate_count, 0);
    // The Undo names the books in any order.
    let reversed: Vec<BookId> = ids.iter().rev().copied().collect();
    env.core.undo_not_duplicates(&lib, &reversed).unwrap();
    let health = env.core.library_health(&lib).unwrap();
    assert_eq!(health.duplicate_count, 1);
    let again: Vec<BookId> = health.duplicates[0]
        .books
        .iter()
        .map(|b| b.row.id)
        .collect();
    assert_eq!(again, ids);
}

#[test]
fn undo_of_not_duplicates_needs_two_books_and_keeps_the_mark_of_the_pair() {
    let env = Env::new();
    let root = calibre_twins(&env);
    let lib = env.core.import_calibre(Some(root)).unwrap().library.id;
    let ids = vec![BookId(1), BookId(2)];
    env.core.set_not_duplicates(&lib, &ids).unwrap();
    assert!(env.core.undo_not_duplicates(&lib, &[BookId(1)]).is_err());
    assert!(
        env.core
            .undo_not_duplicates(&lib, &[BookId(1), BookId(1)])
            .is_err()
    );
    // The books of another set: the mark of the pair stays.
    env.core
        .undo_not_duplicates(&lib, &[BookId(1), BookId(2), BookId(3)])
        .unwrap();
    assert_eq!(env.core.library_health(&lib).unwrap().duplicate_count, 0);
}

#[test]
fn the_fields_that_count_change_missing_details() {
    use ryn_api::health::DetailField;
    let env = Env::new();
    let lib = library(&env);
    added(
        &env,
        &lib,
        "a.epub",
        &BookSpec::new("Middlemarch", "George Eliot"),
    );
    let health = env.core.library_health(&lib).unwrap();
    assert_eq!(health.fields, DetailField::DEFAULT.to_vec());
    let findings = env
        .core
        .health_findings(&lib, Check::MissingDetails)
        .unwrap();
    // The defaults are the fields that a fetch can fill: the published date counts no
    // longer (`DetailField::fetched`).
    let detail = &findings.findings[0].detail;
    assert!(
        detail.starts_with("No cover, description, ISBN") && !detail.contains("published"),
        "{detail}"
    );
    env.core
        .set_health_fields(&[DetailField::Language])
        .unwrap();
    let health = env.core.library_health(&lib).unwrap();
    assert_eq!(health.fields, vec![DetailField::Language]);
    assert_eq!(
        health.count(Check::MissingDetails),
        0,
        "the book has a language"
    );
}
