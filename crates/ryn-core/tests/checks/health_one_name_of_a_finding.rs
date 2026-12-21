//! "Use one name…" of a finding of "One author, two spellings" shows and fixes the
//! spellings of the name of the finding, also when another author of the book has two
//! spellings in the library.
//!
//! `docs/library/health.md`, "Fixes": "“Use one name” lists the spellings of the name
//! with their numbers of books … Every book with another spelling gets the chosen one."
//! `ryn_api::health::FixRequest::OneName`: "“Use one name” of the spellings of the finding
//! of `book`."

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::health::{Check, FixRequest};
use ryn_api::{BookEdit, BookId, LibraryId};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

fn added(env: &Env, lib: &LibraryId, name: &str, spec: &BookSpec) -> BookId {
    let path = env.file(name, &books::epub(spec));
    let report = env.core.add_books(lib, &[path]).unwrap();
    assert!(report.review.is_empty(), "{report:?}");
    report.added[0]
}

/// Gives `book` these authors exactly as typed in Edit details: "Add books" stores a name
/// "Last, First" of a file first name first (`docs/features.md`, row 4), and Edit details
/// keeps a typed name as it is.
fn spelled(env: &Env, lib: &LibraryId, book: BookId, authors: &[&str]) {
    let edit = BookEdit {
        authors: Some(authors.iter().map(|a| (*a).to_owned()).collect()),
        ..BookEdit::default()
    };
    env.core.edit_details(lib, book, &edit).unwrap();
}

#[test]
fn use_one_name_of_a_finding_offers_the_spellings_of_that_finding() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    // Neil Gaiman: 3 books as "Neil Gaiman" (Good Omens is one), 1 as "Gaiman, Neil".
    added(
        &env,
        &lib,
        "coraline.epub",
        &BookSpec::new("Coraline", "Neil Gaiman"),
    );
    added(
        &env,
        &lib,
        "stardust.epub",
        &BookSpec::new("Stardust", "Neil Gaiman"),
    );
    let neverwhere = added(
        &env,
        &lib,
        "neverwhere.epub",
        &BookSpec::new("Neverwhere", "Gaiman, Neil"),
    );
    // The book gets its sort-form spelling back.
    spelled(&env, &lib, neverwhere, &["Gaiman, Neil"]);
    // Terry Pratchett: 3 books as "Terry Pratchett", 1 (Good Omens) as "Pratchett, Terry".
    added(
        &env,
        &lib,
        "mort.epub",
        &BookSpec::new("Mort", "Terry Pratchett"),
    );
    added(
        &env,
        &lib,
        "small-gods.epub",
        &BookSpec::new("Small Gods", "Terry Pratchett"),
    );
    added(
        &env,
        &lib,
        "guards.epub",
        &BookSpec::new("Guards! Guards!", "Terry Pratchett"),
    );
    let mut omens = BookSpec::new("Good Omens", "Neil Gaiman");
    omens.authors.push("Pratchett, Terry".to_owned());
    let good_omens = added(&env, &lib, "good-omens.epub", &omens);
    spelled(&env, &lib, good_omens, &["Neil Gaiman", "Pratchett, Terry"]);

    // Set-up: the finding of Good Omens is about the spelling of Pratchett: Good Omens
    // has the main spelling of Gaiman.
    let findings = env
        .core
        .health_findings(&lib, Check::AuthorSpellings)
        .unwrap();
    let finding = findings
        .findings
        .iter()
        .find(|f| f.row.id == good_omens)
        .expect("set-up: Good Omens has a finding of One author, two spellings");
    assert!(
        finding.detail.contains("Pratchett, Terry"),
        "set-up: the finding of Good Omens names the spelling of Pratchett: {}",
        finding.detail
    );
    assert!(
        !finding.detail.contains("Gaiman"),
        "set-up: the finding of Good Omens is not about Gaiman: {}",
        finding.detail
    );

    // "Use one name…" of that finding.
    let preview = env
        .core
        .preview_fix(
            &lib,
            &FixRequest::OneName {
                book: good_omens,
                keep: None,
            },
        )
        .unwrap();
    let names: Vec<&str> = preview.spellings.iter().map(|s| s.name.as_str()).collect();
    assert!(
        names.contains(&"Pratchett, Terry") && names.contains(&"Terry Pratchett"),
        "bug: \"Use one name…\" of the finding of Good Omens (about \"Pratchett, Terry\") \
         lists the spellings {names:?} of its first author instead of the spellings of the \
         finding"
    );
    assert!(
        preview.changes.iter().any(|c| c.book == good_omens),
        "bug: \"Use one name…\" of the finding of Good Omens does not change Good Omens: \
         its finding cannot be fixed; changes: {:?}",
        preview.changes
    );
}
