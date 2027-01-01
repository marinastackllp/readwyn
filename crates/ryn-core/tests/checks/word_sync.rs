use crate::support::{Env, START};
use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{
    BookId, LibraryId, SyncAction, SyncChoices, SyncDirection, SyncItem, SyncPreview, Timestamp,
};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, add_word, write_device};
use ryn_store::StepClock;

const DUNE: BookId = BookId(1);
const CHILDREN: BookId = BookId(2);
const EMMA: BookId = BookId(3);
const PIRANESI: BookId = BookId(7);
const ARAM: BookId = BookId(9);
const PONNIYIN: BookId = BookId(10);

const DUNE_PATH: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";
const EMMA_PATH: &str = "Jane Austen/Emma - Jane Austen.kepub.epub";
const ARAM_PATH: &str = "jeymooknnn/arrm - jeymooknnn.kepub.epub";
const PONNIYIN_PATH: &str = "klki/ponnniyinn celvnn - klki.kepub.epub";
const KLARA_PATH: &str = "Kazuo Ishiguro/Klara and the Sun - Kazuo Ishiguro.kepub.epub";

fn volume(path: &str) -> String {
    format!("file:///mnt/onboard/{path}")
}

fn entry(lpath: &str, id: i64, title: &str) -> CalibreDeviceEntry {
    CalibreDeviceEntry {
        lpath: lpath.into(),
        uuid: Some(format!("00000000-0000-4000-8000-{id:012}")),
        application_id: Some(id),
        title: title.into(),
        authors: vec![],
    }
}

fn book(path: &str, title: &str, author: &str, words: &[(&str, &str)]) -> KoboBook {
    let mut book = KoboBook::new(path, title, author);
    book.words = words
        .iter()
        .map(|(text, date)| (text.to_string(), date.to_string()))
        .collect();
    book
}

fn kobo(env: &Env, words: &[(&str, &[(&str, &str)])]) {
    let words_of = |path: &str| {
        words
            .iter()
            .find(|(p, _)| *p == path)
            .map_or(&[][..], |(_, w)| *w)
    };
    write_device(
        &env.kobo(),
        &[
            book(DUNE_PATH, "Dune", "Frank Herbert", words_of(DUNE_PATH)),
            book(EMMA_PATH, "Emma", "Jane Austen", words_of(EMMA_PATH)),
            book(ARAM_PATH, "அறம்", "ஜெயமோகன்", words_of(ARAM_PATH)),
            book(
                PONNIYIN_PATH,
                "பொன்னியின் செல்வன்",
                "கல்கி",
                words_of(PONNIYIN_PATH),
            ),
            book(
                KLARA_PATH,
                "Klara and the Sun",
                "Kazuo Ishiguro",
                words_of(KLARA_PATH),
            ),
        ],
    );
    ryn_fixtures::kobo::write_calibre_device_files(
        &env.kobo(),
        "main",
        &[
            entry(DUNE_PATH, 1, "Dune"),
            entry(EMMA_PATH, 3, "Emma"),
            entry(ARAM_PATH, 9, "அறம்"),
            entry(PONNIYIN_PATH, 10, "பொன்னியின் செல்வன்"),
        ],
    );
}

fn word_rows(preview: &SyncPreview, merge: bool) -> Vec<(String, SyncAction, String)> {
    let mut rows: Vec<(String, SyncAction, String)> = preview
        .rows
        .iter()
        .filter_map(|row| {
            let word = match &row.item {
                SyncItem::AddWord { word }
                | SyncItem::UpdateWord { word, .. }
                | SyncItem::TargetOnlyWord { word } => word.clone(),
                _ => return None,
            };
            Some((row.book_title.clone(), row.action(merge), word))
        })
        .collect();
    rows.sort_by(|a, b| (&a.0, &a.2).cmp(&(&b.0, &b.2)));
    rows
}

fn row(title: &str, action: SyncAction, word: &str) -> (String, SyncAction, String) {
    (title.to_owned(), action, word.to_owned())
}

