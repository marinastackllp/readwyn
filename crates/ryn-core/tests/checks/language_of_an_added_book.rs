#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId, FileContent, FileOpening, Filter, LibraryId};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

fn book_in(env: &Env, library: &LibraryId, language: &str) -> BookId {
    let mut spec = BookSpec::new("Harbour Sketches", "A. Writer");
    spec.language = language.into();
    let file = env.file("harbour.epub", &books::epub(&spec));
    env.core.add_books(library, &[file]).unwrap().added[0]
}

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

#[test]
fn a_book_that_names_its_language_in_words_is_a_book_of_that_language() {
    let env = Env::new();
    let library = env.core.create_library("Main").unwrap().id;
    let book = book_in(&env, &library, "English");
    let facets = env.core.facets_for(&library, &Filter::default()).unwrap();
    let languages: Vec<&str> = facets.languages.iter().map(|v| v.value.as_str()).collect();
    assert_eq!(languages, ["eng"]);
    let opened = env.core.open_reader(&library, book).unwrap();
    assert_eq!(opened.language.as_deref(), Some("eng"));
}

#[test]
fn an_opened_file_that_names_its_language_in_words_has_that_language() {
    let env = Env::new();
    let mut spec = BookSpec::new("Harbour Sketches", "A. Writer");
    spec.language = "English".into();
    let file = env.file("harbour.epub", &books::epub(&spec));
    let FileOpening::Outside(opened) = env.core.open_file(&file, None).unwrap() else {
        panic!("the file is in no library");
    };
    let FileContent::Book(book) = opened.content else {
        panic!("the file is no comic");
    };
    assert_eq!(book.language.as_deref(), Some("eng"));
}
