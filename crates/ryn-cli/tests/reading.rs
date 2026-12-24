mod common;

use std::io::ErrorKind;
use std::sync::Arc;

use common::{Home, moby, path, run_on};
use ryn_api::calls::*;
use ryn_api::{BookId, Level, LibraryId, PageStarts, ReadingPosition};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::MemorySecrets;
use ryn_fixtures::books::BookSpec;
use ryn_server::{LibraryLock, Server, ServerConfig};
use serde_json::json;

#[test]
fn the_contents_name_each_chapter_with_its_length() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let toc = home.run(&["book", "toc", &id]).json();
    let chapters = toc["chapters"].as_array().unwrap();
    assert!(chapters.len() >= 3, "{toc}");
    assert!(chapters.iter().all(|c| c["length"].as_u64().is_some()));
    let titles: Vec<&str> = toc["toc"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["title"].as_str().unwrap())
        .collect();
    assert_eq!(
        titles,
        vec!["Loomings", "The Carpet-Bag", "The Spouter-Inn"]
    );
    assert!(toc["toc"][0]["chapter"].as_u64().is_some());
}

#[test]
fn the_text_of_a_chapter_prints_as_markdown() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let toc = home.run(&["book", "toc", &id]).json();
    let first = toc["toc"][0]["chapter"].as_u64().unwrap().to_string();
    let run = home.run(&["book", "text", &id, "--chapter", &first]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("Call me Ishmael."), "{}", run.stdout);
    assert!(run.stdout.contains("I went to sea."), "{}", run.stdout);
    assert!(!run.stdout.contains("Carpet-Bag rested"), "{}", run.stdout);
    assert!(
        run.stdout.contains("Ishmael.\n\nSome years"),
        "{}",
        run.stdout
    );
}

#[test]
fn the_whole_text_holds_every_chapter_in_order() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let run = home.run(&["book", "text", &id, "--all"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let a = run.stdout.find("Call me Ishmael.").unwrap();
    let b = run.stdout.find("Carpet-Bag rested").unwrap();
    let c = run.stdout.find("whale of a painting").unwrap();
    assert!(a < b && b < c);
}

#[test]
fn the_text_of_a_listing_keeps_its_indentation() {
    let home = Home::new();
    let code = "    def f():\n        return 1\n\tpass";
    let id = home
        .add(&BookSpec {
            blocks: vec![(0, 1, format!("<pre>{code}\n</pre>"))],
            ..moby()
        })
        .to_string();
    let run = home.run(&["book", "text", &id, "--all"]);
    let fence = format!("\n\n```\n{code}\n```\n\n");
    assert!(run.stdout.contains(&fence), "{:?}", run.stdout);
    let run = home.run(&["book", "text", &id, "--all", "--format", "plain"]);
    let plain = format!("\n\n{code}\n\n");
    assert!(run.stdout.contains(&plain), "{:?}", run.stdout);
}

#[test]
fn the_text_needs_a_chapter_or_all() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let run = home.run(&["book", "text", &id]);
    assert_eq!(run.code, 2);
    let message = run.error()["error"]["message"].as_str().unwrap().to_owned();
    assert!(message.contains("book toc"), "{message}");
    let past = home.run(&["book", "text", &id, "--chapter", "99"]);
    assert_eq!(past.code, 2);
}

#[test]
fn the_text_as_json_wraps_each_chapter() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let text = home.run(&["book", "text", &id, "--all", "--json"]).json();
    let chapters = text["chapters"].as_array().unwrap();
    assert!(
        chapters
            .iter()
            .any(|c| c["text"].as_str().unwrap().contains("Ishmael"))
    );
    assert!(chapters[0]["index"].as_u64().is_some());
}

#[test]
fn reading_the_text_records_no_reading_time_and_no_position() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    home.run(&["book", "text", &id, "--all"]);
    home.run(&["book", "search", &id, "whale"]);
    let detail = home.run(&["book", "show", &id]).json();
    assert_eq!(detail["progress"], json!(null));
    assert_eq!(detail["status"], json!(null));
    assert!(detail["time_read_seconds"].is_null() || detail["time_read_seconds"] == 0);
}

