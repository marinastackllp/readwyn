use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::fault::Fault;
use ryn_api::{
    AddReport, CannotImport, DeviceImportReport, Format, ImportStep, JobKind, JobState, LibraryId,
    SyncDirection,
};
use ryn_fixtures::kindle::{KindleBook, kindle_mobi, write_kindle};
use ryn_fixtures::kobo::{
    CalibreDeviceEntry, KoboBook, KoboHighlight, KoboStoreBook, add_store_books,
    write_calibre_device_files, write_device,
};
use ryn_fixtures::locked_pdf::{self, Cipher, Lock};
use ryn_fixtures::{BookSpec, books, protection};

/// The time of a folder tells a file that was there only for a moment.
type State = BTreeMap<PathBuf, (Option<Vec<u8>>, SystemTime)>;

fn state(root: &Path) -> State {
    let time = std::fs::metadata(root).unwrap().modified().unwrap();
    let mut out = State::from([(root.to_owned(), (None, time))]);
    let mut folders = vec![root.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let time = std::fs::metadata(&path).unwrap().modified().unwrap();
            if path.is_dir() {
                folders.push(path.clone());
                out.insert(path, (None, time));
            } else {
                let bytes = std::fs::read(&path).unwrap();
                out.insert(path, (Some(bytes), time));
            }
        }
    }
    out
}

fn spec(title: &str, author: &str) -> BookSpec {
    BookSpec::new(title, author)
}

fn on_kobo(path: &str, title: &str, author: &str, file: Vec<u8>) -> KoboBook {
    let mut book = KoboBook::new(path, title, author);
    book.file = Some(file);
    book
}

fn epub(title: &str, author: &str) -> Vec<u8> {
    books::epub(&spec(title, author))
}

fn library(env: &Env) -> LibraryId {
    env.core.create_library("Home library").unwrap().id
}

fn list(env: &Env, lib: &LibraryId, mount: &Path) -> Vec<(String, Option<CannotImport>)> {
    let found = env.core.device_import_books(lib, mount).unwrap();
    found
        .books
        .into_iter()
        .map(|b| (b.title, b.cannot))
        .collect()
}

fn keys(env: &Env, lib: &LibraryId, mount: &Path) -> Vec<String> {
    let found = env.core.device_import_books(lib, mount).unwrap();
    found.books.into_iter().map(|b| b.key).collect()
}

fn import_all(env: &Env, lib: &LibraryId, mount: &Path) -> DeviceImportReport {
    let keys = keys(env, lib, mount);
    env.core.import_device_books(lib, mount, &keys).unwrap()
}

fn titles(env: &Env, lib: &LibraryId) -> Vec<String> {
    let mut rows = env.core.list_books(lib, &Default::default()).unwrap();
    rows.sort_by_key(|row| row.id);
    rows.into_iter().map(|row| row.title).collect()
}

fn staged(env: &Env) -> usize {
    std::fs::read_dir(env.paths.cache_root.join("Device import"))
        .map(|entries| entries.count())
        .unwrap_or(0)
}

