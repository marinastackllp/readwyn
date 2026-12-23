use ryn_api::BookId;

use super::*;
use crate::event::Event;
use crate::{StepClock, Store};

const PERSON: &str = "5f0c7a3e9d2b4c1e8a6f1b2d3c4e5f60";

/// The time of a record of an early build, and of a record after the formats of today.
const EARLY: i64 = 1_796_000_000_000;
const LATE: i64 = 1_798_000_000_000;

/// A sealed line of the log with `event`, a JSON text.
fn line(seq: u64, ts: i64, event: &str) -> String {
    let rec = format!(r#"{{"seq":{seq},"ts":{ts},"v":1,"by":"{PERSON}","event":{event}}}"#);
    let sum = crc32fast::hash(rec.as_bytes());
    format!("{{\"rec\":{rec},\"sum\":\"{sum:08x}\"}}\n")
}

fn book(id: i64) -> String {
    format!(
        r#"{{"type":"book_added","book":{id},"title":"Dracula","authors":["Bram Stoker"],"added_at":{EARLY}}}"#
    )
}

fn rated(id: i64, rating: &str) -> String {
    format!(r#"{{"type":"rating_set","book":{id},"rating":{rating},"at":{EARLY}}}"#)
}

/// A library with a log of `events`, each at `ts`, and the folders beside it.
struct Library {
    _root: tempfile::TempDir,
    data: PathBuf,
    cache: PathBuf,
    backups: PathBuf,
}

impl Library {
    fn new(ts: i64, events: &[String]) -> Library {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("Libraries").join("Novels");
        fs::create_dir_all(data.join("log")).unwrap();
        fs::create_dir_all(data.join("blobs")).unwrap();
        fs::write(data.join("blobs").join("a.epub"), b"book").unwrap();
        let log: String = events
            .iter()
            .enumerate()
            .map(|(i, event)| line(i as u64 + 1, ts, event))
            .collect();
        fs::write(data.join("log").join("000001.jsonl"), log).unwrap();
        Library {
            cache: root.path().join("cache").join("index.db"),
            backups: root.path().join("Upgrade Backups"),
            data,
            _root: root,
        }
    }

    /// Gives the library a cache of the schema `schema`.
    fn with_schema(self, schema: i64) -> Library {
        fs::create_dir_all(self.cache.parent().unwrap()).unwrap();
        let conn = rusqlite::Connection::open(&self.cache).unwrap();
        conn.pragma_update(None, "user_version", schema).unwrap();
        self
    }

    fn upgrade(&self) -> Option<PathBuf> {
        upgrade(&self.data, &self.cache, &self.backups, &|_| Ok(None)).unwrap()
    }

    fn log(&self) -> String {
        fs::read_to_string(self.data.join("log").join("000001.jsonl")).unwrap()
    }

    /// The rating of book `id` in quarter stars, as the store of today reads it.
    fn rating(&self, id: u64) -> Option<u8> {
        let store = Store::open(&self.data, &self.cache, StepClock::at(LATE, 1), PERSON).unwrap();
        let detail = store.cache().book(BookId(id), store.blobs()).unwrap();
        detail.unwrap().row.rating
    }
}

/// The early form and the form of today of each record that changed.
#[test]
fn each_early_record_gets_the_form_of_today() {
    let blob = |ext: &str| format!("{}.{ext}", "b".repeat(64));
    let (jpg, pdf, epub) = (blob("jpg"), blob("pdf"), blob("epub"));
    let conversion = |notes: &str| {
        format!(
            r#"{{"type":"conversion_added","book":42,"source":"{pdf}","blob":"{epub}","size":5,"converter":3,"notes":[{notes}]}}"#
        )
    };
    let failed = |reason: &str| {
        format!(
            r#"{{"type":"conversion_failed","book":42,"source":"{pdf}","converter":1,"reason":{reason}}}"#
        )
    };
    let note = |early: &str, today: &str| (conversion(&format!("\"{early}\"")), conversion(today));
    let shelf = |a: &str, b: &str, c: &str, d: &str, stars: &str| {
        format!(
            r#"{{"type":"smart_shelf_set","id":"a","name":"Good","rules":{{"matching":"any","rules":[{{"field":"pages","condition":"{a}","value":"300"}},{{"field":"{b}","condition":"{c}","value":"30"}},{{"field":"rating","condition":"{d}","value":"{stars}"}}]}}}}"#
        )
    };
    let pairs = [
        (rated(42, "8"), rated(42, "16")),
        (rated(42, "7.5"), rated(42, "15")),
        (
            r#"{"type":"read_set","book":42,"read":2,"started":1,"finished":2,"outcome":"finished","rating":8}"#.into(),
            r#"{"type":"read_set","book":42,"read":2,"started":1,"finished":2,"outcome":"finished","rating":16}"#.into(),
        ),
        (
            r#"{"type":"service_base_set","book":42,"service":"goodreads","rating":4}"#.into(),
            r#"{"type":"service_base_set","book":42,"service":"goodreads","rating":8}"#.into(),
        ),
        (
            format!(r#"{{"type":"cover_set","book":42,"cover":"{jpg}","origin":"book_file"}}"#),
            format!(r#"{{"type":"cover_set","book":42,"cover":"{jpg}","origin":"book-file"}}"#),
        ),
        (
            format!(r#"{{"type":"spine_set","book":42,"spine":"{jpg}","origin":"book_file","width":60,"height":512}}"#),
            format!(r#"{{"type":"spine_set","book":42,"spine":"{jpg}","origin":"book-file","width":60,"height":512}}"#),
        ),
        (
            r#"{"type":"sync_applied","peer":"kobo:1","direction":"FromDevice","changes":4,"unticked":1,"left_out":1,"at":3}"#.into(),
            r#"{"type":"sync_applied","peer":"kobo:1","direction":"from-device","changes":4,"unticked":1,"left_out":1,"at":3}"#.into(),
        ),
        (
            r#"{"type":"sync_applied","peer":"kobo:1","direction":"ToDevice","changes":4,"unticked":1,"left_out":1,"at":3}"#.into(),
            r#"{"type":"sync_applied","peer":"kobo:1","direction":"to-device","changes":4,"unticked":1,"left_out":1,"at":3}"#.into(),
        ),
        (
            shelf("is_under", "last_read", "not_in_last_days", "is_over", "7"),
            shelf("is-under", "last-read", "not-in-last-days", "is-over", "14"),
        ),
        (failed(r#""corrupt file: no records""#), failed(r#"{"code":"damaged"}"#)),
        (failed(r#""the file has DRM""#), failed(r#"{"code":"drm"}"#)),
        (failed(r#""unsupported: HUFF""#), failed(r#"{"code":"unsupported"}"#)),
        (
            failed(r#""the converter failed on this file""#),
            failed(r#"{"code":"converter-failed"}"#),
        ),
        (
            failed(r#""the file does not read: gone""#),
            failed(r#"{"code":"file-does-not-read"}"#),
        ),
        (failed(r#""der Konverter""#), failed(r#"{"code":"other"}"#)),
        note(
            "the KF8 part failed (x); the MOBI 6 part was used",
            r#"{"code":"kf8-part-left-out"}"#,
        ),
        note(
            "a.html has more than 9 bytes: its text after the limit is left out",
            r#"{"code":"document-too-large","document":"a.html"}"#,
        ),
        note(
            "a.html has more than 9 nodes: its text after the limit is left out",
            r#"{"code":"document-too-complex","document":"a.html"}"#,
        ),
        note(
            "the book has more than 9 nodes: the text of a.html after the limit is left out",
            r#"{"code":"book-too-complex","document":"a.html"}"#,
        ),
        note(
            "some links of page 3 were left out: the page has too many links and pieces of text",
            r#"{"code":"links-left-out","page":3}"#,
        ),
        note(
            "an image of page 4 did not convert: bad",
            r#"{"code":"image-left-out","page":4}"#,
        ),
        note(
            "5 images did not convert: the images of the PDF are over the limit of one conversion",
            r#"{"code":"images-over-limit","count":5}"#,
        ),
        note("another text", r#"{"code":"other"}"#),
    ];
    for (early, today) in pairs {
        let converted = convert_line(&line(7, EARLY, &early))
            .unwrap_or_else(|| panic!("no conversion: {early}"));
        let (ts, event) = log::unsealed_event(&converted).unwrap();
        assert_eq!(ts, Timestamp(EARLY));
        // Both as an event of today: the order of the keys is no part of a record.
        let expected: Event = serde_json::from_str(&today).unwrap();
        assert_eq!(
            serde_json::from_value::<Event>(event).unwrap(),
            expected,
            "{early}"
        );
        assert!(converted.starts_with(&format!("{{\"rec\":{{\"seq\":7,\"ts\":{EARLY},")));
    }
}

#[test]
fn a_record_that_did_not_change_stays_byte_for_byte() {
    for event in [
        book(1),
        rated(1, "null"),
        r#"{"type":"cover_set","book":1,"cover":null}"#.to_owned(),
        r#"{"type":"record_of_a_newer_build","rating":8}"#.to_owned(),
    ] {
        assert_eq!(convert_line(&line(1, EARLY, &event)), None, "{event}");
    }
    let damaged = line(1, EARLY, &rated(1, "8")).replace("\"rating\":8", "\"rating\":9");
    assert_eq!(convert_segment(damaged.as_bytes()), None);
}

#[test]
fn the_number_of_an_append_stays_in_the_record() {
    let rec = format!(
        r#"{{"seq":3,"ts":{EARLY},"v":1,"by":"{PERSON}","event":{},"more":2}}"#,
        rated(1, "8")
    );
    let sum = crc32fast::hash(rec.as_bytes());
    let converted = convert_line(&format!("{{\"rec\":{rec},\"sum\":\"{sum:08x}\"}}\n")).unwrap();
    assert!(converted.contains("\"more\":2"), "{converted}");
}

#[test]
fn an_early_library_keeps_its_rating_and_a_whole_backup() {
    let library = Library::new(EARLY, &[book(1), rated(1, "8")]).with_schema(37);
    let before = library.log();
    let backup = library.upgrade().unwrap();
    assert_eq!(backup, library.backups.join("Novels"));
    assert_eq!(library.rating(1), Some(16));
    let copy = |name: &str| fs::read_to_string(backup.join(name)).unwrap();
    assert_eq!(copy("log/000001.jsonl"), before);
    assert_eq!(copy("blobs/a.epub"), "book");
    assert!(!backup.join(RUNNING).exists());
    // The next open converts nothing, with the cache of today and without a cache.
    assert_eq!(library.upgrade(), None);
    cache::remove_cache_files(&library.cache).unwrap();
    assert_eq!(library.upgrade(), None);
    assert_eq!(library.rating(1), Some(16));
}

/// macOS deletes the caches of an app when the disk is almost full.
#[test]
fn an_early_library_without_a_cache_is_found_by_its_log() {
    let named = r#"{"type":"cover_set","book":1,"cover":null,"origin":"book_file"}"#.to_owned();
    let by_value = Library::new(LATE, &[book(1), rated(1, "8"), named]);
    assert!(by_value.upgrade().is_some());
    assert_eq!(by_value.rating(1), Some(16));
    // An import from calibre: no value tells the build, only the date.
    let by_date = Library::new(EARLY, &[book(1), rated(1, "8")]);
    assert!(by_date.upgrade().is_some());
    assert_eq!(by_date.rating(1), Some(16));
}

#[test]
fn a_library_of_today_does_not_change() {
    let events = [book(1), rated(1, "8")];
    let with_cache = Library::new(EARLY, &events).with_schema(FIRST_SCHEMA_OF_TODAY);
    let by_date = Library::new(LATE, &events);
    let named = r#"{"type":"cover_set","book":1,"cover":null,"origin":"book-file"}"#.to_owned();
    let by_value = Library::new(EARLY, &[book(1), rated(1, "8"), named]);
    for library in [with_cache, by_date, by_value] {
        let before = library.log();
        assert_eq!(library.upgrade(), None);
        assert_eq!(library.log(), before);
        assert!(!library.backups.exists());
        assert_eq!(library.rating(1), Some(8));
    }
}

/// A process that stops after some segments: the next open converts from the backup, so no
/// rating is converted twice.
#[test]
fn an_upgrade_that_stopped_goes_on_from_its_backup() {
    let library = Library::new(EARLY, &[book(1), rated(1, "4")]).with_schema(37);
    let backup = library.upgrade().unwrap();
    fs::write(backup.join(RUNNING), b"").unwrap();
    assert_eq!(library.upgrade(), Some(backup));
    assert_eq!(library.rating(1), Some(8));
    assert_eq!(library.upgrade(), None);
}

/// A user puts the backup back and removes the cache: the library upgrades again, and the
/// first backup stays.
#[test]
fn a_backup_that_exists_is_never_written_again() {
    let library = Library::new(EARLY, &[book(1), rated(1, "4")]).with_schema(37);
    fs::create_dir_all(library.backups.join("Novels")).unwrap();
    assert_eq!(library.upgrade(), Some(library.backups.join("Novels 2")));
    assert_eq!(
        fs::read_dir(library.backups.join("Novels"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn a_backup_that_fails_leaves_the_library_as_it_was() {
    let library = Library::new(EARLY, &[book(1), rated(1, "8")]).with_schema(37);
    let before = library.log();
    // A file in the place of the folder of the backups.
    fs::write(&library.backups, b"").unwrap();
    assert!(
        upgrade(&library.data, &library.cache, &library.backups, &|_| Ok(
            None
        ))
        .is_err()
    );
    assert_eq!(library.log(), before);
    assert_eq!(cache::schema_of(&library.cache).unwrap(), Some(37));
}
