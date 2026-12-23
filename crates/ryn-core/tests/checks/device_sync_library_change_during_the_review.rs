//! The library changes while the review of Device → Readwyn is open (another window, or a
//! paired computer). The user approved the replacement of the value that the row showed: an
//! apply never replaces or deletes a later value. It changes nothing, and says that the
//! preview is out of date.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    ApiResult, BookId, BookRow, HighlightChange, LibraryId, ReadingStatus, SyncAction, SyncChoices,
    SyncDirection, SyncField, SyncItem, SyncPreview, SyncReport, SyncRow,
};
use ryn_fixtures::kobo::{
    CalibreDeviceEntry, KoboBook, KoboHighlight, write_calibre_device_files, write_device,
};
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";
const FEAR: &str = "fear";
const MINE: &str = "My own note, written after the review opened";

fn dune() -> KoboBook {
    let mut book = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("Book One".into()))];
    book
}

fn dune_with_highlight() -> KoboBook {
    let mut book = dune();
    book.highlights = vec![KoboHighlight::new(
        FEAR,
        "text/chapter1.xhtml",
        "Fear is the mind-killer.",
        None,
    )];
    book
}

/// A library, and a Kobo with `book`, which is Dune of the library.
fn library_and_kobo(book: KoboBook) -> (Env, LibraryId) {
    let env = Env::new();
    let lib = env.imported();
    write_device(&env.kobo(), &[book]);
    let entry = CalibreDeviceEntry {
        lpath: DUNE_PATH.into(),
        uuid: Some("00000000-0000-4000-8000-000000000001".into()),
        application_id: Some(1),
        title: "Dune".into(),
        authors: vec![],
    };
    write_calibre_device_files(&env.kobo(), "main", &[entry]);
    (env, lib)
}

fn on_kobo(env: &Env, sql: &str) {
    let db = rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
    assert_eq!(db.execute(sql, []).unwrap(), 1, "{sql}");
}

fn note_on_kobo(env: &Env) {
    on_kobo(
        env,
        "UPDATE Bookmark SET Type = 'note', Annotation = 'abc', \
         DateModified = '2025-06-01T09:00:00Z' WHERE BookmarkID = 'fear'",
    );
}

fn write_mine(env: &Env, lib: &LibraryId) {
    let change = HighlightChange::note(Some(MINE.into()));
    env.core.update_highlight(lib, DUNE, FEAR, &change).unwrap();
}

/// Applies the rows of `preview` that `wanted` picks.
fn apply(
    env: &Env,
    lib: &LibraryId,
    preview: &SyncPreview,
    merge: bool,
    wanted: impl Fn(&SyncRow) -> bool,
) -> ApiResult<SyncReport> {
    let picked = |row: &&SyncRow| wanted(row) && row.action(merge) != SyncAction::Keep;
    assert_eq!(
        preview.rows.iter().filter(picked).count(),
        1,
        "{:?}",
        preview.rows
    );
    let unchecked = preview.rows.iter().filter(|r| !wanted(r)).map(|r| r.id);
    let choices = SyncChoices {
        merge,
        unchecked: unchecked.collect(),
    };
    env.core.apply_device_sync(lib, preview.id, &choices)
}

#[track_caller]
fn out_of_date(applied: ApiResult<SyncReport>) {
    let message = applied.map_err(|error| error.message);
    assert_eq!(
        message,
        Err(ryn_text::text!("core-sync-out-of-date").to_owned())
    );
}

/// The highlights of Dune in the library, each with its note.
fn notes(env: &Env, lib: &LibraryId) -> Vec<(String, Option<String>)> {
    let book = env.core.book(lib, DUNE).unwrap();
    book.annotations
        .into_iter()
        .map(|a| (a.id, a.note))
        .collect()
}

fn mine() -> Vec<(String, Option<String>)> {
    vec![(FEAR.into(), Some(MINE.into()))]
}

#[test]
fn a_note_written_after_the_review_stays_when_the_kobo_has_another_note() {
    let (env, lib) = library_and_kobo(dune_with_highlight());
    env.sync(&lib, SyncDirection::FromDevice);
    note_on_kobo(&env);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    write_mine(&env, &lib);

    let applied = apply(&env, &lib, &preview, true, |r| {
        matches!(r.item, SyncItem::UpdateHighlight { .. })
    });

    assert_eq!(notes(&env, &lib), mine());
    out_of_date(applied);
}

