use crate::support;

use std::fs;

use crate::support::{Env, log_text};
use ryn_api::calls::*;
use ryn_api::{
    BookId, HighlightVersion, ReadOutcome, ReadingStatus, SyncDirection, SyncItem, SyncPreview,
    Timestamp,
};
use ryn_fixtures::kobo::{KoboBook, write_device};

fn ts(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

#[test]
fn no_device_means_none_and_a_clear_error() {
    let env = Env::new();
    let lib = env.core.create_library("Library").unwrap().id;
    assert_eq!(env.core.detect_device().unwrap(), None);
    assert_eq!(env.core.detect_devices().unwrap(), []);
    let preview = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::FromDevice)
        .unwrap_err();
    let send = env.core.send_to_device(&lib, &[BookId(1)]).unwrap_err();
    assert_eq!(
        (preview.message.as_str(), send.message.as_str()),
        (
            "The e-reader was disconnected. Connect it again, then try again.",
            "No device is connected."
        )
    );
}

#[test]
fn copies_plain_epubs_with_unicode_names() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1), BookId(9)]);
    write_device(&env.kobo(), &[]);
    let device = env.core.detect_device().unwrap().unwrap();
    assert_eq!(device.mount_point, env.kobo());
    assert_eq!(device.model.as_deref(), Some("Kobo Elipsa"));
    assert_eq!(device.firmware.as_deref(), Some("4.38.21908"));
    assert_eq!(device.art.as_deref(), Some("kobo-387"));
    env.core
        .set_device_options(ryn_api::DeviceOptions {
            convert_to_kepub: false,
            ..env.core.device_options().unwrap()
        })
        .unwrap();
    let report = env
        .core
        .send_to_device(&lib, &[BookId(1), BookId(9)])
        .unwrap();
    assert_eq!(report.copied, [BookId(1), BookId(9)]);
    let epub = env.kobo().join("Books/ஜெயமோகன் - அறம்.epub");
    let detail = env.core.book(&lib, BookId(9)).unwrap();
    let sent = detail.reading_epub().unwrap();
    assert!(sent.converted_from.is_some());
    assert_eq!(
        support::entries_but_package(&fs::read(&epub).unwrap()),
        support::entries_but_package(&fs::read(&sent.path).unwrap())
    );
    let meta = ryn_formats::read_metadata(&epub, ryn_api::Format::Epub).unwrap();
    assert_eq!(meta.title.as_deref(), Some(detail.row.title.as_str()));
    assert!(!env.kobo().join("Books/ஜெயமோகன் - அறம்.kepub.epub").exists());
    let again = env.core.send_to_device(&lib, &[BookId(9)]).unwrap();
    assert_eq!(again.already_on_device, [BookId(9)]);
}

#[test]
fn device_values_reach_the_library_even_if_older() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(2), BookId(4), BookId(7)]);
    let mut children = KoboBook::new(
        "Frank Herbert/Children of Dune - Frank Herbert.epub",
        "Children of Dune",
        "Frank Herbert",
    );
    children.read_status = 1;
    children.percent_read = 60;
    children.date_last_read = Some("2024-07-01T09:30:00Z".into());
    children.time_spent_reading = 9000;
    children.rating = Some((4, "2024-07-01T09:31:00Z".into()));
    let mut left = KoboBook::new(
        "Books/left.epub",
        "The Left Hand of Darkness",
        "Ursula K. Le Guin",
    );
    left.read_status = 1;
    left.percent_read = 5;
    left.date_last_read = Some("2024-04-01T00:00:00Z".into());
    let mut piranesi = KoboBook::new(
        "Books/Susanna Clarke - Piranesi.epub",
        "Piranesi",
        "Susanna Clarke",
    );
    piranesi.read_status = 2;
    piranesi.date_last_read = Some("2024-08-15T21:00:00Z".into());
    let stranger = KoboBook::new("Books/stranger.epub", "Stranger", "Nobody");
    write_device(&env.kobo(), &[children, left, piranesi, stranger]);

    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let mut books: Vec<BookId> = preview.rows.iter().map(|r| r.book).collect();
    books.sort();
    books.dedup();
    assert_eq!(books, [BookId(2), BookId(4), BookId(7)]);
    let statuses = field_rows(ryn_api::SyncField::Status, &preview);
    let imported = statuses.iter().find(|r| r.book == BookId(7)).unwrap();
    assert!(imported.ticked_by_default(), "{imported:?}");
    env.sync(&lib, SyncDirection::FromDevice);

    let children = env.core.book(&lib, BookId(2)).unwrap();
    assert_eq!(children.row.percent_read, Some(60.0));
    assert_eq!(children.row.last_read, Some(ts("2024-07-01T09:30:00Z")));
    assert_eq!(children.time_spent_seconds, Some(9000));
    assert_eq!(children.row.rating, Some(16));

    let left = env.core.book(&lib, BookId(4)).unwrap();
    assert_eq!(left.row.percent_read, Some(5.0));
    assert_eq!(left.row.last_read, Some(ts("2024-04-01T00:00:00Z")));

    let piranesi = env.core.book(&lib, BookId(7)).unwrap();
    assert_eq!(piranesi.row.status, Some(ReadingStatus::Read));
    assert_eq!(piranesi.row.percent_read, Some(100.0));
    let read = piranesi.reads.last().unwrap();
    assert_eq!(read.outcome, ReadOutcome::Finished);
    assert_eq!(read.finished, Some(ts("2024-08-15T21:00:00Z")));

    let again = env.preview(&lib, SyncDirection::FromDevice);
    assert!(
        again
            .rows
            .iter()
            .all(|r| r.action(true) == ryn_api::SyncAction::Keep),
        "{:?}",
        again.rows
    );
}

fn calibre_entry(lpath: &str, id: i64, title: &str) -> ryn_fixtures::kobo::CalibreDeviceEntry {
    ryn_fixtures::kobo::CalibreDeviceEntry {
        lpath: lpath.into(),
        uuid: Some(format!("00000000-0000-4000-8000-{id:012}")),
        application_id: Some(id),
        title: title.into(),
        authors: vec![],
    }
}

#[test]
fn matches_books_through_calibres_device_list_on_the_device_and_the_card() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(2), BookId(9)]);
    let mut children = KoboBook::new(
        "Frank Herbert/Children of Dune - Frank Herbert.epub",
        "Children of Dune (Dune 3)",
        "Herbert, Frank",
    );
    children.read_status = 1;
    children.percent_read = 70;
    children.date_last_read = Some("2024-08-01T10:00:00Z".into());
    let mut aram = KoboBook::new("jeymooknnn/arrm - jeymooknnn.epub", "arrm", "jeymooknnn");
    aram.on_card = true;
    aram.read_status = 1;
    aram.percent_read = 25;
    aram.date_last_read = Some("2024-08-02T10:00:00Z".into());
    aram.time_spent_reading = 1800;
    write_device(&env.kobo(), &[children, aram]);
    ryn_fixtures::kobo::write_calibre_device_files(
        &env.kobo(),
        "main",
        &[calibre_entry(
            "Frank Herbert/Children of Dune - Frank Herbert.epub",
            2,
            "Children of Dune",
        )],
    );
    ryn_fixtures::kobo::write_calibre_device_files(
        &env.paths.mount_roots[0].join("KOBO SD"),
        "A",
        &[calibre_entry("jeymooknnn/arrm - jeymooknnn.epub", 9, "அறம்")],
    );

    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let mut books: Vec<BookId> = preview.rows.iter().map(|r| r.book).collect();
    books.dedup();
    assert_eq!(books, [BookId(2), BookId(9)]);
    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(
        env.core.book(&lib, BookId(2)).unwrap().row.percent_read,
        Some(70.0)
    );
    let aram = env.core.book(&lib, BookId(9)).unwrap();
    assert_eq!(aram.row.percent_read, Some(25.0));
    assert_eq!(aram.time_spent_seconds, Some(1800));
    assert_eq!(aram.row.status, Some(ReadingStatus::CurrentlyReading));
}

#[test]
fn the_reopened_option_keeps_finished_books_finished() {
    let mut env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    assert!(
        !env.core
            .device_options()
            .unwrap()
            .skip_finished_when_reopened
    );
    let mut dune = KoboBook::new(
        "Frank Herbert/Dune - Frank Herbert.epub",
        "Dune",
        "Frank Herbert",
    );
    dune.read_status = 1;
    dune.percent_read = 2;
    dune.date_last_read = Some("2025-01-01T10:00:00Z".into());
    write_device(&env.kobo(), &[dune]);

    env.core
        .set_device_options(ryn_api::DeviceOptions {
            skip_finished_when_reopened: true,
            ..ryn_api::DeviceOptions::default()
        })
        .unwrap();
    env.restart();
    assert!(
        env.core
            .device_options()
            .unwrap()
            .skip_finished_when_reopened
    );
    env.sync(&lib, SyncDirection::FromDevice);
    let book = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(book.row.percent_read, Some(100.0));
    assert_eq!(book.row.status, Some(ReadingStatus::Read));

    env.core
        .set_device_options(ryn_api::DeviceOptions::default())
        .unwrap();
    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(
        env.core.book(&lib, BookId(1)).unwrap().row.percent_read,
        Some(2.0)
    );
}

#[test]
fn lists_the_books_on_the_kobo_with_and_without_a_library_match() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(2), BookId(9)]);
    assert!(env.core.device_books(&lib).is_err(), "no Kobo is connected");
    let mut children = KoboBook::new(
        "Frank Herbert/Children of Dune - Frank Herbert.epub",
        "Children of Dune",
        "Frank Herbert",
    );
    children.read_status = 1;
    children.percent_read = 70;
    let stranger = KoboBook::new("Books/Someone - A Stranger.epub", "A Stranger", "Someone");
    write_device(&env.kobo(), &[children, stranger]);
    ryn_fixtures::kobo::write_calibre_device_files(
        &env.kobo(),
        "main",
        &[calibre_entry(
            "Frank Herbert/Children of Dune - Frank Herbert.epub",
            2,
            "Children of Dune",
        )],
    );
    env.core.send_to_device(&lib, &[BookId(9)]).unwrap();

    let contents = env.core.device_books(&lib).unwrap();
    assert_eq!(contents.in_library, [BookId(2), BookId(9)]);
    assert_eq!(contents.not_in_library.len(), 1);
    let stranger = &contents.not_in_library[0];
    assert_eq!(stranger.title, "A Stranger");
    assert_eq!(stranger.author.as_deref(), Some("Someone"));
    assert_eq!(stranger.path, "Books/Someone - A Stranger.epub");
    assert!(stranger.in_device_database);
    let file = env.kobo().join("Books/Someone - A Stranger.epub");
    assert_eq!(stranger.size, Some(std::fs::metadata(file).unwrap().len()));
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let before = support::record_count(&data);
    env.core.device_books(&lib).unwrap();
    assert_eq!(support::record_count(&data), before);
}

