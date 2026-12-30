use std::path::{Path, PathBuf};

use crate::support::{Env, record_count};
use ryn_api::calls::*;
use ryn_api::{
    BookId, ErrorKind, FileContent, FileId, FileOpening, Format, LibraryId, OpenFile,
    ReadingPosition,
};
use ryn_fixtures::locked_pdf::{self, Cipher, Lock};
use ryn_fixtures::{BookSpec, MobiCompression, books};
use ryn_view::open_stores::OpenStores;
use ryn_view::opened::actions::{add_reader_file, attach_reader};
use ryn_view::opened::place::PlaceOfAdd;
use ryn_view::opened::{AttachRequest, Attached};

fn spec(title: &str) -> BookSpec {
    BookSpec::new(title, "Mary Shelley")
}

fn epub_bytes(title: &str) -> Vec<u8> {
    books::epub(&spec(title))
}

fn add(env: &Env, library: &LibraryId, path: &Path) -> BookId {
    let report = env.core.add_books(library, &[path.to_owned()]).unwrap();
    assert_eq!(report.failed, []);
    report.added[0]
}

fn outside(opening: FileOpening) -> OpenFile {
    match opening {
        FileOpening::Outside(file) => *file,
        other => panic!("the file should be outside the libraries: {other:?}"),
    }
}

fn opened_files(env: &Env) -> PathBuf {
    env.paths.cache_root.join("opened-files")
}

fn files_under(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                folders.push(entry.path());
            } else {
                found.push(entry.path());
            }
        }
    }
    found.sort();
    found
}

#[test]
fn a_file_of_the_current_library_opens_that_book() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let path = env.file("frankenstein.epub", &epub_bytes("Frankenstein"));
    let book = add(&env, &home, &path);
    let opening = env.core.open_file(&path, Some(&home)).unwrap();
    assert_eq!(
        opening,
        FileOpening::InLibrary {
            library: home.clone(),
            book
        }
    );
    assert_eq!(files_under(&opened_files(&env)), Vec::<PathBuf>::new());
}

#[test]
fn a_copy_of_the_file_under_another_name_is_the_same_file() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let bytes = epub_bytes("Frankenstein");
    let book = add(&env, &home, &env.file("frankenstein.epub", &bytes));
    let copy = env.file("a copy from the desktop.epub", &bytes);
    assert_eq!(
        env.core.open_file(&copy, None).unwrap(),
        FileOpening::InLibrary {
            library: home,
            book
        }
    );
}

#[test]
fn a_file_of_one_other_library_opens_there() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let classics = env.core.create_library("Classics").unwrap().id;
    let path = env.file("middlemarch.epub", &epub_bytes("Middlemarch"));
    let book = add(&env, &classics, &path);
    assert_eq!(
        env.core.open_file(&path, Some(&home)).unwrap(),
        FileOpening::InLibrary {
            library: classics,
            book
        }
    );
}

#[test]
fn the_current_library_wins_over_a_library_where_the_reader_read_it_later() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let classics = env.core.create_library("Classics").unwrap().id;
    let path = env.file("emma.epub", &epub_bytes("Emma"));
    let at_home = add(&env, &home, &path);
    let in_classics = add(&env, &classics, &path);
    read_some(&env, &classics, in_classics, 50);
    assert_eq!(
        env.core.open_file(&path, Some(&home)).unwrap(),
        FileOpening::InLibrary {
            library: home,
            book: at_home
        }
    );
}

fn read_some(env: &Env, library: &LibraryId, book: BookId, share: u32) {
    let reader = env.core.open_reader(library, book).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[0].clone(),
        offset: reader.chapter_lengths[0] * share / 100,
    };
    env.core
        .set_reading_position(library, book, &position)
        .unwrap();
    env.core.close_reader(library, book).unwrap();
    assert!(
        env.core
            .book(library, book)
            .unwrap()
            .row
            .last_read
            .is_some()
    );
}

