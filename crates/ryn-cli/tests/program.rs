//! The help, the usage errors, the form of the output, and the commands of the jobs, the
//! stats, the devices, and the state of `readwyn-cli`.

mod common;

use common::{Home, moby};
use ryn_api::calls::LibraryCalls as _;
use serde_json::json;

#[test]
fn the_help_names_every_command_with_its_summary() {
    let home = Home::new();
    let run = home.run(&["help"]);
    assert_eq!(run.code, 0);
    for command in ryn_cli::COMMANDS {
        let name = command.name();
        assert!(
            run.stdout.contains(&name),
            "the help does not name `{name}`"
        );
        assert!(!command.summary.is_empty(), "`{name}` has no summary");
    }
    assert_eq!(home.run(&["--help"]).stdout, run.stdout);
    assert_eq!(home.run(&[]).stdout, run.stdout);
}

/// The sync with an e-reader is experimental in the beta: its help says so first.
#[test]
fn the_help_of_device_sync_says_that_it_is_experimental() {
    let home = Home::new();
    let run = home.run(&["help", "device", "sync"]);
    assert_eq!(run.code, 0);
    assert!(run.stdout.contains("Experimental."), "{}", run.stdout);
    let sync = ryn_cli::COMMANDS
        .iter()
        .find(|c| c.name() == "device sync")
        .expect("the command device sync");
    assert!(
        sync.summary.starts_with("Experimental. "),
        "{}",
        sync.summary
    );
}

#[test]
fn the_help_of_a_command_gives_its_usage_and_options() {
    let home = Home::new();
    let run = home.run(&["help", "book", "edit"]);
    assert_eq!(run.code, 0);
    assert!(
        run.stdout.contains("readwyn-cli book edit"),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("--series-index"), "{}", run.stdout);
    assert_eq!(home.run(&["book", "edit", "--help"]).stdout, run.stdout);
    // A group without an action lists its commands.
    let group = home.run(&["book"]);
    assert_eq!(group.code, 2);
    assert!(group.stderr.contains("book show"), "{}", group.stderr);
}

#[test]
fn every_command_is_in_the_help_and_in_the_manual() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let help = Home::new().run(&["--help"]).stdout;
    let manual = std::fs::read_to_string(root.join("site/content/help/command-line.md")).unwrap();
    for command in ryn_cli::COMMANDS {
        let name = command.name();
        assert!(
            help.contains(name.as_str()),
            "`readwyn-cli --help` does not name `{name}`:\n{help}"
        );
        assert!(
            manual.contains(&format!("`{name}")),
            "the manual page does not name `{name}`"
        );
    }
}

#[test]
fn an_unknown_command_or_option_is_a_usage_error() {
    let home = Home::new();
    let run = home.run(&["shelvez"]);
    assert_eq!(run.code, 2);
    assert_eq!(run.error()["error"]["kind"], "usage");
    let run = home.run(&["books", "--colour", "red"]);
    assert_eq!(run.code, 2);
    let message = run.error()["error"]["message"].as_str().unwrap().to_owned();
    assert!(message.contains("--colour"), "{message}");
    let run = home.run(&["books", "--limit"]);
    assert_eq!(run.code, 2);
    let run = home.run(&["book", "show"]);
    assert_eq!(run.code, 2);
    let run = home.run(&["book", "show", "1", "2"]);
    assert_eq!(run.code, 2);
}

#[test]
fn an_option_takes_its_value_after_an_equals_sign() {
    let home = Home::new();
    home.add(&moby());
    let books = home.run(&["books", "--search=moby"]).json();
    assert_eq!(books["total"], 1);
}

#[test]
fn the_output_is_compact_unless_pretty() {
    let home = Home::new();
    let compact = home.run(&["libraries"]);
    assert_eq!(compact.stdout.trim_end().lines().count(), 1);
    let pretty = home.run(&["libraries", "--pretty"]);
    assert!(pretty.stdout.lines().count() > 1);
    let env = ryn_cli::Env {
        pretty: true,
        ..ryn_cli::Env::default()
    };
    assert!(home.run_with(&env, &["libraries"]).stdout.lines().count() > 1);
}

#[test]
fn the_version_is_the_version_of_the_app() {
    let home = Home::new();
    let version = home.run(&["version"]).json();
    assert_eq!(version["version"], env!("CARGO_PKG_VERSION"));
}

#[test]
fn the_status_names_the_holder_and_the_libraries() {
    let home = Home::new();
    let status = home.run(&["status"]).json();
    assert_eq!(status["holder"], "app");
    assert_eq!(status["command_host_pid"], json!(null));
    let env = ryn_cli::Env {
        holder: ryn_cli::Holder::CommandHost(4242),
        ..ryn_cli::Env::default()
    };
    let status = home.run_with(&env, &["status"]).json();
    assert_eq!(status["holder"], "command-host");
    assert_eq!(status["command_host_pid"], 4242);
    assert_eq!(status["libraries"].as_array().unwrap().len(), 1);
    assert_eq!(status["version"], env!("CARGO_PKG_VERSION"));
    assert!(status["connection"].is_object());
}

#[test]
fn host_stop_says_which_command_host_it_stopped() {
    let home = Home::new();
    let env = ryn_cli::Env {
        stop_host: Some(Box::new(|| Ok(Some(4242)))),
        ..ryn_cli::Env::default()
    };
    assert_eq!(
        home.run_with(&env, &["host", "stop"]).json(),
        json!({ "stopped": 4242 })
    );
    let env = ryn_cli::Env {
        stop_host: Some(Box::new(|| Ok(None))),
        ..ryn_cli::Env::default()
    };
    assert_eq!(
        home.run_with(&env, &["host", "stop"]).json(),
        json!({ "stopped": null })
    );
}