fn dune_with_highlights() -> KoboBook {
    let mut dune = KoboBook::new(
        "Frank Herbert/Dune - Frank Herbert.kepub.epub",
        "Dune",
        "Frank Herbert",
    );
    dune.read_status = 1;
    dune.percent_read = 30;
    dune.chapters = vec![
        ("ch1.xhtml".into(), Some("Book One".into())),
        ("ch2.xhtml".into(), None),
    ];
    let mut late =
        ryn_fixtures::kobo::KoboHighlight::new("h-late", "ch2.xhtml", "The spice must flow.", None);
    late.chapter_progress = 0.1;
    let early = ryn_fixtures::kobo::KoboHighlight::new(
        "n-early",
        "ch1.xhtml",
        "Fear is the mind-killer.",
        Some("The litany"),
    );
    dune.highlights = vec![late, early];
    dune
}

fn kobo_db(env: &Env) -> rusqlite::Connection {
    rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap()
}

#[test]
fn highlights_and_notes_follow_the_kobo() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    write_device(&env.kobo(), &[dune_with_highlights()]);
    ryn_fixtures::kobo::write_calibre_device_files(
        &env.kobo(),
        "main",
        &[calibre_entry(
            "Frank Herbert/Dune - Frank Herbert.kepub.epub",
            1,
            "Dune",
        )],
    );

    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(
        (
            report.highlights_added,
            report.highlights_updated,
            report.highlights_deleted
        ),
        (2, 0, 0)
    );
    let notes = env.core.book(&lib, BookId(1)).unwrap().annotations;
    let ids: Vec<&str> = notes.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["n-early", "h-late"]);
    assert_eq!(notes[0].note.as_deref(), Some("The litany"));
    assert_eq!(notes[0].chapter_title.as_deref(), Some("Book One"));
    assert_eq!(notes[1].chapter_title.as_deref(), Some("Book One"));

    let again = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(
        (
            again.highlights_added,
            again.highlights_updated,
            again.highlights_deleted
        ),
        (0, 0, 0)
    );

    let db = kobo_db(&env);
    db.execute(
        "UPDATE Bookmark SET Annotation = 'Edited on the Kobo', DateModified = '2025-05-01T09:00:00Z' WHERE BookmarkID = 'n-early'",
        [],
    )
    .unwrap();
    db.execute("DELETE FROM Bookmark WHERE BookmarkID = 'h-late'", [])
        .unwrap();
    drop(db);
    let merged = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(
        (merged.highlights_updated, merged.highlights_deleted),
        (1, 0)
    );
    assert_eq!(env.core.book(&lib, BookId(1)).unwrap().annotations.len(), 2);
    let changed = env.sync_replacing(&lib);
    assert_eq!(
        (
            changed.highlights_added,
            changed.highlights_updated,
            changed.highlights_deleted
        ),
        (0, 0, 1)
    );
    let notes = env.core.book(&lib, BookId(1)).unwrap().annotations;
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].note.as_deref(), Some("Edited on the Kobo"));

    let db = kobo_db(&env);
    db.execute(
        "UPDATE Bookmark SET Hidden = 'true' WHERE BookmarkID = 'n-early'",
        [],
    )
    .unwrap();
    drop(db);
    env.sync_replacing(&lib);
    assert!(
        env.core
            .book(&lib, BookId(1))
            .unwrap()
            .annotations
            .is_empty()
    );
}

#[test]
fn notes_stay_when_the_whole_book_leaves_the_kobo() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    write_device(&env.kobo(), &[dune_with_highlights()]);
    ryn_fixtures::kobo::write_calibre_device_files(
        &env.kobo(),
        "main",
        &[calibre_entry(
            "Frank Herbert/Dune - Frank Herbert.kepub.epub",
            1,
            "Dune",
        )],
    );
    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(env.core.book(&lib, BookId(1)).unwrap().annotations.len(), 2);

    let db = kobo_db(&env);
    db.execute("DELETE FROM Bookmark", []).unwrap();
    db.execute("DELETE FROM content", []).unwrap();
    drop(db);
    let report = env.sync_replacing(&lib);
    assert_eq!(report.highlights_deleted, 0);
    assert_eq!(env.core.book(&lib, BookId(1)).unwrap().annotations.len(), 2);
}

fn dune_kepub_book() -> KoboBook {
    let mut spec = ryn_fixtures::books::BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec![
        "A beginning is the time. It is delicate.".into(),
        "I must not fear. Fear is the mind-killer.".into(),
        "Fear is the mind-killer. It is said twice.".into(),
    ]];
    let mut book = KoboBook::new(
        "Frank Herbert/Dune - Frank Herbert.kepub.epub",
        "Dune",
        "Frank Herbert",
    );
    book.read_status = 1;
    book.percent_read = 30;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("Book One".into()))];
    let mut litany = ryn_fixtures::kobo::KoboHighlight::new(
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

fn kobo_with(env: &Env, book: KoboBook) {
    write_device(&env.kobo(), &[book]);
    ryn_fixtures::kobo::write_calibre_device_files(
        &env.kobo(),
        "main",
        &[calibre_entry(
            "Frank Herbert/Dune - Frank Herbert.kepub.epub",
            1,
            "Dune",
        )],
    );
}

#[test]
fn sync_captures_the_exact_context_and_keeps_it_without_the_kobo() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_with(&env, dune_kepub_book());
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.contexts_captured, 1);
    let context = env.core.book(&lib, BookId(1)).unwrap().annotations[0]
        .context
        .clone()
        .unwrap();
    assert_eq!(
        context.before,
        "I must not fear. Fear is the mind-killer.\n"
    );
    assert_eq!(context.after, " It is said twice.");

    std::fs::remove_dir_all(env.kobo()).unwrap();
    let book = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(book.annotations[0].context.as_ref(), Some(&context));
}

#[test]
fn a_later_sync_adds_context_to_highlights_that_have_none() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let mut without_file = dune_kepub_book();
    without_file.file = None;
    kobo_with(&env, without_file);
    let first = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!((first.highlights_added, first.contexts_captured), (1, 0));
    assert_eq!(
        env.core.book(&lib, BookId(1)).unwrap().annotations[0].context,
        None
    );

    std::fs::remove_dir_all(env.kobo()).unwrap();
    kobo_with(&env, dune_kepub_book());
    let second = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(
        (
            second.highlights_added,
            second.highlights_updated,
            second.contexts_captured
        ),
        (0, 0, 1)
    );
    assert!(
        env.core.book(&lib, BookId(1)).unwrap().annotations[0]
            .context
            .is_some()
    );
    let third = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(third.contexts_captured, 0);
}

#[test]
fn a_preview_counts_the_highlights_whose_place_the_sync_finds() {
    let summary = |preview: &ryn_api::SyncPreview| {
        let changes = preview.rows.iter();
        let changes = changes.filter(|row| row.action(true) != ryn_api::SyncAction::Keep);
        (changes.count(), preview.placed_highlights)
    };
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let mut without_file = dune_kepub_book();
    without_file.file = None;
    kobo_with(&env, without_file);
    env.sync(&lib, SyncDirection::FromDevice);
    let before = env.preview(&lib, SyncDirection::FromDevice);
    assert_eq!(summary(&before), (0, 0));

    std::fs::remove_dir_all(env.kobo()).unwrap();
    kobo_with(&env, dune_kepub_book());
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert_eq!(summary(&preview), (0, 1));
    let to_device = env.preview(&lib, SyncDirection::ToDevice);
    assert_eq!(to_device.placed_highlights, 0);

    env.sync(&lib, SyncDirection::FromDevice);
    let after = env.preview(&lib, SyncDirection::FromDevice);
    assert_eq!(summary(&after), (0, 0));
}

#[test]
fn an_unticked_update_of_a_highlight_still_adds_its_context() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let mut without_file = dune_kepub_book();
    without_file.file = None;
    kobo_with(&env, without_file);
    env.sync(&lib, SyncDirection::FromDevice);
    let shown = env.core.book(&lib, BookId(1)).unwrap().annotations[0].clone();
    let mine =
        ryn_api::HighlightChange::note(Some("My own note".into())).over(shown.note.as_deref());
    env.core
        .update_highlight(&lib, BookId(1), "litany", &mine)
        .unwrap();

    std::fs::remove_dir_all(env.kobo()).unwrap();
    kobo_with(&env, dune_kepub_book());
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let update = preview
        .rows
        .iter()
        .find(|r| matches!(r.item, SyncItem::UpdateHighlight { .. }))
        .unwrap();
    assert!(!update.ticked_by_default(), "{update:?}");
    assert_eq!(preview.placed_highlights, 1);
    let choices = ryn_api::SyncChoices {
        merge: true,
        unchecked: vec![update.id],
    };
    let report = env
        .core
        .apply_device_sync(&lib, preview.id, &choices)
        .unwrap();
    assert_eq!(
        (report.highlights_updated, report.contexts_captured),
        (0, 1)
    );

    let highlight = &env.core.book(&lib, BookId(1)).unwrap().annotations[0];
    assert_eq!(highlight.note.as_deref(), Some("My own note"));
    assert!(highlight.context.is_some());
}

#[test]
fn a_note_written_after_the_review_survives_the_capture_of_the_context() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let mut without_file = dune_kepub_book();
    without_file.file = None;
    kobo_with(&env, without_file);
    env.sync(&lib, SyncDirection::FromDevice);
    let stored = env.core.book(&lib, BookId(1)).unwrap().annotations[0].clone();
    assert_eq!(stored.id, "litany");
    assert_eq!(stored.context, None);

    std::fs::remove_dir_all(env.kobo()).unwrap();
    kobo_with(&env, dune_kepub_book());
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    env.core
        .update_highlight(
            &lib,
            BookId(1),
            "litany",
            &ryn_api::HighlightChange::note(Some(
                "My own note, written after the review opened".into(),
            ))
            .over(stored.note.as_deref()),
        )
        .unwrap();
    let report = env
        .core
        .apply_device_sync(
            &lib,
            preview.id,
            &ryn_api::SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    assert_eq!(report.contexts_captured, 1);

    let after = env.core.book(&lib, BookId(1)).unwrap().annotations[0].clone();
    assert!(after.context.is_some(), "the context comes in");
    assert_eq!(
        after.note.as_deref(),
        Some("My own note, written after the review opened"),
        "the apply wrote the whole highlight as it was when the review opened (to add \
         its context), and replaced the note that the reader wrote meanwhile"
    );
}

#[test]
fn a_highlight_deleted_after_the_review_stays_deleted() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let mut without_file = dune_kepub_book();
    without_file.file = None;
    kobo_with(&env, without_file);
    env.sync(&lib, SyncDirection::FromDevice);

    std::fs::remove_dir_all(env.kobo()).unwrap();
    kobo_with(&env, dune_kepub_book());
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    env.core
        .delete_highlight(&lib, BookId(1), "litany")
        .unwrap();
    let report = env
        .core
        .apply_device_sync(
            &lib,
            preview.id,
            &ryn_api::SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap();
    assert_eq!(report.contexts_captured, 0);
    assert!(
        env.core
            .book(&lib, BookId(1))
            .unwrap()
            .annotations
            .is_empty(),
        "the capture of the context brought back a deleted highlight"
    );
}

