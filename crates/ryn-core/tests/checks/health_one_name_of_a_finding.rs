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
    spelled(&env, &lib, neverwhere, &["Gaiman, Neil"]);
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
