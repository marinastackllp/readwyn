//! The language of an added book: a Polish EPUB (`dc:language` "pl") gets the
//! code "pol", as the Language menu and a calibre import give, so the Filter menu shows
//! Polish once and its chip finds every Polish book.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookEdit, Filter};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

#[test]
fn a_polish_epub_and_a_book_set_to_polish_share_one_language() {
    let env = Env::new();
    let lib = env.core.create_library("Polskie").unwrap().id;
    let mut lalka = BookSpec::new("Lalka", "Bolesław Prus");
    lalka.language = "pl".into();
    let mut tadeusz = BookSpec::new("Pan Tadeusz", "Adam Mickiewicz");
    tadeusz.language = "en".into();
    let add = |name: &str, spec: &BookSpec| {
        let file = env.file(name, &books::epub(spec));
        let report = env
            .core
            .add_books(&lib, std::slice::from_ref(&file))
            .unwrap();
        assert_eq!(report.added.len(), 1);
        report.added[0]
    };
    let lalka_id = add("Lalka.epub", &lalka);
    let tadeusz_id = add("Pan Tadeusz.epub", &tadeusz);
    // The reader corrects the language of the second book with the Language menu of
    // Edit details, which offers Polish as "pol" (`ryn_view::edit::LANGUAGES`).
    env.core
        .edit_details(
            &lib,
            tadeusz_id,
            &BookEdit {
                language: Some(Some("pol".to_owned())),
                ..BookEdit::default()
            },
        )
        .unwrap();
    let tadeusz_languages = env.core.book(&lib, tadeusz_id).unwrap().row.languages;
    assert_eq!(tadeusz_languages.first().map(String::as_str), Some("pol"));

    let lalka_languages = env.core.book(&lib, lalka_id).unwrap().row.languages;
    let facets = env.core.facets_for(&lib, &Filter::default()).unwrap();
    let polish: Vec<(String, u32)> = facets
        .languages
        .iter()
        .filter(|v| matches!(v.value.as_str(), "pl" | "pol"))
        .map(|v| (v.value.clone(), v.count))
        .collect();
    assert_eq!(
        lalka_languages,
        ["pol"],
        "bug: the Polish EPUB keeps the language code \"pl\", so the Filter menu shows \
         Polish twice ({polish:?}) and each chip finds only some of the Polish books"
    );
    assert_eq!(
        polish,
        [("pol".to_owned(), 2)],
        "one Polish chip for both books"
    );
}