#[test]
fn the_list_names_what_keeps_a_book_out_and_the_import_brings_the_others() {
    let env = Env::new();
    let lib = library(&env);
    let mut reading = on_kobo(
        "Books/Emma.epub",
        "Emma",
        "Jane Austen",
        epub("Emma", "Jane Austen"),
    );
    (reading.read_status, reading.percent_read) = (1, 62);
    write_device(
        &env.kobo(),
        &[
            reading,
            on_kobo(
                "Books/Notes.txt",
                "Notes",
                "Someone",
                b"plain words".to_vec(),
            ),
            on_kobo("Books/Lost.epub", "Lost", "Someone", Vec::new()),
        ],
    );
    std::fs::remove_file(env.kobo().join("Books/Lost.epub")).unwrap();
    let kepub = |title: &str| Some(books::kepub(&spec(title, "Ann Leckie"), "OEBPS"));
    let mut locked = KoboStoreBook::new("id-1", "Locked", "Ann Leckie", kepub("Locked"));
    locked.key = true;
    add_store_books(
        &env.kobo(),
        &[
            locked,
            KoboStoreBook::new("id-2", "Open", "Ann Leckie", kepub("Open")),
            KoboStoreBook::new("id-3", "Cloudy", "Ann Leckie", None),
        ],
    );
    let before = state(&env.kobo());
    // An import of a stopped process: its ID is above the limit of Linux and macOS.
    let leftover = env.paths.cache_root.join("Device import");
    std::fs::create_dir_all(leftover.join(".books.99999999-1a.tmp")).unwrap();

    let found = env.core.device_import_books(&lib, &env.kobo()).unwrap();
    assert_eq!(found.in_library, 0);
    assert_eq!(found.books[0].author.as_deref(), Some("Jane Austen"));
    assert_eq!(found.books[0].percent_read, Some(62.0));
    assert!(found.books[0].size.is_some_and(|size| size > 100));
    assert_eq!(
        list(&env, &lib, &env.kobo()),
        [
            ("Emma".into(), None),
            ("Open".into(), None),
            ("Cloudy".into(), Some(CannotImport::Cloud)),
            ("Locked".into(), Some(CannotImport::Protected)),
            ("Lost".into(), Some(CannotImport::Gone)),
            ("Notes".into(), Some(CannotImport::Format("TXT".into()))),
        ]
    );
    let keys = keys(&env, &lib, &env.kobo());
    let looks = env.core.device_import_looks(&env.kobo(), &keys).unwrap();
    assert_eq!(
        (looks[0].cannot.clone(), looks[1].cannot.clone()),
        (None, None)
    );

    let done = env
        .core
        .import_device_books(&lib, &env.kobo(), &keys)
        .unwrap();
    assert_eq!(done.report.added.len(), 2);
    assert_eq!(done.not_imported.len(), 4, "{done:?}");
    assert_eq!((done.total, done.stopped, done.fault), (6, false, None));
    assert_eq!(titles(&env, &lib), ["Emma", "Open"]);
    assert_eq!(state(&env.kobo()), before, "the e-reader changed");
    assert_eq!(staged(&env), 0);
    let job = env.core.jobs().unwrap().pop().unwrap();
    assert_eq!((job.state, job.problem_books), (JobState::Done, 4));
    let after = env.core.device_import_books(&lib, &env.kobo()).unwrap();
    assert_eq!((after.in_library, after.books.len()), (2, 4), "{after:?}");
}

#[test]
fn a_kepub_opens_in_the_reader() {
    let env = Env::new();
    let lib = library(&env);
    write_device(&env.kobo(), &[]);
    let kepub = books::kepub(
        &BookSpec::with_chapter_words("Provenance", &[300, 300]),
        "OEBPS",
    );
    add_store_books(
        &env.kobo(),
        &[KoboStoreBook::new(
            "id",
            "Provenance",
            "Ann Leckie",
            Some(kepub),
        )],
    );
    let done = import_all(&env, &lib, &env.kobo());
    let book = done.report.added[0];
    assert_eq!(
        env.core.book(&lib, book).unwrap().row.formats,
        [Format::Epub]
    );
    let opened = env.core.open_reader(&lib, book).unwrap();
    assert_eq!(opened.title, "Provenance");
    assert!(opened.chapters.len() >= 2);
}

#[test]
fn a_book_with_copy_protection_never_comes_in() {
    let env = Env::new();
    let lib = library(&env);
    let kepub = books::kepub(&spec("Rights", "Someone"), "OEBPS");
    let mobi = kindle_mobi(&spec("Kindled", "Someone"), 7);
    write_device(
        &env.kobo(),
        &[
            on_kobo(
                "a.epub",
                "Adept",
                "Someone",
                protection::epub(epub("Adept", "Someone")),
            ),
            on_kobo(
                "b.kepub.epub",
                "Rights",
                "Someone",
                protection::kepub(kepub),
            ),
            on_kobo("c.mobi", "Kindled", "Someone", protection::mobi(mobi)),
        ],
    );
    let keys = keys(&env, &lib, &env.kobo());
    let looks = env.core.device_import_looks(&env.kobo(), &keys).unwrap();
    for look in &looks {
        assert_eq!(look.cannot, Some(CannotImport::Protected));
        assert_eq!(look.cover, None);
    }
    let done = env
        .core
        .import_device_books(&lib, &env.kobo(), &keys)
        .unwrap();
    let reasons: Vec<_> = done.not_imported.iter().map(|(_, reason)| reason).collect();
    assert_eq!(reasons, [&CannotImport::Protected; 3]);
    assert_eq!(titles(&env, &lib), Vec::<String>::new());
}

