use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    BookId, DeviceFeature, HighlightColor, LeftOutKind, LibraryId, NewHighlight, SyncChoices,
    SyncDirection, SyncField, SyncItem, SyncPreview, SyncReport, SyncRow,
};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, KoboHighlight, write_device};
use ryn_store::StepClock;

const DUNE: BookId = BookId(1);
const PIRANESI: BookId = BookId(7);
const DUNE_EPUB: &str = "Frank Herbert/Dune - Frank Herbert.epub";
const DUNE_KEPUB: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";
const DUNE_MOBI: &str = "documents/Dune - Frank Herbert.mobi";

struct M24Env {
    _dir: tempfile::TempDir,
    paths: Paths,
    core: Core,
}

impl M24Env {
    fn new() -> M24Env {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::for_home(&dir.path().join("home"));
        paths.mount_roots = vec![dir.path().join("Volumes")];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        let core = Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap();
        M24Env {
            _dir: dir,
            paths,
            core,
        }
    }

    fn imported(&self) -> LibraryId {
        let root = self.paths.home.join("Calibre Library");
        ryn_fixtures::calibre::write_standard_library(&root);
        self.core.import_calibre(None).unwrap().library.id
    }

    fn kobo(&self) -> PathBuf {
        self.paths.mount_roots[0].join("KOBOeReader")
    }

    fn kindle(&self) -> PathBuf {
        self.paths.mount_roots[0].join("Kindle")
    }

    fn preview_at(&self, lib: &LibraryId, mount: &Path, direction: SyncDirection) -> SyncPreview {
        self.core
            .preview_device_sync(lib, mount, direction)
            .unwrap()
    }

    fn preview(&self, lib: &LibraryId, direction: SyncDirection) -> SyncPreview {
        self.preview_at(lib, &self.kobo(), direction)
    }

    fn sync(&self, lib: &LibraryId, direction: SyncDirection) -> SyncReport {
        let preview = self.preview(lib, direction);
        self.core
            .apply_device_sync(
                lib,
                preview.id,
                &SyncChoices {
                    merge: true,
                    unchecked: Vec::new(),
                },
            )
            .unwrap()
    }

    fn kobo_db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.kobo().join(".kobo/KoboReader.sqlite")).unwrap()
    }
}

fn field_row(preview: &SyncPreview, book: BookId, field: SyncField) -> Option<&SyncRow> {
    preview.rows.iter().find(|r| {
        r.book == book && matches!(&r.item, SyncItem::Field { field: f, .. } if *f == field)
    })
}

fn labels(row: &SyncRow) -> (Option<String>, String) {
    match &row.item {
        SyncItem::Field { from, to, .. } => (from.clone(), to.clone()),
        other => panic!("not a field row: {other:?}"),
    }
}

fn mac_highlight(env: &M24Env, lib: &LibraryId, quote: &str) {
    let path = env.core.book_file(lib, PIRANESI).unwrap();
    let book = ryn_formats::BookText::open(&path).unwrap();
    let text = book.chapter("OEBPS/text/chapter1.xhtml").unwrap().text();
    let at = text.find(quote).unwrap();
    let start = text[..at].chars().count() as u32;
    env.core
        .create_highlight(
            lib,
            PIRANESI,
            &NewHighlight {
                chapter: 0,
                start,
                end: start + quote.chars().count() as u32,
                color: HighlightColor::Green,
                note: None,
            },
        )
        .unwrap();
}

/// Dune as a KEPUB on the Kobo with one highlight with a note, and calibre's device list
/// that maps it to the library's Dune.
fn dune_kepub_book() -> KoboBook {
    let mut spec = ryn_fixtures::books::BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec![
        "A beginning is the time. It is delicate.".into(),
        "I must not fear. Fear is the mind-killer.".into(),
        "Fear is the mind-killer. It is said twice.".into(),
    ]];
    let mut book = KoboBook::new(DUNE_KEPUB, "Dune", "Frank Herbert");
    book.read_status = 1;
    book.percent_read = 30;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("Book One".into()))];
    let mut litany = KoboHighlight::new(
        "litany",
        "text/chapter1.xhtml",
        "Fear is the mind-killer.",
        Some("The litany"),
    );
    litany.start = Some(("kobo.3.1".into(), 0));
    litany.end = Some(("kobo.3.1".into(), 24));
    book.highlights = vec![litany];
    book
}