#[test]
fn an_edited_note_keeps_its_context_if_the_book_file_is_gone() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_with(&env, dune_kepub_book());
    env.sync(&lib, SyncDirection::FromDevice);
    std::fs::write(
        env.kobo()
            .join("Frank Herbert/Dune - Frank Herbert.kepub.epub"),
        b"gone",
    )
    .unwrap();
    let db = kobo_db(&env);
    db.execute(
        "UPDATE Bookmark SET Annotation = 'Edited', DateModified = '2025-06-01T09:00:00Z' WHERE BookmarkID = 'litany'",
        [],
    )
    .unwrap();
    drop(db);
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.highlights_updated, 1);
    let note = &env.core.book(&lib, BookId(1)).unwrap().annotations[0];
    assert_eq!(note.note.as_deref(), Some("Edited"));
    assert!(note.context.is_some());
}

fn library_dune_on_kobo() -> KoboBook {
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 1)
        .unwrap()
        .spec;
    let mut book = KoboBook::new(
        "Frank Herbert/Dune - Frank Herbert.kepub.epub",
        "Dune",
        "Frank Herbert",
    );
    book.read_status = 1;
    book.percent_read = 50;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    book.chapters = vec![
        ("text/chapter1.xhtml".into(), Some("Book One".into())),
        ("text/chapter2.xhtml".into(), Some("Book Two".into())),
    ];
    let mut sand =
        ryn_fixtures::kobo::KoboHighlight::new("sand", "text/chapter2.xhtml", "sand sand", None);
    sand.start = Some(("kobo.3.1".into(), 0));
    sand.end = Some(("kobo.3.1".into(), 9));
    book.highlights = vec![sand];
    book
}

#[test]
fn sync_anchors_highlights_in_the_library_epub_and_gives_a_page() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_with(&env, library_dune_on_kobo());
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.contexts_captured, 1);
    let detail = env.core.book(&lib, BookId(1)).unwrap();
    let highlight = &detail.annotations[0];
    let anchor = highlight.anchor.clone().unwrap();
    assert_eq!(anchor.chapter, "OEBPS/text/chapter2.xhtml");
    let paragraph = "sand ".repeat(25).trim_end().chars().count();
    assert_eq!(anchor.start as usize, 2 * (paragraph + 1));
    let library =
        ryn_formats::BookText::open(&env.core.book_file(&lib, BookId(1)).unwrap()).unwrap();
    let chapter = library.chapter(&anchor.chapter).unwrap();
    assert_eq!(
        chapter.slice(anchor.start as usize..anchor.end as usize),
        "sand sand"
    );
    let epub = detail
        .files
        .iter()
        .find(|f| f.format == ryn_api::Format::Epub)
        .unwrap();
    assert_eq!(anchor.book_hash, epub.content_hash);
    assert_eq!(anchor.rules, ryn_formats::CANONICAL_RULES);
    let start = anchor.start as usize;
    assert_eq!(anchor.before, chapter.slice(start - 32..start));
    assert_eq!(
        anchor.after,
        chapter.slice(anchor.end as usize..anchor.end as usize + 32)
    );
    // Chapter 1 has 4,500 characters and chapter 2 has 3,750. The highlight is 250 into chapter 2,
    // and calibre gives the book 412 pages.
    let position = highlight.location.as_ref().unwrap().position;
    assert!((position - 4750.0 / 8250.0).abs() < 1e-4, "{position}");
    assert_eq!(
        highlight.page,
        Some(ryn_api::PageNumber::Estimated { page: 238, of: 412 })
    );
}

/// The KEPUB has other words than the library EPUB, so no highlight gets an anchor there. A
/// highlight is a file and the number of a paragraph, and `kobo.N.1` is the ID of paragraph N.
fn dune_of_another_edition(highlights: &[(u32, u32)]) -> KoboBook {
    let mut book = library_dune_on_kobo();
    let mut spec = ryn_fixtures::books::BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![ryn_fixtures::books::paragraphs(30, 25, "dune"); 2];
    book.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    let highlight = |(file, paragraph): &(u32, u32)| {
        let mut h = ryn_fixtures::kobo::KoboHighlight::new(
            &format!("{file}-{paragraph}"),
            &format!("text/chapter{file}.xhtml"),
            "dune dune",
            None,
        );
        h.start = Some((format!("kobo.{paragraph}.1"), 0));
        h.end = Some((format!("kobo.{paragraph}.1"), 9));
        h
    };
    book.highlights = highlights.iter().map(highlight).collect();
    book
}

fn kobo_with_headings(env: &Env, book: KoboBook, headings: &[(u32, &str, &str)]) {
    let (volume, prefix) = (book.content_id(), book.chapter_prefix());
    kobo_with(env, book);
    let db = kobo_db(env);
    db.execute("DELETE FROM content WHERE ContentType = '899'", [])
        .unwrap();
    for (n, (file, anchor, title)) in headings.iter().enumerate() {
        db.execute(
            "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, VolumeIndex, ___UserID)
             VALUES (?1, '899', 'application/x-kobo-epub+zip', ?2, ?3, ?4, '')",
            rusqlite::params![
                format!("{prefix}!OEBPS!text/chapter{file}.xhtml{anchor}-1"),
                volume,
                title,
                n as i64
            ],
        )
        .unwrap();
    }
}

fn headings_in_an_export(
    book: KoboBook,
    of_second_file: &[(&str, &str)],
) -> Vec<(String, Option<String>)> {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let mut headings = vec![(1, "", "Book One")];
    headings.extend(
        of_second_file
            .iter()
            .map(|(anchor, title)| (2, *anchor, *title)),
    );
    kobo_with_headings(&env, book, &headings);
    env.sync(&lib, SyncDirection::FromDevice);
    let found = env.core.book(&lib, BookId(1)).unwrap().annotations;
    assert!(found.iter().all(|a| a.anchor.is_none()));
    let text = ryn_api::notebook::annotations_copy_text("Dune", &[], &found);
    let mut heading = None;
    let mut shown = Vec::new();
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            heading = Some(title.to_owned());
        } else if line.starts_with('“') {
            shown.push(heading.clone());
        }
    }
    assert_eq!(shown.len(), found.len(), "{text}");
    found.into_iter().map(|a| a.id).zip(shown).collect()
}

fn under(shown: &[(String, Option<String>)]) -> Vec<(&str, &str)> {
    shown
        .iter()
        .map(|(id, title)| (id.as_str(), title.as_deref().unwrap_or_default()))
        .collect()
}

#[test]
fn a_highlight_of_another_edition_has_the_only_heading_of_its_file() {
    let book = || dune_of_another_edition(&[(1, 1), (2, 3)]);
    // The file has no element `start`.
    for anchor in ["#start", "#kobo.1.1", "#kobo.3.1"] {
        let shown = headings_in_an_export(book(), &[(anchor, "Book Two")]);
        assert_eq!(
            under(&shown),
            [("1-1", "Book One"), ("2-3", "Book Two")],
            "{anchor}"
        );
    }
}

#[test]
fn a_highlight_of_another_edition_has_the_last_heading_before_it_in_its_file() {
    let book = dune_of_another_edition(&[(1, 1), (2, 1), (2, 3), (2, 6), (2, 8)]);
    let headings = [
        ("#kobo.2.1", "Morning"),
        ("#kobo.5.1", "Noon"),
        ("#kobo.8.1", "Night"),
    ];
    assert_eq!(
        under(&headings_in_an_export(book, &headings)),
        [
            ("1-1", "Book One"),
            ("2-1", "Book One"),
            ("2-3", "Morning"),
            ("2-6", "Noon"),
            ("2-8", "Night")
        ]
    );
}

#[test]
fn a_highlight_between_the_start_of_its_file_and_an_anchor_has_the_heading_of_the_start() {
    let book = dune_of_another_edition(&[(1, 1), (2, 3), (2, 6)]);
    let headings = [("", "Book Two"), ("#kobo.5.1", "Noon")];
    assert_eq!(
        under(&headings_in_an_export(book, &headings)),
        [("1-1", "Book One"), ("2-3", "Book Two"), ("2-6", "Noon")]
    );
}

fn titles_when_the_book_file_comes_back(note: Option<&str>) -> Vec<(String, Option<String>)> {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let headings = [
        (1, "", "Dawn"),
        (1, "#kobo.3.1", "Morning"),
        (2, "#kobo.5.1", "Noon"),
    ];
    let book = || dune_of_another_edition(&[(2, 1), (2, 3), (2, 6)]);
    let mut without_file = book();
    without_file.file = None;
    kobo_with_headings(&env, without_file, &headings);
    env.sync(&lib, SyncDirection::FromDevice);
    let first = env.core.book(&lib, BookId(1)).unwrap().annotations;
    assert_eq!(first.len(), 3);
    assert!(
        first
            .iter()
            .all(|a| a.is_unplaced() && a.chapter_title.is_none())
    );

    std::fs::remove_dir_all(env.kobo()).unwrap();
    let mut with_file = book();
    for highlight in &mut with_file.highlights {
        highlight.note = note.map(str::to_owned);
    }
    kobo_with_headings(&env, with_file, &headings);
    env.sync(&lib, SyncDirection::FromDevice);
    let second = env.core.book(&lib, BookId(1)).unwrap().annotations;
    assert!(second.iter().all(|a| a.note.as_deref() == note));
    second
        .into_iter()
        .map(|a| (a.id, a.chapter_title))
        .collect()
}

#[test]
fn a_highlight_gets_its_title_when_a_later_sync_finds_its_place() {
    let shown = titles_when_the_book_file_comes_back(None);
    let right = [("2-1", "Morning"), ("2-3", "Morning"), ("2-6", "Noon")];
    assert_eq!(under(&shown), right);
}

#[test]
fn a_highlight_with_a_new_note_gets_its_title_when_a_later_sync_finds_its_place() {
    let shown = titles_when_the_book_file_comes_back(Some("A new note"));
    let right = [("2-1", "Morning"), ("2-3", "Morning"), ("2-6", "Noon")];
    assert_eq!(under(&shown), right);
}

#[test]
fn a_kobo_highlight_of_a_book_whose_library_file_is_gone_gets_its_place_when_the_file_is_back() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_with(&env, library_dune_on_kobo());
    let epub = env.core.book_file(&lib, BookId(1)).unwrap();
    let kept = epub.with_extension("kept");
    std::fs::rename(&epub, &kept).unwrap();
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.highlights_added, 1);
    env.sync(&lib, SyncDirection::ToDevice);
    std::fs::rename(&kept, &epub).unwrap();

    env.sync(&lib, SyncDirection::FromDevice);
    let highlight = &env.core.book(&lib, BookId(1)).unwrap().annotations[0];
    assert!(highlight.anchor.is_some(), "{highlight:?}");
}