#[test]
fn a_damaged_file_stays_out_and_the_import_goes_on() {
    let env = Env::new();
    let lib = library(&env);
    let mut cut = epub("Cut", "Someone");
    cut.truncate(cut.len() / 2);
    let mobi = kindle_mobi(&spec("Short", "Someone"), 7);
    write_device(
        &env.kobo(),
        &[
            on_kobo("a.epub", "A cut", "Someone", cut),
            on_kobo("b.epub", "B zeros", "Someone", vec![0; 5000]),
            on_kobo("c.mobi", "C short", "Someone", mobi[..90].to_vec()),
            on_kobo(
                "d.epub",
                "Dune",
                "Frank Herbert",
                epub("Dune", "Frank Herbert"),
            ),
        ],
    );
    let keys = keys(&env, &lib, &env.kobo());
    let looks = env.core.device_import_looks(&env.kobo(), &keys).unwrap();
    let cannot: Vec<_> = looks.into_iter().map(|look| look.cannot).collect();
    let damaged = Some(CannotImport::Damaged);
    assert_eq!(cannot, [damaged.clone(), damaged.clone(), damaged, None]);
    let done = env
        .core
        .import_device_books(&lib, &env.kobo(), &keys)
        .unwrap();
    assert_eq!(done.not_imported.len(), 3);
    assert_eq!(titles(&env, &lib), ["Dune"]);
}

#[test]
fn a_book_that_readwyn_sent_is_the_book_of_the_library() {
    let env = Env::new();
    let lib = library(&env);
    let file = env.file("Dune.epub", &epub("Dune", "Frank Herbert"));
    let dune = env.core.add_books(&lib, &[file]).unwrap().added;
    write_device(&env.kobo(), &[]);
    let kindle = env.kindle();
    write_kindle(
        &kindle,
        &[KindleBook::new("documents/x.mobi", spec("X", "Y"), 9)],
    );
    for mount in [env.kobo(), kindle] {
        let options = env.core.options_of_mount(&mount).unwrap();
        let sent = env
            .core
            .send_to_device_at(&lib, &dune, &mount, &options, false)
            .unwrap();
        assert_eq!(sent.skipped, [], "{}", mount.display());
        let found = env.core.device_import_books(&lib, &mount).unwrap();
        assert_eq!(found.in_library, 1, "{}", mount.display());
        assert!(found.books.iter().all(|book| book.title != "Dune"));
    }
}

#[test]
fn a_pdf_that_needs_a_password_stays_on_the_e_reader_with_its_reason() {
    let env = Env::new();
    let lib = library(&env);
    let lock = Lock {
        user_password: "sesame",
        ..Lock::new(Cipher::Aes256Revision6)
    };
    let locked = locked_pdf::pdf("The tide.", &lock);
    write_device(&env.kobo(), &[on_kobo("a.pdf", "Notes", "Someone", locked)]);
    let keys = keys(&env, &lib, &env.kobo());
    let looks = env.core.device_import_looks(&env.kobo(), &keys).unwrap();
    assert_eq!(looks[0].cannot, Some(CannotImport::NeedsPassword));
}

#[test]
fn a_book_with_the_title_of_another_author_in_the_list_of_calibre_can_come_in() {
    let env = Env::new();
    let lib = library(&env);
    let file = env.file("Emma.epub", &epub("Emma", "Jane Austen"));
    env.core.add_books(&lib, &[file]).unwrap();
    let path = "Books/Emma.pdf";
    write_device(
        &env.kobo(),
        &[on_kobo(path, "Emma", "", b"%PDF-1.4".to_vec())],
    );
    for (author, in_library) in [("Alexander McCall Smith", 0), ("Jane Austen", 1)] {
        write_calibre_device_files(
            &env.kobo(),
            "main",
            &[CalibreDeviceEntry {
                lpath: path.into(),
                uuid: None,
                application_id: None,
                title: "Emma".into(),
                authors: vec![author.into()],
            }],
        );
        let found = env.core.device_import_books(&lib, &env.kobo()).unwrap();
        assert_eq!(found.in_library, in_library, "{author}");
    }
}

