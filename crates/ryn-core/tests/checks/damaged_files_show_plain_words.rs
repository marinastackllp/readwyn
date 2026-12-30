use std::path::{Path, PathBuf};

use crate::support::{self, Env};
use ryn_api::calls::*;
use ryn_api::{
    ApiResult, BookId, BookQuery, ErrorKind, HighlightColor, LibraryId, NewHighlight, RenderChapter,
};
use ryn_fixtures::books::{self, BookSpec, MobiCompression};
use ryn_text::text;

fn library(env: &Env) -> (LibraryId, BookId) {
    let library = env.core.create_library("Library").unwrap().id;
    let mut spec = BookSpec::new("Harbour", "Ada Brook");
    spec.chapters = vec![books::paragraphs(1, 10, "harbour")];
    let file = env.file("harbour.epub", &books::epub(&spec));
    let book = env.core.add_books(&library, &[file]).unwrap().added[0];
    (library, book)
}

#[test]
fn a_damaged_mark_of_a_compaction_shows_no_path_and_no_words_of_the_parser() {
    let mut env = Env::new();
    let (library, _) = library(&env);
    let log = support::data_folder(&env.core, &library).join("log");
    env.core.close_all();
    std::fs::write(log.join("compaction.commit"), b"{\"seq\": bad").unwrap();
    env.restart();
    let error = env.core.list_books(&library, &BookQuery::default());
    assert_eq!(error.unwrap_err().message, text!("fault-file-failed"));
}

#[test]
fn a_step_on_a_damaged_book_file_shows_no_words_of_the_parser() {
    let env = Env::new();
    let (library, book) = library(&env);
    for file in &env.core.book(&library, book).unwrap().files {
        let bytes = std::fs::read(&file.path).unwrap();
        std::fs::write(&file.path, &bytes[..bytes.len() / 2]).unwrap();
    }
    let words = env.core.count_words(&library, book).unwrap_err();
    let access = env.core.book_accessibility(&library, book).unwrap_err();
    for error in [words, access] {
        assert_eq!(error.message, text!("formats-book-does-not-read"));
        assert_eq!(error.kind, ErrorKind::Invalid);
    }
}

fn harbour() -> BookSpec {
    let mut spec = BookSpec::new("Harbour", "Ada Brook");
    spec.chapters = vec![books::paragraphs(1, 10, "harbour")];
    spec
}

/// The app does not convert it: the reader reads the file that the user added.
fn epub3() -> Vec<u8> {
    let env = Env::new();
    let (library, book) = library(&env);
    let book = env.core.book(&library, book).unwrap();
    std::fs::read(&book.reading_epub().unwrap().path).unwrap()
}

/// The book with a highlight, a note, and a place, and the file that the user added.
fn read_book(env: &Env, name: &str, bytes: &[u8]) -> (LibraryId, BookId, PathBuf) {
    let library = env.core.create_library("Library").unwrap().id;
    let file = env.file(name, bytes);
    let report = env.core.add_books(&library, std::slice::from_ref(&file));
    let book = report.unwrap().added[0];
    let highlight = NewHighlight {
        chapter: 0,
        start: 0,
        end: 5,
        color: HighlightColor::Yellow,
        note: Some("A note".into()),
    };
    env.core
        .create_highlight(&library, book, &highlight)
        .unwrap();
    env.read_to(&library, book, 0, 12);
    (library, book, file)
}

fn chapter(env: &Env, library: &LibraryId, book: BookId) -> ApiResult<RenderChapter> {
    env.core.open_reader(library, book)?;
    env.core.reader_chapter(library, book, 0)
}

type Damage = fn(&Path);

const DAMAGES: &[(&str, Damage)] = &[
    ("cut short", |path| {
        let bytes = std::fs::read(path).unwrap();
        std::fs::write(path, &bytes[..bytes.len() / 2]).unwrap();
    }),
    ("the same size with other bytes", |path| {
        damage_in_place(path)
    }),
    ("gone", |path| std::fs::remove_file(path).unwrap()),
    #[cfg(unix)]
    ("a link", |path| {
        let elsewhere = path.with_extension("elsewhere");
        std::fs::rename(path, &elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, path).unwrap();
    }),
];

