#[path = "../support/mod.rs"]
mod support;

use std::path::Path;

use rusqlite::Connection;
use ryn_api::calls::*;
use ryn_api::{
    BookId, HighlightChange, HighlightColor, LibraryId, NewHighlight, SyncAction, SyncChoices,
    SyncDirection, SyncItem,
};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use support::Env;

const PIRANESI: BookId = BookId(7);

fn spec() -> ryn_fixtures::books::BookSpec {
    ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 7)
        .unwrap()
        .spec
}

fn piranesi_on_kobo(env: &Env, kepub: bool) -> KoboBook {
    let spec = spec();
    let path = if kepub {
        "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub"
    } else {
        "Susanna Clarke/Piranesi - Susanna Clarke.epub"
    };
    let mut book = KoboBook::new(path, "Piranesi", "Susanna Clarke");
    book.read_status = 1;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(if kepub {
        ryn_fixtures::books::kepub(&spec, "OEBPS")
    } else {
        ryn_fixtures::books::epub(&spec)
    });
    book.chapters = vec![
        ("text/chapter1.xhtml".into(), Some("The First Hall".into())),
        (
            "text/chapter2.xhtml".into(),
            Some("The Drowned Halls".into()),
        ),
    ];
    if kepub {
        let spans = ryn_fixtures::books::kepub_spans(&spec.chapters[0]);
        let (span, sentence) = spans[0][1].clone();
        let text = sentence.trim_end().to_owned();
        let mut highlight = KoboHighlight::new("kobo-1", "text/chapter1.xhtml", &text, None);
        highlight.start = Some((span.clone(), 0));
        highlight.end = Some((span, text.chars().count() as u32));
        highlight.color = 1;
        book.highlights = vec![highlight];
    }
    write_device(&env.kobo(), std::slice::from_ref(&book));
    book
}

fn kobo_db(env: &Env) -> Connection {
    Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap()
}

fn range_of(env: &Env, lib: &LibraryId, quote: &str) -> (u32, u32) {
    let path = env.core.book_file(lib, PIRANESI).unwrap();
    let book = ryn_formats::BookText::open(&path).unwrap();
    let text = book.chapter("OEBPS/text/chapter1.xhtml").unwrap().text();
    let at = text.find(quote).unwrap();
    let start = text[..at].chars().count() as u32;
    (start, start + quote.chars().count() as u32)
}

fn mac_highlight(
    env: &Env,
    lib: &LibraryId,
    quote: &str,
    color: HighlightColor,
    note: Option<&str>,
) -> String {
    let (start, end) = range_of(env, lib, quote);
    env.core
        .create_highlight(
            lib,
            PIRANESI,
            &NewHighlight {
                chapter: 0,
                start,
                end,
                color,
                note: note.map(str::to_owned),
            },
        )
        .unwrap()
        .id
}

fn row(env: &Env, id: &str) -> Option<(String, Option<String>, i64, String, i64)> {
    kobo_db(env)
        .query_row(
            "SELECT Text, Annotation, Color, StartContainerPath, StartOffset FROM Bookmark WHERE BookmarkID = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .ok()
}

fn library_note(env: &Env, lib: &LibraryId, id: &str) -> Option<ryn_api::Annotation> {
    env.core
        .book(lib, PIRANESI)
        .unwrap()
        .annotations
        .into_iter()
        .find(|a| a.id == id)
}

#[test]
fn a_mac_highlight_on_a_kepub_shows_on_the_kobo_at_the_same_text() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_on_kobo(&env, true);
    env.sync(&lib, SyncDirection::FromDevice);
    let quote = "I keep a list of the statues that I like best, and why.";
    let id = mac_highlight(
        &env,
        &lib,
        quote,
        HighlightColor::Green,
        Some("From the Mac."),
    );
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    assert!(preview.notes.is_empty(), "{:?}", preview.notes);
    let report = apply(&env, &lib, preview.id, true, vec![]);
    assert_eq!(report.highlights_added, 1);
    let (text, note, color, start, _) = row(&env, &id).unwrap();
    assert_eq!(text, quote);
    assert_eq!(note.as_deref(), Some("From the Mac."));
    assert_eq!(color, 3, "green");
    assert!(start.starts_with("span#kobo\\."));
    let device = ryn_kobo::detect(&env.paths.mount_roots[0]).remove(0);
    let found = device.read_annotations().unwrap();
    let written = found.iter().find(|a| a.id == id).unwrap();
    let epub = env.core.book_file(&lib, PIRANESI).unwrap();
    let captures = device.capture(&[written], Some((&epub, "any")));
    let anchor = captures[&id].anchor.clone().unwrap();
    let made = library_note(&env, &lib, &id).unwrap().anchor.unwrap();
    assert_eq!((anchor.start, anchor.end), (made.start, made.end));
    let backup = report.backup.unwrap();
    assert!(backup.starts_with(env.paths.app_support.join("kobo-backups")));
    let before = Connection::open(&backup).unwrap();
    let rows: i64 = before
        .query_row(
            "SELECT COUNT(*) FROM Bookmark WHERE BookmarkID = ?1",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rows, 0);
    let again = env.sync(&lib, SyncDirection::ToDevice);
    assert_eq!((again.highlights_added, again.backup), (0, None));
}

