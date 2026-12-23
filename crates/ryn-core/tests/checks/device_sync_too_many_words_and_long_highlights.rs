//! A Kobo with more words of My Words than the app reads, or a highlight longer than a sync
//! takes, leaves out only that part with a note, and syncs the rest (`docs/security.md`,
//! "A connected Kobo or Kindle").

use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    BookId, HighlightColor, LibraryId, NewHighlight, SyncChoices, SyncDirection, SyncItem,
    SyncPreview,
};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, KoboHighlight, write_device};
use ryn_store::StepClock;

const DUNE_KEPUB: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";

struct Env {
    _dir: tempfile::TempDir,
    paths: Paths,
    core: Core,
}

impl Env {
    fn new() -> Env {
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
        Env {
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

    fn preview(&self, lib: &LibraryId) -> SyncPreview {
        self.preview_of(lib, SyncDirection::FromDevice)
    }

    fn preview_of(&self, lib: &LibraryId, direction: SyncDirection) -> SyncPreview {
        self.core
            .preview_device_sync(lib, &self.kobo(), direction)
            .unwrap()
    }
}

/// Dune as a KEPUB on the Kobo with the highlights `highlights`, and calibre's device list
/// that maps it to the library's Dune.
fn kobo_with(env: &Env, highlights: Vec<KoboHighlight>) {
    let mut spec = ryn_fixtures::books::BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec![
        "A beginning is the time. It is delicate.".into(),
        "I must not fear. Fear is the mind-killer.".into(),
    ]];
    kobo_with_text(env, &spec, highlights);
}

/// As [`kobo_with`], with the text of `spec`.
fn kobo_with_text(env: &Env, spec: &ryn_fixtures::books::BookSpec, highlights: Vec<KoboHighlight>) {
    let mut book = KoboBook::new(DUNE_KEPUB, "Dune", "Frank Herbert");
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(spec, "OEBPS"));
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("Book One".into()))];
    book.highlights = highlights;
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

