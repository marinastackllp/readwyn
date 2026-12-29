use std::path::{Path, PathBuf};

use crate::support::Env;
use ryn_api::{BookId, LibraryId, SyncDirection};
use ryn_fixtures::kindle::{KindleBook, KrdsHighlight, kindle_mobi, krds_annotations};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, KoboHighlight, write_device};
use ryn_view::book::state::BookTarget;
use ryn_view::book::sync_first::{DeviceCopy, DeviceCopyRequest, remove_copy, send_again};
use ryn_view::settings::backups::{RestoreRequest, RestoreTarget, restore};

const DUNE: BookId = BookId(1);
const CHILDREN: BookId = BookId(2);
const DUNE_KEPUB: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";
const CHILDREN_KEPUB: &str = "Frank Herbert/Children of Dune - Frank Herbert.kepub.epub";

const STOPPED: &str = "The sync Device → Readwyn did not complete, so the e-reader did not \
     change. Some highlights or notes on the device cannot be read, are too long to sync, \
     or can be of another book. To go on without them, try again without syncing.";

fn on_the_kobo(book: BookId, path: &str) -> (KoboBook, CalibreDeviceEntry) {
    let library = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id as u64 == book.0)
        .unwrap();
    let spec = &library.spec;
    let mut on_device = KoboBook::new(path, &spec.title, "Author");
    on_device.opf_folder = Some("OEBPS".into());
    on_device.file = Some(ryn_fixtures::books::kepub(spec, "OEBPS"));
    on_device.chapters = vec![("text/chapter1.xhtml".into(), Some("One".into()))];
    on_device.highlights = vec![KoboHighlight::new(
        &format!("first-{}", book.0),
        "text/chapter1.xhtml",
        &spec.chapters[0][0],
        None,
    )];
    let entry = CalibreDeviceEntry {
        lpath: path.into(),
        uuid: Some(format!("00000000-0000-4000-8000-{:012}", book.0)),
        application_id: Some(book.0 as i64),
        title: spec.title.clone(),
        authors: vec![],
    };
    (on_device, entry)
}

fn synced_kobo() -> (Env, LibraryId) {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE, CHILDREN]);
    let (books, entries): (Vec<_>, Vec<_>) = [(DUNE, DUNE_KEPUB), (CHILDREN, CHILDREN_KEPUB)]
        .map(|(book, path)| on_the_kobo(book, path))
        .into_iter()
        .unzip();
    write_device(&env.kobo(), &books);
    ryn_fixtures::kobo::write_calibre_device_files(&env.kobo(), "main", &entries);
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.highlights_added, 2, "{report:?}");
    (env, lib)
}

fn change_the_database(env: &Env, change: &str) {
    rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .execute_batch(change)
        .unwrap();
}

fn request(lib: &LibraryId, book: BookId, mount: &Path, sync_first: bool) -> DeviceCopyRequest {
    DeviceCopyRequest {
        copy: DeviceCopy {
            target: BookTarget {
                library: lib.clone(),
                book,
            },
            device_name: "the e-reader".into(),
            mount: mount.to_owned(),
            key: None,
            other_program: false,
            stays: false,
        },
        sync_first,
    }
}

fn the_actions_stop(env: &Env, lib: &LibraryId, mount: &Path, file: &Path) {
    let before = std::fs::read(file).unwrap();
    let removed = remove_copy(&env.core, &request(lib, DUNE, mount, true));
    assert!(
        file.is_file(),
        "the book went from the device with a highlight that the library does not have: \
         {removed:?}"
    );
    assert_eq!(removed.map_err(|e| e.message), Err(STOPPED.to_owned()));
    let sent = send_again(&env.core, &request(lib, DUNE, mount, true));
    assert_eq!(
        sent.map(|_| ()).map_err(|e| e.message),
        Err(STOPPED.to_owned())
    );
    assert!(std::fs::read(file).unwrap() == before, "the copy changed");
}