#[test]
fn a_mac_highlight_on_an_epub_shows_on_the_kobo_at_the_same_text() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_on_kobo(&env, false);
    env.sync(&lib, SyncDirection::FromDevice);
    let quote = "Water moved in the lower halls with a sound like slow breathing.";
    let id = mac_highlight(&env, &lib, quote, HighlightColor::Blue, None);
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    assert!(preview.notes.is_empty(), "{:?}", preview.notes);
    let report = apply(&env, &lib, preview.id, true, vec![]);
    assert_eq!(report.highlights_added, 1);
    let (text, note, color, start, offset) = row(&env, &id).unwrap();
    assert_eq!((text.as_str(), note, color), (quote, None, 2));
    let (file, point) = ryn_formats::split_container_path(&start).unwrap();
    assert_eq!(file, "OEBPS/text/chapter1.xhtml");
    let mut epub = ryn_formats::Epub::open(
        &env.kobo()
            .join("Susanna Clarke/Piranesi - Susanna Clarke.epub"),
    )
    .unwrap();
    let html = ryn_formats::decode_text_file(&epub.read_entry(file).unwrap().unwrap());
    let position = ryn_formats::position_for_point(&html, point).unwrap();
    let chapter = ryn_formats::ChapterText::parse(&html);
    assert_eq!(
        chapter.slice(position..position + quote.chars().count()),
        quote
    );
    assert_eq!(
        offset,
        point.rsplit_once(':').unwrap().1.parse::<i64>().unwrap()
    );
}

#[test]
fn a_kobo_highlight_on_an_epub_comes_with_its_anchor_and_context() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_on_kobo(&env, false);
    env.sync(&lib, SyncDirection::FromDevice);
    let quote = "Water moved in the lower halls with a sound like slow breathing.";
    let mut epub = ryn_formats::Epub::open(
        &env.kobo()
            .join("Susanna Clarke/Piranesi - Susanna Clarke.epub"),
    )
    .unwrap();
    let file = "OEBPS/text/chapter1.xhtml";
    let html = ryn_formats::decode_text_file(&epub.read_entry(file).unwrap().unwrap());
    let chapter = ryn_formats::ChapterText::parse(&html);
    let at = chapter.text().find(quote).unwrap();
    let start = chapter.text()[..at].chars().count();
    let end = start + quote.chars().count();
    let start_point = ryn_formats::point_for(&html, start, false).unwrap();
    let end_point = ryn_formats::point_for(&html, end, true).unwrap();
    kobo_db(&env)
        .execute(
            "INSERT INTO Bookmark (BookmarkID, VolumeID, ContentID, StartContainerPath, StartContainerChildIndex,
                StartOffset, EndContainerPath, EndContainerChildIndex, EndOffset, Text, DateCreated,
                ChapterProgress, Hidden, DateModified, Type, Color)
             VALUES ('kobo-epub', 'file:///mnt/onboard/Susanna Clarke/Piranesi - Susanna Clarke.epub',
                '/mnt/onboard/Susanna Clarke/Piranesi - Susanna Clarke.epub!OEBPS!text/chapter1.xhtml',
                ?1, -99, 0, ?2, -99, 0, ?3, '2030-01-01T00:00:00.000', 0.1, 'false',
                '2030-01-01T00:00:00Z', 'highlight', 2)",
            rusqlite::params![
                format!("{file}#point({start_point})"),
                format!("{file}#point({end_point})"),
                quote
            ],
        )
        .unwrap();
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.highlights_added, 1);
    let added = library_note(&env, &lib, "kobo-epub").unwrap();
    assert_eq!(added.color, HighlightColor::Blue);
    let anchor = added.anchor.expect("an anchor in the library EPUB");
    let library =
        ryn_formats::BookText::open(&env.core.book_file(&lib, PIRANESI).unwrap()).unwrap();
    let text = library.chapter(&anchor.chapter).unwrap();
    assert_eq!(
        text.slice(anchor.start as usize..anchor.end as usize),
        quote
    );
    assert!(added.context.is_some());
    let placed = env
        .core
        .reader_chapter(&lib, PIRANESI, 0)
        .unwrap()
        .highlights;
    assert!(placed.iter().any(|h| h.id == "kobo-epub"));
}

