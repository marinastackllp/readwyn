//! The e-readers and the reading services through `readwyn-cli`: a sync of some rows, the
//! removal of books from a Kobo, the name, the options, and the record of an e-reader, and the
//! accounts of the services (the module doc of `crates/ryn-cli/src/devices.rs`).

mod common;

use common::{Home, moby};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_fixtures::kobo::{KoboBook, write_device};
use serde_json::{Value, json};

/// A Kobo with Moby-Dick and Emma of the library, each read in part on the Kobo.
fn kobo_with_progress(home: &Home) -> (u64, u64) {
    let moby_id = home.add(&moby());
    let emma = BookSpec::new("Emma", "Jane Austen");
    let emma_id = home.add(&emma);
    let mut on_kobo = Vec::new();
    for (spec, percent) in [(moby(), 40), (emma, 60)] {
        let mut book = KoboBook::new(
            &format!("Books/{}.epub", spec.title),
            &spec.title,
            &spec.authors[0],
        );
        book.read_status = 1;
        book.percent_read = percent;
        book.date_last_read = Some("2026-11-01T09:30:00Z".into());
        book.file = Some(epub(&spec));
        on_kobo.push(book);
    }
    write_device(&home.kobo(), &on_kobo);
    (moby_id, emma_id)
}

fn progress(home: &Home, book: u64) -> f64 {
    home.run(&["book", "show", &book.to_string()]).json()["progress"]
        .as_f64()
        .unwrap_or(0.0)
}

fn rows(preview: &Value) -> Vec<(u64, u64)> {
    preview["preview"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].as_u64().unwrap(), r["book"].as_u64().unwrap()))
        .collect()
}

#[test]
fn a_sync_applies_only_the_rows_that_are_not_skipped() {
    let home = Home::new();
    let (moby_id, emma_id) = kobo_with_progress(&home);
    let preview = home.run(&["device", "sync"]).json();
    assert_eq!(preview["applied"], false);
    let rows = rows(&preview);
    let skip: Vec<String> = rows
        .iter()
        .filter(|(_, book)| *book == emma_id)
        .map(|(id, _)| id.to_string())
        .collect();
    assert!(!skip.is_empty(), "{preview}");
    assert!(rows.iter().any(|(_, book)| *book == moby_id), "{preview}");

    let applied = home
        .run(&["device", "sync", "--apply", "--skip", &skip.join(",")])
        .json();
    assert_eq!(applied["applied"], true);
    assert!(progress(&home, moby_id) > 0.0);
    assert_eq!(progress(&home, emma_id), 0.0);

    // A row that the preview does not have is a usage error, and so are both options.
    assert_eq!(
        home.run(&["device", "sync", "--apply", "--only", "999"])
            .code,
        2
    );
    assert_eq!(
        home.run(&["device", "sync", "--only", "1", "--skip", "2"])
            .code,
        2
    );
}

#[test]
fn an_e_reader_is_renamed_its_options_changed_and_forgotten() {
    let home = Home::new();
    kobo_with_progress(&home);
    // The record of the Kobo comes with its first applied sync.
    home.run(&["device", "sync", "--apply"]).json();
    let known = home.run(&["devices"]).json()["known"][0].clone();
    let key = known["key"].as_str().unwrap().to_owned();

    let renamed = home.run(&["device", "rename", "Reading Kobo"]).json();
    assert_eq!(renamed["key"], key.as_str());
    assert_eq!(
        home.run(&["devices"]).json()["known"][0]["name"],
        "Reading Kobo"
    );
    home.run(&["device", "rename", "--clear", "--device", "reading kobo"])
        .json();
    assert_eq!(
        home.run(&["devices"]).json()["known"][0]["custom_name"],
        json!(null)
    );

    let options = home.run(&["device", "options"]).json();
    assert_eq!(options["changed"], false);
    assert_eq!(options["options"]["merge"], true);
    let changed = home
        .run(&["device", "options", "--merge", "off", "--kepub", "off"])
        .json();
    assert_eq!(changed["changed"], true);
    let again = home.run(&["device", "options", "--device", &key]).json();
    assert_eq!(again["options"]["merge"], false);
    assert_eq!(again["options"]["convert_to_kepub"], false);
    assert_eq!(home.run(&["device", "options", "--merge", "maybe"]).code, 2);

    // A connected e-reader is not forgotten; after it goes, `--yes` forgets it.
    assert_eq!(
        home.run(&["device", "forget", "--device", &key, "--yes"])
            .code,
        2
    );
    std::fs::remove_dir_all(home.kobo()).unwrap();
    assert_eq!(home.run(&["device", "forget", "--device", &key]).code, 2);
    let forgotten = home
        .run(&["device", "forget", "--device", &key, "--yes"])
        .json();
    assert_eq!(forgotten["forgotten"]["key"], key.as_str());
    assert_eq!(home.run(&["devices"]).json()["known"], json!([]));
    assert_eq!(
        home.run(&["device", "rename", "X", "--device", "nothing"])
            .code,
        3
    );
}