#[test]
fn a_search_finds_each_match_with_its_context() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let found = home.run(&["book", "search", &id, "the"]).json();
    let matches = found["matches"].as_array().unwrap();
    assert!(matches.len() >= 3, "{found}");
    let first = &matches[0];
    assert!(first["chapter"].as_u64().is_some());
    assert!(first["text"].as_str().unwrap().eq_ignore_ascii_case("the"));
    assert!(first["before"].is_string() && first["after"].is_string());
    let limited = home
        .run(&["book", "search", &id, "the", "--limit", "1"])
        .json();
    assert_eq!(limited["matches"].as_array().unwrap().len(), 1);
    assert_eq!(limited["total"], found["total"]);
}

#[test]
fn a_search_prints_each_match_of_a_word_with_thousands_of_matches() {
    let home = Home::new();
    let mut spec = moby();
    spec.chapters = vec![vec!["the ".repeat(50); 50]; 2];
    spec.toc.clear();
    let id = home.add(&spec).to_string();
    let found = home
        .run(&["book", "search", &id, "the", "--limit", "5000"])
        .json();
    let matches = found["matches"].as_array().unwrap();
    assert_eq!((matches.len(), &found["total"]), (5000, &json!(5000)));
    assert!(matches.iter().all(|m| m["text"] == "the"));
    let percents: Vec<f64> = matches
        .iter()
        .map(|m| m["percent"].as_f64().unwrap())
        .collect();
    assert!(percents.is_sorted_by(|a, b| a < b), "{percents:?}");
}

#[test]
fn a_highlight_is_made_on_the_text_listed_edited_and_deleted() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let made = home
        .run(&[
            "highlight",
            "add",
            &id,
            "--text",
            "Call me Ishmael",
            "--color",
            "blue",
            "--note",
            "Famous opening",
        ])
        .json();
    assert_eq!(made["text"], "Call me Ishmael");
    assert_eq!(made["color"], "blue");
    assert_eq!(made["note"], "Famous opening");
    let hid = made["id"].as_str().unwrap().to_owned();

    let listed = home.run(&["highlights", "--book", &id]).json();
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["book"]["id"].as_u64().unwrap().to_string(), id);
    assert_eq!(listed[0]["highlights"][0]["id"], hid.as_str());

    let all = home.run(&["highlights"]).json();
    assert_eq!(all.as_array().unwrap().len(), 1);
    let found = home.run(&["highlights", "--search", "opening"]).json();
    assert_eq!(found.as_array().unwrap().len(), 1);
    let none = home
        .run(&["highlights", "--search", "nothing-like-this"])
        .json();
    assert_eq!(none, json!([]));

    home.run(&[
        "highlight",
        "edit",
        &id,
        &hid,
        "--color",
        "green",
        "--no-note",
    ])
    .json();
    let listed = home.run(&["highlights", "--book", &id]).json();
    assert_eq!(listed[0]["highlights"][0]["color"], "green");
    assert_eq!(listed[0]["highlights"][0]["note"], json!(null));

    home.run(&["highlight", "delete", &id, &hid]).json();
    assert_eq!(home.run(&["highlights", "--book", &id]).json(), json!([]));
}

#[test]
fn a_highlight_of_text_that_is_not_in_the_book_is_not_found() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let run = home.run(&["highlight", "add", &id, "--text", "Call me Ahab"]);
    assert_eq!(run.code, 3);
    assert_eq!(run.error()["error"]["kind"], "not-found");
}

#[test]
fn the_second_match_is_highlighted_with_occurrence() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let made = home
        .run(&[
            "highlight",
            "add",
            &id,
            "--text",
            "the",
            "--occurrence",
            "2",
        ])
        .json();
    let first = home.run(&["book", "search", &id, "the"]).json();
    let second = &first["matches"][1];
    assert_eq!(made["chapter_index"], second["chapter"]);
}

#[test]
fn the_highlights_of_a_book_export_as_markdown() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    home.run(&[
        "highlight",
        "add",
        &id,
        "--text",
        "Call me Ishmael",
        "--note",
        "Opening",
    ])
    .json();
    let run = home.run(&["highlights", "export", &id]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("Call me Ishmael"), "{}", run.stdout);
    assert!(run.stdout.contains("Opening"), "{}", run.stdout);
    let plain = home.run(&["highlights", "export", &id, "--format", "plain"]);
    assert!(plain.stdout.contains("Call me Ishmael"));
}