fn piranesi_at(mount: &Path, id: &str, sentence: (usize, usize), color: i64) -> String {
    let spec = spec();
    let mut book = KoboBook::new(
        "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub",
        "Piranesi",
        "Susanna Clarke",
    );
    book.read_status = 1;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    book.chapters = vec![
        ("text/chapter1.xhtml".into(), Some("The First Hall".into())),
        (
            "text/chapter2.xhtml".into(),
            Some("The Drowned Halls".into()),
        ),
    ];
    let spans = ryn_fixtures::books::kepub_spans(&spec.chapters[0]);
    let (span, text) = spans[sentence.0][sentence.1].clone();
    let text = text.trim_end().to_owned();
    let mut highlight = KoboHighlight::new(id, "text/chapter1.xhtml", &text, None);
    highlight.start = Some((span.clone(), 0));
    highlight.end = Some((span, text.chars().count() as u32));
    highlight.color = color;
    book.highlights = vec![highlight];
    write_device(mount, &[book]);
    text
}

fn db_at(mount: &Path) -> Connection {
    Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap()
}

fn bookmark_ids(mount: &Path) -> Vec<String> {
    let conn = db_at(mount);
    let mut stmt = conn
        .prepare("SELECT BookmarkID FROM Bookmark ORDER BY BookmarkID")
        .unwrap();
    stmt.query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn library_ids(env: &Env, lib: &LibraryId) -> Vec<String> {
    let mut ids: Vec<String> = env
        .core
        .book(lib, PIRANESI)
        .unwrap()
        .annotations
        .into_iter()
        .map(|a| a.id)
        .collect();
    ids.sort();
    ids
}

fn apply(
    env: &Env,
    lib: &LibraryId,
    id: u64,
    merge: bool,
    unchecked: Vec<u32>,
) -> ryn_api::SyncReport {
    env.core
        .apply_device_sync(lib, id, &SyncChoices { merge, unchecked })
        .unwrap()
}

#[test]
fn highlights_of_one_device_survive_a_second_device_and_reach_it() {
    let env = Env::new();
    let lib = env.imported();
    let a = env.paths.mount_roots[0].join("KoboA");
    let b = env.paths.mount_roots[0].join("KoboB");
    let text_a = piranesi_at(&a, "from-a", (0, 1), 1);
    let text_b = piranesi_at(&b, "from-b", (1, 1), 2);

    env.sync_at(&lib, &a, SyncDirection::FromDevice);
    let preview = env
        .core
        .preview_device_sync(&lib, &b, SyncDirection::FromDevice)
        .unwrap();
    let kept: Vec<_> = preview
        .rows
        .iter()
        .filter(|r| r.action(true) == SyncAction::Keep)
        .filter(|r| !matches!(r.item, SyncItem::TargetOnlyShelf { .. }))
        .collect();
    assert_eq!(kept.len(), 1);
    assert!(matches!(&kept[0].item, SyncItem::TargetOnlyHighlight { text, .. } if *text == text_a));
    apply(&env, &lib, preview.id, true, vec![]);
    assert_eq!(library_ids(&env, &lib), ["from-a", "from-b"]);

    let report = env.sync_at(&lib, &b, SyncDirection::ToDevice);
    assert_eq!(report.highlights_added, 1);
    env.sync_at(&lib, &a, SyncDirection::ToDevice);
    assert_eq!(bookmark_ids(&a), ["from-a", "from-b"]);
    assert_eq!(bookmark_ids(&b), ["from-a", "from-b"]);
    let text_on = |mount: &Path, id: &str| -> String {
        db_at(mount)
            .query_row(
                "SELECT Text FROM Bookmark WHERE BookmarkID = ?1",
                [id],
                |r| r.get(0),
            )
            .unwrap()
    };
    assert_eq!(text_on(&b, "from-a"), text_a);
    assert_eq!(text_on(&a, "from-b"), text_b);
    let ids: Vec<Option<String>> = env
        .core
        .detect_devices()
        .unwrap()
        .into_iter()
        .map(|d| d.id)
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(ids[0].is_some() && ids[1].is_some() && ids[0] != ids[1]);
    for mount in [&a, &b] {
        for direction in [SyncDirection::FromDevice, SyncDirection::ToDevice] {
            let preview = env
                .core
                .preview_device_sync(&lib, mount, direction)
                .unwrap();
            assert!(
                preview
                    .rows
                    .iter()
                    .all(|r| r.action(true) == SyncAction::Keep),
                "{direction:?} {mount:?}: {:?}",
                preview.rows
            );
        }
    }
}

#[test]
fn each_sync_shows_a_preview_first_and_changes_nothing_before_it_applies() {
    let env = Env::new();
    let lib = env.imported();
    let kobo_text = piranesi_at(&env.kobo(), "kobo-1", (0, 1), 1);
    let quote = "I keep a list of the statues that I like best, and why.";
    let mac = mac_highlight(
        &env,
        &lib,
        quote,
        HighlightColor::Green,
        Some("From the Mac."),
    );
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let records = support::record_count(&data);
    let database = std::fs::read(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();

    let to_device = env.preview(&lib, SyncDirection::ToDevice);
    let from_device = env.preview(&lib, SyncDirection::FromDevice);
    assert_eq!(support::record_count(&data), records);
    assert_eq!(
        std::fs::read(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap(),
        database
    );
    assert!(!env.kobo().join(".readwyn").exists());
    let add = |preview: &ryn_api::SyncPreview, text: &str| {
        preview.rows.iter().any(|r| {
            r.book_title == "Piranesi"
                && matches!(&r.item, SyncItem::AddHighlight { text: t, .. } if t == text)
        })
    };
    assert!(add(&to_device, quote));
    assert!(add(&from_device, &kobo_text));
    let report = apply(&env, &lib, from_device.id, true, vec![]);
    assert_eq!(report.highlights_added, 1);
    assert!(library_ids(&env, &lib).contains(&"kobo-1".to_owned()));
    assert!(row(&env, &mac).is_none());
    assert!(
        env.core
            .apply_device_sync(&lib, to_device.id, &SyncChoices::default())
            .is_err()
    );
    assert!(
        env.core
            .apply_device_sync(&lib, from_device.id, &SyncChoices::default())
            .is_err()
    );
}

#[test]
fn the_preview_of_the_other_direction_stays_until_an_apply() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_at(&env.kobo(), "kobo-1", (0, 1), 1);
    let quote = "I keep a list of the statues that I like best, and why.";
    let mac = mac_highlight(&env, &lib, quote, HighlightColor::Green, None);

    let from_device = env.preview(&lib, SyncDirection::FromDevice);
    let to_device = env.preview(&lib, SyncDirection::ToDevice);
    let report = apply(&env, &lib, from_device.id, true, vec![]);
    assert_eq!(report.highlights_added, 1);
    assert!(library_ids(&env, &lib).contains(&"kobo-1".to_owned()));
    assert!(row(&env, &mac).is_none());

    let error = env
        .core
        .apply_device_sync(&lib, to_device.id, &SyncChoices::default())
        .unwrap_err();
    assert!(error.message.contains("out of date"), "{error}");
    assert!(row(&env, &mac).is_none());
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

#[test]
fn the_preview_of_the_other_direction_stays_for_a_copy_of_the_same_device() {
    let env = Env::new();
    let lib = env.imported();
    let first = env.paths.mount_roots[0].join("CopyA");
    piranesi_at(&first, "kobo-1", (0, 1), 1);
    env.sync_at(&lib, &first, SyncDirection::FromDevice);
    assert!(first.join(".readwyn/device-id").exists());
    let second = env.paths.mount_roots[0].join("CopyB");
    copy_tree(&first, &second);
    let other = env.paths.mount_roots[0].join("OtherKobo");
    piranesi_at(&other, "kobo-2", (0, 1), 1);

    let from_device = env
        .core
        .preview_device_sync(&lib, &first, SyncDirection::FromDevice)
        .unwrap();
    env.core
        .preview_device_sync(&lib, &second, SyncDirection::ToDevice)
        .unwrap();
    apply(&env, &lib, from_device.id, true, vec![]);

    let from_device = env
        .core
        .preview_device_sync(&lib, &first, SyncDirection::FromDevice)
        .unwrap();
    env.core
        .preview_device_sync(&lib, &other, SyncDirection::ToDevice)
        .unwrap();
    let error = env
        .core
        .apply_device_sync(&lib, from_device.id, &SyncChoices::default())
        .unwrap_err();
    assert!(error.message.contains("out of date"), "{error}");
}

#[test]
fn a_new_preview_of_one_direction_puts_the_earlier_one_out_of_date() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_at(&env.kobo(), "kobo-1", (0, 1), 1);
    let first = env.preview(&lib, SyncDirection::FromDevice);
    let second = env.preview(&lib, SyncDirection::FromDevice);
    let error = env
        .core
        .apply_device_sync(&lib, first.id, &SyncChoices::default())
        .unwrap_err();
    assert!(error.message.contains("out of date"), "{error}");
    let report = apply(&env, &lib, second.id, true, vec![]);
    assert_eq!(report.highlights_added, 1);
}

#[test]
fn an_unchecked_row_is_left_out() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_at(&env.kobo(), "kobo-1", (0, 1), 1);
    let first = "I keep a list of the statues that I like best, and why.";
    let second = "Water moved in the lower halls with a sound like slow breathing.";
    let one = mac_highlight(&env, &lib, first, HighlightColor::Yellow, None);
    let two = mac_highlight(&env, &lib, second, HighlightColor::Blue, None);
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let row_of = |text: &str| {
        preview
            .rows
            .iter()
            .find(|r| matches!(&r.item, SyncItem::AddHighlight { text: t, .. } if t == text))
            .unwrap()
            .id
    };
    let report = apply(&env, &lib, preview.id, true, vec![row_of(second)]);
    assert_eq!(report.highlights_added, 1);
    assert!(row(&env, &one).is_some());
    assert!(row(&env, &two).is_none());
    let again = env.preview(&lib, SyncDirection::ToDevice);
    assert!(
        again
            .rows
            .iter()
            .any(|r| matches!(&r.item, SyncItem::AddHighlight { text, .. } if text == second))
    );
}

#[test]
fn replacing_lists_and_applies_the_deletions() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_at(&env.kobo(), "kobo-1", (0, 1), 1);
    let quote = "I keep a list of the statues that I like best, and why.";
    let mac = mac_highlight(&env, &lib, quote, HighlightColor::Yellow, None);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let only_mac: Vec<_> = preview
        .rows
        .iter()
        .filter(|r| matches!(&r.item, SyncItem::TargetOnlyHighlight { text, .. } if text == quote))
        .collect();
    assert_eq!(only_mac.len(), 1);
    assert_eq!(only_mac[0].action(true), SyncAction::Keep);
    assert_eq!(only_mac[0].action(false), SyncAction::Delete);
    apply(&env, &lib, preview.id, true, vec![]);
    assert!(library_ids(&env, &lib).contains(&mac));
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let report = apply(&env, &lib, preview.id, false, vec![]);
    assert_eq!(report.highlights_deleted, 1);
    assert_eq!(library_ids(&env, &lib), ["kobo-1"]);
    db_at(&env.kobo())
        .execute(
            "UPDATE Bookmark SET BookmarkID = 'kobo-only' WHERE BookmarkID = 'kobo-1'",
            [],
        )
        .unwrap();
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    assert!(
        preview
            .rows
            .iter()
            .any(|r| r.action(false) == SyncAction::Delete)
    );
    let report = apply(&env, &lib, preview.id, false, vec![]);
    assert_eq!(report.highlights_deleted, 1);
    assert_eq!(bookmark_ids(&env.kobo()), ["kobo-1"]);
}