#[test]
fn a_highlight_with_a_note_written_after_the_review_stays_in_a_sync_that_replaces() {
    let (env, lib) = library_and_kobo(dune_with_highlight());
    env.sync(&lib, SyncDirection::FromDevice);
    on_kobo(&env, "DELETE FROM Bookmark WHERE BookmarkID = 'fear'");
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    write_mine(&env, &lib);

    let applied = apply(&env, &lib, &preview, false, |r| {
        matches!(r.item, SyncItem::TargetOnlyHighlight { .. })
    });

    assert_eq!(notes(&env, &lib), mine());
    out_of_date(applied);
}

/// The preview adds a highlight that the user had deleted. "Undo" brings it back with its
/// note while the review is open.
#[test]
fn a_highlight_that_undo_brings_back_after_the_review_keeps_its_note() {
    let (env, lib) = library_and_kobo(dune_with_highlight());
    env.sync(&lib, SyncDirection::FromDevice);
    write_mine(&env, &lib);
    let deleted = env.core.book(&lib, DUNE).unwrap().annotations.remove(0);
    env.core.delete_highlight(&lib, DUNE, FEAR).unwrap();
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    env.core.restore_highlight(&lib, DUNE, &deleted).unwrap();

    let applied = apply(&env, &lib, &preview, true, |r| {
        matches!(r.item, SyncItem::AddHighlight { .. })
    });

    assert_eq!(notes(&env, &lib), mine());
    out_of_date(applied);
}

/// A row that the user unticked replaces nothing: a later value there stops no sync.
#[test]
fn a_change_of_an_unticked_highlight_does_not_stop_the_other_rows() {
    let mut book = dune_with_highlight();
    book.rating = Some((2, "2026-01-01T10:00:00Z".into()));
    let (env, lib) = library_and_kobo(book);
    env.sync(&lib, SyncDirection::FromDevice);
    env.core.set_rating(&lib, DUNE, Some(16)).unwrap();
    note_on_kobo(&env);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    write_mine(&env, &lib);

    apply(&env, &lib, &preview, true, |r| {
        is_field(r, SyncField::Rating)
    })
    .unwrap();

    assert_eq!(notes(&env, &lib), mine());
    assert_eq!(env.core.book(&lib, DUNE).unwrap().row.rating, Some(8));
}

fn is_field(row: &SyncRow, wanted: SyncField) -> bool {
    matches!(&row.item, SyncItem::Field { field, .. } if *field == wanted)
}

/// Checks that a reading value that `change` writes after the review stays: `value` of the
/// book is the same after the apply of the row `field`.
#[track_caller]
fn value_stays<V: PartialEq + std::fmt::Debug>(
    field: SyncField,
    change: impl Fn(&Env, &LibraryId),
    value: impl Fn(BookRow) -> V,
) {
    let mut book = dune();
    book.read_status = 1;
    book.percent_read = 40;
    book.date_last_read = Some("2026-01-01T10:00:00Z".into());
    book.rating = Some((2, "2026-01-01T10:00:00Z".into()));
    let (env, lib) = library_and_kobo(book);
    env.core
        .set_status(&lib, DUNE, Some(ReadingStatus::ToRead))
        .unwrap();
    env.core.set_rating(&lib, DUNE, Some(12)).unwrap();
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let of_dune = || value(env.core.book(&lib, DUNE).unwrap().row);
    let shown = of_dune();
    change(&env, &lib);
    let changed = of_dune();
    assert_ne!(shown, changed);

    let applied = apply(&env, &lib, &preview, true, |r| is_field(r, field));

    assert_eq!(of_dune(), changed);
    out_of_date(applied);
}

#[test]
fn a_rating_set_after_the_review_stays() {
    value_stays(
        SyncField::Rating,
        // 3 stars become 3¼ stars: the review shows both as 3 stars.
        |env, lib| env.core.set_rating(lib, DUNE, Some(13)).unwrap(),
        |row| row.rating,
    );
}

#[test]
fn progress_made_after_the_review_stays() {
    value_stays(
        SyncField::Progress,
        |env, lib| env.core.record_progress(lib, DUNE, 70.0).unwrap(),
        |row| row.percent_read,
    );
}

#[test]
fn a_status_set_after_the_review_stays() {
    value_stays(
        SyncField::Status,
        |env, lib| {
            let read = Some(ReadingStatus::Read);
            env.core.set_status(lib, DUNE, read).unwrap()
        },
        |row| row.status,
    );
}