#[test]
fn an_export_gives_the_page_that_the_reader_kept_for_a_highlight() {
    let home = Home::new();
    let id = home.add(&moby());
    let library = home.core.libraries().unwrap()[0].id.clone();
    let made = home
        .run(&["highlight", "add", &id.to_string(), "--text", "Carpet-Bag"])
        .json();
    let chapter = made["chapter_index"].as_u64().unwrap() as usize;
    assert!(chapter > 0, "{made}");
    let reader = home.core.reader_book(&library, BookId(id)).unwrap();
    let chapters = (0..reader.chapter_lengths.len())
        .map(|c| {
            Some(if c < chapter {
                (0..40).collect()
            } else {
                vec![0]
            })
        })
        .collect();
    let starts = PageStarts {
        paths: reader.chapters,
        lengths: reader.chapter_lengths,
        chapters,
    };
    home.core
        .set_reader_page_starts(&library, BookId(id), &starts)
        .unwrap();
    let run = home.run(&["highlights", "export", &id.to_string()]);
    let page = format!("~p. {}\n", chapter * 40 + 1);
    assert!(run.stdout.contains(&page), "{page}{}", run.stdout);
}

#[test]
fn a_bookmark_is_added_listed_and_removed() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let made = home
        .run(&["bookmark", "add", &id, "--text", "Carpet-Bag rested"])
        .json();
    let bid = made["id"].as_str().unwrap().to_owned();
    let listed = home.run(&["bookmarks", &id]).json();
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["id"], bid.as_str());
    home.run(&["bookmark", "remove", &id, &bid]).json();
    assert_eq!(home.run(&["bookmarks", &id]).json(), json!([]));
}

#[test]
fn the_removal_of_a_missing_bookmark_is_not_found() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    home.run(&["bookmark", "add", &id, "--text", "Carpet-Bag rested"])
        .json();
    let run = home.run(&["bookmark", "remove", &id, "no-such-bookmark"]);
    assert_eq!(run.code, 3, "{}", run.stdout);
    assert!(run.stderr.contains("no-such-bookmark"), "{}", run.stderr);
    let left = home.run(&["bookmarks", &id]).json();
    assert_eq!(left.as_array().unwrap().len(), 1);
}

#[test]
fn a_word_is_saved_listed_and_removed() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    home.run(&["word", "save", "ishmael", "--book", &id]).json();
    let words = home.run(&["words"]).json();
    assert_eq!(words["total"], 1);
    assert_eq!(words["words"][0]["term"], "ishmael");
    assert_eq!(words["words"][0]["book"]["title"], "Moby-Dick");
    let found = home.run(&["words", "--search", "ishm"]).json();
    assert_eq!(found["total"], 1);
    home.run(&["word", "remove", "ishmael"]).json();
    assert_eq!(home.run(&["words"]).json()["total"], 0);
}

#[test]
fn a_word_of_a_missing_book_is_not_saved() {
    let home = Home::new();
    let missing = (home.add(&moby()) + 1).to_string();
    let run = home.run(&["word", "save", "ishmael", "--book", &missing]);
    assert_eq!(run.code, 3, "{}", run.stdout);
    assert_eq!(home.run(&["words"]).json()["total"], 0);
}

#[test]
fn the_removal_of_a_missing_word_is_not_found_and_removes_no_word() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    home.run(&["word", "save", "ishmael", "--book", &id]).json();
    home.run(&["word", "save", "whale", "--book", &id]).json();
    for args in [
        &["word", "remove", "ishmaell"][..],
        &["word", "remove", "ishmael", "ishmaell"],
    ] {
        let run = home.run(args);
        assert_eq!(run.code, 3, "{args:?}: {}", run.stdout);
        assert!(run.stderr.contains("“ishmaell”"), "{}", run.stderr);
        assert_eq!(home.run(&["words"]).json()["total"], 2, "{args:?}");
    }
    home.run(&["word", "remove", "Ishmael", "whale"]).json();
    assert_eq!(home.run(&["words"]).json()["total"], 0);
}

