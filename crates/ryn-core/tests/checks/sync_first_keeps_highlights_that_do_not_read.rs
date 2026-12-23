//! "Sync first, then remove", "Sync first, then send", and "Sync first, then restore"
//! promise that the library keeps the highlights of the e-reader. If the sync cannot read a
//! highlight of the book, the action stops with the reason, and the copy on the e-reader
//! stays (`docs/information/storage.md`, "Never lose data of the user").

#[path = "../support/mod.rs"]
mod support;

use std::path::{Path, PathBuf};

use ryn_api::{BookId, LibraryId, SyncDirection};
use ryn_fixtures::kindle::{KindleBook, KrdsHighlight, kindle_mobi, krds_annotations};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, KoboHighlight, write_device};
use ryn_view::book::state::BookTarget;
use ryn_view::book::sync_first::{DeviceCopy, DeviceCopyRequest, remove_copy, send_again};
use ryn_view::settings::backups::{RestoreRequest, RestoreTarget, restore};
use support::Env;

const DUNE: BookId = BookId(1);
const PIRANESI: BookId = BookId(2);
const DUNE_KEPUB: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";
const PIRANESI_KEPUB: &str = "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub";

const STOPPED: &str = "The sync Device → Readwyn did not complete, so the e-reader did not \
     change. Some highlights or notes on the device cannot be read, or are too long to sync. \
     To go on without them, try again without syncing.";

/// `book` of the standard library as a KEPUB at `path` of the Kobo, with one highlight.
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

/// A library with Dune and Piranesi, both on a Kobo that synced once. Then the Kobo changes
/// by `change`.
fn synced_kobo(change: &str) -> (Env, LibraryId) {
    let env = Env::new();
    let lib = env.imported();
    let (books, entries): (Vec<_>, Vec<_>) = [(DUNE, DUNE_KEPUB), (PIRANESI, PIRANESI_KEPUB)]
        .map(|(book, path)| on_the_kobo(book, path))
        .into_iter()
        .unzip();
    write_device(&env.kobo(), &books);
    ryn_fixtures::kobo::write_calibre_device_files(&env.kobo(), "main", &entries);
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.highlights_added, 2, "{report:?}");
    rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .execute_batch(change)
        .unwrap();
    (env, lib)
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
        },
        sync_first,
    }
}

/// The two actions of the page of `book` stop with the reason, and its file `file` on the
/// device at `mount` stays as it is. Without the sync, the removal goes on.
fn the_actions_stop(env: &Env, lib: &LibraryId, book: BookId, mount: &Path, file: &Path) {
    let before = std::fs::read(file).unwrap();
    let removed = remove_copy(&env.core, &request(lib, book, mount, true));
    assert!(
        file.is_file(),
        "the book went from the device with a highlight that the library does not have: \
         {removed:?}"
    );
    assert_eq!(removed.map_err(|e| e.message), Err(STOPPED.to_owned()));
    let sent = send_again(&env.core, &request(lib, book, mount, true));
    assert_eq!(
        sent.map(|_| ()).map_err(|e| e.message),
        Err(STOPPED.to_owned())
    );
    assert!(std::fs::read(file).unwrap() == before, "the copy changed");

    remove_copy(&env.core, &request(lib, book, mount, false)).unwrap();
    assert!(!file.exists());
}

/// A `Bookmark` table without the columns that the read names.
const ANOTHER_BOOKMARK_TABLE: &str = "ALTER TABLE Bookmark RENAME COLUMN Annotation TO Remark;";

#[test]
fn the_action_stops_if_the_highlights_of_a_kobo_do_not_read() {
    let (env, lib) = synced_kobo(ANOTHER_BOOKMARK_TABLE);
    let file = env.kobo().join(DUNE_KEPUB);
    the_actions_stop(&env, &lib, DUNE, &env.kobo(), &file);
}

/// A note that is too long for a sync stops the actions of its book, and not those of the
/// other book: 70,000 bytes are over the limit of a sync, and 1,100,000 bytes are also over
/// the limit of the read of the device database.
#[test]
fn the_action_stops_for_the_book_with_a_note_that_is_too_long_to_sync() {
    for bytes in [70_000, 1_100_000] {
        let (env, lib) = synced_kobo(&format!(
            "UPDATE Bookmark SET Type = 'note', Annotation = printf('%.{bytes}c', 'n')
             WHERE BookmarkID = 'first-1';"
        ));
        let file = env.kobo().join(DUNE_KEPUB);
        the_actions_stop(&env, &lib, DUNE, &env.kobo(), &file);

        remove_copy(&env.core, &request(&lib, PIRANESI, &env.kobo(), true)).unwrap();
        assert!(!env.kobo().join(PIRANESI_KEPUB).exists());
    }
}

#[test]
fn the_restore_of_a_backup_stops_if_the_highlights_do_not_read() {
    let (env, lib) = synced_kobo(ANOTHER_BOOKMARK_TABLE);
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
    let lib = env.imported();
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
    the_actions_stop(&env, &lib, DUNE, &mount, &file);
}