#[test]
fn the_jobs_of_a_new_home_are_none() {
    let home = Home::new();
    assert_eq!(home.run(&["jobs"]).json(), json!([]));
    let run = home.run(&["job", "stop", "7"]);
    assert_eq!(run.code, 3);
}

#[test]
fn the_reading_stats_take_a_range() {
    let home = Home::new();
    home.add(&moby());
    for range in ["week", "month", "year", "all"] {
        let stats = home.run(&["stats", "--range", range]).json();
        assert!(stats["seconds"].is_u64(), "{range}: {stats}");
    }
    assert_eq!(home.run(&["stats", "--range", "decade"]).code, 2);
    let everywhere = home.run(&["stats", "--all-libraries"]).json();
    assert!(everywhere["seconds"].is_u64());
}

#[test]
fn no_device_is_an_empty_list() {
    let home = Home::new();
    let devices = home.run(&["devices"]).json();
    assert_eq!(devices["connected"], json!([]));
    let run = home.run(&["device", "books"]);
    assert_eq!(run.code, 3);
}

#[test]
fn a_command_that_shows_the_app_says_so_without_an_app() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let shown = std::sync::Arc::new(parking_lot_free::Shown::default());
    let env = ryn_cli::Env {
        show: Some(Box::new({
            let shown = shown.clone();
            move |urls: &[String]| {
                shown.urls.lock().unwrap().extend(urls.iter().cloned());
                Ok(())
            }
        })),
        ..ryn_cli::Env::default()
    };
    home.run_with(&env, &["book", "open", &id]).json();
    let shown_urls = || std::mem::take(&mut *shown.urls.lock().unwrap());
    let first = home.core.libraries().unwrap()[0].id.clone();
    assert_eq!(shown_urls(), [format!("readwyn://book/{first}/{id}")]);
    // The same file in a second library: the app gets the library that the command names.
    home.run(&["library", "create", "Work"]).json();
    let file = home.dir.path().join("moby.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(&moby())).unwrap();
    let added = home.run(&["book", "add", file.to_str().unwrap(), "--library", "Work"]);
    let copy = added.json()["added"][0].to_string();
    home.run_with(&env, &["book", "open", &copy, "--library", "Work"])
        .json();
    let libraries = home.core.libraries().unwrap();
    let work = &libraries.iter().find(|l| l.name == "Work").unwrap().id;
    assert_eq!(shown_urls(), [format!("readwyn://book/{work}/{copy}")]);
    // Without a way to show the app, the command fails and says why.
    let run = home.run(&["book", "open", &id]);
    assert_eq!(run.code, 1);
}

mod parking_lot_free {
    #[derive(Default)]
    pub struct Shown {
        pub urls: std::sync::Mutex<Vec<String>>,
    }
}

#[test]
fn the_counts_of_the_words_of_a_book_are_counted() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let counted = home.run(&["book", "count-words", &id]).json();
    assert!(counted["words"].as_u64().unwrap() > 10);
}

#[test]
fn the_health_of_a_library_has_its_counts() {
    let home = Home::new();
    home.add(&moby());
    let health = home.run(&["health"]).json();
    assert!(health["duplicate_count"].is_u64(), "{health}");
}

/// `calibre scan` gives each book of the calibre library, and whether the library of the
/// command has it already.
#[test]
fn the_calibre_scan_says_which_books_the_library_has() {
    let home = Home::new();
    let mut dune = ryn_fixtures::books::BookSpec::new("Dune", "Frank Herbert");
    dune.isbn = Some("9780441013593".into());
    home.add(&dune);
    let root = home.dir.path().join("Calibre Library");
    let books = ryn_fixtures::calibre::write_standard_library(&root);
    let scan = home
        .run(&["calibre", "scan", root.to_str().unwrap()])
        .json();
    assert_eq!(scan["books"], books.len());
    assert_eq!(scan["books_in_library"], 1);
    let list = scan["list"].as_array().unwrap();
    assert_eq!(list.len(), books.len());
    for book in list {
        let has = book["title"] == "Dune";
        assert_eq!(book["in_library"], has, "{book}");
    }
    let lines = home.run(&[
        "calibre",
        "scan",
        root.to_str().unwrap(),
        "--jsonl",
        "--fields",
        "title,in_library",
    ]);
    assert_eq!(lines.code, 0);
    assert_eq!(lines.stdout.lines().count(), books.len());
}

/// An import into a library with books would give each book of the calibre library a second
/// time.
#[test]
fn an_import_into_a_library_that_had_books_is_refused() {
    let home = Home::new();
    let root = home.dir.path().join("Calibre Library");
    let count = ryn_fixtures::calibre::write_standard_library(&root).len();
    let root = root.to_str().unwrap();
    let import = |to: &[&str]| home.run(&[&["import", "calibre", root], to].concat());
    let books = || {
        let list = home.run(&["books", "--library", "A", "--limit", "100"]);
        list.json()["books"].as_array().unwrap().len()
    };
    home.run(&["library", "create", "A"]).json();
    import(&["--into", "A"]).json();
    assert_eq!(books(), count);
    let again = import(&["--into", "A"]);
    assert_eq!(books(), count, "the books did not come in twice");
    assert_eq!(again.code, 2, "{}", again.stdout);
    let message = again.error()["error"]["message"].to_string();
    assert!(message.contains("--new-library"), "{message}");
}