fn serve(home: &Home, port: u16) -> Arc<Server> {
    let support = &home.core.paths().app_support;
    ServerConfig {
        enabled: true,
        port,
        ..ServerConfig::default()
    }
    .save(support)
    .unwrap();
    let lock = LibraryLock::try_take(support).unwrap().unwrap();
    let clock = Arc::new(ryn_store::SystemClock);
    let server = Server::with_lock(home.core.clone(), clock, lock, "Computer".into()).unwrap();
    server.start().unwrap();
    server
}

fn client(home: &Home, server: &Arc<Server>, secrets: &Arc<MemorySecrets>) -> Client {
    let identity = Identity {
        mac_id: home.core.device_id().to_owned(),
        mac_name: "Computer".to_owned(),
    };
    let host = Host::InProcess(server.clone());
    let core = home.core.clone();
    Client::new(core, host, identity, secrets.clone(), Arc::new(NoAgent))
}

struct Paired {
    there: Home,
    server: Arc<Server>,
    port: u16,
    here: Home,
    own: Arc<Server>,
    secrets: Arc<MemorySecrets>,
    library: LibraryId,
    book: BookId,
}

impl Paired {
    fn new() -> Paired {
        let (there, here) = (Home::new(), Home::new());
        let book = BookId(there.add(&moby()));
        let library = there.core.libraries().unwrap()[0].id.clone();
        let (server, own) = (serve(&there, 0), serve(&here, 0));
        let secrets = Arc::new(MemorySecrets::default());
        let code = client(&there, &server, &secrets)
            .new_pairing_code(Level::Reading)
            .unwrap();
        let address = server.tcp_address().unwrap();
        let app = client(&here, &own, &secrets);
        app.connect_to(&address.to_string()).unwrap();
        app.pair_with_code(&code.code).unwrap();
        let paired = Paired {
            there,
            server,
            port: address.port(),
            here,
            own,
            secrets,
            library,
            book,
        };
        paired.run(&["offline", "add", &book.0.to_string()]);
        paired
    }

    fn client(&self) -> Client {
        client(&self.here, &self.own, &self.secrets)
    }

    fn run(&self, args: &[&str]) -> serde_json::Value {
        run_on(&self.client(), &ryn_cli::Env::default(), args).json()
    }

    fn come_back(&mut self) {
        self.server = serve(&self.there, self.port);
    }
}

#[test]
fn a_word_that_waited_for_another_computer_is_removed_when_it_is_back() {
    let mut paired = Paired::new();
    paired.server.release();
    let id = paired.book.0.to_string();
    paired.run(&["word", "save", "ishmael", "--book", &id]);
    paired.come_back();
    paired.run(&["word", "remove", "ishmael"]);
    assert_eq!(paired.there.run(&["words"]).json()["total"], 0);
}

#[test]
fn a_bookmark_that_waited_for_another_computer_is_removed_when_it_is_back() {
    let mut paired = Paired::new();
    paired.server.release();
    let app = paired.client();
    let chapters = app
        .open_reader(&paired.library, paired.book)
        .unwrap()
        .chapters;
    let place = ReadingPosition {
        chapter: chapters[1].clone(),
        offset: 0,
    };
    let mark = app
        .add_bookmark(&paired.library, paired.book, &place)
        .unwrap();
    drop(app);
    paired.come_back();
    let id = paired.book.0.to_string();
    paired.run(&["bookmark", "remove", &id, &mark.id]);
    let left = paired.there.run(&["bookmarks", &id]).json();
    assert_eq!(left, json!([]));
}

#[test]
fn a_command_does_not_call_the_library_empty_while_the_other_computer_is_away() {
    let paired = Paired::new();
    let id = paired.book.0.to_string();
    let there = &paired.there;
    there.run(&["shelf", "add", "Sea", &id]).json();
    assert_eq!(paired.run(&["shelves"])["shelves"][0]["name"], "Sea");
    paired.server.release();
    for args in [
        &["shelves"][..],
        &["facets"],
        &["facets", "authors"],
        &["shelf", "rename", "Sea", "Ocean"],
        &["smart-shelf", "show", "Soon"],
        &["services"],
    ] {
        let run = run_on(&paired.client(), &ryn_cli::Env::default(), args);
        assert_eq!(run.code, 4, "{args:?}: {}{}", run.stdout, run.stderr);
        assert_eq!(run.error()["error"]["kind"], "network", "{args:?}");
    }
    assert_eq!(paired.run(&["books"])["books"][0]["id"], paired.book.0);
}