#[test]
fn of_several_other_libraries_the_one_read_last_wins() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let classics = env.core.create_library("Classics").unwrap().id;
    let work = env.core.create_library("Work").unwrap().id;
    let path = env.file("emma.epub", &epub_bytes("Emma"));
    let in_classics = add(&env, &classics, &path);
    let at_work = add(&env, &work, &path);
    read_some(&env, &work, at_work, 50);
    read_some(&env, &classics, in_classics, 50);
    assert_eq!(
        env.core.open_file(&path, Some(&home)).unwrap(),
        FileOpening::InLibrary {
            library: classics.clone(),
            book: in_classics
        }
    );
    read_some(&env, &work, at_work, 80);
    assert_eq!(
        env.core.open_file(&path, Some(&home)).unwrap(),
        FileOpening::InLibrary {
            library: work,
            book: at_work
        }
    );
}

#[test]
fn of_several_libraries_that_never_read_it_the_first_of_the_list_wins() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let classics = env.core.create_library("Classics").unwrap().id;
    let work = env.core.create_library("Work").unwrap().id;
    let path = env.file("emma.epub", &epub_bytes("Emma"));
    let in_classics = add(&env, &classics, &path);
    add(&env, &work, &path);
    assert_eq!(
        env.core.open_file(&path, Some(&home)).unwrap(),
        FileOpening::InLibrary {
            library: classics,
            book: in_classics
        }
    );
}

#[test]
fn another_edition_with_the_same_title_is_in_no_library() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let mut edition = spec("Frankenstein");
    add(&env, &home, &env.file("1818.epub", &books::epub(&edition)));
    edition.chapters[0].push("A preface of the later edition.".to_owned());
    let other = env.file("1831.epub", &books::epub(&edition));
    let file = outside(env.core.open_file(&other, Some(&home)).unwrap());
    let FileContent::Book(book) = &file.content else {
        panic!("an EPUB opens as a book");
    };
    assert_eq!(book.title, "Frankenstein");
    assert_eq!(book.position, None);
    assert_eq!(book.bookmarks, []);
}

#[test]
fn a_removed_book_has_the_file_no_more() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let path = env.file("emma.epub", &epub_bytes("Emma"));
    let book = add(&env, &home, &path);
    env.core.remove_book(&home, book).unwrap();
    outside(env.core.open_file(&path, Some(&home)).unwrap());
}

#[test]
fn the_converted_epub_of_a_book_counts_as_its_file() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let mobi = books::mobi(&spec("Persuasion"), MobiCompression::None);
    let book = add(&env, &home, &env.file("persuasion.mobi", &mobi));
    let epub = env
        .core
        .book(&home, book)
        .unwrap()
        .reading_epub()
        .unwrap()
        .path
        .clone();
    assert_eq!(
        env.core.open_file(&epub, None).unwrap(),
        FileOpening::InLibrary {
            library: home,
            book
        }
    );
}

#[test]
fn a_file_outside_the_libraries_reads_and_finds_and_saves_nothing() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let log_before = record_count(&data);
    let path = env.file("loose.epub", &epub_bytes("Loose Leaves"));
    let file = outside(env.core.open_file(&path, Some(&home)).unwrap());
    let FileContent::Book(book) = &file.content else {
        panic!("an EPUB opens as a book");
    };
    assert!(!book.chapters.is_empty());
    let chapter = env.core.file_chapter(file.id, 0).unwrap();
    assert_eq!(chapter.path, book.chapters[0]);
    assert_eq!(chapter.highlights, []);
    assert!(env.core.file_chapter(file.id, 999).is_err());
    let found = env.core.search_file(file.id, "the").unwrap();
    assert!(!found.matches.is_empty());
    let contexts = env
        .core
        .file_contexts(file.id, &found.matches[..1])
        .unwrap();
    assert_eq!(contexts.len(), 1);
    assert_eq!(record_count(&data), log_before, "no record");
    assert_eq!(env.core.library_stats(&home).unwrap().books, 0);
    assert_eq!(
        files_under(&env.paths.cache_root.join(&home.0).join("reader")),
        Vec::<PathBuf>::new(),
        "no image of the file in the cache of a library"
    );
    assert_eq!(file.copy.file_name().unwrap(), "loose.epub");
    assert!(file.copy.starts_with(opened_files(&env)));
    assert!(file.copy.is_file());
    env.core.close_file(file.id).unwrap();
    assert_eq!(files_under(&opened_files(&env)), Vec::<PathBuf>::new());
    assert!(env.core.file_chapter(file.id, 0).is_err());
    env.core.close_file(file.id).unwrap();
}