#[test]
fn a_name_of_two_e_readers_changes_neither_and_the_error_lists_their_keys() {
    let home = Home::new();
    kobo_with_progress(&home);
    home.run(&["device", "sync", "--apply"]).json();
    let other = home.kobo().with_file_name("Other Kobo");
    std::fs::rename(home.kobo(), &other).unwrap();
    std::fs::remove_dir_all(other.join(".readwyn")).unwrap();
    home.run(&["device", "sync", "--apply"]).json();
    let known = home.run(&["devices"]).json()["known"].clone();
    let device = |n: usize, field: &str| known[n][field].as_str().unwrap().to_owned();
    assert_eq!(known.as_array().unwrap().len(), 2, "{known}");
    let name = device(0, "name");
    assert_eq!(name, device(1, "name"));
    std::fs::remove_dir_all(&other).unwrap();

    let known = home.run(&["devices"]).json();
    for args in [
        &["device", "forget", "--device", &name, "--yes"][..],
        &["device", "rename", "Ana", "--device", &name],
        &["device", "options", "--device", &name, "--kepub", "off"],
    ] {
        let failed = home.run(args);
        assert_eq!(home.run(&["devices"]).json(), known, "{args:?}");
        assert_eq!(failed.code, 2, "{args:?}: {}", failed.stdout);
        for key in [device(0, "key"), device(1, "key")] {
            assert!(failed.stderr.contains(&key), "{key}: {}", failed.stderr);
        }
    }
    let key = device(1, "key");
    home.run(&["device", "forget", "--device", &key, "--yes"])
        .json();
    home.run(&["device", "rename", "Ana", "--device", &name])
        .json();
}

#[test]
fn a_book_sent_to_the_e_reader_is_removed_from_it_with_yes() {
    let home = Home::new();
    write_device(&home.kobo(), &[]);
    let id = home.add(&moby()).to_string();
    let sent = home.run(&["device", "send", &id]).json();
    assert_eq!(sent["copied"], json!([id.parse::<u64>().unwrap()]));
    let on_device = home.run(&["device", "books"]).json();
    assert_eq!(on_device["in_library"].as_array().unwrap().len(), 1);

    assert_eq!(home.run(&["device", "remove", &id]).code, 2);
    let removed = home.run(&["device", "remove", &id, "--yes"]).json();
    assert_eq!(removed["removed"], json!([id.parse::<u64>().unwrap()]));
    let on_device = home.run(&["device", "books"]).json();
    assert_eq!(on_device["in_library"], json!([]));
}

/// `--device` names the e-reader of the send, also if another one comes first in the order
/// of the mount points.
#[test]
fn a_send_with_a_named_e_reader_goes_to_that_e_reader() {
    let home = Home::new();
    let other = home.kobo().with_file_name("A Kobo");
    write_device(&other, &[]);
    write_device(&home.kobo(), &[]);
    let id = home.add(&moby()).to_string();
    let mount = home.kobo().display().to_string();
    let sent = home
        .run(&["device", "send", &id, "--device", &mount])
        .json();
    assert_eq!(sent["copied"], json!([id.parse::<u64>().unwrap()]));
    assert!(!other.join("Books").exists(), "the book went to {other:?}");
    assert!(home.kobo().join("Books").is_dir());
}