#[test]
fn a_deleted_highlight_is_restored_from_the_output_of_the_deletion() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let made = home
        .run(&[
            "highlight",
            "add",
            &id,
            "--text",
            "Call me Ishmael",
            "--note",
            "Famous opening",
        ])
        .json();
    let hid = made["id"].as_str().unwrap().to_owned();
    let deleted = home.run(&["highlight", "delete", &id, &hid]).json();
    assert_eq!(deleted["deleted"]["id"], hid.as_str());
    assert_eq!(deleted["deleted"]["text"], "Call me Ishmael");
    assert!(deleted["deleted"]["anchor"].is_object(), "{deleted}");
    assert_eq!(home.run(&["highlights", "--book", &id]).json(), json!([]));

    let env = ryn_cli::Env {
        input: Some(deleted.to_string()),
        ..ryn_cli::Env::default()
    };
    let restored = home
        .run_with(&env, &["highlight", "restore", &id, "-"])
        .json();
    assert_eq!(restored["restored"]["id"], hid.as_str());
    let listed = home.run(&["highlights", "--book", &id]).json();
    assert_eq!(listed[0]["highlights"][0]["id"], hid.as_str());
    assert_eq!(listed[0]["highlights"][0]["note"], "Famous opening");

    assert_eq!(
        home.run(&["highlight", "delete", &id, "no-such-highlight"])
            .code,
        3
    );
    let env = ryn_cli::Env {
        input: Some("{\"text\": 3}".into()),
        ..ryn_cli::Env::default()
    };
    assert_eq!(
        home.run_with(&env, &["highlight", "restore", &id, "-"])
            .code,
        2
    );
}

#[test]
fn the_reading_position_goes_to_a_chapter_and_the_time_left_follows() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let before = home.run(&["book", "show", &id]).json();
    assert_eq!(before["time_left"], json!(null));

    let toc = home.run(&["book", "toc", &id]).json();
    let path = toc["chapters"][2]["path"].clone();
    let moved = home
        .run(&["book", "progress", &id, "--chapter", "2"])
        .json();
    assert_eq!(moved["chapter"], 2);
    assert_eq!(moved["chapter_path"], path);
    assert!(moved["progress"].as_f64().unwrap() > 0.0, "{moved}");

    let after = home.run(&["book", "show", &id]).json();
    assert!(after["time_left"].is_object(), "{after}");
    assert!(after["time_left"]["words_per_minute"].is_u64());

    let wrong = home.run(&["book", "progress", &id, "--chapter", "9"]);
    assert_eq!(wrong.code, 2);
    assert_eq!(home.run(&["book", "progress", &id]).code, 2);
}

fn last_error(stderr: &str) -> serde_json::Value {
    serde_json::from_str(stderr.lines().last().unwrap_or_default())
        .unwrap_or_else(|e| panic!("no JSON error ({e}): {stderr:?}"))
}

#[test]
fn an_export_that_cannot_be_written_is_an_error() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    home.run(&["highlight", "add", &id, "--text", "Call me Ishmael"])
        .json();
    for args in [&["highlights", "export", &id][..], &["books"]] {
        let run = home.run_without_output(ErrorKind::StorageFull, args);
        assert_eq!(run.code, 1, "{args:?}: {}", run.stderr);
        assert_eq!(last_error(&run.stderr)["error"]["kind"], "io", "{args:?}");
        let closed = home.run_without_output(ErrorKind::BrokenPipe, args);
        assert_eq!((closed.code, closed.stderr.as_str()), (0, ""), "{args:?}");
    }
}

#[test]
fn a_deleted_highlight_is_not_lost_with_the_output_of_the_deletion() {
    for kind in [ErrorKind::StorageFull, ErrorKind::BrokenPipe] {
        let home = Home::new();
        let id = home.add(&moby()).to_string();
        let made = home
            .run(&["highlight", "add", &id, "--text", "Call me Ishmael"])
            .json();
        let hid = made["id"].as_str().unwrap();
        let run = home.run_without_output(kind, &["highlight", "delete", &id, hid]);
        assert_eq!(run.code, 1, "{kind}: {}", run.stderr);
        assert_eq!(last_error(&run.stderr)["error"]["kind"], "io", "{kind}");

        let env = ryn_cli::Env {
            input: run.stderr.lines().next().map(str::to_owned),
            ..ryn_cli::Env::default()
        };
        home.run_with(&env, &["highlight", "restore", &id, "-"])
            .json();
        let listed = home.run(&["highlights", "--book", &id]).json();
        assert_eq!(listed[0]["highlights"][0]["id"], hid);
    }
}

