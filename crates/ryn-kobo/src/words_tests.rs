use super::*;
use ryn_api::Timestamp;
use ryn_fixtures::kobo::{KoboBook, add_word, write_device};

fn device() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    book.words = vec![
        ("Perfunctory".into(), "2026-01-09T20:47:22Z".into()),
        ("gave up".into(), "2026-01-08T10:00:00Z".into()),
    ];
    let mut card = KoboBook::new("Books/C - D.epub", "D", "C");
    card.on_card = true;
    card.words = vec![("pallor".into(), "2026-01-10T08:00:00Z".into())];
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[book, card]);
    add_word(
        &mount,
        "perfunctory",
        "file:///mnt/onboard/Books/Gone.kepub.epub",
        "-en",
        "2026-01-07T09:00:00Z",
    );
    let device = crate::detect(root.path()).remove(0);
    (root, device)
}

#[test]
fn the_words_of_the_device_have_their_book_and_date() {
    let (_root, device) = device();
    let words = device.read_words().unwrap().unwrap();
    let rows: Vec<(&str, Option<String>, String)> = words
        .iter()
        .map(|w| {
            (
                w.text.as_str(),
                w.book_key(),
                w.created.unwrap().to_rfc3339(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (
                "perfunctory",
                Some("Books/Gone.kepub.epub".to_owned()),
                "2026-01-07T09:00:00Z".to_owned()
            ),
            (
                "gave up",
                Some("Books/A - B.kepub.epub".to_owned()),
                "2026-01-08T10:00:00Z".to_owned()
            ),
            (
                "Perfunctory",
                Some("Books/A - B.kepub.epub".to_owned()),
                "2026-01-09T20:47:22Z".to_owned()
            ),
            (
                "pallor",
                Some("card:Books/C - D.epub".to_owned()),
                "2026-01-10T08:00:00Z".to_owned()
            ),
        ]
    );
    assert_eq!(words[0].dict_suffix.as_deref(), Some("-en"));
}

#[test]
fn a_word_past_its_limit_is_left_out_and_a_value_past_its_limit_is_null() {
    let (_root, device) = device();
    let volume = "file:///mnt/onboard/Books/A - B.kepub.epub";
    let longest = "a".repeat(MAX_WORD_BYTES);
    add_word(
        &device.mount,
        &longest,
        volume,
        "-en",
        "2026-01-11T08:00:00Z",
    );
    let too_long = "b".repeat(MAX_WORD_BYTES + 1);
    add_word(
        &device.mount,
        &too_long,
        volume,
        "-en",
        "2026-01-11T08:00:01Z",
    );
    let long_volume = format!("{volume}{}", "c".repeat(MAX_FIELD_BYTES));
    add_word(
        &device.mount,
        "lambent",
        &long_volume,
        "-en",
        "2026-01-11T08:00:02Z",
    );
    rusqlite::Connection::open(device.mount.join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .execute("INSERT INTO WordList (Text) VALUES ('susurrus')", [])
        .unwrap();
    let words = device.read_words().unwrap().unwrap();
    let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    assert!(texts.contains(&longest.as_str()));
    assert!(texts.contains(&"susurrus"));
    assert!(!texts.contains(&too_long.as_str()));
    // The row of a value past its limit stays, so that a sync plan still sees its
    // word on the device. The value is read as NULL.
    let lambent = words.iter().find(|w| w.text == "lambent").unwrap();
    assert_eq!(lambent.volume_id, "");
    assert_eq!(lambent.book_key(), None);
    assert_eq!(lambent.dict_suffix.as_deref(), Some("-en"));
    assert!(lambent.created.is_some());
    assert_eq!(words.len(), 7);
}

#[test]
fn a_word_list_past_its_limit_is_an_error() {
    let (_root, device) = device();
    let conn = rusqlite::Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
    // The device has 4 words; this adds the rest up to the limit.
    conn.execute(
        "INSERT INTO WordList (Text)
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?1)
             SELECT 'word ' || i FROM n",
        [MAX_WORDS as i64 - 4],
    )
    .unwrap();
    assert_eq!(device.read_words().unwrap().unwrap().len(), MAX_WORDS);
    // One row more: a sync plan must not run on a part of the list.
    conn.execute("INSERT INTO WordList (Text) VALUES ('one more')", [])
        .unwrap();
    assert!(matches!(device.read_words(), Err(KoboError::Invalid(_))));
}

#[test]
fn a_firmware_without_my_words_has_no_word_list() {
    let (_root, device) = device();
    rusqlite::Connection::open(device.mount.join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .execute_batch("DROP TABLE WordList")
        .unwrap();
    assert_eq!(device.read_words().unwrap(), None);
}

#[test]
fn words_are_added_changed_and_deleted_in_the_guarded_write() {
    use crate::write::{DeviceWrite, NewWord, WordChange};
    let (root, device) = device();
    let backups = root.path().join("backups");
    let volume = "file:///mnt/onboard/Books/A - B.kepub.epub".to_owned();
    let at = Timestamp::parse_rfc3339("2026-10-09T12:30:05.250Z").unwrap();
    let write = DeviceWrite {
        word_inserts: vec![NewWord {
            text: "forlornness".into(),
            volume_id: volume.clone(),
            dict_suffix: "-en".into(),
            created: at,
        }],
        word_updates: vec![WordChange {
            text: "Perfunctory".into(),
            volume_id: volume.clone(),
            created: Timestamp::parse_rfc3339("2025-03-12T08:00:00Z").unwrap(),
        }],
        word_deletes: vec!["pallor".into()],
        ..DeviceWrite::default()
    };
    let report = device
        .write_annotations(&write, &backups, Timestamp(1_790_000_100_000))
        .unwrap();
    assert_eq!(
        (
            report.words_inserted,
            report.words_updated,
            report.words_deleted
        ),
        (1, 1, 1)
    );
    assert!(!device.mount.join(".kobo/KoboReader.sqlite-wal").exists());
    let conn = device.open_for_reading().unwrap();
    let row: (String, String, String) = conn
        .query_row(
            "SELECT VolumeId, DictSuffix, DateCreated FROM WordList WHERE Text = 'forlornness'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    // The date has the form of the Kobo's own rows: no milliseconds, with `Z`.
    assert_eq!(row, (volume, "-en".into(), "2026-10-09T12:30:05Z".into()));
    drop(conn);
    let words = device.read_words().unwrap().unwrap();
    let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    assert_eq!(
        texts,
        ["Perfunctory", "perfunctory", "gave up", "forlornness"]
    );
    let missing = DeviceWrite {
        word_updates: vec![WordChange {
            text: "pallor".into(),
            volume_id: "file:///mnt/onboard/Books/A - B.kepub.epub".into(),
            created: at,
        }],
        word_deletes: vec!["gave up".into()],
        ..DeviceWrite::default()
    };
    assert!(
        device
            .write_annotations(&missing, &backups, Timestamp(1_790_000_200_000))
            .is_err()
    );
    assert_eq!(device.read_words().unwrap().unwrap().len(), 4);
}

#[test]
fn a_word_gets_the_dictionary_of_its_book_language_if_the_device_has_it() {
    let (_root, device) = device();
    let dict = device.mount.join(".kobo/dict");
    std::fs::create_dir_all(&dict).unwrap();
    for name in ["dicthtml.zip", "dicthtml-de-en.zip", "dicthtml-fr-en.zip"] {
        std::fs::write(dict.join(name), b"zip").unwrap();
    }
    let available = device.dictionary_languages();
    assert_eq!(available, ["de", "fr"]);
    assert_eq!(dict_suffix(Some("en"), &available), "-en");
    assert_eq!(dict_suffix(Some("eng"), &available), "-en");
    assert_eq!(dict_suffix(None, &available), "-en");
    assert_eq!(dict_suffix(Some("de"), &available), "-de-en");
    assert_eq!(dict_suffix(Some("ger"), &available), "-de-en");
    assert_eq!(dict_suffix(Some("fr-CA"), &available), "-fr-en");
    assert_eq!(dict_suffix(Some("ita"), &available), "-en");
    assert_eq!(dict_suffix(Some("xx-unknown"), &available), "-en");
}
