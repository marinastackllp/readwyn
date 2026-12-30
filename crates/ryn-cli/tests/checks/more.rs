use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::common::{Home, moby, path};
use ryn_api::calls::{BookCalls, DetailCalls, LibraryCalls, PartialBackend};
use ryn_api::{
    ApiResult, AudiobookState, BookDetail, BookEdit, BookId, Connection, EditReport, Level,
    LibraryId, LibraryInfo, Target, VoiceOption, VoiceQuality,
};
use ryn_fixtures::books::cbz_sized;
use serde_json::json;

fn add_comic(home: &Home) -> (String, Vec<u8>) {
    let file = home.dir.path().join("lantern.cbz");
    let comic = cbz_sized("The Lantern Keeper", "A. Writer", 4, 40, 60);
    std::fs::write(&file, &comic).unwrap();
    let added = home.run(&["book", "add", path(&file)]).json();
    (added["added"][0].to_string(), comic)
}

#[test]
fn the_pages_of_a_comic_are_listed_and_a_page_is_written_to_a_file() {
    let home = Home::new();
    let (comic, file) = add_comic(&home);
    let pages = home.run(&["comic", "pages", &comic]).json();
    assert_eq!(pages["count"], 4);
    for (index, page) in pages["pages"].as_array().unwrap().iter().enumerate() {
        assert_eq!(page["page"], index);
        assert_eq!((&page["width"], &page["height"]), (&json!(40), &json!(60)));
    }

    let out = home.dir.path().join("page-2.img");
    let written = home
        .run(&["comic", "page", &comic, "2", "--out", path(&out)])
        .json();
    assert_eq!(written["page"], 2);
    assert_eq!(written["path"], json!(out));
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(written["bytes"], bytes.len());
    assert_eq!(written["format"], "jpg");
    // The first page is page 0, and the archive stores its pages without compression.
    let name = file.windows(7).position(|name| name == b"003.jpg").unwrap();
    assert!(file[name + 7..].starts_with(&bytes));

    let raw = home.run(&["comic", "page", &comic, "2", "--out", "-"]);
    assert_eq!(raw.code, 0, "{}", raw.stderr);
    assert_eq!(raw.bytes, bytes);

    assert_eq!(
        home.run(&["comic", "page", &comic, "4", "--out", "-"]).code,
        2
    );
    assert_eq!(home.run(&["comic", "page", &comic, "1"]).code, 2);
}

#[test]
fn the_text_of_a_comic_is_a_usage_error_that_names_comic_page() {
    let home = Home::new();
    let (comic, _) = add_comic(&home);
    let run = home.run(&["book", "text", &comic, "--all"]);
    assert_eq!(run.code, 2);
    let message = run.error()["error"]["message"].as_str().unwrap().to_owned();
    assert!(message.contains("comic page"), "{message}");
    assert_eq!(home.run(&["book", "search", &comic, "lantern"]).code, 2);
    let book = home.add(&moby()).to_string();
    assert_eq!(home.run(&["comic", "pages", &book]).code, 2);
}