fn add_book_with_terminal_codes(home: &Home) -> String {
    let mut files = ryn_fixtures::structure::files();
    let (_, chapter) = files
        .iter_mut()
        .find(|(name, _)| name.ends_with("chapter1.xhtml"))
        .unwrap();
    *chapter = b"<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>One</title></head>\
        <body><p>A&#x1B;]0;x&#x07;B</p><p>C\xC2\x9B2J&#x7F;D</p></body></html>"
        .to_vec();
    let file = home.dir.path().join("codes.epub");
    std::fs::write(&file, ryn_fixtures::structure::archive(files)).unwrap();
    let added = home.run(&["book", "add", path(&file)]).json();
    added["added"][0].to_string()
}

fn assert_no_control_characters(text: &str) {
    let found = text
        .chars()
        .find(|&c| c.is_control() && c != '\n' && c != '\t');
    assert_eq!(found, None, "{text:?}");
}

#[test]
fn sec_the_text_of_a_book_sends_no_control_character_to_the_terminal() {
    let home = Home::new();
    let id = add_book_with_terminal_codes(&home);
    for args in [
        &["book", "text", &id, "--chapter", "0"][..],
        &["book", "text", &id, "--chapter", "0", "--format", "plain"],
    ] {
        let run = home.run(args);
        assert_eq!(run.code, 0, "{}", run.stderr);
        assert_no_control_characters(&run.stdout);
        assert_eq!(run.stdout, "A]0;xB\n\nC2JD\n");
    }
}

#[test]
fn sec_json_escapes_each_control_character_of_a_book() {
    let home = Home::new();
    let id = add_book_with_terminal_codes(&home);
    let pretty = home.run(&["book", "text", &id, "--all", "--json", "--pretty"]);
    assert_no_control_characters(&pretty.stdout);
    assert_eq!(
        pretty.json()["chapters"][0]["text"],
        "A\u{1b}]0;x\u{7}B\n\nC\u{9b}2J\u{7f}D"
    );

    let text = "C\u{9b}2J\u{7f}D";
    home.run(&["highlight", "add", &id, "--text", text]).json();
    let lines = home.run(&["highlights", "--jsonl"]);
    assert_no_control_characters(&lines.stdout);
    assert_eq!(lines.json()["highlights"][0]["text"], text);

    let missing = home.run(&["books", "--library", "\u{9b}2J"]);
    assert_no_control_characters(&missing.stderr);
    let message = missing.error()["error"]["message"].to_string();
    assert!(message.contains("\u{9b}2J"), "{message:?}");
}

#[test]
fn a_service_command_gives_a_network_error_while_the_other_computer_is_away() {
    let paired = Paired::new();
    paired.server.release();
    for command in ["sync", "disconnect", "history"] {
        let args = ["service", command, "goodreads"];
        let run = run_on(&paired.client(), &ryn_cli::Env::default(), &args);
        assert_eq!(run.code, 4, "{command}: {}{}", run.stdout, run.stderr);
        assert_eq!(run.error()["error"]["kind"], "network", "{command}");
    }
}

#[test]
fn offline_clear_fails_and_keeps_the_copies_while_this_computer_shows_its_own_libraries() {
    let paired = Paired::new();
    paired.run(&["connect", "--this-computer"]);
    let clear = ["offline", "clear", "--yes"];
    let env = ryn_cli::Env::default();
    let failed = run_on(&paired.client(), &env, &clear);
    assert_eq!(failed.code, 1, "{}", failed.stdout);
    assert_eq!(failed.error()["error"]["kind"], "invalid");

    let address = format!("127.0.0.1:{}", paired.port);
    paired.run(&["connect", &address, "--yes"]);
    assert_eq!(
        paired.run(&["offline"])["books"],
        json!([paired.book.0]),
        "the failed clear removed the copy"
    );
    assert_eq!(paired.run(&clear)["all_libraries"]["books"], 0);
    assert_eq!(paired.run(&["offline"])["books"], json!([]));
}