#[test]
fn two_files_of_one_book_give_one_book_and_a_question() {
    let env = Env::new();
    let lib = library(&env);
    let kepub = books::kepub(&spec("Dune", "Frank Herbert"), "OEBPS");
    write_device(
        &env.kobo(),
        &[
            on_kobo(
                "Dune.epub",
                "Dune",
                "Frank Herbert",
                epub("Dune", "Frank Herbert"),
            ),
            on_kobo("Dune.kepub.epub", "Dune", "Frank Herbert", kepub),
        ],
    );
    let done = import_all(&env, &lib, &env.kobo());
    assert_eq!(
        (done.report.added.len(), done.report.review.len()),
        (1, 1),
        "{done:?}"
    );
    assert!(done.report.review[0].path.is_file());
    assert_eq!(titles(&env, &lib), ["Dune"]);
}

#[test]
fn the_same_file_twice_gives_one_book() {
    let env = Env::new();
    let lib = library(&env);
    let file = epub("Dune", "Frank Herbert");
    write_device(
        &env.kobo(),
        &[
            on_kobo("a/Dune.epub", "Dune", "Frank Herbert", file.clone()),
            on_kobo("b/Dune.epub", "Dune", "Frank Herbert", file),
        ],
    );
    let done = import_all(&env, &lib, &env.kobo());
    assert_eq!(
        (done.report.added.len(), done.report.duplicates.len()),
        (1, 1)
    );
    assert_eq!(done.in_library(), 2);
}

#[test]
fn a_file_whose_name_differs_from_its_row_only_in_letter_case_is_one_book() {
    let env = Env::new();
    let lib = library(&env);
    let file = epub("Dune", "Frank Herbert");
    write_device(
        &env.kobo(),
        &[on_kobo("Books/Dune.epub", "Dune", "Frank Herbert", file)],
    );
    let folder = env.kobo().join("Books");
    std::fs::rename(folder.join("Dune.epub"), folder.join("DUNE.epub")).unwrap();
    std::fs::write(folder.join("Dune 2.epub"), epub("Dune 2", "Frank Herbert")).unwrap();
    assert_eq!(
        keys(&env, &lib, &env.kobo()),
        ["Books/Dune.epub", "Books/Dune 2.epub"]
    );
    let done = import_all(&env, &lib, &env.kobo());
    assert_eq!(done.report.added.len(), 2, "{done:?}");
}

fn three_books(env: &Env) {
    let book = |n: u32| {
        let title = format!("Book {n}");
        on_kobo(
            &format!("{n}.epub"),
            &title,
            "Someone",
            epub(&title, "Someone"),
        )
    };
    write_device(&env.kobo(), &[book(1), book(2), book(3)]);
}

fn import_with(
    env: &Env,
    lib: &LibraryId,
    at_book: &dyn Fn(u32) -> Option<AddReport>,
) -> DeviceImportReport {
    let keys = keys(env, lib, &env.kobo());
    let count = Cell::new(0);
    env.core
        .device_sync()
        .import_as_job(lib, &env.kobo(), &keys, &|files| {
            count.set(count.get() + 1);
            match at_book(count.get()) {
                Some(report) => Ok(report),
                None => env.core.add_books(lib, files),
            }
        })
        .unwrap()
}

#[test]
fn a_pulled_cable_stops_the_import_and_leaves_whole_books() {
    let env = Env::new();
    let lib = library(&env);
    three_books(&env);
    let done = import_with(&env, &lib, &|book| {
        if book == 2 {
            std::fs::rename(env.kobo(), env.dir.path().join("gone")).unwrap();
        }
        None
    });
    assert_eq!(done.fault, Some(Fault::DeviceGone.message()));
    assert_eq!((done.report.added.len(), done.not_imported.len()), (2, 0));
    assert_eq!(titles(&env, &lib), ["Book 1", "Book 2"]);
    for book in &done.report.added {
        env.core.open_reader(&lib, *book).unwrap();
    }
    assert_eq!(staged(&env), 0);
    let job = env.core.jobs().unwrap().pop().unwrap();
    assert_eq!((job.state, job.message), (JobState::Failed, done.fault));
}

