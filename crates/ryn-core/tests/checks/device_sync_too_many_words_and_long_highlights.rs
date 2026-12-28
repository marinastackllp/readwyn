use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{
    BookId, HighlightColor, NewHighlight, SyncDirection, SyncItem, SyncPreview, Timestamp,
};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight};
use ryn_store::Event;

const DUNE: BookId = BookId(1);
const DUNE_KEPUB: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";

const WORDS_LEFT_OUT: &str = "The words of My Words on the device cannot be read, so this sync \
                              leaves them out. The rest of the sync goes on.";
const TOO_LONG: &str = "A highlight or a note on the device is too long to sync, so this sync \
                        leaves it out. The rest of the sync goes on.";

fn kobo_with(env: &Env, highlights: Vec<KoboHighlight>) {
    let mut spec = ryn_fixtures::books::BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec![
        "A beginning is the time. It is delicate.".into(),
        "I must not fear. Fear is the mind-killer.".into(),
    ]];
    kobo_with_text(env, &spec, highlights);
}

fn kobo_with_text(env: &Env, spec: &ryn_fixtures::books::BookSpec, highlights: Vec<KoboHighlight>) {
    let mut book = KoboBook::new(DUNE_KEPUB, "Dune", "Frank Herbert");
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(spec, "OEBPS"));
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("Book One".into()))];
    book.highlights = highlights;
    env.kobo_with_dune(DUNE_KEPUB, &[book]);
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
    let lib = env.imported_books(&[DUNE]);
    kobo_with(&env, vec![fear()]);
    let conn = env.kobo_db();
    conn.execute_batch(&format!(
        "INSERT INTO WordList (Text, VolumeId, DictSuffix, DateCreated)
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 100001)
         SELECT 'word' || i, 'file:///mnt/onboard/{DUNE_KEPUB}', '-en',
                '2026-01-09T20:47:22Z' FROM n;"
    ))
    .unwrap();
    drop(conn);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert!(
        preview
            .left_out_rows
            .iter()
            .any(|r| r.reason == WORDS_LEFT_OUT),
        "{:?}",
        preview.left_out_rows
    );
    assert_eq!(added(&preview), ["Fear is the mind-killer."]);
}

#[test]
fn fix_a_highlight_over_the_text_limit_stays_on_the_device() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let long = "w".repeat(ryn_device::MAX_ANNOTATION_TEXT + 1);
    let huge = KoboHighlight::new("huge", "text/chapter1.xhtml", &long, None);
    let mut noted = KoboHighlight::new("noted", "text/chapter1.xhtml", "It is delicate.", None);
    noted.note = Some(long.clone());
    noted.kind = Some("note".into());
    kobo_with(&env, vec![fear(), huge, noted]);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert!(
        preview.notes.iter().any(|n| n == TOO_LONG),
        "{:?}",
        preview.notes
    );
    assert_eq!(added(&preview), ["Fear is the mind-killer."]);
}

#[test]
fn a_highlight_over_a_limit_on_both_sides_is_not_missing_on_the_device() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let dune = ryn_fixtures::calibre::standard_books().remove(0);
    assert_eq!(dune.id, 1);
    kobo_with_text(&env, &dune.spec, Vec::new());
    // The database read of the Kobo leaves out a text of the second size.
    let sizes = [
        ryn_device::MAX_ANNOTATION_TEXT + 1,
        ryn_kobo::MAX_TEXT_BYTES as usize + 1,
    ];
    let mut own = [(0, 5), (6, 11)]
        .into_iter()
        .zip(sizes)
        .map(|((start, end), size)| {
            let new = NewHighlight {
                chapter: 0,
                start,
                end,
                color: HighlightColor::Yellow,
                note: Some("n".repeat(size)),
            };
            env.core.create_highlight(&lib, DUNE, &new).unwrap().id
        })
        .collect::<Vec<_>>();
    own.sort();
    let report = env.sync_with(&lib, &env.kobo(), SyncDirection::ToDevice, false);
    assert_eq!(report.highlights_added, 2);

    for direction in [SyncDirection::ToDevice, SyncDirection::FromDevice] {
        let preview = env.preview(&lib, direction);
        let highlights: Vec<&SyncItem> = preview
            .rows
            .iter()
            .map(|r| &r.item)
            .filter(|item| {
                matches!(
                    item,
                    SyncItem::AddHighlight { .. } | SyncItem::TargetOnlyHighlight { .. }
                )
            })
            .collect();
        assert!(
            highlights.is_empty(),
            "{direction:?}: {} rows",
            highlights.len()
        );
        assert!(
            preview.notes.iter().any(|n| n == TOO_LONG),
            "{direction:?}: {:?}",
            preview.notes
        );
        env.sync_with(&lib, &env.kobo(), direction, false);
        let book = env.core.book(&lib, DUNE).unwrap();
        let mut ids: Vec<String> = book.annotations.into_iter().map(|a| a.id).collect();
        ids.sort();
        assert_eq!(ids, own, "{direction:?}");
    }
}

#[test]
fn an_apply_of_many_shelves_is_one_append() {
    const SHELVES: usize = 300;
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let mut dune = KoboBook::new(DUNE_KEPUB, "Dune", "Frank Herbert");
    dune.collections = (0..SHELVES).map(|n| format!("Collection {n}")).collect();
    env.kobo_with_dune(DUNE_KEPUB, &[dune]);
    let report = env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(report.shelves_added as usize, SHELVES);
    let shelves = env.core.book(&lib, DUNE).unwrap().row.shelves;
    let from_kobo = shelves.iter().filter(|s| s.starts_with("Collection "));
    assert_eq!(from_kobo.count(), SHELVES);

    let library = env.core.libraries().unwrap().remove(0);
    let segments = ryn_store::log::read_all(&library.data_folder.join("log")).unwrap();
    // The clock of the tests moves on at each reading, so each append has its own time.
    let times: Vec<Timestamp> = segments
        .iter()
        .flat_map(|segment| &segment.records)
        .filter(|record| {
            matches!(&record.event, Event::ShelfAdded { shelf, .. } if shelf.starts_with("Collection "))
        })
        .map(|record| record.ts)
        .collect();
    assert_eq!(times.len(), SHELVES);
    assert!(times.iter().all(|time| *time == times[0]), "{times:?}");
}