#[test]
fn highlights_without_a_complete_capture_are_captured_again() {
    let mut env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_with(&env, library_dune_on_kobo());
    env.sync(&lib, SyncDirection::FromDevice);
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let partial = ryn_store::Event::AnnotationSet {
        book: BookId(1),
        id: "sand".into(),
        kind: ryn_api::AnnotationKind::Highlight,
        text: "sand sand".into(),
        note: None,
        chapter_title: Some("Book Two".into()),
        chapter_index: Some(1),
        chapter_progress: 0.0,
        position: String::new(),
        created: None,
        modified: None,
        source: "kobo".into(),
        color: ryn_api::HighlightColor::Yellow,
        context: Some(ryn_api::AnnotationContext {
            before: "partial".into(),
            after: "partial".into(),
            notes: Vec::new(),
        }),
        anchor: None,
        location: None,
    };
    support::write_records(&data, Timestamp(support::START + 100_000_000), &[partial]);
    env.restart();
    let before = &env.core.book(&lib, BookId(1)).unwrap().annotations[0];
    assert_eq!(
        (before.location.as_ref(), before.page.as_ref()),
        (None, None)
    );

    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.contexts_captured, 1);
    let after = &env.core.book(&lib, BookId(1)).unwrap().annotations[0];
    assert!(after.anchor.is_some() && after.page.is_some());
    assert_ne!(after.context.as_ref().unwrap().before, "partial");
}

fn dune_in_colours() -> KoboBook {
    let mut dune = dune_with_highlights();
    dune.highlights.clear();
    for (value, text) in [
        (0, "Yellow on the Kobo."),
        (1, "Pink on the Kobo."),
        (2, "Blue on the Kobo."),
        (3, "Green on the Kobo."),
    ] {
        let mut h =
            ryn_fixtures::kobo::KoboHighlight::new(&format!("c{value}"), "ch1.xhtml", text, None);
        h.color = value;
        h.chapter_progress = 0.1 * value as f64;
        dune.highlights.push(h);
    }
    dune
}

fn colours(env: &Env, lib: &ryn_api::LibraryId) -> Vec<(String, ryn_api::HighlightColor)> {
    let mut found: Vec<(String, ryn_api::HighlightColor)> = env
        .core
        .book(lib, BookId(1))
        .unwrap()
        .annotations
        .into_iter()
        .map(|a| (a.id, a.color))
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

#[test]
fn the_sync_stores_the_colour_of_each_kobo_highlight() {
    use ryn_api::HighlightColor::*;
    let mut env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_with(&env, dune_in_colours());
    env.sync(&lib, SyncDirection::FromDevice);
    let expected = vec![
        ("c0".to_owned(), Yellow),
        ("c1".to_owned(), Pink),
        ("c2".to_owned(), Blue),
        ("c3".to_owned(), Green),
    ];
    assert_eq!(colours(&env, &lib), expected);
    // After the restart: Windows refuses to remove a file that a core holds open.
    env.restart();
    fs::remove_dir_all(&env.paths.cache_root).unwrap();
    assert_eq!(colours(&env, &lib), expected);
    let db = kobo_db(&env);
    db.execute(
        "UPDATE Bookmark SET Color = 3, DateModified = '2025-07-01T09:00:00Z' WHERE BookmarkID = 'c1'",
        [],
    )
    .unwrap();
    drop(db);
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.highlights_updated, 1);
    assert_eq!(colours(&env, &lib)[1], ("c1".to_owned(), Green));
}

#[test]
fn readwyn_to_device_corrects_the_date_of_a_highlight_on_the_kobo() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_with(&env, dune_with_highlights());
    env.sync(&lib, SyncDirection::FromDevice);
    let library_date = env
        .core
        .book(&lib, BookId(1))
        .unwrap()
        .annotations
        .into_iter()
        .find(|a| a.id == "h-late")
        .unwrap()
        .modified
        .unwrap();
    let db = kobo_db(&env);
    db.execute(
        "UPDATE Bookmark SET DateModified = '2026-10-18T09:00:00Z' WHERE BookmarkID = 'h-late'",
        [],
    )
    .unwrap();
    drop(db);
    let highlight_items = |direction| -> Vec<SyncItem> {
        env.preview(&lib, direction)
            .rows
            .into_iter()
            .map(|r| r.item)
            .filter(|i| {
                matches!(
                    i,
                    SyncItem::AddHighlight { .. }
                        | SyncItem::UpdateHighlight { .. }
                        | SyncItem::UpdateHighlightDate { .. }
                        | SyncItem::TargetOnlyHighlight { .. }
                )
            })
            .collect()
    };
    assert_eq!(highlight_items(SyncDirection::FromDevice), []);
    assert_eq!(
        highlight_items(SyncDirection::ToDevice),
        [SyncItem::UpdateHighlightDate {
            text: "The spice must flow.".into(),
            from: Some(ts("2026-10-18T09:00:00Z")),
            to: library_date,
        }]
    );
    let report = env.sync(&lib, SyncDirection::ToDevice);
    assert_eq!(report.highlights_updated, 1);
    let (date, note): (String, Option<String>) = kobo_db(&env)
        .query_row(
            "SELECT DateModified, Annotation FROM Bookmark WHERE BookmarkID = 'h-late'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(date, "2025-03-30T11:15:15Z");
    assert_eq!(note, None);
    assert_eq!(highlight_items(SyncDirection::ToDevice), []);
}

#[test]
fn a_colour_that_the_mac_changed_goes_to_the_device() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_with(&env, dune_in_colours());
    env.sync(&lib, SyncDirection::FromDevice);
    env.core
        .update_highlight(
            &lib,
            BookId(1),
            "c1",
            &ryn_api::HighlightChange::both(None, ryn_api::HighlightColor::Blue),
        )
        .unwrap();
    env.sync(&lib, SyncDirection::ToDevice);
    let device_colour: i64 = kobo_db(&env)
        .query_row(
            "SELECT Color FROM Bookmark WHERE BookmarkID = 'c1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(device_colour, 2, "blue");
    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(
        colours(&env, &lib)[1],
        ("c1".to_owned(), ryn_api::HighlightColor::Blue)
    );
}

#[test]
fn sending_converts_an_epub_to_kepub_if_the_option_is_on() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(7)]);
    write_device(&env.kobo(), &[]);
    assert!(env.core.device_options().unwrap().convert_to_kepub);
    let report = env.core.send_to_device(&lib, &[BookId(7)]).unwrap();
    assert_eq!(report.copied, [BookId(7)]);
    let kepub = env
        .kobo()
        .join("Books/Susanna Clarke - Piranesi.kepub.epub");
    assert!(kepub.is_file());
    assert!(
        !env.kobo()
            .join("Books/Susanna Clarke - Piranesi.epub")
            .exists()
    );
    let device = ryn_formats::BookText::open(&kepub).unwrap();
    let library =
        ryn_formats::BookText::open(&env.core.book_file(&lib, BookId(7)).unwrap()).unwrap();
    let chapter = "OEBPS/text/chapter1.xhtml";
    assert_eq!(
        device.chapter(chapter).unwrap().text(),
        library.chapter(chapter).unwrap().text()
    );
    assert!(
        device
            .chapter(chapter)
            .unwrap()
            .element("kobo.2.1")
            .is_some()
    );
    let again = env.core.send_to_device(&lib, &[BookId(7)]).unwrap();
    assert_eq!(again.already_on_device, [BookId(7)]);
}