fn left_out(preview: &SyncPreview) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = preview
        .left_out
        .iter()
        .map(|w| (w.word.clone(), w.reason.clone()))
        .collect();
    rows.sort();
    rows
}

fn apply(env: &Env, lib: &LibraryId, preview: &SyncPreview, merge: bool) -> ryn_api::SyncReport {
    env.core
        .apply_device_sync(
            lib,
            preview.id,
            &SyncChoices {
                merge,
                unchecked: Vec::new(),
            },
        )
        .unwrap()
}

fn my_words(env: &Env) -> Vec<(String, Option<BookId>, String)> {
    let mut words: Vec<(String, Option<BookId>, String)> = env
        .core
        .my_words(None)
        .unwrap()
        .groups
        .into_iter()
        .flat_map(|g| g.terms)
        .map(|t| (t.term, t.book.map(|b| b.book), t.saved_at.to_rfc3339()))
        .collect();
    words.sort();
    words
}

fn word(term: &str, book: BookId, date: &str) -> (String, Option<BookId>, String) {
    (term.to_owned(), Some(book), date.to_owned())
}

fn word_list(env: &Env) -> Vec<(String, String, String)> {
    let conn = rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
    let mut stmt = conn
        .prepare("SELECT Text, VolumeId, DictSuffix FROM WordList ORDER BY Text")
        .unwrap();
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn listed(text: &str, path: &str, suffix: &str) -> (String, String, String) {
    (text.to_owned(), volume(path), suffix.to_owned())
}

fn save_at(env: &Env, lib: &LibraryId, term: &str, book: BookId) {
    env.core.save_word(term, lib, book).unwrap();
}

#[test]
fn device_words_of_library_books_come_to_my_words_and_the_others_are_named() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE, EMMA]);
    kobo(
        &env,
        &[
            (
                DUNE_PATH,
                &[
                    ("Perfunctory", "2026-01-09T20:47:22Z"),
                    ("gave up", "2026-01-08T10:00:00Z"),
                ],
            ),
            (EMMA_PATH, &[("forlornness", "2026-01-10T08:00:00Z")]),
            (KLARA_PATH, &[("hauteur", "2026-01-11T09:00:00Z")]),
        ],
    );
    add_word(
        &env.kobo(),
        "pallor",
        &volume("Books/Gone.kepub.epub"),
        "-en",
        "2026-01-12T09:00:00Z",
    );
    let preview = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::FromDevice)
        .unwrap();
    assert_eq!(
        word_rows(&preview, true),
        [
            row("Dune", SyncAction::Add, "Perfunctory"),
            row("Dune", SyncAction::Add, "gave up"),
            row("Emma", SyncAction::Add, "forlornness"),
        ]
    );
    assert_eq!(
        left_out(&preview),
        [
            (
                "hauteur".to_owned(),
                "Its book, “Klara and the Sun”, is not in this library.".to_owned()
            ),
            (
                "pallor".to_owned(),
                "Its book is not on the device.".to_owned()
            ),
        ]
    );
    assert!(my_words(&env).is_empty());
    let report = apply(&env, &lib, &preview, true);
    assert_eq!(report.words_added, 3);
    assert_eq!(
        my_words(&env),
        [
            word("Perfunctory", DUNE, "2026-01-09T20:47:22Z"),
            word("forlornness", EMMA, "2026-01-10T08:00:00Z"),
            word("gave up", DUNE, "2026-01-08T10:00:00Z"),
        ]
    );
    assert_eq!(word_list(&env).len(), 5);
    let again = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::FromDevice)
        .unwrap();
    assert!(word_rows(&again, true).is_empty());
}