#[test]
fn a_book_is_split_at_the_entries_of_its_outline() {
    let home = Home::new();
    let book = home.add(&moby()).to_string();
    let outline = home.run(&["book", "split", &book]).json();
    let entries: Vec<String> = outline["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["splittable"] == true)
        .map(|e| e["entry"].to_string())
        .collect();
    assert!(entries.len() >= 2, "{outline}");
    let mut args = vec!["book", "split", book.as_str()];
    for entry in &entries {
        args.push("--part");
        args.push(entry);
    }
    let preview = home.run(&args).json();
    assert_eq!(preview["applied"], false);
    assert_eq!(preview["parts"][0]["title"], "Loomings");
    assert_eq!(home.run(&["books"]).json()["total"], 1);

    args.push("--apply");
    let split = home.run(&args).json();
    assert_eq!(
        split["books"].as_array().unwrap().len(),
        entries.len(),
        "{split}"
    );
    assert_eq!(home.run(&["books"]).json()["total"], 1 + entries.len());
    assert_eq!(home.run(&["book", "split", &book, "--apply"]).code, 2);
    assert_eq!(home.run(&["book", "split", &book, "--part", "99"]).code, 2);
}

#[test]
fn a_library_of_epub_books_converts_nothing() {
    let home = Home::new();
    home.add(&moby());
    let converted = home.run(&["library", "convert"]).json();
    assert_eq!(converted["converted"], json!([]));
    assert_eq!(converted["failed"], json!([]));
}

#[test]
fn the_audiobook_of_a_book_has_its_state() {
    let home = Home::new();
    let book = home.add(&moby()).to_string();
    let state = home.run(&["audiobook", &book]).json();
    assert!(state["audiobook"]["none"].is_object(), "{state}");
    assert_eq!(home.run(&["audiobook", "remove", &book]).code, 2);
}

struct OneVoice {
    home: Home,
    level: Level,
    created: AtomicUsize,
}

impl PartialBackend for OneVoice {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection {
            target: Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            level: Some(self.level),
            ..Connection::this_mac("Study")
        })
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        self.home.core.libraries()
    }

    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        self.home.core.book(library, book)
    }

    fn edit_details(
        &self,
        library: &LibraryId,
        book: BookId,
        edit: &BookEdit,
    ) -> ApiResult<EditReport> {
        self.home.core.edit_details(library, book, edit)
    }

    fn audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<AudiobookState> {
        let heart = VoiceOption {
            id: "natural-heart".into(),
            name: "Heart".into(),
            tag: "en-US".into(),
            accent: "American".into(),
            quality: VoiceQuality::Natural,
            pack: "natural".into(),
            ready: true,
            prepares_ahead: true,
            min_words: 0,
        };
        Ok(AudiobookState::None {
            voice: Some(heart.clone()),
            voices: vec![heart],
            automatic: true,
            kept: None,
        })
    }

    fn create_audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.created.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

struct InWork {
    of: OneVoice,
    in_voice: &'static str,
}

impl PartialBackend for InWork {
    fn connection(&self) -> ApiResult<Connection> {
        PartialBackend::connection(&self.of)
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        PartialBackend::libraries(&self.of)
    }

    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        PartialBackend::book(&self.of, library, book)
    }

    fn stop_audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        panic!("the run stops before another one can take its place");
    }

    fn audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<AudiobookState> {
        let AudiobookState::None { voice, .. } =
            PartialBackend::audiobook(&self.of, library, book)?
        else {
            panic!("a book without an audiobook");
        };
        Ok(AudiobookState::Creating {
            percent: 40,
            seconds_left: None,
            voice_id: self.in_voice.to_owned(),
            voice,
            automatic: false,
        })
    }
}

#[test]
fn a_creation_in_the_background_starts_unless_a_run_in_the_voice_of_the_book_works() {
    for (in_voice, starts) in [("natural-heart", 0), ("standard-cori", 1)] {
        for limit in [&["--no-wait"][..], &["--timeout", "1"]] {
            let home = Home::new();
            let book = home.add(&moby()).to_string();
            let of = OneVoice {
                home,
                level: Level::Admin,
                created: AtomicUsize::new(0),
            };
            let started = Arc::new(AtomicUsize::new(0));
            let seen = started.clone();
            let env = ryn_cli::Env {
                start: Some(Box::new(move |_: &[&str]| {
                    seen.fetch_add(1, Ordering::SeqCst);
                    Err(ryn_api::ApiError::other("not started".to_owned()))
                })),
                ..ryn_cli::Env::default()
            };
            let args = [&["audiobook", "create", &book][..], limit].concat();
            common::run_on(&InWork { of, in_voice }, &env, &args);
            assert_eq!(
                started.load(Ordering::SeqCst),
                starts,
                "{in_voice} {limit:?}"
            );
        }
    }
}

#[test]
fn an_audiobook_of_a_narrated_book_makes_its_voice_the_voice_of_the_book() {
    use ryn_fixtures::narration::{self, Voice};
    let narration = narration::epub(&Voice::Tone).unwrap();
    for (narrated, level, chosen) in [
        (true, Level::Admin, Some("natural-heart")),
        (true, Level::Reading, None),
        (false, Level::Admin, None),
    ] {
        let home = Home::new();
        let book = if narrated {
            let file = home.dir.path().join("night-crossing.epub");
            std::fs::write(&file, &narration).unwrap();
            let added = home.run(&["book", "add", path(&file)]).json();
            added["added"][0].as_u64().unwrap()
        } else {
            home.add(&moby())
        };
        let backend = OneVoice {
            home,
            level,
            created: AtomicUsize::new(0),
        };
        let args = ["audiobook", "create", &book.to_string(), "--no-wait"];
        let run = common::run_on(&backend, &ryn_cli::Env::default(), &args);
        assert_eq!(run.code, 0, "{}", run.stderr);
        assert_eq!(backend.created.load(Ordering::SeqCst), 1);
        let core = &backend.home.core;
        let library = &core.libraries().unwrap()[0].id;
        let voice = core.book(library, BookId(book)).unwrap().voice;
        assert_eq!(voice.chosen.as_deref(), chosen, "{narrated} {level:?}");
    }
}