#[test]
fn the_target_takes_the_source_version_and_a_newer_target_is_a_hint() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_at(&env.kobo(), "kobo-1", (0, 1), 1);
    env.sync(&lib, SyncDirection::FromDevice);
    env.core
        .update_highlight(
            &lib,
            PIRANESI,
            "kobo-1",
            &ryn_api::HighlightChange::both(Some("Mac note.".into()), HighlightColor::Blue),
        )
        .unwrap();
    db_at(&env.kobo())
        .execute(
            "UPDATE Bookmark SET Annotation = 'Kobo note.', DateModified = '2020-01-01T00:00:00Z' WHERE BookmarkID = 'kobo-1'",
            [],
        )
        .unwrap();
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let update = preview
        .rows
        .iter()
        .find(|r| matches!(r.item, SyncItem::UpdateHighlight { .. }))
        .unwrap();
    assert!(update.target_newer);
    let changed_here = library_note(&env, &lib, "kobo-1").unwrap().modified;
    assert!(changed_here.is_some());
    assert_eq!(update.target_modified, changed_here);
    apply(&env, &lib, preview.id, true, vec![]);
    let note = library_note(&env, &lib, "kobo-1").unwrap();
    assert_eq!(note.note.as_deref(), Some("Kobo note."));
    assert_eq!(note.color, HighlightColor::Pink);
    env.core
        .update_highlight(
            &lib,
            PIRANESI,
            "kobo-1",
            &ryn_api::HighlightChange::both(Some("Mac again.".into()), HighlightColor::Green)
                .over(note.note.as_deref()),
        )
        .unwrap();
    env.sync(&lib, SyncDirection::ToDevice);
    let (_, note, color, _, _) = row(&env, "kobo-1").unwrap();
    assert_eq!((note.as_deref(), color), (Some("Mac again."), 3));
}