#[test]
fn the_same_file_again_opens_no_second_time() {
    let env = Env::new();
    let bytes = epub_bytes("Loose Leaves");
    let path = env.file("loose.epub", &bytes);
    let file = outside(env.core.open_file(&path, None).unwrap());
    assert_eq!(
        env.core.open_file(&path, None).unwrap(),
        FileOpening::AlreadyOpen(file.id)
    );
    let copy = env.file("the same.epub", &bytes);
    assert_eq!(
        env.core.open_file(&copy, None).unwrap(),
        FileOpening::AlreadyOpen(file.id)
    );
    let folders = std::fs::read_dir(opened_files(&env)).unwrap().count();
    assert_eq!(folders, 1, "the second open keeps no copy");
}

#[test]
fn two_files_stay_apart_while_the_next_one_opens() {
    let env = Env::new();
    let first = outside(
        env.core
            .open_file(&env.file("a.epub", &epub_bytes("One")), None)
            .unwrap(),
    );
    let second = outside(
        env.core
            .open_file(&env.file("b.epub", &epub_bytes("Two")), None)
            .unwrap(),
    );
    assert_ne!(first.id, second.id);
    env.core.close_file(first.id).unwrap();
    assert!(env.core.file_chapter(second.id, 0).is_ok());
    assert!(second.copy.is_file());
}

#[test]
fn a_mobi_and_a_pdf_open_through_a_conversion_in_the_cache() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let mobi = env.file(
        "persuasion.mobi",
        &books::mobi(&spec("Persuasion"), MobiCompression::None),
    );
    let pdf = env.file("persuasion.pdf", &books::pdf(&spec("Persuasion")));
    for path in [mobi, pdf] {
        let file = outside(env.core.open_file(&path, Some(&home)).unwrap());
        let FileContent::Book(book) = &file.content else {
            panic!("{} opens as a book", path.display());
        };
        assert!(!book.chapters.is_empty(), "{}", path.display());
        assert!(env.core.file_chapter(file.id, 0).is_ok());
        assert!(!files_under(&opened_files(&env)).is_empty());
        env.core.close_file(file.id).unwrap();
        assert_eq!(files_under(&opened_files(&env)), Vec::<PathBuf>::new());
    }
    assert_eq!(env.core.library_stats(&home).unwrap().books, 0);
}

#[test]
fn a_comic_opens_in_the_page_reader_and_its_pages_stay_in_the_cache_folder() {
    let Some(comics) = ryn_test_rules::private::file("corpus/comics") else {
        return;
    };
    let env = Env::new();
    for name in [
        "the-lantern-keeper-1.cbz",
        "night-train-to-kyoto-1.cb7",
        "harbour-sketches.cbt",
    ] {
        let file = outside(env.core.open_file(&comics.join(name), None).unwrap());
        let FileContent::Comic(comic) = &file.content else {
            panic!("{name} opens as a comic");
        };
        assert!(!comic.pages.is_empty());
        assert_eq!(comic.position, None);
        let page = env.core.file_page(file.id, 0).unwrap();
        assert!(page.is_file());
        assert!(page.starts_with(opened_files(&env)), "{name}");
        assert!(env.core.file_page(file.id, 9999).is_err());
        env.core.close_file(file.id).unwrap();
        assert_eq!(files_under(&opened_files(&env)), Vec::<PathBuf>::new());
    }
}

/// The file has no copy in the library, so an add puts nothing back.
#[test]
fn a_damaged_file_outside_the_libraries_does_not_tell_the_user_to_add_it_again() {
    let env = Env::new();
    let comic = books::cbz("Tides", "Ada Brook", 3);
    let path = env.file("tides.cbz", &comic);
    let file = outside(env.core.open_file(&path, None).unwrap());
    let [copy] = &files_under(&opened_files(&env))[..] else {
        panic!("the app reads its own copy of the file");
    };
    std::fs::write(copy, vec![0; comic.len()]).unwrap();
    let error = env.core.file_page(file.id, 2).unwrap_err();
    assert_eq!(error.message, ryn_text::text!("formats-file-does-not-read"));
}

