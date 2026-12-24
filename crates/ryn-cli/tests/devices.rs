mod common;

use common::{Home, moby};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_fixtures::kobo::{KoboBook, write_device};
use serde_json::{Value, json};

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

fn rows(preview: &Value) -> Vec<(String, u64)> {
    preview["preview"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let id = r["id"].as_str().unwrap().to_owned();
            (id, r["book"].as_u64().unwrap())
        })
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
        .map(|(id, _)| id.clone())
        .collect();
    assert!(!skip.is_empty(), "{preview}");
    assert!(rows.iter().any(|(_, book)| *book == moby_id), "{preview}");

    let applied = home
        .run(&["device", "sync", "--apply", "--skip", &skip.join(",")])
        .json();
    assert_eq!(applied["applied"], true);
    assert!(progress(&home, moby_id) > 0.0);
    assert_eq!(progress(&home, emma_id), 0.0);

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

fn changes(home: &Home) -> Vec<(String, Value)> {
    let preview = home.run(&["device", "sync"]).json();
    let rows = preview["preview"]["rows"].as_array().unwrap();
    rows.iter()
        .map(|row| {
            let id = match &row["id"] {
                Value::String(id) => id.clone(),
                id => id.to_string(),
            };
            (id, json!({ "book": row["book"], "item": row["item"] }))
        })
        .collect()
}