#[test]
fn a_highlight_that_changed_later_on_the_kobo_shows_the_date_of_that_change() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_at(&env.kobo(), "kobo-1", (0, 1), 1);
    env.sync(&lib, SyncDirection::FromDevice);
    db_at(&env.kobo())
        .execute(
            "UPDATE Bookmark SET Annotation = 'Kobo note.', DateModified = '2099-01-01T00:00:00Z' WHERE BookmarkID = 'kobo-1'",
            [],
        )
        .unwrap();
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let update = preview
        .rows
        .iter()
        .find(|r| matches!(r.item, SyncItem::UpdateHighlight { .. }))
        .unwrap();
    assert!(update.target_newer);
    assert_eq!(
        update.target_modified,
        ryn_api::Timestamp::parse_rfc3339("2099-01-01T00:00:00Z")
    );
}

#[test]
fn reading_values_follow_the_direction_and_progress_can_move_back() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_at(&env.kobo(), "kobo-1", (0, 1), 1);
    db_at(&env.kobo())
        .execute(
            "UPDATE content SET ___PercentRead = 30, DateLastRead = '2026-01-01T10:00:00Z',
                TimeSpentReading = 1200 WHERE ContentType = 6",
            [],
        )
        .unwrap();
    env.core.record_progress(&lib, PIRANESI, 80.0).unwrap();
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    let progress = preview
        .rows
        .iter()
        .find(|r| {
            matches!(
                r.item,
                SyncItem::Field {
                    field: ryn_api::SyncField::Progress,
                    ..
                }
            )
        })
        .expect("a progress row");
    let SyncItem::Field { from, to, .. } = &progress.item else {
        unreachable!()
    };
    assert_eq!(from.as_deref(), Some("80%"));
    assert_eq!(to, "30%");
    apply(&env, &lib, preview.id, true, vec![]);
    let row = env.core.book(&lib, PIRANESI).unwrap().row;
    assert_eq!(row.percent_read, Some(30.0));
    assert_eq!(
        row.last_read,
        Some(ryn_api::Timestamp::parse_rfc3339("2026-01-01T10:00:00Z").unwrap())
    );
    env.core
        .set_status(&lib, PIRANESI, Some(ryn_api::ReadingStatus::Read))
        .unwrap();
    env.core.set_rating(&lib, PIRANESI, Some(13)).unwrap();
    let report = env.sync(&lib, SyncDirection::ToDevice);
    assert!(report.values_set >= 3, "{report:?}");
    let (status, percent, rating): (i64, i64, i64) = db_at(&env.kobo())
        .query_row(
            "SELECT c.ReadStatus, c.___PercentRead, r.Rating FROM content c
             JOIN ratings r ON r.ContentID = c.ContentID WHERE c.ContentType = 6",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!((status, percent, rating), (2, 100, 4));
}