fn added(preview: &SyncPreview) -> Vec<String> {
    preview
        .rows
        .iter()
        .filter_map(|r| match &r.item {
            SyncItem::AddHighlight { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn fear() -> KoboHighlight {
    KoboHighlight::new(
        "fear",
        "text/chapter1.xhtml",
        "Fear is the mind-killer.",
        None,
    )
}

#[test]
fn fix_a_word_list_over_the_limit_leaves_out_only_the_words() {
    let env = Env::new();
    let lib = env.imported();
    kobo_with(&env, vec![fear()]);
    let conn = rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute_batch(&format!(
        "INSERT INTO WordList (Text, VolumeId, DictSuffix, DateCreated)
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 100001)
         SELECT 'word' || i, 'file:///mnt/onboard/{DUNE_KEPUB}', '-en',
                '2026-01-09T20:47:22Z' FROM n;"
    ))
    .unwrap();
    drop(conn);
    let preview = env.preview(&lib);
    assert!(
        preview
            .notes
            .iter()
            .any(|n| n == ryn_text::text!("core-sync-words-left-out")),
        "{:?}",
        preview.notes
    );
    assert_eq!(added(&preview), ["Fear is the mind-killer."]);
}

#[test]
fn fix_a_highlight_over_the_text_limit_stays_on_the_device() {
    let env = Env::new();
    let lib = env.imported();
    let long = "w".repeat(ryn_device::MAX_ANNOTATION_TEXT + 1);
    let huge = KoboHighlight::new("huge", "text/chapter1.xhtml", &long, None);
    let mut noted = KoboHighlight::new("noted", "text/chapter1.xhtml", "It is delicate.", None);
    noted.note = Some(long.clone());
    noted.kind = Some("note".into());
    kobo_with(&env, vec![fear(), huge, noted]);
    let preview = env.preview(&lib);
    assert!(
        preview
            .notes
            .iter()
            .any(|n| n == ryn_text::text!("core-sync-highlight-too-long")),
        "{:?}",
        preview.notes
    );
    assert_eq!(added(&preview), ["Fear is the mind-killer."]);
}

/// A highlight of the library whose note is over the limit went to the Kobo. It is on the
/// Kobo, although the sync does not take it from there: a sync never takes it as missing.
fn a_long_note_on_both_sides_stays_on_both_sides(bytes: usize) {
    const DUNE: BookId = BookId(1);
    let env = Env::new();
    let lib = env.imported();
    // The place of a library highlight on the Kobo needs the text of the library's Dune.
    let dune = ryn_fixtures::calibre::standard_books().remove(0);
    assert_eq!(dune.id, 1);
    kobo_with_text(&env, &dune.spec, Vec::new());
    let new = NewHighlight {
        chapter: 0,
        start: 0,
        end: 11,
        color: HighlightColor::Yellow,
        note: Some("n".repeat(bytes)),
    };
    let id = env.core.create_highlight(&lib, DUNE, &new).unwrap().id;
    let replace = SyncChoices {
        merge: false,
        unchecked: Vec::new(),
    };
    let first = env.preview_of(&lib, SyncDirection::ToDevice);
    assert_eq!(added(&first).len(), 1, "{:?}", first.notes);
    let report = env
        .core
        .apply_device_sync(&lib, first.id, &replace)
        .unwrap();
    assert_eq!(report.highlights_added, 1);

    let both = [SyncDirection::ToDevice, SyncDirection::FromDevice];
    let previews = both.map(|direction| env.preview_of(&lib, direction));
    let highlights: Vec<(SyncDirection, &str)> = previews
        .iter()
        .flat_map(|p| p.rows.iter().map(|r| (p.direction, &r.item)))
        .filter_map(|(direction, item)| match item {
            SyncItem::AddHighlight { .. } => Some((direction, "add")),
            SyncItem::TargetOnlyHighlight { .. } => Some((direction, "only on the target")),
            _ => None,
        })
        .collect();
    assert_eq!(highlights, []);
    let note = ryn_text::text!("core-sync-highlight-too-long");
    for preview in &previews {
        assert!(
            preview.notes.iter().any(|n| n == note),
            "{:?}",
            preview.notes
        );
    }
    for direction in both {
        let preview = env.preview_of(&lib, direction);
        env.core
            .apply_device_sync(&lib, preview.id, &replace)
            .unwrap();
        let book = env.core.book(&lib, DUNE).unwrap();
        assert!(book.annotations.iter().any(|a| a.id == id));
    }
}

#[test]
fn a_highlight_over_the_text_limit_on_both_sides_is_not_missing_on_the_device() {
    a_long_note_on_both_sides_stays_on_both_sides(ryn_device::MAX_ANNOTATION_TEXT + 1);
}

/// As above, for a value that the read of the device database leaves out.
#[test]
fn a_highlight_over_the_limit_of_the_database_read_is_not_missing_on_the_device() {
    a_long_note_on_both_sides_stays_on_both_sides(ryn_kobo::MAX_TEXT_BYTES as usize + 1);
}

/// Dune in 20,000 collections of the Kobo. An apply that appends and flushes the records of
/// each row on its own, and reads the shelves of the book again for each row, takes
/// 20,000 flushes and reads 2 x 10^8 shelf rows.
#[test]
fn fix_an_apply_of_many_shelves_appends_their_records_at_once() {
    let env = Env::new();
    let lib = env.imported();
    kobo_with(&env, vec![fear()]);
    let conn = rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
    conn.execute_batch(&format!(
        "INSERT INTO Shelf (CreationDate, Id, InternalName, LastModified, Name, Type,
                _IsDeleted, _IsVisible, _IsSynced)
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000)
         SELECT '2026-01-09T20:47:22Z', 'zoo-c-' || i, 'Collection ' || i,
                '2026-01-09T20:47:22Z', 'Collection ' || i, 'UserTag', 'false', 'true', 'true'
         FROM n;
         INSERT INTO ShelfContent (ShelfName, ContentId, DateModified, _IsDeleted, _IsSynced)
         SELECT Name, 'file:///mnt/onboard/{DUNE_KEPUB}', '2026-01-09T20:47:22Z', 'false',
                'true' FROM Shelf WHERE Id LIKE 'zoo-c-%';"
    ))
    .unwrap();
    drop(conn);
    let preview = env.preview(&lib);
    // The CPU time (`ryn_test_rules::cpu::measure`): the apply took 0.81 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    let (report, took) = ryn_test_rules::cpu::measure(|| {
        env.core
            .apply_device_sync(
                &lib,
                preview.id,
                &ryn_api::SyncChoices {
                    merge: true,
                    unchecked: Vec::new(),
                },
            )
            .unwrap()
    });
    eprintln!("the apply of 20,000 shelves took {took:?} of CPU time");
    assert_eq!(report.shelves_added, 20_000);
    assert!(
        took < std::time::Duration::from_secs(8),
        "the apply of 20,000 shelves took {took:?} of CPU time"
    );
}