#[test]
fn a_full_disk_stops_the_import() {
    // The library can be on a computer with another language.
    let full_in_german = ryn_api::ApiError {
        message: "Der Datenträger ist voll.".to_owned(),
        ..Fault::DiskFull.error()
    };
    let env = Env::new();
    let lib = library(&env);
    three_books(&env);
    let tried = Cell::new(0);
    let done = import_with(&env, &lib, &|book| {
        tried.set(book);
        (book == 2).then(|| AddReport {
            failed: vec![(PathBuf::from("x"), full_in_german.clone())],
            ..AddReport::default()
        })
    });
    assert_eq!(done.fault, Some(full_in_german.message));
    assert_eq!((tried.get(), done.not_imported.len()), (2, 0));
    assert_eq!(titles(&env, &lib), ["Book 1"]);
}

#[test]
fn a_cache_folder_that_takes_no_file_is_no_damaged_book() {
    let env = Env::new();
    let lib = library(&env);
    three_books(&env);
    std::fs::create_dir_all(&env.paths.cache_root).unwrap();
    std::fs::write(env.paths.cache_root.join("Device import"), b"a file").unwrap();
    let keys = keys(&env, &lib, &env.kobo());
    env.core
        .import_device_books(&lib, &env.kobo(), &keys)
        .unwrap_err();
    assert_eq!(titles(&env, &lib), Vec::<String>::new());
}

#[test]
fn a_stop_keeps_the_books_that_are_in() {
    let env = Env::new();
    let lib = library(&env);
    three_books(&env);
    let done = import_with(&env, &lib, &|_| {
        let job = env.core.jobs().unwrap().pop().unwrap();
        assert!(job.runs(JobKind::Import));
        assert_eq!((job.total, job.current.as_deref()), (3, Some("Book 1")));
        assert_eq!(job.step, Some(ImportStep::Copying));
        assert!(job.device.is_some());
        env.core.stop_job(job.id).unwrap();
        None
    });
    assert!(done.stopped);
    assert_eq!(done.fault, None);
    assert_eq!(titles(&env, &lib), ["Book 1"]);
    let job = env.core.jobs().unwrap().pop().unwrap();
    assert_eq!((job.state, job.done), (JobState::Stopped, 1));
}

#[test]
fn the_job_names_the_book_that_it_converts() {
    let env = Env::new();
    let lib = library(&env);
    let mobi = kindle_mobi(&spec("Kindled", "Someone"), 7);
    write_device(
        &env.kobo(),
        &[
            on_kobo("a.epub", "Emma", "Someone", epub("Emma", "Someone")),
            on_kobo("b.mobi", "Kindled", "Someone", mobi),
        ],
    );
    let shown = std::cell::RefCell::new(Vec::new());
    import_with(&env, &lib, &|_| {
        let job = env.core.jobs().unwrap().pop().unwrap();
        shown
            .borrow_mut()
            .push((job.done, job.percent, job.current, job.step));
        None
    });
    assert_eq!(
        shown.into_inner(),
        [
            (0, 0, Some("Emma".into()), Some(ImportStep::Copying)),
            (
                1,
                50,
                Some("Kindled".into()),
                Some(ImportStep::Converting(Format::Mobi))
            ),
        ]
    );
}

#[test]
fn a_key_that_names_no_book_of_the_e_reader_reads_nothing() {
    let env = Env::new();
    let lib = library(&env);
    three_books(&env);
    let outside = env.file("secret.epub", &epub("Secret", "Someone"));
    let keys = [
        "../../incoming/secret.epub".to_owned(),
        outside.to_string_lossy().into_owned(),
        ".kobo/KoboReader.sqlite".to_owned(),
        ".kobo/kepub/../../1.epub".to_owned(),
    ];
    let looks = env.core.device_import_looks(&env.kobo(), &keys).unwrap();
    assert!(
        looks
            .iter()
            .all(|look| look.cannot == Some(CannotImport::Gone))
    );
    let done = env
        .core
        .import_device_books(&lib, &env.kobo(), &keys)
        .unwrap();
    assert_eq!((done.report.added.len(), done.not_imported.len()), (0, 4));
    assert_eq!(titles(&env, &lib), Vec::<String>::new());
}