#[test]
fn the_first_sync_gives_the_device_an_id_and_registers_it() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    write_device(&env.kobo(), &[dune_with_highlights()]);
    let device = env.core.detect_devices().unwrap().remove(0);
    assert_eq!(device.id, None);
    assert_eq!(env.core.device_books(&lib).unwrap().registered, None);
    env.preview(&lib, SyncDirection::FromDevice);
    assert!(!env.kobo().join(".readwyn").exists());

    env.sync(&lib, SyncDirection::FromDevice);
    let id = fs::read_to_string(env.kobo().join(".readwyn/device-id")).unwrap();
    let id = id.trim();
    assert_eq!(
        env.core.detect_devices().unwrap()[0].id.as_deref(),
        Some(id)
    );
    let registered = env.core.device_books(&lib).unwrap().registered.unwrap();
    assert_eq!(registered.key, format!("kobo:{id}"));
    assert_eq!(registered.model.as_deref(), Some("Kobo Elipsa"));
    assert_eq!(registered.volume, "KOBOeReader");
    let log = log_text(&env.core, &lib);
    assert!(log.contains(&format!(r#""type":"device_registered","key":"kobo:{id}""#)));
    assert!(log.contains(&format!(r#""device":"kobo:{id}""#)));
    env.sync(&lib, SyncDirection::ToDevice);
    assert_eq!(
        fs::read_to_string(env.kobo().join(".readwyn/device-id"))
            .unwrap()
            .trim(),
        id
    );
    assert_eq!(
        log_text(&env.core, &lib)
            .matches("device_registered")
            .count(),
        1
    );
}

#[test]
fn a_device_id_that_does_not_parse_stays() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    write_device(&env.kobo(), &[dune_with_highlights()]);
    let file = env.kobo().join(".readwyn/device-id");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let damaged = b"kobo-v2:7f3a9c\n";
    fs::write(&file, damaged).unwrap();
    let message = ryn_text::text!("core-device-id-unreadable");

    let preview = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::FromDevice)
        .unwrap_err();
    let send = env.core.send_to_device(&lib, &[BookId(1)]).unwrap_err();

    assert_eq!(preview.message, message);
    assert_eq!(send.message, message);
    assert_eq!(fs::read(&file).unwrap(), damaged);
    assert_eq!(env.core.device_books(&lib).unwrap().registered, None);
    assert!(!log_text(&env.core, &lib).contains("device_registered"));
}

#[test]
fn a_factory_reset_device_is_a_new_device() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    write_device(&env.kobo(), &[dune_with_highlights()]);
    env.sync(&lib, SyncDirection::FromDevice);
    let first = env.core.detect_devices().unwrap()[0].id.clone().unwrap();
    fs::remove_dir_all(env.kobo().join(".readwyn")).unwrap();
    env.sync(&lib, SyncDirection::FromDevice);
    let second = env.core.detect_devices().unwrap()[0].id.clone().unwrap();
    assert_ne!(first, second);
    let log = log_text(&env.core, &lib);
    assert_eq!(log.matches("device_registered").count(), 2);
    assert!(log.contains(&format!(r#""device":"kobo:{first}""#)));
    assert_eq!(
        env.core.device_books(&lib).unwrap().registered.unwrap().key,
        format!("kobo:{second}")
    );
}

#[test]
fn sending_books_gives_the_device_its_id_and_records_paths_under_its_key() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(9)]);
    write_device(&env.kobo(), &[]);
    env.core.send_to_device(&lib, &[BookId(9)]).unwrap();
    let id = env.core.detect_devices().unwrap()[0].id.clone().unwrap();
    let log = log_text(&env.core, &lib);
    assert!(log.contains(&format!(r#""type":"device_registered","key":"kobo:{id}""#)));
    assert!(
        log.contains(&format!(r#""book":9,"device":"kobo:{id}""#)),
        "{log}"
    );
    assert!(!log.contains(r#""device":"kobo","#));
}

#[test]
fn a_book_never_opened_on_the_device_is_unread_there() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(3)]);
    let emma = KoboBook::new("Books/emma.epub", "Emma", "Jane Austen");
    write_device(&env.kobo(), &[emma]);
    env.core
        .set_status(&lib, BookId(3), Some(ReadingStatus::ToRead))
        .unwrap();
    let book = env.core.book(&lib, BookId(3)).unwrap();
    assert_eq!(book.row.title, "Emma");
    for direction in [SyncDirection::ToDevice, SyncDirection::FromDevice] {
        let preview = env.preview(&lib, direction);
        assert!(
            preview.rows.iter().all(|r| r.book != BookId(3)),
            "{direction:?}: {:?}",
            preview.rows
        );
    }
    env.core
        .set_status(&lib, BookId(3), Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.sync(&lib, SyncDirection::ToDevice);
    let status: i64 = kobo_db(&env)
        .query_row(
            "SELECT ReadStatus FROM content WHERE ContentType = 6",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, 1);
    let again = env.preview(&lib, SyncDirection::ToDevice);
    assert!(again.rows.is_empty(), "{:?}", again.rows);
}

fn kobo_at(env: &Env, book: KoboBook, layout: &ryn_fixtures::kobo::KoboLayout) {
    ryn_fixtures::kobo::write_device_at(&env.kobo(), &[book], layout);
    ryn_fixtures::kobo::write_calibre_device_files(
        &env.kobo(),
        "main",
        &[calibre_entry(
            "Frank Herbert/Dune - Frank Herbert.kepub.epub",
            1,
            "Dune",
        )],
    );
}

#[test]
fn a_kobo_with_an_unknown_database_takes_nothing_and_names_the_reason() {
    use ryn_api::DeviceFeature as F;
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_at(
        &env,
        dune_with_highlights(),
        &ryn_fixtures::kobo::KoboLayout::new(124),
    );
    let device = env.core.detect_device().unwrap().unwrap();
    let reason = |feature| {
        device
            .unavailable
            .iter()
            .find(|u| u.feature == feature)
            .map(|u| u.reason.clone())
    };
    for feature in [
        F::ProgressToDevice,
        F::ReadingToDevice,
        F::HighlightsToDevice,
        F::CollectionsToDevice,
    ] {
        let reason = reason(feature).unwrap_or_else(|| panic!("{feature:?}"));
        assert!(reason.contains("older than 3.19"), "{feature:?}: {reason}");
    }
    assert!(
        reason(F::MyWords).is_some(),
        "no WordList before version 133"
    );
    assert!(
        reason(F::HighlightColors).is_some(),
        "no Color before version 175"
    );
    assert!(
        reason(F::TimeSpent).is_some(),
        "no TimeSpentReading before version 126"
    );

    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.highlights_added, 2);
    env.core
        .set_status(&lib, BookId(1), Some(ReadingStatus::Read))
        .unwrap();
    env.core
        .update_highlight(
            &lib,
            BookId(1),
            "h-late",
            &ryn_api::HighlightChange::both(
                Some("A note from the Mac.".into()),
                ryn_api::HighlightColor::Yellow,
            ),
        )
        .unwrap();
    env.core
        .set_shelf(&lib, BookId(1), "Classics", true)
        .unwrap();
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    assert!(preview.rows.is_empty(), "{:?}", preview.rows);
    let database = env.kobo().join(".kobo/KoboReader.sqlite");
    let before = fs::read(&database).unwrap();
    env.sync(&lib, SyncDirection::ToDevice);
    assert_eq!(fs::read(&database).unwrap(), before);
    assert!(!env.paths.app_support.join("kobo-backups").exists());
}

#[test]
fn a_kobo_without_highlight_colours_changes_no_colour_in_the_library() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_at(
        &env,
        dune_in_colours(),
        &ryn_fixtures::kobo::KoboLayout::new(174),
    );
    let device = env.core.detect_device().unwrap().unwrap();
    assert!(
        device
            .unavailable
            .iter()
            .any(|u| u.feature == ryn_api::DeviceFeature::HighlightColors)
    );
    env.sync(&lib, SyncDirection::FromDevice);
    env.core
        .update_highlight(
            &lib,
            BookId(1),
            "c1",
            &ryn_api::HighlightChange::both(None, ryn_api::HighlightColor::Blue),
        )
        .unwrap();
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert!(
        !preview
            .rows
            .iter()
            .any(|r| matches!(r.item, SyncItem::UpdateHighlight { .. })),
        "{:?}",
        preview.rows
    );
    kobo_db(&env)
        .execute(
            "UPDATE Bookmark SET Annotation = 'A note of the Kobo.' WHERE BookmarkID = 'c1'",
            [],
        )
        .unwrap();
    env.sync(&lib, SyncDirection::FromDevice);
    let detail = env.core.book(&lib, BookId(1)).unwrap();
    let highlight = detail.annotations.iter().find(|a| a.id == "c1").unwrap();
    assert_eq!(
        (highlight.note.as_deref(), highlight.color),
        (Some("A note of the Kobo."), ryn_api::HighlightColor::Blue)
    );
}

#[test]
fn a_kobo_without_highlight_colours_gets_no_colour_change() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_at(
        &env,
        dune_in_colours(),
        &ryn_fixtures::kobo::KoboLayout::new(174),
    );
    env.sync(&lib, SyncDirection::FromDevice);
    let updates = || -> Vec<(HighlightVersion, HighlightVersion)> {
        env.preview(&lib, SyncDirection::ToDevice)
            .rows
            .into_iter()
            .filter_map(|row| match row.item {
                SyncItem::UpdateHighlight { from, to, .. } => Some((from, to)),
                _ => None,
            })
            .collect()
    };
    assert_eq!(updates(), []);
    env.core
        .update_highlight(
            &lib,
            BookId(1),
            "c1",
            &ryn_api::HighlightChange::both(Some("A note.".into()), ryn_api::HighlightColor::Blue),
        )
        .unwrap();
    let rows = updates();
    assert_eq!(rows.len(), 1);
    let (from, to) = &rows[0];
    assert_eq!(to.note.as_deref(), Some("A note."));
    assert_eq!(from.color, to.color);
}

#[test]
fn a_kobo_book_of_the_same_title_by_another_author_is_another_book() {
    const EMMA: BookId = BookId(3);
    const OTHER: &str = "Books/Alexander McCall Smith - Emma.kepub.epub";
    const OTHER_BYTES: &[u8] = b"the KEPUB of Emma: A Modern Retelling, by Alexander McCall Smith";
    let env = Env::new();
    let lib = env.imported_books(&[BookId(3)]);
    let austen = env.core.book(&lib, EMMA).unwrap();
    assert_eq!(austen.row.title, "Emma", "precondition");
    assert_eq!(austen.row.authors, ["Jane Austen"], "precondition");
    let mut other = KoboBook::new(OTHER, "Emma", "Alexander McCall Smith");
    other.read_status = 2;
    other.percent_read = 100;
    other.date_last_read = Some("2025-02-01T20:00:00Z".into());
    other.file = Some(OTHER_BYTES.to_vec());
    write_device(&env.kobo(), &[other]);

    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let rows_of_austen: Vec<String> = preview
        .rows
        .iter()
        .filter(|r| r.book == EMMA)
        .map(|r| format!("{:?}", r.item))
        .collect();
    env.sync(&lib, SyncDirection::FromDevice);
    env.core.send_to_device(&lib, &[EMMA]).unwrap();

    assert_eq!(
        fs::read(env.kobo().join(OTHER)).unwrap(),
        OTHER_BYTES,
        "sending Jane Austen's Emma wrote over Alexander McCall Smith's Emma on the Kobo"
    );
    assert!(
        rows_of_austen.is_empty(),
        "the sync gave Jane Austen's Emma the reading state of Alexander McCall Smith's \
         Emma: {rows_of_austen:?}"
    );
}

const OWN_PDF: &[u8] = b"%PDF-1.4\n% The reader's own PDF edition of Dune.\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n";

#[test]
fn send_to_a_kobo_does_not_write_the_epub_over_a_pdf_of_the_book() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let mut dune = KoboBook::new("Books/Dune.pdf", "Dune", "Frank Herbert");
    dune.file = Some(OWN_PDF.to_vec());
    write_device(&env.kobo(), &[dune]);
    let pdf = env.kobo().join("Books/Dune.pdf");
    env.sync(&lib, SyncDirection::FromDevice);

    for convert_to_kepub in [false, true] {
        let options = ryn_api::DeviceOptions {
            convert_to_kepub,
            ..ryn_api::DeviceOptions::default()
        };
        let report = env
            .core
            .send_to_device_at(&lib, &[BookId(1)], &env.kobo(), &options, false)
            .unwrap();
        assert!(
            report.skipped.is_empty(),
            "the send must not fail: {report:?}"
        );
        assert_eq!(
            fs::read(&pdf).unwrap(),
            OWN_PDF,
            "Send to device (KEPUB {convert_to_kepub}) wrote over Books/Dune.pdf, the \
             recorded path of the book"
        );
    }
}

#[test]
fn a_shelf_with_the_name_of_a_kobo_system_collection_stays_in_readwyn() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_with(&env, dune_with_highlights());
    for shelf in ["ReadingList", "Classics"] {
        env.core.set_shelf(&lib, BookId(1), shelf, true).unwrap();
    }
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let shelves: Vec<&SyncItem> = preview
        .rows
        .iter()
        .map(|r| &r.item)
        .filter(|i| matches!(i, SyncItem::AddShelf { .. }))
        .collect();
    let classics = SyncItem::AddShelf {
        shelf: "Classics".into(),
    };
    assert!(shelves.contains(&&classics), "{shelves:?}");
    assert!(
        !shelves
            .iter()
            .any(|s| matches!(s, SyncItem::AddShelf { shelf } if shelf == "ReadingList")),
        "{shelves:?}"
    );
    let left_out: Vec<(ryn_api::LeftOutKind, Option<&str>)> = preview
        .left_out_rows
        .iter()
        .map(|r| (r.kind, r.text.as_deref()))
        .collect();
    assert_eq!(
        left_out,
        [(ryn_api::LeftOutKind::Shelf, Some("ReadingList"))]
    );
    assert!(preview.left_out_rows[0].reason.contains("ReadingList"));
    env.sync(&lib, SyncDirection::ToDevice);
    let names: Vec<String> = kobo_db(&env)
        .prepare("SELECT Name FROM Shelf ORDER BY Name")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(names.contains(&"Classics".to_owned()), "{names:?}");
    assert!(!names.iter().any(|n| n == "ReadingList"), "{names:?}");
}

fn part_of(item: &SyncItem) -> &'static str {
    use ryn_api::SyncField;
    match item {
        SyncItem::AddHighlight { .. }
        | SyncItem::UpdateHighlight { .. }
        | SyncItem::UpdateHighlightDate { .. }
        | SyncItem::TargetOnlyHighlight { .. } => "highlights",
        SyncItem::AddWord { .. }
        | SyncItem::UpdateWord { .. }
        | SyncItem::TargetOnlyWord { .. } => "words",
        SyncItem::AddShelf { .. } | SyncItem::TargetOnlyShelf { .. } => "collections",
        SyncItem::Field { field, .. } => match field {
            SyncField::Rating => "ratings",
            SyncField::Status | SyncField::Progress | SyncField::TimeSpent => "reading",
        },
    }
}

fn parts_of(preview: &SyncPreview) -> std::collections::BTreeSet<&'static str> {
    preview.rows.iter().map(|r| part_of(&r.item)).collect()
}