#[test]
fn the_id_of_a_change_names_that_change_also_after_another_change_is_applied() {
    let home = Home::new();
    let (moby_id, _) = kobo_with_progress(&home);
    let before = changes(&home);
    let (first, later) = (&before[0], &before[before.len() - 2]);
    assert!(before.len() >= 4, "{before:?}");

    for (id, _) in [first, later] {
        home.run(&["device", "sync", "--apply", "--only", id])
            .json();
    }
    let left = |all: &[(String, Value)]| -> Vec<Value> {
        all.iter().map(|(_, change)| change.clone()).collect()
    };
    let mut expected = left(&before);
    expected.retain(|change| *change != first.1 && *change != later.1);
    assert_eq!(left(&changes(&home)), expected);

    let old = changes(&home);
    let progress = old
        .iter()
        .find(|(_, change)| change["book"] == moby_id && change["item"]["field"].is_object())
        .unwrap();
    home.run(&["book", "progress", &moby_id.to_string(), "10"])
        .json();
    let now = changes(&home);
    let failed = home.run(&["device", "sync", "--apply", "--skip", &progress.0]);
    assert_eq!(failed.code, 2, "{}", failed.stdout);
    assert_eq!(changes(&home), now);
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

#[test]
fn a_book_that_is_not_on_the_e_reader_does_not_stop_the_removal_of_the_others() {
    let home = Home::new();
    write_device(&home.kobo(), &[]);
    let ids: Vec<u64> = ["Emma", "Persuasion", "Mansfield Park"]
        .iter()
        .map(|title| home.add(&BookSpec::new(title, "Jane Austen")))
        .collect();
    let args: Vec<String> = ids.iter().map(u64::to_string).collect();
    home.run(&["device", "send", &args[0], &args[2]]).json();

    let remove = ["device", "remove", &args[0], &args[1], &args[2], "--yes"];
    let removed = home.run(&remove);
    let on_device = home.run(&["device", "books"]).json();
    assert_eq!(on_device["in_library"], json!([]), "{}", removed.stderr);
    let removed = removed.json();
    assert_eq!(removed["removed"], json!([ids[0], ids[2]]));
    assert_eq!(removed["failed"].as_array().unwrap().len(), 1, "{removed}");
    assert_eq!(removed["failed"][0]["book"], ids[1]);
    assert!(removed["failed"][0]["reason"].is_string(), "{removed}");

    let again = home.run(&remove);
    assert_eq!(again.code, 3, "{}", again.stdout);
    for id in &args {
        assert!(again.stderr.contains(id), "{id}: {}", again.stderr);
    }
}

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

#[test]
fn the_books_of_a_named_e_reader_are_those_of_that_e_reader() {
    let home = Home::new();
    let emma = BookSpec::new("Emma", "Jane Austen");
    let (moby_id, emma_id) = (home.add(&moby()), home.add(&emma));
    let first = home.kobo().with_file_name("A Kobo");
    for (mount, spec) in [(&first, emma), (&home.kobo(), moby())] {
        let mut book = KoboBook::new("Books/Book.epub", &spec.title, &spec.authors[0]);
        book.file = Some(epub(&spec));
        write_device(mount, &[book]);
    }
    for (mount, id) in [(&first, emma_id), (&home.kobo(), moby_id)] {
        let mount = mount.display().to_string();
        let books = home.run(&["device", "books", "--device", &mount]).json();
        assert_eq!(books["in_library"], json!([id]), "{mount}: {books}");
    }
    let books = home.run(&["device", "books"]).json();
    assert_eq!(books["in_library"], json!([emma_id]), "{books}");
}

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
fn a_restore_of_a_backup_of_an_e_reader_over_mtp_points_to_the_app() {
    let home = Home::new();
    let folder = ryn_api::calls::SyncCalls::device_backups_folder(&*home.core).unwrap();
    let kindle = "2026-09-01T10-00-00Z-kindle.1a2b3c4d";
    let tolino = "2026-09-02T10-00-00Z-tolino.1a2b3c4d";
    let kobo = "2026-09-03T10-00-00Z";
    for name in [kindle, tolino, kobo] {
        std::fs::create_dir_all(folder.join(name)).unwrap();
        std::fs::write(folder.join(name).join("file"), b"file").unwrap();
    }
    let points = |args: &[&str]| {
        let run = home.run(&[&["device", "restore"], args].concat());
        assert_ne!(run.code, 0, "{args:?}: {}", run.stdout);
        run.stderr.contains("Settings > E-readers")
    };
    for name in [kindle, tolino] {
        assert!(points(&[name]), "before the question for --yes");
        assert!(points(&[name, "--yes"]));
        assert!(points(&[name, "--yes", "--device", "/no/such/drive"]));
    }
    assert!(!points(&[kobo, "--yes"]));
    write_device(&home.kobo(), &[]);
    assert!(points(&[kindle, "--yes"]), "the only drive is a Kobo");
    let drive = home.kobo().with_file_name("Kindle");
    ryn_fixtures::kindle::write_kindle(&drive, &[]);
    assert!(!points(&[kindle]), "the drive can be the Kindle");
    let id = drive.join(".readwyn/device-id");
    std::fs::create_dir_all(id.parent().unwrap()).unwrap();
    std::fs::write(&id, "1a2b3c4d-0000-4000-8000-000000000000").unwrap();
    assert!(!points(&[kindle]), "the drive is the Kindle");
    std::fs::write(&id, "ffffffff-0000-4000-8000-000000000000").unwrap();
    assert!(points(&[kindle]), "the drive is another Kindle");

    let help = home.run(&["device", "restore", "--help"]).stdout;
    assert!(help.contains("Settings > E-readers"), "{help}");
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
    let env = ryn_cli::Env {
        input: Some("only-a-key".into()),
        ..ryn_cli::Env::default()
    };
    assert_eq!(home.run_with(&env, &["service", "key", &id]).code, 2);
    let removed = home.run(&["service", "key", &id, "--remove"]).json();
    assert_eq!(removed["key"], "removed");
    assert_ne!(home.run(&["service", "connect", &id, "--finish"]).code, 0);

    for args in [
        &["service", "history", "nothing"][..],
        &["service", "connect", "nothing"],
        &["service", "disconnect", "nothing"],
    ] {
        assert_eq!(home.run(args).code, 3, "{args:?}");
    }
}

#[test]
fn a_sync_with_a_service_takes_its_name_or_its_id() {
    let home = Home::new();
    let services = home.run(&["services"]).json();
    let id = services[0]["id"].as_str().unwrap().to_owned();
    let name = services[0]["name"].as_str().unwrap().to_owned();
    let by_id = home.run(&["service", "sync", &id]);
    assert_eq!(by_id.error()["error"]["kind"], "not-connected");
    for wanted in [name.clone(), name.to_uppercase()] {
        let by_name = home.run(&["service", "sync", &wanted]);
        assert_eq!(by_name.error(), by_id.error(), "{wanted}");
        assert_eq!(by_name.code, by_id.code, "{wanted}");
    }
    let unknown = home.run(&["service", "sync", "nothing"]);
    assert_eq!(unknown.code, 3);
    assert!(unknown.stderr.contains(&id), "{}", unknown.stderr);
}