#[test]
fn nothing_goes_to_the_device_while_it_adds_books() {
    let env = Env::new();
    let lib = env.imported();
    piranesi_at(&env.kobo(), "kobo-1", (0, 1), 1);
    let quote = "I keep a list of the statues that I like best, and why.";
    let id = mac_highlight(&env, &lib, quote, HighlightColor::Yellow, None);
    std::fs::write(env.kobo().join("New Book.kepub.epub"), b"not added yet").unwrap();
    let preview = env.preview(&lib, SyncDirection::ToDevice);
    let error = env
        .core
        .apply_device_sync(
            &lib,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: vec![],
            },
        )
        .unwrap_err();
    assert!(error.message.contains("still adding"), "{error}");
    assert_eq!(row(&env, &id), None);
    std::fs::remove_file(env.kobo().join("New Book.kepub.epub")).unwrap();
    let report = env.sync(&lib, SyncDirection::ToDevice);
    assert_eq!(report.highlights_added, 1);
    assert!(Path::new(&report.backup.unwrap()).is_file());
}

fn kobo_1_on_both_sides(env: &Env) -> LibraryId {
    let lib = env.imported();
    piranesi_at(&env.kobo(), "kobo-1", (0, 1), 1);
    env.sync(&lib, SyncDirection::FromDevice);
    lib
}