#[test]
fn a_part_that_a_sync_to_the_kobo_cannot_write_is_left_out_and_is_no_change() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let mut dune = dune_in_colours();
    dune.rating = Some((1, "2024-07-01T09:31:00Z".into()));
    kobo_with(&env, dune);
    env.sync(&lib, SyncDirection::FromDevice);
    let blue = ryn_api::HighlightChange::both(None, ryn_api::HighlightColor::Blue);
    env.core
        .update_highlight(&lib, BookId(1), "c1", &blue)
        .unwrap();
    env.core.record_progress(&lib, BookId(1), 80.0).unwrap();
    env.core
        .set_shelf(&lib, BookId(1), "Classics", true)
        .unwrap();
    env.core.save_word("ephemeral", &lib, BookId(1)).unwrap();
    env.core.set_rating(&lib, BookId(1), Some(20)).unwrap();
    let all = ["collections", "highlights", "ratings", "reading", "words"];
    let whole = env.preview(&lib, SyncDirection::ToDevice);
    assert_eq!(parts_of(&whole), all.into());
    let left_out_before = whole.left_out_rows.len();

    for (table, part, reason) in [
        (
            "Bookmark",
            "highlights",
            ryn_text::text!("core-sync-highlights-not-written"),
        ),
        (
            "ratings",
            "ratings",
            ryn_text::text!("core-sync-ratings-not-written"),
        ),
        (
            "content",
            "reading",
            ryn_text::text!("core-sync-reading-not-written"),
        ),
        (
            "ShelfContent",
            "collections",
            ryn_text::text!("core-sync-collections-not-written"),
        ),
        (
            "WordList",
            "words",
            ryn_text::text!("core-sync-words-not-written"),
        ),
    ] {
        kobo_db(&env)
            .execute_batch(&format!(
                "CREATE TRIGGER mod AFTER UPDATE ON {table} BEGIN SELECT 1; END;"
            ))
            .unwrap();
        let preview = env.preview(&lib, SyncDirection::ToDevice);
        let mut others = std::collections::BTreeSet::from(all);
        others.remove(part);
        assert_eq!(parts_of(&preview), others, "a trigger on {table}");
        let named = preview.left_out_rows.iter().filter(|r| r.reason == reason);
        assert_eq!(named.count(), 1, "{:?}", preview.left_out_rows);
        assert_eq!(preview.left_out_rows.len(), left_out_before + 1);
        assert_eq!(preview.notes, [""; 0]);
        let counts = env.core.sync_counts(&lib, &env.kobo()).unwrap();
        let changes = preview.rows.iter();
        let changes = changes.filter(|r| r.action(true) != ryn_api::SyncAction::Keep);
        assert_eq!(counts.to_device.changes as usize, changes.count());
        let back = env.preview(&lib, SyncDirection::FromDevice);
        assert!(back.left_out_rows.iter().all(|r| r.reason != reason));
        kobo_db(&env).execute_batch("DROP TRIGGER mod;").unwrap();
    }
}

#[test]
fn ratings_of_the_kobo_that_do_not_read_are_left_out_in_both_directions() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_with(&env, dune_with_highlights());
    env.core.set_rating(&lib, BookId(1), Some(20)).unwrap();
    let to_device = || env.preview(&lib, SyncDirection::ToDevice);
    assert!(parts_of(&to_device()).contains("ratings"));
    kobo_db(&env)
        .execute_batch(
            "DROP TABLE ratings;
             CREATE VIEW ratings AS SELECT ContentID, 5 AS Rating, '' AS DateModified FROM content;",
        )
        .unwrap();
    for preview in [to_device(), env.preview(&lib, SyncDirection::FromDevice)] {
        assert!(
            !parts_of(&preview).contains("ratings"),
            "{:?}",
            preview.rows
        );
        let reason = ryn_text::text!("core-sync-ratings-left-out");
        let named = preview.left_out_rows.iter().filter(|r| r.reason == reason);
        assert_eq!(named.count(), 1, "{:?}", preview.left_out_rows);
    }
}

#[test]
fn a_tolino_has_its_model_name_and_the_drawing_of_its_kobo() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    kobo_at(
        &env,
        dune_with_highlights(),
        &ryn_fixtures::kobo::KoboLayout::new(220),
    );
    fs::write(
        env.kobo().join(".kobo/version"),
        "N0000000000000,4.9.77,5.18.279364,4.9.77,4.9.77,00000000-0000-0000-0000-000000000690\n",
    )
    .unwrap();
    let device = env.core.detect_device().unwrap().unwrap();
    assert_eq!(device.model.as_deref(), Some("Tolino Vision Color"));
    assert_eq!(device.firmware.as_deref(), Some("5.18.279364"));
    assert_eq!(device.art.as_deref(), Some("kobo-390"));
    assert_eq!(device.unavailable, []);
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.highlights_added, 2);
    env.core
        .set_status(&lib, BookId(1), Some(ReadingStatus::Read))
        .unwrap();
    env.sync(&lib, SyncDirection::ToDevice);
    let status: i64 = kobo_db(&env)
        .query_row(
            "SELECT ReadStatus FROM content WHERE ContentType = 6",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, 2);
}

fn tolino_at(env: &Env, version: u32) {
    kobo_at(
        env,
        dune_with_highlights(),
        &ryn_fixtures::kobo::KoboLayout::new(version),
    );
    fs::write(
        env.kobo().join(".kobo/version"),
        "N0000000000000,4.9.77,5.18.279364,4.9.77,4.9.77,00000000-0000-0000-0000-000000000691\n",
    )
    .unwrap();
}

#[test]
fn what_a_tolino_that_kobo_made_lacks_names_the_tolino() {
    let env = Env::new();
    tolino_at(&env, 222);
    rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .execute("UPDATE DbVersion SET version = 230", [])
        .unwrap();
    let device = env.core.detect_device().unwrap().unwrap();
    assert_eq!(device.model.as_deref(), Some("Tolino Shine 5"));
    assert!(!device.unavailable.is_empty());
    for item in &device.unavailable {
        assert!(item.reason.contains("this Tolino"), "{item:?}");
        assert!(!item.reason.contains("Kobo"), "{item:?}");
    }
}

#[test]
fn the_reading_of_a_tolino_that_kobo_made_comes_from_a_tolino() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    tolino_at(&env, 220);
    env.sync(&lib, SyncDirection::FromDevice);
    let detail = env.core.book(&lib, BookId(1)).unwrap();
    let highlight = detail.annotations.iter().find(|a| a.id == "h-late");
    let source = highlight.unwrap().source.as_str();
    let opened = env.core.open_reader(&lib, BookId(1)).unwrap();
    let notice = ryn_view::reader::source::device_place_notice(opened.opened_from_device);
    assert_eq!(
        (
            ryn_view::notebook::source_name(source).as_str(),
            notice.map(|n| n.text).as_deref()
        ),
        ("Tolino", Some("Opened at your place from Tolino."))
    );
    let unplaced = ryn_view::notebook::unplaced_text(source);
    assert!(
        unplaced.starts_with("These highlights came from a Tolino."),
        "{unplaced}"
    );
    assert!(!unplaced.contains("notes.txt"), "{unplaced}");
}

#[test]
fn a_tolino_that_kobo_made_and_still_adds_a_book_is_called_a_tolino() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    tolino_at(&env, 220);
    env.core
        .set_status(&lib, BookId(1), Some(ReadingStatus::Read))
        .unwrap();
    fs::write(env.kobo().join("New Book.kepub.epub"), b"not added yet").unwrap();
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let choices = ryn_api::SyncChoices {
        merge: true,
        unchecked: vec![],
    };
    let error = env
        .core
        .apply_device_sync(&lib, preview.id, &choices)
        .unwrap_err();
    assert!(
        error
            .message
            .starts_with("The Tolino is still adding the book"),
        "{error}"
    );
}

#[test]
fn a_book_on_the_kobo_twice_syncs_from_the_copy_of_the_recorded_path() {
    const CHILDREN: BookId = BookId(2);
    const EPUB_PATH: &str = "Books/Frank Herbert - Children of Dune.epub";
    const KEPUB_PATH: &str = "Books/Frank Herbert - Children of Dune.kepub.epub";
    const KEPUB_HIGHLIGHT: &str = "He who controls the spice controls the universe.";
    let convert_to_kepub = |env: &Env, on: bool| {
        env.core
            .set_device_options(ryn_api::DeviceOptions {
                convert_to_kepub: on,
                ..env.core.device_options().unwrap()
            })
            .unwrap();
    };
    let env = Env::new();
    let lib = env.imported_books(&[BookId(2)]);
    let mut old = KoboBook::new(EPUB_PATH, "Children of Dune", "Frank Herbert");
    old.read_status = 1;
    old.percent_read = 20;
    old.date_last_read = Some("2024-07-01T09:30:00Z".into());
    let mut current = KoboBook::new(KEPUB_PATH, "Children of Dune", "Frank Herbert");
    current.read_status = 1;
    current.percent_read = 70;
    current.date_last_read = Some("2024-09-01T09:30:00Z".into());
    current.chapters = vec![("ch1.xhtml".into(), None)];
    current.highlights = vec![ryn_fixtures::kobo::KoboHighlight::new(
        "made-in-the-kepub",
        "ch1.xhtml",
        KEPUB_HIGHLIGHT,
        None,
    )];
    write_device(&env.kobo(), &[old, current]);
    for path in [EPUB_PATH, KEPUB_PATH] {
        std::fs::remove_file(env.kobo().join(path)).unwrap();
    }

    convert_to_kepub(&env, false);
    let first = env.core.send_to_device(&lib, &[CHILDREN]).unwrap();
    assert_eq!(first.copied, [CHILDREN], "{first:?}");
    convert_to_kepub(&env, true);
    let second = env.core.send_to_device(&lib, &[CHILDREN]).unwrap();
    assert_eq!(second.copied, [CHILDREN], "{second:?}");
    let recorded: Vec<String> = env
        .core
        .book_device_paths(&lib, CHILDREN)
        .unwrap()
        .into_iter()
        .map(|(_, path, _)| path)
        .collect();
    assert_eq!(recorded, [KEPUB_PATH], "the log records the KEPUB");

    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let progress_to: Vec<&str> = preview
        .rows
        .iter()
        .filter(|r| r.book == CHILDREN)
        .filter_map(|r| match &r.item {
            SyncItem::Field {
                field: ryn_api::SyncField::Progress,
                to,
                ..
            } => Some(to.as_str()),
            _ => None,
        })
        .collect();
    assert!(
        progress_to.len() == 1 && progress_to[0].starts_with("70%"),
        "the progress comes from the old EPUB copy, not from the KEPUB that the log \
         records: {progress_to:?}"
    );
    assert!(
        preview.rows.iter().any(|r| matches!(
            &r.item,
            SyncItem::AddHighlight { text, .. } if text == KEPUB_HIGHLIGHT
        )),
        "the highlight of the recorded KEPUB is not in the review: {:?}",
        preview.rows
    );
}