fn kobo_with(env: &M24Env, book: KoboBook) {
    write_device(&env.kobo(), &[book]);
    ryn_fixtures::kobo::write_calibre_device_files(
        &env.kobo(),
        "main",
        &[CalibreDeviceEntry {
            lpath: DUNE_KEPUB.into(),
            uuid: Some("00000000-0000-4000-8000-000000000001".into()),
            application_id: Some(1),
            title: "Dune".into(),
            authors: vec![],
        }],
    );
}

fn dune_on_kindle() -> KindleBook {
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 1)
        .unwrap()
        .spec;
    KindleBook::new(DUNE_MOBI, spec, 0x00D0_0E01)
}

fn kindle_with_dune(env: &M24Env) {
    let mut dune = dune_on_kindle();
    let html = dune.html();
    let paragraph = &dune.spec.chapters[1][1];
    let start = html.find(paragraph.as_str()).unwrap() as u32;
    let highlight = "sand sand sand";
    let end = start + highlight.len() as u32;
    let note_at = start + 20;
    dune.mbp = Some(kindle_mbp(
        "Dune",
        dune.uid,
        html.len() as u32 / 2,
        1_790_000_000,
        &[
            MbpEntry::Highlight {
                start,
                end,
                text: highlight.into(),
            },
            MbpEntry::Note {
                start: note_at,
                end: note_at + 4,
                text: "Dry.".into(),
            },
        ],
    ));
    write_kindle(&env.kindle(), &[dune]);
}

#[test]
fn mut_a_highlight_that_has_no_place_on_the_device_is_left_out_with_its_reason() {
    let env = M24Env::new();
    let lib = env.imported();
    // Piranesi on the Kobo as a placeholder file: no highlight finds a place in it.
    let mut piranesi = KoboBook::new(
        "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub",
        "Piranesi",
        "Susanna Clarke",
    );
    piranesi.read_status = 1;
    write_device(&env.kobo(), &[piranesi]);
    let quote = "I keep a list of the statues that I like best, and why.";
    mac_highlight(&env, &lib, quote);

    let preview = env.preview(&lib, SyncDirection::ToDevice);
    assert!(
        !preview
            .rows
            .iter()
            .any(|r| matches!(r.item, SyncItem::AddHighlight { .. })),
        "{:?}",
        preview.rows
    );
    assert!(!preview.notes.is_empty());
    let left: Vec<_> = preview
        .left_out_rows
        .iter()
        .filter(|r| r.kind == LeftOutKind::Highlight)
        .collect();
    assert_eq!(left.len(), 1, "{:?}", preview.left_out_rows);
    assert_eq!(left[0].book, Some(PIRANESI));
    assert_eq!(left[0].book_title, "Piranesi");
    assert_eq!(left[0].text.as_deref(), Some(quote));
    assert!(
        left[0]
            .reason
            .starts_with("Has no place in the copy on the device ("),
        "{}",
        left[0].reason
    );
    assert!(left[0].reason.ends_with(")."), "{}", left[0].reason);
}

#[test]
fn mut_the_same_percent_at_another_time_is_not_ahead_on_the_device() {
    let env = M24Env::new();
    let lib = env.imported();
    // Dune is finished in the library (100 %, last read in 2024) and on the Kobo
    // (100 %, last read in 2025): the progress rows differ only in the time.
    let mut dune = KoboBook::new(DUNE_EPUB, "Dune", "Frank Herbert");
    dune.read_status = 2;
    dune.date_last_read = Some("2025-01-01T10:00:00Z".into());
    write_device(&env.kobo(), &[dune]);

    let from_device = env.preview(&lib, SyncDirection::FromDevice);
    let row = field_row(&from_device, DUNE, SyncField::Progress).expect("a progress row");
    let (from, to) = labels(row);
    assert!(
        from.as_deref().is_some_and(|f| f.starts_with("100%")),
        "{from:?}"
    );
    assert!(to.starts_with("100%"), "{to}");
    assert!(!row.device_ahead, "{row:?}");
    assert!(!row.moves_back, "{row:?}");

    let to_device = env.preview(&lib, SyncDirection::ToDevice);
    let row = field_row(&to_device, DUNE, SyncField::Progress).expect("a progress row");
    let (from, to) = labels(row);
    assert!(
        from.as_deref().is_some_and(|f| f.starts_with("100%")),
        "{from:?}"
    );
    assert!(to.starts_with("100%"), "{to}");
    assert!(!row.device_ahead, "{row:?}");
    assert!(!row.moves_back, "{row:?}");
}