fn change_in_library(env: &Env, lib: &LibraryId, change: &HighlightChange) {
    env.core
        .update_highlight(lib, PIRANESI, "kobo-1", change)
        .unwrap();
}

fn change_on_kobo(env: &Env, set: &str) {
    let sql = format!(
        "UPDATE Bookmark SET {set}, DateModified = '2031-01-01T00:00:00Z'
         WHERE BookmarkID = 'kobo-1'"
    );
    assert_eq!(kobo_db(env).execute(&sql, []).unwrap(), 1);
}

fn updates(env: &Env, lib: &LibraryId, direction: SyncDirection, merge: bool) -> Vec<SyncAction> {
    let preview = env.preview(lib, direction);
    let rows = preview.rows.iter();
    rows.filter(|r| matches!(r.item, SyncItem::UpdateHighlight { .. }))
        .map(|r| r.action(merge))
        .collect()
}

#[test]
fn a_note_that_only_the_library_has_stays_when_the_sync_merges() {
    let env = Env::new();
    let lib = kobo_1_on_both_sides(&env);
    change_in_library(&env, &lib, &HighlightChange::note(Some("Mine.".into())));
    change_on_kobo(&env, "Color = 2");

    env.sync(&lib, SyncDirection::FromDevice);

    let highlight = library_note(&env, &lib, "kobo-1").unwrap();
    assert_eq!(highlight.note.as_deref(), Some("Mine."));
    assert_eq!(highlight.kind, ryn_api::AnnotationKind::Note);
    assert_eq!(highlight.color, HighlightColor::Blue);
    let left = |merge| updates(&env, &lib, SyncDirection::FromDevice, merge);
    assert_eq!(left(true), [SyncAction::Keep]);
    assert_eq!(left(false), [SyncAction::Update]);
    env.sync_replacing(&lib);
    assert_eq!(library_note(&env, &lib, "kobo-1").unwrap().note, None);
}

#[test]
fn a_note_that_only_the_kobo_has_stays_when_the_sync_merges() {
    let env = Env::new();
    let lib = kobo_1_on_both_sides(&env);
    change_on_kobo(&env, "Annotation = 'On the Kobo.', Type = 'note'");
    change_in_library(&env, &lib, &HighlightChange::color(HighlightColor::Green));

    env.sync(&lib, SyncDirection::ToDevice);

    let (_, note, color, _, _) = row(&env, "kobo-1").unwrap();
    assert_eq!((note.as_deref(), color), (Some("On the Kobo."), 3));
    let left = |merge| updates(&env, &lib, SyncDirection::ToDevice, merge);
    assert_eq!(left(true), [SyncAction::Keep]);
    env.sync_with(&lib, &env.kobo(), SyncDirection::ToDevice, false);
    assert_eq!(row(&env, "kobo-1").unwrap().1, None);
}