/// `device import` lists the books that the library does not have, and brings in the ones
/// that a KEY or `--all` names. A book that cannot come in keeps its reason.
#[test]
fn the_books_of_the_e_reader_come_into_the_library() {
    let home = Home::new();
    home.add(&moby());
    let mut on_kobo = Vec::new();
    for title in ["Moby-Dick", "Emma", "Persuasion"] {
        let author = if title == "Moby-Dick" {
            "Herman Melville"
        } else {
            "Jane Austen"
        };
        let mut book = KoboBook::new(&format!("Books/{title}.epub"), title, author);
        book.file = Some(epub(&BookSpec::new(title, author)));
        on_kobo.push(book);
    }
    let mut text = KoboBook::new("Books/Notes.txt", "Notes", "Nobody");
    text.file = Some(b"Some text".to_vec());
    on_kobo.push(text);
    write_device(&home.kobo(), &on_kobo);

    let list = home.run(&["device", "import"]).json();
    assert_eq!(list["in_library"], 1, "{list}");
    let titles: Vec<&str> = list["books"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["Emma", "Persuasion", "Notes"]);
    assert_eq!(list["books"][2]["cannot"], json!({ "format": "TXT" }));
    let lines = home.run(&["device", "import", "--jsonl", "--fields", "key"]);
    assert_eq!(lines.stdout.lines().count(), 3, "{}", lines.stdout);

    let one = home.run(&["device", "import", "Books/Emma.epub"]).json();
    assert_eq!(one["added"].as_array().unwrap().len(), 1, "{one}");
    assert_eq!(one["stopped_by"], Value::Null);
    let all = home.run(&["device", "import", "--all"]).json();
    assert_eq!(all["added"].as_array().unwrap().len(), 1, "{all}");
    assert_eq!(home.run(&["device", "import"]).json()["in_library"], 3);

    assert_eq!(home.run(&["device", "import", "--all", "x"]).code, 2);
    let unknown = home.run(&["device", "import", "Books/Other.epub"]);
    assert!(unknown.stderr.contains("not-found"), "{}", unknown.stderr);
}

/// The backups list newest first; a restore needs `--yes`, a known backup, and a backup of
/// the kind of the connected e-reader.
#[test]
fn the_backups_are_listed_and_a_restore_checks_the_backup() {
    let home = Home::new();
    write_device(&home.kobo(), &[]);
    let folder = ryn_api::calls::SyncCalls::device_backups_folder(&*home.core).unwrap();
    let kindle = folder.join("2026-09-01T10-00-00Z-kindle.1a2b3c4d");
    std::fs::create_dir_all(kindle.join("documents")).unwrap();
    std::fs::write(kindle.join("documents/Emma.mbp"), b"mbp").unwrap();
    let kobo = folder.join("2026-09-02T10-00-00Z");
    std::fs::create_dir_all(&kobo).unwrap();
    std::fs::write(kobo.join("KoboReader.sqlite"), b"db").unwrap();

    let list = home.run(&["device", "backups"]).json();
    assert_eq!(list[0]["name"], "2026-09-02T10-00-00Z", "{list}");
    assert_eq!(list[0]["kind"], "kobo");
    assert_eq!(list[1]["device"], "1a2b3c4d");
    assert_eq!(list[1]["files"], json!(["documents/Emma.mbp"]));

    assert_eq!(
        home.run(&["device", "restore", "2026-09-02T10-00-00Z"])
            .code,
        2
    );
    assert_eq!(
        home.run(&["device", "restore", "2026-09-03T10-00-00Z", "--yes"])
            .code,
        3
    );
    // A Kobo backup is not restored yet, and a Kindle backup is not for a Kobo.
    for name in [
        "2026-09-02T10-00-00Z",
        "2026-09-01T10-00-00Z-kindle.1a2b3c4d",
    ] {
        let failed = home.run(&["device", "restore", name, "--yes"]);
        assert_eq!(failed.code, 1, "{name}: {}", failed.stderr);
    }
    assert_eq!(
        std::fs::read(kobo.join("KoboReader.sqlite")).unwrap(),
        b"db"
    );
}

#[test]
fn the_account_of_a_service_is_named_disconnected_and_its_history_listed() {
    let home = Home::new();
    let services = home.run(&["services"]).json();
    let id = services[0]["id"].as_str().unwrap().to_owned();
    let name = services[0]["name"].as_str().unwrap().to_owned();

    let history = home.run(&["service", "history", &name]).json();
    assert_eq!(history, json!([]));
    let disconnected = home.run(&["service", "disconnect", &id]).json();
    assert_eq!(disconnected, json!({ "service": id, "connected": false }));
    // The key comes from the standard input only: an input without a secret is a usage
    // error, and `--remove` needs no input.
    let env = ryn_cli::Env {
        input: Some("only-a-key".into()),
        ..ryn_cli::Env::default()
    };
    assert_eq!(home.run_with(&env, &["service", "key", &id]).code, 2);
    let removed = home.run(&["service", "key", &id, "--remove"]).json();
    assert_eq!(removed["key"], "removed");
    // A connection that never began does not finish.
    assert_ne!(home.run(&["service", "connect", &id, "--finish"]).code, 0);

    for args in [
        &["service", "history", "nothing"][..],
        &["service", "connect", "nothing"],
        &["service", "disconnect", "nothing"],
    ] {
        assert_eq!(home.run(args).code, 3, "{args:?}");
    }
}