#[test]
fn a_file_that_does_not_read_gives_a_clear_error_and_leaves_nothing() {
    let env = Env::new();
    let damaged = env.file("damaged.epub", b"PK\x03\x04 this is no book at all");
    let notes = env.file("notes.txt", b"just some notes");
    let scan = env.file(
        "scan.pdf",
        b"%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
        3 0 obj << /Type /Page /MediaBox [0 0 612 792] >> endobj\n\
        trailer << /Root 1 0 R >>\n%%EOF",
    );
    for (path, name) in [
        (&damaged, "damaged.epub"),
        (&notes, "notes.txt"),
        (&scan, "scan.pdf"),
    ] {
        let error = env.core.open_file(path, None).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid, "{name}");
        assert!(error.message.contains(name), "{}", error.message);
        assert_eq!(files_under(&opened_files(&env)), Vec::<PathBuf>::new());
    }
}

#[test]
fn a_folder_a_pipe_and_a_missing_file_are_refused_at_once() {
    let env = Env::new();
    let folder = env.dir.path().join("a folder.epub");
    std::fs::create_dir(&folder).unwrap();
    let error = env.core.open_file(&folder, None).unwrap_err();
    assert!(error.message.contains("folder"), "{}", error.message);

    #[cfg(unix)]
    {
        let pipe = env.dir.path().join("pipe.epub");
        let name = std::ffi::CString::new(pipe.to_str().unwrap()).unwrap();
        // SAFETY: `name` is a valid C string.
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        let error = env.core.open_file(&pipe, None).unwrap_err();
        assert!(
            error.message.contains("not a book file"),
            "{}",
            error.message
        );
    }

    let error = env
        .core
        .open_file(&env.dir.path().join("gone.epub"), None)
        .unwrap_err();
    assert!(error.message.contains("gone.epub"), "{}", error.message);
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_opens_its_file_under_the_name_of_the_link() {
    let env = Env::new();
    let target = env.file("target.epub", &epub_bytes("Linked"));
    let link = env.dir.path().join("link.epub");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let file = outside(env.core.open_file(&link, None).unwrap());
    assert_eq!(file.copy.file_name().unwrap(), "link.epub");
    let dangling = env.dir.path().join("dangling.epub");
    std::os::unix::fs::symlink(env.dir.path().join("nothing"), &dangling).unwrap();
    assert!(env.core.open_file(&dangling, None).is_err());
}

#[test]
fn a_file_over_the_limit_is_refused_before_it_is_read() {
    let env = Env::new();
    let path = env.dir.path().join("huge.epub");
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(ryn_core::MAX_OPENED_FILE + 1).unwrap();
    let error = env.core.open_file(&path, None).unwrap_err();
    assert!(error.message.contains("too large"), "{}", error.message);
    assert_eq!(files_under(&opened_files(&env)), Vec::<PathBuf>::new());
}

#[test]
fn the_copy_of_an_open_file_adds_with_the_name_of_the_file() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let path = env.file("persuasion.epub", &epub_bytes("Persuasion"));
    let file = outside(env.core.open_file(&path, Some(&home)).unwrap());
    let report = env
        .core
        .add_books(&home, std::slice::from_ref(&file.copy))
        .unwrap();
    let book = report.added[0];
    let detail = env.core.book(&home, book).unwrap();
    assert_eq!(detail.files[0].format, Format::Epub);
    assert_eq!(
        detail.files[0].original_name.as_deref(),
        Some("persuasion.epub")
    );
    env.core.close_file(file.id).unwrap();
    assert_eq!(
        env.core.open_file(&path, None).unwrap(),
        FileOpening::InLibrary {
            library: home,
            book
        }
    );
}