#[test]
fn a_word_in_another_case_is_one_word_and_the_earlier_date_wins() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE, EMMA]);
    save_at(&env, &lib, "perfunctory", EMMA);
    kobo(
        &env,
        &[(DUNE_PATH, &[("Perfunctory", "2026-01-09T20:47:22Z")])],
    );
    let preview = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::FromDevice)
        .unwrap();
    assert_eq!(
        word_rows(&preview, true),
        [row("Dune", SyncAction::Update, "Perfunctory")]
    );
    let SyncItem::UpdateWord { to, .. } = &preview
        .rows
        .iter()
        .find(|r| matches!(r.item, SyncItem::UpdateWord { .. }))
        .unwrap()
        .item
    else {
        unreachable!()
    };
    assert_eq!(
        *to,
        Timestamp::parse_rfc3339("2026-01-09T20:47:22Z").unwrap()
    );
    let report = apply(&env, &lib, &preview, true);
    assert_eq!(report.words_updated, 1);
    assert_eq!(
        my_words(&env),
        [word("Perfunctory", DUNE, "2026-01-09T20:47:22Z")]
    );
    let to_device = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::ToDevice)
        .unwrap();
    assert!(word_rows(&to_device, true).is_empty());
}

#[test]
fn app_words_go_to_the_device_without_a_second_case_and_only_for_books_on_it() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE, CHILDREN, EMMA]);
    kobo(
        &env,
        &[(DUNE_PATH, &[("Perfunctory", "2026-01-09T20:47:22Z")])],
    );
    save_at(&env, &lib, "perfunctory", DUNE);
    save_at(&env, &lib, "forlornness", DUNE);
    save_at(&env, &lib, "Casaubon", EMMA);
    save_at(&env, &lib, "solace", CHILDREN);
    let preview = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::ToDevice)
        .unwrap();
    assert_eq!(
        word_rows(&preview, true),
        [
            row("Dune", SyncAction::Add, "forlornness"),
            row("Emma", SyncAction::Add, "Casaubon"),
        ]
    );
    assert_eq!(
        left_out(&preview),
        [(
            "solace".to_owned(),
            "Its book, “Children of Dune”, is not on the device.".to_owned()
        )]
    );
    let report = apply(&env, &lib, &preview, true);
    assert_eq!(report.words_added, 2);
    assert_eq!(
        word_list(&env),
        [
            listed("Casaubon", EMMA_PATH, "-en"),
            listed("Perfunctory", DUNE_PATH, "-en"),
            listed("forlornness", DUNE_PATH, "-en"),
        ]
    );
}

#[test]
fn the_words_of_a_merged_book_go_to_the_device_with_the_kept_book() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE, CHILDREN]);
    kobo(&env, &[]);
    save_at(&env, &lib, "solace", CHILDREN);
    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: DUNE,
                others: vec![CHILDREN],
                files: Vec::new(),
                progress: None,
            },
        )
        .unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::ToDevice)
        .unwrap();
    assert_eq!(left_out(&preview), []);
    assert_eq!(
        word_rows(&preview, true),
        [row("Dune", SyncAction::Add, "solace")]
    );
}

#[test]
fn replacing_deletes_the_target_words_of_synced_books_and_merging_keeps_them() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE, CHILDREN, EMMA]);
    kobo(
        &env,
        &[
            (DUNE_PATH, &[("Perfunctory", "2026-01-09T20:47:22Z")]),
            (KLARA_PATH, &[("hauteur", "2026-01-11T09:00:00Z")]),
        ],
    );
    save_at(&env, &lib, "forlornness", DUNE);
    save_at(&env, &lib, "solace", CHILDREN);
    let preview = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::ToDevice)
        .unwrap();
    assert_eq!(
        word_rows(&preview, true),
        [
            row("Dune", SyncAction::Keep, "Perfunctory"),
            row("Dune", SyncAction::Add, "forlornness"),
        ]
    );
    assert_eq!(
        word_rows(&preview, false),
        [
            row("Dune", SyncAction::Delete, "Perfunctory"),
            row("Dune", SyncAction::Add, "forlornness"),
        ]
    );
    apply(&env, &lib, &preview, true);
    assert_eq!(word_list(&env).len(), 3);
    let preview = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::ToDevice)
        .unwrap();
    let report = apply(&env, &lib, &preview, false);
    assert_eq!(report.words_deleted, 1);
    assert_eq!(
        word_list(&env),
        [
            listed("forlornness", DUNE_PATH, "-en"),
            listed("hauteur", KLARA_PATH, "-en"),
        ]
    );
    save_at(&env, &lib, "ephemeral", EMMA);
    let preview = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::FromDevice)
        .unwrap();
    assert_eq!(
        word_rows(&preview, false),
        [row("Emma", SyncAction::Delete, "ephemeral")]
    );
    let report = apply(&env, &lib, &preview, false);
    assert_eq!(report.words_deleted, 1);
    let terms: Vec<String> = my_words(&env).into_iter().map(|w| w.0).collect();
    assert_eq!(terms, ["forlornness", "solace"]);
}