#[test]
fn a_book_with_a_decomposed_title_syncs_with_the_copy_of_the_recorded_path() {
    let env = Env::new();
    let lib = env.core.create_library("Library").unwrap().id;
    let spec = ryn_fixtures::books::BookSpec::new("Cafe\u{301} Stories", "Ann Author");
    let book = env.add_new_book(&lib, "cafe.epub", &spec);
    let title = env.core.book(&lib, book).unwrap().row.title;
    assert_eq!(title, "Cafe\u{301} Stories", "the library keeps the title");

    let epub = "Books/Ann Author - Caf\u{e9} Stories.epub";
    let kepub = "Books/Ann Author - Caf\u{e9} Stories.kepub.epub";
    let mut old = KoboBook::new(epub, "Caf\u{e9} Stories", "Ann Author");
    old.read_status = 1;
    old.percent_read = 20;
    old.date_last_read = Some("2024-07-01T09:30:00Z".into());
    let new = KoboBook::new(kepub, "Caf\u{e9} Stories", "Ann Author");
    write_device(&env.kobo(), &[old, new]);
    for path in [epub, kepub] {
        std::fs::remove_file(env.kobo().join(path)).unwrap();
    }
    for convert_to_kepub in [false, true] {
        env.core
            .set_device_options(ryn_api::DeviceOptions {
                convert_to_kepub,
                ..env.core.device_options().unwrap()
            })
            .unwrap();
        let report = env.core.send_to_device(&lib, &[book]).unwrap();
        assert_eq!(report.copied, [book], "{report:?}");
    }
    env.core.record_progress(&lib, book, 60.0).unwrap();

    env.sync(&lib, SyncDirection::ToDevice);
    let percent = |path: &str| -> i64 {
        kobo_db(&env)
            .query_row(
                "SELECT ___PercentRead FROM content WHERE ContentType = 6 AND ContentID LIKE ?1",
                [format!("%{path}")],
                |r| r.get(0),
            )
            .unwrap()
    };
    assert_eq!(
        (percent(epub), percent(kepub)),
        (20, 60),
        "the EPUB, the KEPUB"
    );
    let recorded = env.core.book_device_paths(&lib, book).unwrap();
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert!(recorded[0].1.ends_with(".kepub.epub"), "{recorded:?}");
}

#[test]
fn a_kobo_book_without_a_last_read_date_does_not_move_the_last_read_date_of_the_library() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let mut dune = KoboBook::new("Books/Dune.epub", "Dune", "Frank Herbert");
    dune.read_status = 1;
    dune.percent_read = 40;
    dune.date_last_read = Some("2024-07-01T09:30:00Z".into());
    write_device(&env.kobo(), &[dune]);
    let library = || {
        let row = env.core.book(&lib, BookId(1)).unwrap().row;
        (row.percent_read, row.last_read)
    };
    let progress_rows = || {
        let rows = env.preview(&lib, SyncDirection::FromDevice).rows;
        rows.into_iter()
            .filter(|r| {
                let progress = ryn_api::SyncField::Progress;
                matches!(&r.item, SyncItem::Field { field, .. } if *field == progress)
            })
            .collect::<Vec<_>>()
    };
    let read_at = ts("2024-07-01T09:30:00Z");
    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(library(), (Some(40.0), Some(read_at)));

    for (status, percent) in [(1, 60), (2, 100)] {
        let changed = kobo_db(&env)
            .execute(
                "UPDATE content SET ReadStatus = ?1, ___PercentRead = ?2, DateLastRead = NULL
                 WHERE ContentType = 6",
                [status, percent],
            )
            .unwrap();
        assert_eq!(changed, 1);
        assert_eq!(progress_rows().len(), 1, "{percent}");
        env.sync(&lib, SyncDirection::FromDevice);
        assert_eq!(library(), (Some(percent as f32), Some(read_at)));
        assert!(progress_rows().is_empty(), "{:?}", progress_rows());
        env.sync(&lib, SyncDirection::FromDevice);
        assert_eq!(library(), (Some(percent as f32), Some(read_at)));
    }
}

fn field_rows(wanted: ryn_api::SyncField, preview: &SyncPreview) -> Vec<ryn_api::SyncRow> {
    let is_wanted =
        |item: &SyncItem| matches!(item, SyncItem::Field { field, .. } if *field == wanted);
    let rows = preview.rows.iter().filter(|r| is_wanted(&r.item));
    rows.cloned().collect()
}

struct PlacedBook {
    env: Env,
    lib: ryn_api::LibraryId,
    reader: ryn_api::ReaderBook,
}

impl PlacedBook {
    const DUNE: BookId = BookId(1);

    fn at(share: f32) -> PlacedBook {
        let env = Env::new();
        let lib = env.imported_books(&[Self::DUNE]);
        let dune = KoboBook::new("Books/Dune.epub", "Dune", "Frank Herbert");
        write_device(&env.kobo(), &[dune]);
        let reader = env.core.open_reader(&lib, Self::DUNE).unwrap();
        let book = PlacedBook { env, lib, reader };
        book.turn_to(share);
        book
    }

    fn turn_to(&self, share: f32) {
        let lengths = &self.reader.chapter_lengths;
        let (chapter, offset) = ryn_api::reading_place::place_at_share(share, lengths);
        let chapter = self.reader.chapters[chapter as usize].clone();
        let place = ryn_api::ReadingPosition::new(chapter, offset);
        let core = &self.env.core;
        core.set_reading_position(&self.lib, Self::DUNE, &place)
            .unwrap();
    }

    fn row(&self) -> ryn_api::BookRow {
        self.env.core.book(&self.lib, Self::DUNE).unwrap().row
    }

    fn opens_at(&self) -> Option<f32> {
        let place = self
            .env
            .core
            .open_position(&self.lib, Self::DUNE)
            .unwrap()?;
        let chapters = &self.reader.chapters;
        let chapter = chapters.iter().position(|c| *c == place.chapter).unwrap();
        let lengths = &self.reader.chapter_lengths;
        let at = ryn_api::reading_place::share_at(lengths, chapter as u32, place.offset);
        Some(at * 100.0)
    }

    fn read_on_kobo(&self, percent: i64, read_at: Option<&str>) {
        let status = if percent == 100 { 2 } else { 1 };
        let changed = kobo_db(&self.env).execute(
            "UPDATE content SET ReadStatus = ?1, ___PercentRead = ?2, DateLastRead = ?3
             WHERE ContentType = 6",
            rusqlite::params![status, percent, read_at],
        );
        assert_eq!(changed.unwrap(), 1);
    }

    fn progress_rows(&self, preview: &SyncPreview) -> Vec<ryn_api::SyncRow> {
        field_rows(ryn_api::SyncField::Progress, preview)
    }

    fn status_row(&self, direction: SyncDirection) -> ryn_api::SyncRow {
        let preview = self.env.preview(&self.lib, direction);
        let rows = field_rows(ryn_api::SyncField::Status, &preview);
        assert_eq!(rows.len(), 1, "{:?}", preview.rows);
        rows[0].clone()
    }

    fn set_status(&self, status: ReadingStatus) {
        let core = &self.env.core;
        core.set_status(&self.lib, Self::DUNE, Some(status))
            .unwrap();
    }

    fn apply_as_it_opens(&self, direction: SyncDirection) {
        let preview = self.env.preview(&self.lib, direction);
        let unticked = preview.rows.iter().filter(|r| !r.ticked_by_default());
        let choices = ryn_api::SyncChoices {
            merge: true,
            unchecked: unticked.map(|r| r.id).collect(),
        };
        let core = &self.env.core;
        core.apply_device_sync(&self.lib, preview.id, &choices)
            .unwrap();
    }
}

/// The clock of the tests is in 2027.
const KOBO_DATES: [Option<&str>; 3] = [
    None,
    Some("2024-07-01T09:30:00Z"),
    Some("2030-07-01T09:30:00Z"),
];