#[test]
fn the_files_of_an_earlier_run_go_at_the_start() {
    let env = Env::new();
    let path = env.file("loose.epub", &epub_bytes("Loose Leaves"));
    let file = outside(env.core.open_file(&path, None).unwrap());
    assert!(file.copy.is_file());
    env.core.clear_opened_files();
    assert_eq!(files_under(&opened_files(&env)), Vec::<PathBuf>::new());
}

#[test]
fn a_chapter_of_a_file_that_is_not_open_is_an_error() {
    let env = Env::new();
    assert_eq!(
        env.core.file_chapter(FileId(77), 0).unwrap_err().kind,
        ErrorKind::NotFound
    );
}

#[test]
fn a_palm_database_of_another_reader_is_no_book_file() {
    let env = Env::new();
    let mut bytes = vec![0u8; 78];
    bytes[..8].copy_from_slice(b"Zoo Book");
    bytes[60..68].copy_from_slice(b"DataPlkr");
    bytes[76..78].copy_from_slice(&1u16.to_be_bytes());
    bytes.extend(86u32.to_be_bytes());
    bytes.extend([0; 4]);
    bytes.extend(b"Zoo text.");
    let path = env.file("Zoo Book.pdb", &bytes);
    let error = env.core.open_file(&path, None).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(
        error.message.contains("is not a book file"),
        "{}",
        error.message
    );
    assert_eq!(files_under(&opened_files(&env)), Vec::<PathBuf>::new());
}

#[test]
fn a_pdf_opens_unless_it_needs_a_password() {
    let env = Env::new();
    let lock = Lock::new(Cipher::Aes256Revision6);
    let open = locked_pdf::pdf("The tide came in at noon.", &lock);
    let open = env.file("open.pdf", &open);
    let file = outside(env.core.open_file(&open, None).unwrap());
    let FileContent::Book(book) = &file.content else {
        panic!("a PDF opens as a book");
    };
    assert_eq!(book.title, "Locked Notes");
    let lock = Lock {
        user_password: "sesame",
        ..lock
    };
    let locked = locked_pdf::pdf("The tide came in at noon.", &lock);
    let locked = env.file("locked.pdf", &locked);
    let error = env.core.open_file(&locked, None).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(
        error.message,
        ryn_text::text!("core-open-needs-password", name = "locked.pdf")
    );
}