#[test]
fn a_note_with_a_joined_emoji_is_the_same_on_both_sides_and_stays_whole() {
    const FAMILY: &str = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467} read with the kids";
    let env = Env::new();
    let lib = kobo_1_on_both_sides(&env);
    change_in_library(&env, &lib, &HighlightChange::note(Some(FAMILY.into())));
    env.sync(&lib, SyncDirection::ToDevice);
    let on_kobo = || row(&env, "kobo-1").unwrap().1;
    let in_library = || library_note(&env, &lib, "kobo-1").unwrap();
    assert_eq!(on_kobo().as_deref(), Some(FAMILY));

    for direction in [SyncDirection::FromDevice, SyncDirection::ToDevice] {
        assert_eq!(updates(&env, &lib, direction, true), [], "{direction:?}");
    }
    change_on_kobo(&env, "Color = 2");
    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(in_library().color, HighlightColor::Blue);
    assert_eq!(in_library().note.as_deref(), Some(FAMILY));
    kobo_db(&env)
        .execute(
            "UPDATE Bookmark SET DateModified = '2032-01-01T00:00:00Z'",
            [],
        )
        .unwrap();
    env.sync(&lib, SyncDirection::ToDevice);
    assert_eq!(on_kobo().as_deref(), Some(FAMILY));
}

fn highlight_in_the_older_copy_on_the_kobo(env: &Env) -> (LibraryId, String) {
    const EPUB: &str = "Books/Susanna Clarke - Piranesi.epub";
    const KEPUB: &str = "Books/Susanna Clarke - Piranesi.kepub.epub";
    let lib = env.imported();
    let copy = |path: &str| {
        let mut book = KoboBook::new(path, "Piranesi", "Susanna Clarke");
        book.read_status = 1;
        book.opf_folder = Some("OEBPS".into());
        book.chapters = vec![("text/chapter1.xhtml".into(), None)];
        book
    };
    let emma = KoboBook::new("Books/emma.epub", "Emma", "Jane Austen");
    write_device(&env.kobo(), &[copy(EPUB), copy(KEPUB), emma]);
    let send = |path: &str, convert_to_kepub: bool| {
        std::fs::remove_file(env.kobo().join(path)).unwrap();
        let options = ryn_api::DeviceOptions {
            convert_to_kepub,
            ..env.core.device_options().unwrap()
        };
        env.core.set_device_options(options).unwrap();
        let report = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
        assert_eq!(report.copied, [PIRANESI], "{report:?}");
        let paths = env.core.book_device_paths(&lib, PIRANESI).unwrap();
        assert_eq!(paths[0].1, path);
    };
    send(EPUB, false);
    let quote = "I keep a list of the statues that I like best, and why.";
    let id = mac_highlight(env, &lib, quote, HighlightColor::Yellow, None);
    env.sync(&lib, SyncDirection::ToDevice);
    assert!(row(env, &id).is_some());
    send(KEPUB, true);
    (lib, id)
}

#[test]
fn a_highlight_in_another_copy_on_the_kobo_is_left_out_and_the_rest_syncs() {
    const EMMA: BookId = BookId(3);
    let env = Env::new();
    let (lib, id) = highlight_in_the_older_copy_on_the_kobo(&env);
    env.core
        .set_status(&lib, EMMA, Some(ryn_api::ReadingStatus::CurrentlyReading))
        .unwrap();

    let preview = env.preview(&lib, SyncDirection::ToDevice);
    apply(&env, &lib, preview.id, true, vec![]);

    let left: Vec<_> = preview.left_out_rows.iter().map(|r| &r.reason).collect();
    assert_eq!(
        left,
        [
            "Has no place in the copy on the device (the highlight is in another copy on the device)."
        ]
    );
    assert!(row(&env, &id).is_some());
    let status: i64 = kobo_db(&env)
        .query_row(
            "SELECT ReadStatus FROM content WHERE ContentType = 6 AND Title = 'Emma'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, 1);
}

#[test]
fn a_replacing_sync_keeps_a_highlight_that_another_copy_on_the_kobo_has() {
    let env = Env::new();
    let (lib, id) = highlight_in_the_older_copy_on_the_kobo(&env);
    env.sync_replacing(&lib);
    assert!(library_note(&env, &lib, &id).is_some());
}