#[test]
fn the_reader_opens_at_the_progress_that_a_sync_from_a_kobo_applied() {
    let near = |percent: f32, wanted: f32| (percent - wanted).abs() < 1.0;
    let mut wrong = Vec::new();
    for read_at in KOBO_DATES {
        for (from, to) in [(0.3, 80), (0.8, 30), (1.0, 40)] {
            let book = PlacedBook::at(from);
            let before = book.row();
            let to_percent = to as f32;
            let last_read = read_at.map(ts).or(before.last_read);
            book.read_on_kobo(to, read_at);
            book.env.sync(&book.lib, SyncDirection::FromDevice);
            let preview = book.env.preview(&book.lib, SyncDirection::FromDevice);
            assert_eq!(book.progress_rows(&preview), [], "{read_at:?}");
            book.env.sync(&book.lib, SyncDirection::FromDevice);

            let shown = book.row();
            let opened = book.opens_at().unwrap_or_default();
            book.turn_to(opened / 100.0 + 0.015);
            let turned = book.row().percent_read.unwrap();
            let opened_again = book.opens_at().unwrap_or_default();
            let right = (shown.percent_read, shown.last_read) == (Some(to_percent), last_read)
                && near(opened, to_percent)
                && near(turned, to_percent + 1.0)
                && near(opened_again, to_percent + 1.5);
            if !right {
                wrong.push(format!(
                    "{} % -> {to} %, Kobo date {read_at:?}: the library has {:?} % and the date \
                     {:?}, the book opens at {opened} %, and a page later the library has {turned} %",
                    from * 100.0,
                    shown.percent_read,
                    shown.last_read
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn two_syncs_without_a_page_turn_between_them_each_move_the_place() {
    for read_at in KOBO_DATES {
        let book = PlacedBook::at(0.3);
        let reading = Some(ReadingStatus::CurrentlyReading);
        let core = &book.env.core;
        core.set_status(&book.lib, PlacedBook::DUNE, reading)
            .unwrap();
        for to in [80, 60] {
            book.read_on_kobo(to, read_at);
            book.env.sync(&book.lib, SyncDirection::FromDevice);
            let opened = book.opens_at().unwrap();
            assert!((opened - to as f32).abs() < 1.0, "{read_at:?}: {opened}");
        }
        let last_read = book.row().last_read;
        book.read_on_kobo(100, None);
        book.env.sync(&book.lib, SyncDirection::FromDevice);
        let row = book.row();
        assert_eq!((row.percent_read, row.last_read), (Some(100.0), last_read));
        assert_eq!(book.opens_at(), None, "a finished book opens at its start");
    }
}

#[test]
fn a_page_turn_in_a_reader_that_was_open_during_a_sync_decides_again() {
    for read_at in KOBO_DATES {
        let book = PlacedBook::at(0.3);
        book.read_on_kobo(80, read_at);
        book.env.sync(&book.lib, SyncDirection::FromDevice);
        book.turn_to(0.32);
        let (shown, opened) = (book.row().percent_read.unwrap(), book.opens_at().unwrap());
        let agree = (shown - 32.0).abs() < 1.5 && (opened - 32.0).abs() < 1.5;
        assert!(agree, "{read_at:?}: {shown} {opened}");
    }
}

#[test]
fn a_merge_after_a_sync_keeps_the_last_read_date_and_the_progress() {
    let text = crate::support::copies::paragraphs("lighthouse", 12);
    for read_at in KOBO_DATES {
        for kept_has_a_place in [false, true] {
            let book = PlacedBook::at(0.0);
            let (env, lib) = (&book.env, &book.lib);
            book.read_on_kobo(40, read_at);
            env.sync(lib, SyncDirection::FromDevice);
            let synced = book.row();
            let kept = env.added_text(lib, "Dune copy", &text, 3);
            if kept_has_a_place {
                env.read_to(lib, kept, 0, 0);
            }
            env.merge(lib, kept, PlacedBook::DUNE, None);
            let row = env.core.book(lib, kept).unwrap().row;
            assert_eq!(
                (row.percent_read, row.last_read),
                (Some(40.0), synced.last_read),
                "{read_at:?}, {kept_has_a_place}"
            );
            let reader = env.core.open_reader(lib, kept).unwrap();
            let place = reader.position.as_ref().unwrap();
            let chapter = reader.chapter_index(&place.chapter).unwrap() as u32;
            let lengths = &reader.chapter_lengths;
            let opened = ryn_api::reading_place::share_at(lengths, chapter, place.offset) * 100.0;
            assert!((opened - 40.0).abs() < 1.0, "{read_at:?}: {opened}");
        }
    }
}

#[test]
fn a_synced_book_that_gets_the_file_of_a_copy_keeps_its_last_read_date() {
    let book = PlacedBook::at(0.0);
    let (env, lib) = (&book.env, &book.lib);
    book.read_on_kobo(40, KOBO_DATES[1]);
    env.sync(lib, SyncDirection::FromDevice);
    book.turn_to(0.0);
    let synced = (Some(40.0), KOBO_DATES[1].map(ts));
    let row = book.row();
    assert_eq!((row.percent_read, row.last_read), synced, "setup");
    let text = crate::support::copies::paragraphs("lighthouse", 12);
    let copy = env.added_text(lib, "Dune copy", &text, 3);
    let file = Some((ryn_api::Format::Epub, copy));
    env.merge(lib, PlacedBook::DUNE, copy, file);
    let row = book.row();
    assert_eq!((row.percent_read, row.last_read), synced);
}

#[test]
fn an_older_progress_of_a_kobo_starts_unticked_and_then_changes_nothing() {
    let book = PlacedBook::at(0.5);
    let before = book.row();
    for to in [80, 20] {
        book.read_on_kobo(to, KOBO_DATES[1]);
        let preview = book.env.preview(&book.lib, SyncDirection::FromDevice);
        let rows = book.progress_rows(&preview);
        assert_eq!(rows.len(), 1, "{to}");
        assert!(!rows[0].ticked_by_default(), "{to}: {:?}", rows[0]);
        let choices = ryn_api::SyncChoices {
            merge: true,
            unchecked: vec![rows[0].id],
        };
        let core = &book.env.core;
        core.apply_device_sync(&book.lib, preview.id, &choices)
            .unwrap();
        let after = book.row();
        assert_eq!(
            (after.percent_read, after.last_read),
            (before.percent_read, before.last_read)
        );
        assert!((book.opens_at().unwrap() - 50.0).abs() < 1.0);
    }
}

#[test]
fn a_finish_on_the_kobo_before_the_last_reading_starts_unticked() {
    let [undated, older, newer] = KOBO_DATES;
    for (read_at, ticked) in [(undated, true), (older, false), (newer, true)] {
        let book = PlacedBook::at(0.5);
        book.set_status(ReadingStatus::CurrentlyReading);
        book.turn_to(0.52);
        let before = book.row();
        book.read_on_kobo(100, read_at);
        let row = book.status_row(SyncDirection::FromDevice);
        assert_eq!(row.ticked_by_default(), ticked, "{read_at:?}: {row:?}");
        let shown = before.last_read.filter(|_| !ticked);
        assert_eq!(row.target_modified, shown, "{read_at:?}");

        book.apply_as_it_opens(SyncDirection::FromDevice);
        let after = book.row();
        if ticked {
            let read = (Some(ReadingStatus::Read), Some(100.0));
            assert_eq!((after.status, after.percent_read), read, "{read_at:?}");
        } else {
            let values = |row: &ryn_api::BookRow| (row.status, row.percent_read, row.last_read);
            assert_eq!(values(&after), values(&before));
            assert!((book.opens_at().unwrap() - 52.0).abs() < 1.0);
        }
    }
}

#[test]
fn a_status_chosen_after_the_last_reading_stays_in_a_sync_from_the_kobo() {
    for status in [
        ReadingStatus::ToRead,
        ReadingStatus::NextUp,
        ReadingStatus::DidNotFinish,
        ReadingStatus::CurrentlyReading,
    ] {
        let book = PlacedBook::at(0.5);
        book.read_on_kobo(100, KOBO_DATES[1]);
        book.env.sync(&book.lib, SyncDirection::FromDevice);
        book.set_status(status);

        let row = book.status_row(SyncDirection::FromDevice);
        assert!(row.target_newer, "{status:?}: {row:?}");
        assert!(row.target_modified > KOBO_DATES[1].map(ts), "{status:?}");
        book.apply_as_it_opens(SyncDirection::FromDevice);
        assert_eq!(book.row().status, Some(status));
        let row = book.status_row(SyncDirection::ToDevice);
        assert!(row.ticked_by_default(), "{status:?}: {row:?}");
    }
}

#[test]
fn a_merge_keeps_the_date_of_the_status() {
    let env = Env::new();
    let lib = env.imported_books(&[PlacedBook::DUNE]);
    env.core.set_status(&lib, PlacedBook::DUNE, None).unwrap();
    let text = crate::support::copies::paragraphs("lighthouse", 2);
    let copy = env.added_text(&lib, "Dune copy", &text, 2);
    let next_up = Some(ReadingStatus::NextUp);
    env.core.set_status(&lib, copy, next_up).unwrap();
    env.merge(&lib, PlacedBook::DUNE, copy, None);
    let merged = env.core.book(&lib, PlacedBook::DUNE).unwrap().row;
    assert_eq!(merged.status, next_up);

    let mut dune = KoboBook::new("Books/Dune.epub", "Dune", "Frank Herbert");
    dune.read_status = 2;
    dune.date_last_read = KOBO_DATES[1].map(str::to_owned);
    write_device(&env.kobo(), &[dune]);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let rows = field_rows(ryn_api::SyncField::Status, &preview);
    let row = rows.first().unwrap();
    assert!(row.target_modified > merged.last_read, "{row:?}");
}

#[test]
fn a_finish_on_the_kobo_after_the_last_reading_starts_unticked_in_a_sync_to_it() {
    let [undated, older, newer] = KOBO_DATES;
    for (read_at, ticked) in [(undated, true), (older, true), (newer, false)] {
        let book = PlacedBook::at(0.5);
        book.set_status(ReadingStatus::CurrentlyReading);
        book.read_on_kobo(100, read_at);
        let row = book.status_row(SyncDirection::ToDevice);
        assert_eq!(row.ticked_by_default(), ticked, "{read_at:?}: {row:?}");
        let shown = read_at.map(ts).filter(|_| !ticked);
        assert_eq!(row.target_modified, shown, "{read_at:?}");
    }
}

#[test]
fn a_kobo_book_without_a_last_read_date_gets_no_date_from_the_sync() {
    const EMMA: BookId = BookId(3);
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1), BookId(3)]);
    let recent = || {
        let query = ryn_api::BookQuery {
            sort: ryn_api::SortKey::Recent,
            descending: true,
            ..Default::default()
        };
        let rows = env.core.list_books(&lib, &query).unwrap();
        rows.iter().map(|r| r.id).collect::<Vec<_>>()
    };
    let before = recent();
    assert_ne!(before[0], EMMA);
    let emma = KoboBook::new("Books/Emma.epub", "Emma", "Jane Austen");
    write_device(&env.kobo(), &[emma]);
    for (status, percent) in [(1, 40), (2, 100)] {
        kobo_db(&env)
            .execute(
                "UPDATE content SET ReadStatus = ?1, ___PercentRead = ?2 WHERE ContentType = 6",
                [status, percent],
            )
            .unwrap();
        env.sync(&lib, SyncDirection::FromDevice);
        let book = env.core.book(&lib, EMMA).unwrap();
        assert_eq!(book.row.percent_read, Some(percent as f32));
        assert_eq!(book.row.last_read, None);
        assert_eq!(recent(), before);
        let days: Vec<_> = book.reads.iter().map(|r| (r.started, r.finished)).collect();
        assert_eq!(days, [(None, None)]);
        for direction in [SyncDirection::FromDevice, SyncDirection::ToDevice] {
            let rows = env.preview(&lib, direction).rows;
            assert!(rows.is_empty(), "{rows:?}");
        }
    }
}

#[test]
fn a_kobo_highlight_in_a_book_with_soft_hyphens_gets_its_place() {
    const TEXT: &str = "It was a won\u{ad}der\u{ad}ful\u{200b} day.";
    let env = Env::new();
    let lib = env.core.create_library("Library").unwrap().id;
    let mut spec = ryn_fixtures::books::BookSpec::new("Soft Days", "Ann Author");
    spec.chapters = vec![vec!["Before it.".into(), TEXT.into(), "After it.".into()]];
    let book = env.add_new_book(&lib, "soft.epub", &spec);
    let mut on_kobo = KoboBook::new("Books/Soft Days.kepub.epub", "Soft Days", "Ann Author");
    on_kobo.read_status = 1;
    on_kobo.opf_folder = Some("OEBPS".into());
    on_kobo.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    on_kobo.chapters = vec![("text/chapter1.xhtml".into(), None)];
    let (span, sentence) = ryn_fixtures::books::kepub_spans(&spec.chapters[0])[1][0].clone();
    assert_eq!(sentence.trim_end(), TEXT);
    let mut highlight =
        ryn_fixtures::kobo::KoboHighlight::new("soft", "text/chapter1.xhtml", TEXT, None);
    highlight.start = Some((span.clone(), 0));
    highlight.end = Some((span, TEXT.chars().count() as u32));
    on_kobo.highlights = vec![highlight];
    write_device(&env.kobo(), &[on_kobo]);

    env.sync(&lib, SyncDirection::FromDevice);
    let found = env.core.book(&lib, book).unwrap().annotations;
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].context.is_some(), "{found:?}");
    let anchor = found[0].anchor.clone().expect("an anchor");
    let epub = ryn_formats::BookText::open(&env.core.book_file(&lib, book).unwrap()).unwrap();
    let chapter = epub.chapter(&anchor.chapter).unwrap();
    let at = anchor.start as usize..anchor.end as usize;
    assert_eq!(chapter.slice(at.clone()), TEXT);
    for hash in [anchor.book_hash.as_str(), "another file"] {
        let placed = ryn_formats::place(chapter, hash, &anchor, &found[0].text);
        assert_eq!(placed.range(), Some(at.clone()), "{hash}");
    }
}