#[test]
fn the_dictionaries_are_listed_and_a_missing_one_is_not_found() {
    let home = Home::with_dictionaries(ryn_dict::Dictionaries::new(vec![Arc::new(EachWord)]));
    let list = home.run(&["dictionaries"]).json();
    assert_eq!(list[0]["name"], "Each word", "{list}");
    for args in [
        &["dictionary", "download", "No Such Dictionary"][..],
        &["dictionary", "remove", "No Such Dictionary", "--yes"],
        &["dictionary", "order", "No Such Dictionary"],
    ] {
        assert_eq!(home.run(args).code, 3, "{args:?}");
    }
    let define = Home::new().run(&["define", "zzqxvw"]);
    assert_eq!(define.code, 3);
    let message = define.error()["error"]["message"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(message.contains("dictionary download"), "{message}");
}

struct EachWord;

impl ryn_dict::Lexicon for EachWord {
    fn name(&self) -> &str {
        "Each word"
    }

    fn term_at(&self, text: &str, _: usize) -> Option<std::ops::Range<usize>> {
        (!text.contains(' ')).then(|| 0..text.chars().count())
    }

    fn definition(&self, term: &str) -> Option<String> {
        (!term.contains(' ')).then(|| format!("{term} | tɜːm | noun a word."))
    }
}

#[test]
fn define_looks_up_the_given_word_of_the_context() {
    let home = Home::with_dictionaries(ryn_dict::Dictionaries::new(vec![Arc::new(EachWord)]));
    for (word, context, expected) in [
        ("he", "The man said he left", "he"),
        ("in", "The king was in the hall", "in"),
        ("HE", "The man said he left", "he"),
        ("well", "A swell by a well-known well", "well"),
        ("her", "The ot\u{AD}her man saw her", "her"),
        ("wonder", "The won\u{AD}der", "wonder"),
        ("well", "A swell by a well-known inn", "well-known"),
        ("kin", "The king", "king"),
    ] {
        let found = home.run(&["define", word, "--context", context]).json();
        let reading = &found["readings"][0];
        assert_eq!(reading["text"], expected, "{word} in {context:?}: {found}");
        assert!(reading["entry"].is_object(), "{found}");
    }
    let missing = home.run(&["define", "whale", "--context", "The king"]);
    assert_eq!(missing.code, 2, "{}", missing.stdout);
}

#[test]
fn the_computers_of_the_server_are_listed_and_a_missing_request_is_not_found() {
    let home = Home::new();
    let computers = home.run(&["computers"]).json();
    assert_eq!(computers["macs"], json!([]));
    assert_eq!(computers["requests"], json!([]));
    for args in [
        &["computer", "allow", "nothing"][..],
        &["computer", "deny", "nothing"],
        &["computer", "level", "nothing", "admin"],
        &["computer", "remove", "nothing", "--yes"],
    ] {
        assert_eq!(home.run(args).code, 3, "{args:?}");
    }
    assert_eq!(
        home.run(&["computer", "allow", "x", "--level", "boss"])
            .code,
        2
    );
}

#[test]
fn another_computer_needs_its_address_and_yes() {
    let home = Home::new();
    assert_eq!(home.run(&["connect"]).code, 2);
    assert_eq!(home.run(&["connect", "mac-b.local:47313"]).code, 2);
    assert_eq!(
        home.run(&["connect", "mac-b.local:47313", "--this-computer"])
            .code,
        2
    );
    assert_eq!(home.run(&["server", "forget", "abc"]).code, 2);
}

#[test]
fn the_offline_books_are_listed_and_cleared_with_yes() {
    let home = Home::new();
    let offline = home.run(&["offline"]).json();
    assert_eq!(offline["books"], json!([]));
    assert_eq!(home.run(&["offline", "clear"]).code, 2);
}