#[test]
fn mut_time_read_goes_to_the_kobo_and_rows_are_numbered_from_one() {
    let env = M24Env::new();
    let lib = env.imported();
    let mut dune = KoboBook::new(DUNE_EPUB, "Dune", "Frank Herbert");
    dune.read_status = 1;
    dune.percent_read = 40;
    dune.date_last_read = Some("2026-01-01T10:00:00Z".into());
    dune.time_spent_reading = 7200;
    write_device(&env.kobo(), &[dune]);

    // The rows of a preview are numbered 1, 2, 3, ... in planning order.
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let mut ids: Vec<u32> = preview.rows.iter().map(|r| r.id).collect();
    ids.sort_unstable();
    assert!(ids.len() >= 3, "{:?}", preview.rows);
    let expected: Vec<u32> = (1..=ids.len() as u32).collect();
    assert_eq!(ids, expected);

    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(
        env.core.book(&lib, DUNE).unwrap().time_spent_seconds,
        Some(7200)
    );
    env.kobo_db()
        .execute(
            "UPDATE content SET TimeSpentReading = 60 WHERE ContentType = 6",
            [],
        )
        .unwrap();
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    assert!(field_row(&preview, DUNE, SyncField::TimeSpent).is_some());
    env.sync(&lib, SyncDirection::ToDevice);
    let spent: i64 = env
        .kobo_db()
        .query_row(
            "SELECT CAST(TimeSpentReading AS INTEGER) FROM content WHERE ContentType = 6",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(spent, 7200);
}

#[test]
fn mut_readwyn_to_device_captures_no_context() {
    let env = M24Env::new();
    let lib = env.imported();
    // The first sync has no book file to capture from.
    let mut book = dune_kepub_book();
    let file = book.file.take().unwrap();
    kobo_with(&env, book);
    let first = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!((first.highlights_added, first.contexts_captured), (1, 0));
    std::fs::write(env.kobo().join(DUNE_KEPUB), &file).unwrap();
    let to_device = env.sync(&lib, SyncDirection::ToDevice);
    assert_eq!(to_device.contexts_captured, 0);
    assert_eq!(
        env.core.book(&lib, DUNE).unwrap().annotations[0].context,
        None
    );
    let back = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(back.contexts_captured, 1);
    assert!(
        env.core.book(&lib, DUNE).unwrap().annotations[0]
            .context
            .is_some()
    );
}

#[test]
fn mut_an_updated_highlight_counts_its_capture_once() {
    let env = M24Env::new();
    let lib = env.imported();
    let mut book = dune_kepub_book();
    let file = book.file.take().unwrap();
    kobo_with(&env, book);
    env.sync(&lib, SyncDirection::FromDevice);
    // The file arrives, and the note changed on the Kobo: the update row carries the
    // capture, and no separate capture record is made.
    std::fs::write(env.kobo().join(DUNE_KEPUB), &file).unwrap();
    env.kobo_db()
        .execute(
            "UPDATE Bookmark SET Annotation = 'Edited', DateModified = '2025-06-01T09:00:00Z' WHERE BookmarkID = 'litany'",
            [],
        )
        .unwrap();
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(
        (report.highlights_updated, report.contexts_captured),
        (1, 1),
        "{report:?}"
    );
    let note = &env.core.book(&lib, DUNE).unwrap().annotations[0];
    assert_eq!(note.note.as_deref(), Some("Edited"));
    assert!(note.context.is_some());
}

/// A classic Kindle takes collections (`docs/devices/kindle.md`, "Collections"). A Kindle that
/// opened no book can be of any firmware: it lacks `CollectionsToDevice`, so its
/// collections come in as shelves and no shelf goes out.
#[test]
fn mut_collections_of_a_kindle_that_opened_no_book_come_in_and_do_not_go_out() {
    let env = M24Env::new();
    let lib = env.imported();
    let mount = env.kindle();
    write_kindle(&mount, &[dune_on_kindle()]);
    let item = ryn_kindle::collections::path_item(DUNE_MOBI);
    std::fs::write(
        mount.join("system/collections.json"),
        format!(r#"{{"Science fiction@en-US":{{"items":["{item}"],"lastAccess":1}}}}"#),
    )
    .unwrap();
    // With the annotation log, it is a classic Kindle, and it takes collections.
    let device = env.core.detect_device().unwrap().unwrap();
    let lacks: Vec<DeviceFeature> = device.unavailable.iter().map(|u| u.feature).collect();
    assert!(!lacks.contains(&DeviceFeature::CollectionsToDevice));
    // Without it, and without an `.mbp` file, the Kindle opened no book.
    std::fs::remove_file(mount.join("system/userannotlog")).unwrap();
    let device = env.core.detect_device().unwrap().unwrap();
    let lacks: Vec<DeviceFeature> = device.unavailable.iter().map(|u| u.feature).collect();
    assert!(lacks.contains(&DeviceFeature::CollectionsToDevice));

    let from_device = env.preview_at(&lib, &mount, SyncDirection::FromDevice);
    assert!(
        from_device.rows.iter().any(|r| r.book == DUNE
            && r.item
                == SyncItem::AddShelf {
                    shelf: "Science fiction".into()
                }),
        "{:?}",
        from_device.rows
    );
    env.core.set_shelf(&lib, DUNE, "Favourites", true).unwrap();
    let to_device = env.preview_at(&lib, &mount, SyncDirection::ToDevice);
    assert!(
        !to_device.rows.iter().any(|r| matches!(
            r.item,
            SyncItem::AddShelf { .. } | SyncItem::TargetOnlyShelf { .. }
        )),
        "{:?}",
        to_device.rows
    );
}

#[test]
fn mut_progress_comes_from_a_kindle_that_takes_none() {
    let env = M24Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let mount = env.kindle();
    // The version file makes it a Kindle of firmware 5, which takes no progress.
    std::fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
    let device = env.core.detect_device().unwrap().unwrap();
    let lacks: Vec<DeviceFeature> = device.unavailable.iter().map(|u| u.feature).collect();
    assert!(
        lacks.contains(&DeviceFeature::ProgressToDevice),
        "{lacks:?}"
    );

    let from_device = env.preview_at(&lib, &mount, SyncDirection::FromDevice);
    assert!(
        field_row(&from_device, DUNE, SyncField::Progress).is_some(),
        "a progress row: {:?}",
        from_device.rows
    );

    let to_device = env.preview_at(&lib, &mount, SyncDirection::ToDevice);
    assert!(
        field_row(&to_device, DUNE, SyncField::Progress).is_none(),
        "{:?}",
        to_device.rows
    );
    assert!(
        !to_device
            .left_out_rows
            .iter()
            .any(|r| r.reason.starts_with("Progress stays in Readwyn")),
        "{:?}",
        to_device.left_out_rows
    );
}

/// Replace mode (merge off) deletes a highlight of the library that the device does not
/// have. A Kobo whose `Bookmark` table does not read gives no highlights, and that is no
/// deletion: the highlight of the library stays (`docs/process.md`, "The data of the user").
#[test]
fn mut_replace_mode_keeps_the_highlights_of_a_kobo_whose_highlights_do_not_read() {
    let env = M24Env::new();
    let lib = env.imported();
    kobo_with(&env, dune_kepub_book());
    env.sync(&lib, SyncDirection::FromDevice);
    let notes = |env: &M24Env| -> Vec<Option<String>> {
        env.core
            .book(&lib, DUNE)
            .unwrap()
            .annotations
            .iter()
            .map(|a| a.note.clone())
            .collect()
    };
    assert_eq!(notes(&env), [Some("The litany".to_owned())]);
    // A table of another schema: the read of the highlights cannot name its columns.
    env.kobo_db()
        .execute_batch(
            "DROP TABLE Bookmark;
             CREATE TABLE Bookmark (BookmarkID TEXT NOT NULL, VolumeID TEXT NOT NULL,
                 Text TEXT, PRIMARY KEY (BookmarkID));",
        )
        .unwrap();
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert!(
        !preview
            .rows
            .iter()
            .any(|r| matches!(r.item, SyncItem::TargetOnlyHighlight { .. })),
        "{:?}",
        preview.rows
    );
    env.core
        .apply_device_sync(
            &lib,
            preview.id,
            &SyncChoices {
                merge: false,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    assert_eq!(notes(&env), [Some("The litany".to_owned())]);
}
