#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::Path;

use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, FileContent, FileOpening, Filter, Format, LibraryId, ReaderSettings, Script,
};
use ryn_fixtures::books::{self, BookSpec};
use ryn_view::languages::script_of_book;
use ryn_view::reader::model::ReaderModel;
use ryn_view::reader::pages;
use ryn_view::reader::source::Source;
use support::Env;

fn book_in(env: &Env, library: &LibraryId, language: &str) -> BookId {
    let mut spec = BookSpec::new("Harbour Sketches", "A. Writer");
    spec.language = language.into();
    let file = env.file("harbour.epub", &books::epub(&spec));
    env.core.add_books(library, &[file]).unwrap().added[0]
}

fn languages_on_device(env: &Env, mount: &Path, book: BookId, library: &LibraryId) -> Vec<String> {
    let report = env.core.send_to_device(library, &[book]).unwrap();
    assert_eq!(report.copied, [book], "{report:?}");
    let sent = &env.core.device_files(library, book).unwrap()[0].path;
    let format = if sent.ends_with(".mobi") {
        Format::Mobi
    } else {
        Format::Epub
    };
    ryn_formats::read_metadata(&mount.join(sent), format)
        .unwrap()
        .languages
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

#[test]
fn a_book_in_traditional_chinese_opens_in_traditional_chinese() {
    for language in ["zh-TW", "zh-Hant", "zh_HK"] {
        let env = Env::new();
        let library = env.core.create_library("Main").unwrap().id;
        let book = book_in(&env, &library, language);
        assert_eq!(
            env.core.book(&library, book).unwrap().row.languages,
            ["zho"]
        );
        let opened = env.core.open_reader(&library, book).unwrap().language;
        assert_eq!(
            opened.as_deref().and_then(script_of_book),
            Some(Script::TraditionalChinese),
            "{language}: {opened:?}"
        );
    }
}

#[test]
fn the_voice_of_a_looked_up_word_has_no_region_of_the_book() {
    let env = Env::new();
    let library = env.core.create_library("Main").unwrap().id;
    let book = book_in(&env, &library, "zh-Hant");
    let opened = env.core.open_reader(&library, book).unwrap();
    let source = Source::Library(library);
    let model = ReaderModel::new(source, opened, ReaderSettings::default());
    let request = model.doc.voice_request("term").unwrap();
    let voice = pages::load_voice(&env.core, &request).unwrap();
    assert_eq!(voice.as_deref(), Some("Chinese"));
}

#[test]
fn a_language_that_the_user_chose_wins_over_the_language_of_the_file() {
    let env = Env::new();
    let library = env.core.create_library("Main").unwrap().id;
    let book = book_in(&env, &library, "zh-TW");
    let edit = BookEdit {
        language: Some(Some("jpn".to_owned())),
        ..BookEdit::default()
    };
    env.core.edit_details(&library, book, &edit).unwrap();
    let opened = env.core.open_reader(&library, book).unwrap();
    assert_eq!(opened.language.as_deref(), Some("jpn"));
}

#[test]
fn a_kobo_gets_the_region_of_the_language_of_the_book() {
    let env = Env::new();
    let library = env.core.create_library("Main").unwrap().id;
    ryn_fixtures::kobo::write_device(&env.kobo(), &[]);
    let book = book_in(&env, &library, "zh-TW");
    let sent = languages_on_device(&env, &env.kobo(), book, &library);
    assert_eq!(sent, ["zh-TW"]);
}

#[test]
fn a_tolino_gets_the_region_of_the_language_of_the_book() {
    let env = Env::new();
    let library = env.core.create_library("Main").unwrap().id;
    let mount = env.paths.mount_roots[0].join("tolino");
    fs::create_dir_all(mount.join(".tolino/cover_images")).unwrap();
    let book = book_in(&env, &library, "pt-BR");
    let sent = languages_on_device(&env, &mount, book, &library);
    assert_eq!(sent, ["pt-BR"]);
}

#[test]
fn a_kindle_gets_the_region_of_the_language_of_the_book() {
    let env = Env::new();
    let library = env.core.create_library("Main").unwrap().id;
    let mount = env.paths.mount_roots[0].join("Kindle");
    ryn_fixtures::kindle::write_kindle(&mount, &[]);
    let book = book_in(&env, &library, "zh-TW");
    let sent = languages_on_device(&env, &mount, book, &library);
    assert_eq!(sent, ["zh-TW"]);
}