#[test]
fn a_word_of_a_book_in_another_language_gets_its_dictionary_if_the_device_has_it() {
    let env = Env::new();
    let lib = env.imported_books(&[EMMA, ARAM, PONNIYIN]);
    kobo(&env, &[]);
    let dict = env.kobo().join(".kobo/dict");
    std::fs::create_dir_all(&dict).unwrap();
    std::fs::write(dict.join("dicthtml.zip"), b"zip").unwrap();
    std::fs::write(dict.join("dicthtml-ta-en.zip"), b"zip").unwrap();
    save_at(&env, &lib, "அறம்", ARAM);
    save_at(&env, &lib, "Casaubon", EMMA);
    env.sync(&lib, SyncDirection::ToDevice);
    std::fs::remove_file(dict.join("dicthtml-ta-en.zip")).unwrap();
    save_at(&env, &lib, "செல்வன்", PONNIYIN);
    env.sync(&lib, SyncDirection::ToDevice);
    assert_eq!(
        word_list(&env),
        [
            listed("Casaubon", EMMA_PATH, "-en"),
            listed("அறம்", ARAM_PATH, "-ta-en"),
            listed("செல்வன்", PONNIYIN_PATH, "-en"),
        ]
    );
}

#[test]
fn unchecked_word_rows_change_nothing() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    kobo(
        &env,
        &[(DUNE_PATH, &[("Perfunctory", "2026-01-09T20:47:22Z")])],
    );
    let preview = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::FromDevice)
        .unwrap();
    let id = preview
        .rows
        .iter()
        .find(|r| matches!(r.item, SyncItem::AddWord { .. }))
        .unwrap()
        .id;
    env.core
        .apply_device_sync(
            &lib,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: vec![id],
            },
        )
        .unwrap();
    assert!(my_words(&env).is_empty());
}

#[test]
fn a_word_that_went_to_the_device_does_not_come_back_as_a_change() {
    let env = Env::with_clock(StepClock::at(START + 500, 1000));
    let lib = env.imported_books(&[DUNE]);
    kobo(&env, &[]);
    save_at(&env, &lib, "forlornness", DUNE);
    env.sync(&lib, SyncDirection::ToDevice);
    assert_eq!(word_list(&env), [listed("forlornness", DUNE_PATH, "-en")]);
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert_eq!(word_rows(&preview, true), []);
}

#[test]
fn a_word_of_a_store_book_does_not_say_that_the_book_is_gone_from_the_device() {
    const STORE_ID: &str = "3f6c1a52-8a0e-4d0b-9b61-5a0c7e1d2f34";
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    kobo(&env, &[]);
    rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite"))
        .unwrap()
        .execute(
            "INSERT INTO content (ContentID, ContentType, MimeType, Title, ___UserID)
             VALUES (?1, 6, 'application/x-kobo-epub+zip', 'Piranesi', 'user')",
            [STORE_ID],
        )
        .unwrap();
    add_word(
        &env.kobo(),
        "labyrinth",
        STORE_ID,
        "-en",
        "2026-01-12T09:00:00Z",
    );
    let preview = env.preview(&lib, SyncDirection::FromDevice);
    assert_eq!(
        left_out(&preview),
        [(
            "labyrinth".to_owned(),
            "Its book, “Piranesi”, has no file on the device that Readwyn can read.".to_owned()
        )]
    );
}