#[test]
fn a_file_with_copy_protection_says_so_and_leaves_nothing() {
    let env = Env::new();
    let mobi = books::mobi(&spec("Persuasion"), MobiCompression::None);
    let mobi = env.file("bought.mobi", &ryn_fixtures::protection::mobi(mobi));
    let pdf = ryn_fixtures::protection::pdf(books::pdf(&spec("Persuasion")));
    let pdf = env.file("bought.pdf", &pdf);
    for (path, name) in [(mobi, "bought.mobi"), (pdf, "bought.pdf")] {
        let error = env.core.open_file(&path, None).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid, "{name}");
        assert_eq!(
            error.message,
            ryn_text::text!("core-open-protected", name = name)
        );
        assert_eq!(files_under(&opened_files(&env)), Vec::<PathBuf>::new());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_file_with_a_long_name_that_is_not_utf_8_opens_and_adds() {
    use std::os::unix::ffi::OsStringExt;
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let mut name = vec![0xE0; 90];
    name.extend(b".epub");
    let path = env.dir.path().join(std::ffi::OsString::from_vec(name));
    std::fs::write(&path, epub_bytes("Persuasion")).unwrap();
    let file = outside(env.core.open_file(&path, Some(&home)).unwrap());
    let copy = file.copy.file_name().unwrap().to_str().unwrap();
    assert!(copy.ends_with("\u{fffd}.epub"), "{copy}");
    let book = add(&env, &home, &file.copy);
    assert_eq!(env.core.book(&home, book).unwrap().row.title, "Persuasion");
}

fn left_at(mut content: FileContent, place: &ReadingPosition) -> FileContent {
    match &mut content {
        FileContent::Book(book) => book.position = Some(place.clone()),
        FileContent::Comic(comic) => comic.position = Some(place.clone()),
    }
    content
}

fn stored_place(env: &Env, library: &LibraryId, book: BookId) -> Option<ReadingPosition> {
    if env.core.book(library, book).unwrap().is_comic() {
        env.core.comic_book(library, book).unwrap().position
    } else {
        env.core.reader_book(library, book).unwrap().position
    }
}

#[test]
fn an_add_stores_the_place_of_a_reader_that_closed_before_its_end() {
    let comic = books::cbz("Panels", "Ann Author", 4);
    for (name, bytes) in [
        ("frankenstein.epub", epub_bytes("Frankenstein")),
        ("panels.cbz", comic),
    ] {
        let env = Env::new();
        let home = env.core.create_library("Home").unwrap().id;
        let file = outside(env.core.open_file(&env.file(name, &bytes), None).unwrap());
        let place = match &file.content {
            FileContent::Book(book) => ReadingPosition {
                chapter: book.chapters[0].clone(),
                offset: book.chapter_lengths[0] / 2,
            },
            FileContent::Comic(comic) => comic.position_of(2),
        };
        let add = |library: &LibraryId, place: &ReadingPosition| {
            let of_add = PlaceOfAdd::default();
            of_add.begin(true);
            let left = of_add.leave(left_at(file.content.clone(), place));
            assert_eq!(left, None, "the library does not have the file yet");
            let added = add_reader_file(
                &env.core,
                library,
                file.copy.clone(),
                &OpenStores::default(),
                &of_add,
            );
            let added = added.unwrap().unwrap();
            assert_eq!(added.place, Ok(()));
            let duplicates = added.report.duplicates.iter().map(|(_, book)| *book);
            added.report.added.iter().copied().chain(duplicates).next()
        };
        let book = add(&home, &place).expect("the book");
        assert_eq!(stored_place(&env, &home, book), Some(place.clone()));
        let progress = env.core.book(&home, book).unwrap().row.percent_read;
        assert!(
            progress.is_some_and(|percent| percent > 0.0),
            "{progress:?}"
        );

        let earlier = ReadingPosition {
            offset: 1,
            ..place.clone()
        };
        assert_eq!(add(&home, &earlier), Some(book), "the same file again");
        assert_eq!(stored_place(&env, &home, book), Some(place), "{name}");
    }
}

#[test]
fn the_last_place_of_a_file_that_opens_again_after_its_add_replaces_only_its_own_place() {
    let comic = books::cbz("Panels", "Ann Author", 6);
    for (name, bytes) in [
        ("frankenstein.epub", epub_bytes("Frankenstein")),
        ("panels.cbz", comic),
    ] {
        let env = Env::new();
        let home = env.core.create_library("Home").unwrap().id;
        let file = outside(env.core.open_file(&env.file(name, &bytes), None).unwrap());
        // A book at its last place is read.
        let places: Vec<ReadingPosition> = match &file.content {
            FileContent::Book(book) => (1..=5)
                .map(|part| ReadingPosition {
                    chapter: book.chapters.last().unwrap().clone(),
                    offset: book.chapter_lengths.last().unwrap() * part / 5,
                })
                .collect(),
            FileContent::Comic(comic) => [1, 2, 3, 4, 5].map(|at| comic.position_of(at)).into(),
        };
        let of_add = PlaceOfAdd::default();
        of_add.begin(true);
        of_add.leave(left_at(file.content.clone(), &places[1]));
        let stores = OpenStores::default();
        let added = add_reader_file(&env.core, &home, file.copy.clone(), &stores, &of_add);
        let added = added.unwrap().unwrap();
        assert_eq!(added.place, Ok(()));
        let book = added.report.added[0];
        let request = AttachRequest {
            library: home.clone(),
            book,
            comic: matches!(file.content, FileContent::Comic(_)),
            place: of_add.clone(),
        };
        let is_in_place = || {
            let answer = attach_reader(&env.core, &request).unwrap().unwrap();
            env.core.close_reader(&home, book).unwrap();
            let position = match answer.opened {
                Attached::Book(book) => book.position,
                Attached::Comic(comic) => comic.position,
            };
            !answer.has_progress && position.is_none()
        };
        for at in [1, 3, 4, 2] {
            if let Some(left) = of_add.leave(left_at(file.content.clone(), &places[at])) {
                assert_eq!(left.store(&env.core), Ok(()));
            }
            let is_read = env.core.book(&home, book).unwrap().row.read_to_end();
            assert_eq!(is_read, at == 4, "{name}, {at}");
            let place = (!is_read).then(|| places[at].clone());
            assert_eq!(stored_place(&env, &home, book), place, "{name}, {at}");
            assert!(is_in_place(), "{name}, {at}");
        }

        let start = match &file.content {
            FileContent::Book(book) => ReadingPosition {
                chapter: book.chapters[0].clone(),
                offset: 0,
            },
            FileContent::Comic(comic) => comic.position_of(0),
        };
        for place in [&places[4], &start, &places[2]] {
            let left = of_add.leave(left_at(file.content.clone(), place));
            assert_eq!(left.expect("a place").store(&env.core), Ok(()));
            assert!(is_in_place(), "{name}, {place:?}");
        }
        let place = stored_place(&env, &home, book);
        assert_eq!(place.as_ref(), Some(&places[2]), "{name}: after the start");

        env.core
            .set_reading_position(&home, book, &places[0])
            .unwrap();
        assert!(!is_in_place(), "{name}: another reader moved the place");
        let left = of_add.leave(left_at(file.content.clone(), &places[1]));
        assert_eq!(left.expect("a place").store(&env.core), Ok(()));
        let place = stored_place(&env, &home, book);
        assert_eq!(place.as_ref(), Some(&places[0]), "{name}");
    }
}

/// Another reader finishes the book after the add stored the end and then a middle place.
fn finished_by_another_reader(check: impl Fn(&Env, &AttachRequest, &FileContent)) {
    for (name, bytes) in [
        ("frankenstein.epub", epub_bytes("Frankenstein")),
        ("panels.cbz", books::cbz("Panels", "Ann Author", 6)),
    ] {
        let env = Env::new();
        let home = env.core.create_library("Home").unwrap().id;
        let file = outside(env.core.open_file(&env.file(name, &bytes), None).unwrap());
        let (end, middle, last) = match &file.content {
            FileContent::Book(book) => {
                let at = |part| ReadingPosition {
                    chapter: book.chapters.last().unwrap().clone(),
                    offset: book.chapter_lengths.last().unwrap() * part / 5,
                };
                (at(5), at(2), at(4))
            }
            FileContent::Comic(comic) => (
                comic.position_of(5),
                comic.position_of(2),
                comic.position_of(4),
            ),
        };
        let place = PlaceOfAdd::default();
        place.begin(true);
        let stores = OpenStores::default();
        let added = add_reader_file(&env.core, &home, file.copy.clone(), &stores, &place);
        let request = AttachRequest {
            library: home.clone(),
            book: added.unwrap().unwrap().report.added[0],
            comic: matches!(file.content, FileContent::Comic(_)),
            place,
        };
        for at in [&end, &middle] {
            let left = request.place.leave(left_at(file.content.clone(), at));
            assert_eq!(left.expect("a place").store(&env.core), Ok(()));
        }
        env.core
            .set_reading_position(&home, request.book, &end)
            .unwrap();
        check(&env, &request, &left_at(file.content.clone(), &last));
        let row = env.core.book(&home, request.book).unwrap().row;
        assert!(row.read_to_end(), "{name}: {:?} %", row.percent_read);
    }
}

#[test]
fn a_file_that_closes_after_another_reader_finished_its_book_keeps_the_book_read() {
    finished_by_another_reader(|env, request, last| {
        let left = request.place.leave(last.clone()).expect("a place");
        assert_eq!(left.store(&env.core), Ok(()));
    });
}

#[test]
fn a_file_that_shows_after_another_reader_finished_its_book_does_not_stay_at_its_place() {
    finished_by_another_reader(|env, request, _| {
        let answer = attach_reader(&env.core, request).unwrap().unwrap();
        assert!(answer.has_progress, "the book opens anew");
        env.core
            .close_reader(&request.library, request.book)
            .unwrap();
    });
}
