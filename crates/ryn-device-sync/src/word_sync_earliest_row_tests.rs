use super::*;

const BOOK_PATH: &str = "Books/A Book.kepub.epub";

fn content_id() -> String {
    format!("file:///mnt/onboard/{BOOK_PATH}")
}

fn device_word(text: &str, created: Option<i64>) -> DeviceWord {
    DeviceWord {
        text: text.to_owned(),
        volume_id: content_id(),
        book_title: None,
        dict_suffix: Some("-en".to_owned()),
        created: created.map(Timestamp),
    }
}

fn kept(words: &[DeviceWord], term: &str) -> String {
    let map = earliest_by_key(words.iter());
    assert_eq!(map.len(), 1);
    map[&word_key(term)].text.clone()
}

#[test]
fn mut_earliest_by_key_keeps_the_row_with_the_earlier_date() {
    let words = [
        device_word("Perfunctory", Some(200_000)),
        device_word("perfunctory", Some(100_000)),
    ];
    assert_eq!(kept(&words, "perfunctory"), "perfunctory");
    let words = [
        device_word("perfunctory", Some(100_000)),
        device_word("Perfunctory", Some(200_000)),
    ];
    assert_eq!(kept(&words, "perfunctory"), "perfunctory");
}

#[test]
fn mut_earliest_by_key_keeps_the_first_row_of_equal_dates() {
    let words = [
        device_word("Perfunctory", Some(100_000)),
        device_word("perfunctory", Some(100_000)),
    ];
    assert_eq!(kept(&words, "perfunctory"), "Perfunctory");
}

#[test]
fn mut_earliest_by_key_prefers_a_dated_row_to_an_undated_row() {
    let words = [
        device_word("Perfunctory", None),
        device_word("perfunctory", Some(100_000)),
    ];
    assert_eq!(kept(&words, "perfunctory"), "perfunctory");
    let words = [
        device_word("perfunctory", Some(100_000)),
        device_word("Perfunctory", None),
    ];
    assert_eq!(kept(&words, "perfunctory"), "perfunctory");
}

fn scope(library: &LibraryId) -> WordScope<'_> {
    WordScope {
        library,
        synced: vec![SyncedBook {
            key: BOOK_PATH.to_owned(),
            book: BookId(1),
            title: "A Book".to_owned(),
            content_id: content_id(),
            language: None,
        }],
        titles: HashMap::from([(BookId(1), "A Book".to_owned())]),
        device_titles: HashMap::from([(BOOK_PATH.to_owned(), "A Book".to_owned())]),
        dict_languages: Vec::new(),
        now: Timestamp(9_000_000),
    }
}

#[test]
fn mut_to_device_an_app_word_saved_earlier_updates_the_device_word() {
    let library = LibraryId("main".to_owned());
    let scope = scope(&library);
    let app = [StoredWord {
        term: "Perfunctory".to_owned(),
        library: Some(library.clone()),
        book: Some(BookId(1)),
        saved_at: Timestamp(1_000_000),
    }];
    let device = [device_word("perfunctory", Some(2_000_000))];
    let plan = plan_words(SyncDirection::ToDevice, &scope, &app, &device);
    assert!(plan.left_out.is_empty());
    assert_eq!(plan.rows.len(), 1);
    let row = &plan.rows[0];
    assert_eq!(row.book, BookId(1));
    assert_eq!(
        row.item,
        SyncItem::UpdateWord {
            word: "perfunctory".to_owned(),
            from: Timestamp(2_000_000),
            to: Timestamp(1_000_000),
        }
    );
    assert_eq!(
        row.action,
        WordAction::Update(WordChange {
            text: "perfunctory".to_owned(),
            volume_id: content_id(),
            created: Timestamp(1_000_000),
        })
    );

    let later = [StoredWord {
        saved_at: Timestamp(3_000_000),
        ..app[0].clone()
    }];
    let plan = plan_words(SyncDirection::ToDevice, &scope, &later, &device);
    assert!(plan.rows.is_empty());
}

#[test]
fn dates_of_the_same_second_are_equal_in_both_directions() {
    let library = LibraryId("main".to_owned());
    let scope = scope(&library);
    let rows = |direction, saved_at, created| {
        let app = [StoredWord {
            term: "perfunctory".to_owned(),
            library: Some(library.clone()),
            book: Some(BookId(1)),
            saved_at: Timestamp(saved_at),
        }];
        let device = [device_word("perfunctory", Some(created))];
        plan_words(direction, &scope, &app, &device).rows.len()
    };
    assert_eq!(rows(SyncDirection::FromDevice, 1_000_500, 1_000_000), 0);
    assert_eq!(rows(SyncDirection::FromDevice, 1_000_500, 999_000), 1);
    assert_eq!(rows(SyncDirection::ToDevice, 1_000_000, 1_000_500), 0);
    assert_eq!(rows(SyncDirection::ToDevice, 999_000, 1_000_500), 1);
}