#[track_caller]
fn an_add_puts_each_damaged_file_back(name: &str, bytes: &[u8]) {
    let mut env = Env::new();
    let (library, book, file) = read_book(&env, name, bytes);
    let before = env.core.book(&library, book).unwrap();
    assert_eq!(
        before.annotations.len(),
        1,
        "setup: the book has a highlight"
    );
    let read = chapter(&env, &library, book).unwrap();
    let stored: Vec<_> = before.files.iter().map(|file| file.path.clone()).collect();
    let good: Vec<_> = stored
        .iter()
        .map(|path| std::fs::read(path).unwrap())
        .collect();
    for (what, damage) in DAMAGES {
        env.restart();
        stored.iter().for_each(|path| damage(path));
        assert!(
            chapter(&env, &library, book).is_err(),
            "setup: {what}: the book does not read"
        );
        let again = env.core.add_books(&library, std::slice::from_ref(&file));
        let again = again.unwrap();
        assert_eq!((again.added, again.failed), (vec![], vec![]), "{what}");
        for (path, good) in stored.iter().zip(&good) {
            assert!(!path.is_symlink(), "{what}");
            assert!(std::fs::read(path).unwrap() == *good, "{what}: {path:?}");
        }
        assert_eq!(chapter(&env, &library, book).unwrap(), read, "{what}");
        let after = env.core.book(&library, book).unwrap();
        assert_eq!(after.annotations, before.annotations, "{what}");
        assert_eq!(after.files, before.files, "{what}");
        let opened = env.core.open_reader(&library, book).unwrap();
        assert_eq!(
            opened.position.map(|place| place.offset),
            Some(12),
            "{what}"
        );
    }
}

#[test]
fn an_add_of_the_original_file_puts_a_damaged_file_of_the_book_back() {
    an_add_puts_each_damaged_file_back("harbour.epub", &epub3());
}

#[test]
fn an_add_of_the_original_file_puts_a_damaged_conversion_of_the_book_back() {
    let mobi = books::mobi(&harbour(), MobiCompression::None);
    an_add_puts_each_damaged_file_back("harbour.mobi", &mobi);
    an_add_puts_each_damaged_file_back("harbour.epub", &books::epub(&harbour()));
}

/// The open file stays the same file, so the app that holds it open reads the damaged bytes.
fn damage_in_place(path: &Path) {
    let length = std::fs::metadata(path).unwrap().len();
    std::fs::write(path, vec![0; length as usize]).unwrap();
}

#[test]
fn an_open_book_reads_the_file_that_an_add_put_back() {
    let env = Env::new();
    let (library, book, file) = read_book(&env, "harbour.epub", &epub3());
    let read = chapter(&env, &library, book).unwrap();
    env.core.close_all();
    env.core.open_reader(&library, book).unwrap();
    damage_in_place(&env.core.book(&library, book).unwrap().files[0].path);
    let damaged = env.core.reader_chapter(&library, book, 0);
    assert_ne!(
        damaged.as_ref().ok(),
        Some(&read),
        "setup: the damage shows"
    );
    env.core.add_books(&library, &[file]).unwrap();
    assert_eq!(chapter(&env, &library, book).unwrap(), read);
}

#[test]
fn an_open_comic_reads_the_file_that_an_add_put_back() {
    let env = Env::new();
    let library = env.core.create_library("Library").unwrap().id;
    let file = env.file("tides.cbz", &books::cbz("Tides", "Ada Brook", 3));
    let report = env.core.add_books(&library, std::slice::from_ref(&file));
    let book = report.unwrap().added[0];
    env.core.open_comic(&library, book).unwrap();
    damage_in_place(&env.core.book(&library, book).unwrap().files[0].path);
    let error = env.core.comic_page(&library, book, 2).unwrap_err();
    assert_eq!(error.message, text!("formats-book-does-not-read"));
    env.core.add_books(&library, &[file]).unwrap();
    assert!(env.core.comic_page(&library, book, 2).unwrap().is_file());
}

#[test]
fn an_add_of_a_book_that_is_whole_changes_no_file_and_no_record() {
    let env = Env::new();
    let (library, book, file) = read_book(&env, "harbour.epub", &books::epub(&harbour()));
    let stored = env.core.book(&library, book).unwrap().files;
    assert_eq!(stored.len(), 2, "setup: the book has a conversion");
    let data = support::data_folder(&env.core, &library);
    let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    for file in &stored {
        let open = std::fs::File::options().write(true).open(&file.path);
        open.unwrap().set_modified(old).unwrap();
    }
    let records = support::record_count(&data);
    env.core.add_books(&library, &[file]).unwrap();
    for file in &stored {
        let written = std::fs::metadata(&file.path).unwrap().modified().unwrap();
        assert_eq!(written, old, "{:?}", file.path);
    }
    assert_eq!(support::record_count(&data), records);
}
