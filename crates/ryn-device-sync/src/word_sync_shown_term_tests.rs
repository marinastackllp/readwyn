use std::sync::Arc;

use ryn_store::{Event, Store, SystemClock};

use super::*;

const BOOK_PATH: &str = "Books/A Book.kepub.epub";
const NOW: Timestamp = Timestamp(9_000_000);

fn device_word(text: &str) -> DeviceWord {
    DeviceWord {
        text: text.to_owned(),
        volume_id: format!("file:///mnt/onboard/{BOOK_PATH}"),
        book_title: None,
        dict_suffix: Some("-en".to_owned()),
        created: Some(Timestamp(1_000_000)),
    }
}

fn plan(direction: SyncDirection, app: &[StoredWord], device: &[DeviceWord]) -> WordPlan {
    let library = LibraryId("main".to_owned());
    let scope = WordScope {
        library: &library,
        synced: vec![SyncedBook {
            key: BOOK_PATH.to_owned(),
            book: BookId(1),
            title: "A Book".to_owned(),
            content_id: format!("file:///mnt/onboard/{BOOK_PATH}"),
            language: None,
        }],
        titles: HashMap::from([(BookId(1), "A Book".to_owned())]),
        device_titles: HashMap::from([(BOOK_PATH.to_owned(), "A Book".to_owned())]),
        dict_languages: Vec::new(),
        now: NOW,
    };
    plan_words(direction, &scope, app, device)
}

fn items(plan: &WordPlan) -> Vec<&SyncItem> {
    plan.rows.iter().map(|row| &row.item).collect()
}

fn saved(plan: &WordPlan) -> Vec<StoredWord> {
    let folder = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &folder.path().join("words"),
        &folder.path().join("words.sqlite"),
        Arc::new(SystemClock),
        "test",
    )
    .unwrap();
    let events = plan.rows.iter().map(|row| match &row.action {
        WordAction::Save {
            term,
            book,
            saved_at,
        } => Event::WordSaved {
            term: term.clone(),
            library: LibraryId("main".to_owned()),
            book: *book,
            saved_at: *saved_at,
        },
        other => panic!("no save: {other:?}"),
    });
    store.append(events.collect()).unwrap();
    store.cache().words().unwrap()
}

#[test]
fn a_device_word_with_removed_characters_matches_itself_after_a_sync() {
    let long = "a phrase ".repeat(460);
    let texts = [
        "שלום\u{200F}",
        "per\u{200B}functory",
        "\u{200D}word",
        long.as_str(),
    ];
    let device = texts.map(device_word);
    let first = plan(SyncDirection::FromDevice, &[], &device);
    assert_eq!(first.rows.len(), texts.len());
    let app = saved(&first);
    assert_eq!(app.len(), texts.len());
    for direction in [SyncDirection::FromDevice, SyncDirection::ToDevice] {
        let again = plan(direction, &app, &device);
        assert!(again.rows.is_empty(), "{direction:?}: {:?}", items(&again));
    }
    let shown: HashSet<&str> = app.iter().map(|word| word.term.as_str()).collect();
    for item in items(&first) {
        assert!(
            matches!(item, SyncItem::AddWord { word } if shown.contains(word.as_str())),
            "{item:?}"
        );
    }
}