#[test]
fn the_sync_after_the_import_brings_the_progress_and_the_highlights() {
    let env = Env::new();
    let lib = library(&env);
    let mut spec = spec("Emma", "Jane Austen");
    let text = "Emma Woodhouse was handsome, clever, and rich.";
    spec.chapters = vec![vec![text.to_owned()]];
    let mut emma = on_kobo("Emma.epub", "Emma", "Jane Austen", books::epub(&spec));
    (emma.read_status, emma.percent_read) = (1, 62);
    emma.date_last_read = Some("2026-01-01T10:00:00Z".into());
    let id = "11111111-1111-4111-8111-111111111111";
    emma.highlights = vec![KoboHighlight::new(
        id,
        "OEBPS/chapter1.xhtml",
        "handsome, clever, and rich",
        Some("a note"),
    )];
    write_device(&env.kobo(), &[emma]);
    let book = import_all(&env, &lib, &env.kobo()).report.added[0];
    let row = env.core.book(&lib, book).unwrap().row;
    assert_eq!(row.percent_read, None);

    env.sync(&lib, SyncDirection::FromDevice);
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.row.percent_read, Some(62.0));
    let notes = detail.annotations;
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].note.as_deref(), Some("a note"));
}

#[test]
fn the_books_of_a_kindle_come_in_as_books_that_open() {
    let env = Env::new();
    let lib = library(&env);
    let kindle = env.kindle();
    write_kindle(
        &kindle,
        &[KindleBook::new(
            "documents/Emma.mobi",
            spec("Emma", "Jane Austen"),
            9,
        )],
    );
    std::fs::write(kindle.join("documents/Store book.kfx"), b"\xeaDRMION\xee").unwrap();
    let before = state(&kindle);
    let found = list(&env, &lib, &kindle);
    assert_eq!(found[0], ("Emma".into(), None));
    assert_eq!(found[1].1, Some(CannotImport::Format("KFX".into())));
    let done = import_all(&env, &lib, &kindle);
    env.core.open_reader(&lib, done.report.added[0]).unwrap();
    assert_eq!(state(&kindle), before, "the e-reader changed");
}

/// The files have other names than in the database: the list must look for each file in its folder.
fn cost_of_the_list(books: usize) -> std::time::Duration {
    let env = Env::new();
    let lib = library(&env);
    let listed: Vec<KoboBook> = (0..books)
        .map(|n| KoboBook::new(&format!("Books/{n}.epub"), &format!("Book {n}"), "Someone"))
        .collect();
    write_device(&env.kobo(), &listed);
    for n in 0..books {
        let books = env.kobo().join("Books");
        let name = books.join(format!("{n}.epub"));
        std::fs::rename(name, books.join(format!("{n}.old"))).unwrap();
    }
    ryn_test_rules::cpu::per_run(|| {
        let found = env.core.device_import_books(&lib, &env.kobo()).unwrap();
        assert_eq!(found.books.len(), books);
    })
}

#[test]
fn the_time_of_the_list_grows_with_the_number_of_books_and_not_faster() {
    let few = cost_of_the_list(50);
    let many = cost_of_the_list(400);
    eprintln!("50 books: {few:?}, 400 books: {many:?}");
    assert!(many < few * 16, "50 books: {few:?}, 400 books: {many:?}");
}

#[test]
fn a_cover_comes_as_a_small_picture() {
    let env = Env::new();
    let lib = library(&env);
    let mut spec = spec("Emma", "Jane Austen");
    spec.cover = Some(books::cover_jpeg_sized([200, 0, 0], [0, 0, 200], 800, 1200));
    write_device(
        &env.kobo(),
        &[on_kobo(
            "Emma.epub",
            "Emma",
            "Jane Austen",
            books::epub(&spec),
        )],
    );
    let keys = keys(&env, &lib, &env.kobo());
    let looks = env.core.device_import_looks(&env.kobo(), &keys).unwrap();
    let cover = looks[0].cover.clone().unwrap();
    assert!(cover.starts_with(&env.paths.cache_root));
    assert!(std::fs::metadata(&cover).unwrap().len() < 40_000);
}

#[test]
fn a_book_that_the_library_removed_can_come_in_again() {
    let env = Env::new();
    let lib = library(&env);
    three_books(&env);
    let first = import_all(&env, &lib, &env.kobo()).report.added;
    env.core.remove_book(&lib, first[0]).unwrap();
    assert_eq!(import_all(&env, &lib, &env.kobo()).report.added.len(), 1);
    assert_eq!(titles(&env, &lib).len(), 3);
}