fn the_book_goes_without_a_sync(env: &Env, lib: &LibraryId, mount: &Path, file: &Path) {
    remove_copy(&env.core, &request(lib, DUNE, mount, false)).unwrap();
    assert!(!file.exists());
}

const ANOTHER_BOOKMARK_TABLE: &str = "ALTER TABLE Bookmark RENAME COLUMN Annotation TO Remark;";

#[test]
fn the_action_stops_if_the_highlights_of_a_kobo_do_not_read() {
    let (env, lib) = synced_kobo();
    change_the_database(&env, ANOTHER_BOOKMARK_TABLE);
    let file = env.kobo().join(DUNE_KEPUB);
    the_actions_stop(&env, &lib, &env.kobo(), &file);
    the_book_goes_without_a_sync(&env, &lib, &env.kobo(), &file);
}

/// 70,000 bytes are over the limit of a sync, 1,100,000 bytes also over the limit of the read of
/// the device database.
#[test]
fn the_action_stops_for_the_book_with_a_note_that_is_too_long_to_sync() {
    let (env, lib) = synced_kobo();
    let file = env.kobo().join(DUNE_KEPUB);
    for bytes in [70_000, 1_100_000] {
        let long_note = format!(
            "UPDATE Bookmark SET Type = 'note', Annotation = printf('%.{bytes}c', 'n')
             WHERE BookmarkID = 'first-1';"
        );
        change_the_database(&env, &long_note);
        the_actions_stop(&env, &lib, &env.kobo(), &file);
    }
    the_book_goes_without_a_sync(&env, &lib, &env.kobo(), &file);

    remove_copy(&env.core, &request(&lib, CHILDREN, &env.kobo(), true)).unwrap();
    assert!(!env.kobo().join(CHILDREN_KEPUB).exists());
}

#[test]
fn the_restore_of_a_backup_stops_if_the_highlights_do_not_read() {
    let (env, lib) = synced_kobo();
    change_the_database(&env, ANOTHER_BOOKMARK_TABLE);
    let restore = RestoreRequest {
        backup: "2026-12-03T20-19-47Z.1a2b3c4d".into(),
        time: "3 Dec, 20:19".into(),
        target: RestoreTarget {
            name: "the e-reader".into(),
            mount: env.kobo(),
            key: None,
        },
        sync_first: Some(lib),
    };
    let stopped = self::restore(&env.core, &restore).map_err(|e| e.message);
    assert_eq!(stopped.map(|_| ()), Err(STOPPED.to_owned()));
}

#[test]
fn the_action_stops_if_the_highlights_of_a_kindle_book_do_not_read() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let mount: PathBuf = env.paths.mount_roots[0].join("Kindle");
    let spec = ryn_fixtures::calibre::standard_books().remove(0).spec;
    let book = KindleBook::new("documents/Dune - Frank Herbert.azw3", spec, 0x00D0_0E01);
    let sdr = mount.join("documents/Dune - Frank Herbert.sdr");
    std::fs::create_dir_all(&sdr).unwrap();
    std::fs::create_dir_all(mount.join("system")).unwrap();
    std::fs::write(mount.join("system/version.txt"), "Kindle 5.16.2").unwrap();
    let file = mount.join(&book.path);
    std::fs::write(&file, kindle_mobi(&book.spec, book.uid)).unwrap();
    let text = book.spec.chapters[0][1].as_str();
    let start = book.html().find(text).unwrap() as u32;
    let data = krds_annotations(&[KrdsHighlight {
        start,
        end: start + text.len() as u32,
        time: 1_791_201_600_000,
        color: None,
    }]);
    let highlights = sdr.join("Dune - Frank Herbert.azw3r");
    std::fs::write(&highlights, &data).unwrap();
    let report = env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    assert_eq!(report.highlights_added, 1, "{report:?}");

    std::fs::write(&highlights, &data[..data.len() - 1]).unwrap();
    the_actions_stop(&env, &lib, &mount, &file);
    the_book_goes_without_a_sync(&env, &lib, &mount, &file);
}
