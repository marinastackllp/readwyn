use std::path::{Path, PathBuf};

use crate::support::{self, Env};
use ryn_api::calls::*;
use ryn_api::{
    AddStep, ApiResult, BookDetail, BookId, BookQuery, ErrorKind, Format, HighlightColor,
    LibraryId, NewHighlight, RenderChapter,
};
use ryn_fixtures::books::{self, BookSpec, MobiCompression};
use ryn_host::add_files::AddMode;
use ryn_store::{BlobRef, Event, Store};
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
    assert_eq!(error.unwrap_err().message, text!("core-library-damaged"));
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
    converted_epub(&harbour())
}

fn converted_epub(spec: &BookSpec) -> Vec<u8> {
    let env = Env::new();
    let library = env.core.create_library("Library").unwrap().id;
    let file = env.file("harbour.epub", &books::epub(spec));
    let book = env.core.add_books(&library, &[file]).unwrap().added[0];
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

/// The converter of today gives other bytes than this conversion.
fn older_conversion(env: &Env, library: &LibraryId, book: BookId) -> BlobRef {
    let source = blob_of(&file_of_the_mobi(env, library, book));
    let mut edition = harbour();
    edition.chapters[0].push("A line of the older converter.".into());
    let epub = converted_epub(&edition);
    ryn_host::with_store(&env.core, library, |store| {
        let blob = store.put_blob_bytes(&epub, "epub").unwrap();
        store
            .append(vec![Event::ConversionAdded {
                book,
                source,
                blob: blob.clone(),
                size: epub.len() as u64,
                converter: ryn_convert::CONVERTER_VERSION,
                notes: Vec::new(),
            }])
            .unwrap();
        Ok(blob)
    })
    .unwrap()
}

fn blob_of(path: &Path) -> BlobRef {
    path.file_name().unwrap().to_str().unwrap().parse().unwrap()
}

#[cfg(unix)]
#[test]
fn an_add_replaces_no_file_that_only_does_not_read_now() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let env = Env::new();
    let mobi = books::mobi(&harbour(), MobiCompression::None);
    let (library, book, file) = read_book(&env, "harbour.mobi", &mobi);
    older_conversion(&env, &library, book);
    let data = support::data_folder(&env.core, &library);
    let before = env.core.book(&library, book).unwrap().files;
    assert_eq!(before.len(), 2, "setup: the MOBI and its older conversion");
    let records = support::record_count(&data);
    let set_mode = |path: &Path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap()
    };
    for stored in &before {
        let inode = std::fs::metadata(&stored.path).unwrap().ino();
        set_mode(&stored.path, 0o000);
        let refused = std::fs::read(&stored.path).unwrap_err();
        let report = env.core.add_books(&library, std::slice::from_ref(&file));
        let failed = report.unwrap().failed;
        set_mode(&stored.path, 0o644);
        let reason = ryn_api::fault::io_error(&stored.path, &refused);
        assert_eq!(failed, [(file.clone(), reason)]);
        assert_eq!(std::fs::metadata(&stored.path).unwrap().ino(), inode);
    }
    assert_eq!(support::record_count(&data), records);
    assert_eq!(env.core.book(&library, book).unwrap().files, before);
}

#[test]
fn a_change_during_the_conversion_of_an_add_wins_over_the_conversion() {
    type Change = fn(&mut Store, BookId, &BlobRef, &[u8]);
    let changes: [Change; 4] = [
        |store, book, _, _| {
            store.append(vec![Event::BookRemoved { book }]).unwrap();
        },
        |store, book, _, _| {
            let format = Format::Mobi;
            let event = Event::FormatRemoved { book, format };
            store.append(vec![event]).unwrap();
        },
        |store, book, source, _| {
            let blob = store.put_blob_bytes(b"other", "epub").unwrap();
            let event = Event::ConversionAdded {
                book,
                source: source.clone(),
                blob,
                size: 5,
                converter: ryn_convert::CONVERTER_VERSION,
                notes: Vec::new(),
            };
            store.append(vec![event]).unwrap();
        },
        |store, _, _, older| {
            store.put_blob_bytes(older, "epub").unwrap();
        },
    ];
    for change in changes {
        let env = Env::new();
        let mobi = books::mobi(&harbour(), MobiCompression::None);
        let (library, book, file) = read_book(&env, "harbour.mobi", &mobi);
        let lost = older_conversion(&env, &library, book);
        let source = blob_of(&file_of_the_mobi(&env, &library, book));
        let older = ryn_host::with_store(&env.core, &library, |store| {
            let path = store.blobs().path(&lost);
            let older = std::fs::read(&path).unwrap();
            std::fs::remove_file(path).unwrap();
            Ok(older)
        })
        .unwrap();
        let data = support::data_folder(&env.core, &library);
        let mut records = None;
        let files = [(file, AddMode::Check)];
        ryn_add::doors::add_book_files_seen(&env.core, &library, &files, &mut |progress| {
            if progress.step == AddStep::Converting && records.is_none() {
                ryn_host::with_store(&env.core, &library, |store| {
                    change(store, book, &source, &older);
                    Ok(())
                })
                .unwrap();
                records = Some(support::record_count(&data));
            }
        })
        .unwrap();
        let records = records.expect("setup: the add converts the book");
        assert_eq!(support::record_count(&data), records);
    }
}

#[test]
fn an_add_records_a_new_conversion_if_the_older_one_is_gone() {
    let env = Env::new();
    let mobi = books::mobi(&harbour(), MobiCompression::None);
    let (library, book, file) = read_book(&env, "harbour.mobi", &mobi);
    let before = env.core.book(&library, book).unwrap();
    let read = chapter(&env, &library, book).unwrap();
    older_conversion(&env, &library, book);
    let older = env.core.book(&library, book).unwrap();
    std::fs::remove_file(&older.reading_epub().unwrap().path).unwrap();
    let report = env.core.add_books(&library, std::slice::from_ref(&file));
    assert_eq!(report.unwrap().duplicates, [(file, book)]);
    let after = env.core.book(&library, book).unwrap();
    let hash = |book: &BookDetail| book.reading_epub().unwrap().content_hash.clone();
    assert_ne!(hash(&older), hash(&before), "setup: other bytes");
    assert_eq!(hash(&after), hash(&before));
    assert_eq!(after.annotations, before.annotations);
    assert_eq!(chapter(&env, &library, book).unwrap(), read);
}

fn file_of_the_mobi(env: &Env, library: &LibraryId, book: BookId) -> PathBuf {
    let files = env.core.book(library, book).unwrap().files;
    let mobi = files.into_iter().find(|file| file.format == Format::Mobi);
    mobi.unwrap().path
}
