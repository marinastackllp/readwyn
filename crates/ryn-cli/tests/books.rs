//! The libraries, the books, their details, their reading status, and the shelves through
//! `readwyn-cli`.

mod common;

use std::sync::Mutex;

use common::{Home, moby, path};
use ryn_api::calls::*;
use ryn_api::{
    ApiResult, BookDetail, BookEdit, BookId, BooksEdit, BooksEditReport, EditReport, LibraryId,
    LibraryInfo, NamesChange,
};
use ryn_core::Core;
use ryn_fixtures::books::BookSpec;
use serde_json::json;

#[test]
fn a_new_home_lists_its_one_library() {
    let home = Home::new();
    let libraries = home.run(&["libraries"]).json();
    let list = libraries.as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["books"], 0);
    assert!(list[0]["id"].is_string());
    assert!(list[0]["name"].is_string());
}

#[test]
fn a_library_is_created_renamed_and_deleted() {
    let home = Home::new();
    let made = home.run(&["library", "create", "Work"]).json();
    assert_eq!(made["name"], "Work");
    let renamed = home.run(&["library", "rename", "Work", "Study"]).json();
    assert_eq!(renamed["name"], "Study");
    assert_eq!(renamed["id"], made["id"]);
    // A deletion needs --yes: an agent states that it means it.
    let refused = home.run(&["library", "delete", "Study"]);
    assert_eq!(refused.code, 2);
    assert_eq!(refused.error()["error"]["kind"], "usage");
    home.run(&["library", "delete", "Study", "--yes"]).json();
    let names: Vec<String> = home
        .run(&["libraries"])
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["name"].as_str().unwrap().to_owned())
        .collect();
    assert!(!names.contains(&"Study".to_owned()));
}

#[test]
fn an_added_book_shows_in_the_list_and_in_its_details() {
    let home = Home::new();
    let id = home.add(&moby());
    let books = home.run(&["books"]).json();
    let rows = books["books"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], id);
    assert_eq!(rows[0]["title"], "Moby-Dick");
    assert_eq!(rows[0]["authors"], json!(["Herman Melville"]));
    assert_eq!(books["total"], 1);

    let detail = home.run(&["book", "show", &id.to_string()]).json();
    assert_eq!(detail["title"], "Moby-Dick");
    assert_eq!(detail["formats"], json!(["epub"]));
    assert!(detail["files"][0]["path"].is_string());
}

#[test]
fn the_same_file_twice_is_a_duplicate() {
    let home = Home::new();
    let file = home.book_file(&moby());
    home.run(&["book", "add", path(&file)]).json();
    let again = home.run(&["book", "add", path(&file)]).json();
    assert_eq!(again["added"], json!([]));
    assert_eq!(again["duplicates"].as_array().unwrap().len(), 1);
}

#[test]
fn the_list_filters_by_text_status_and_shelf() {
    let home = Home::new();
    let moby = home.add(&moby());
    let emma = home.add(&BookSpec::new("Emma", "Jane Austen"));
    home.run(&["book", "status", &emma.to_string(), "next-up"])
        .json();
    home.run(&["shelf", "add", "Classics", &moby.to_string()])
        .json();

    let ids = |args: &[&str]| -> Vec<u64> {
        let mut all = vec!["books"];
        all.extend_from_slice(args);
        home.run(&all).json()["books"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["id"].as_u64().unwrap())
            .collect()
    };
    assert_eq!(ids(&["--search", "austen"]), vec![emma]);
    assert_eq!(ids(&["--status", "next-up"]), vec![emma]);
    assert_eq!(ids(&["--status", "none"]), vec![moby]);
    assert_eq!(ids(&["--shelf", "Classics"]), vec![moby]);
    assert_eq!(ids(&["--sort", "title"]), vec![emma, moby]);
    assert_eq!(ids(&["--sort", "title", "--desc"]), vec![moby, emma]);
    assert_eq!(ids(&["--sort", "title", "--limit", "1"]), vec![emma]);
    assert_eq!(ids(&["--sort", "title", "--offset", "1"]), vec![moby]);
}

#[test]
fn a_status_is_read_set_and_cleared() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    assert_eq!(
        home.run(&["book", "status", &id]).json()["status"],
        json!(null)
    );
    let set = home
        .run(&["book", "status", &id, "currently-reading"])
        .json();
    assert_eq!(set["status"], "currently-reading");
    assert_eq!(
        home.run(&["book", "show", &id]).json()["status"],
        "currently-reading"
    );
    home.run(&["book", "status", &id, "none"]).json();
    assert_eq!(
        home.run(&["book", "show", &id]).json()["status"],
        json!(null)
    );
    let wrong = home.run(&["book", "status", &id, "finished"]);
    assert_eq!(wrong.code, 2);
    let message = wrong.error()["error"]["message"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(message.contains("currently-reading"), "{message}");
}

#[test]
fn a_rating_and_a_review_are_set() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    home.run(&["book", "rate", &id, "4.5"]).json();
    home.run(&["book", "review", &id, "A whale of a book."])
        .json();
    let detail = home.run(&["book", "show", &id]).json();
    assert_eq!(detail["stars"], 4.5);
    assert_eq!(detail["review"], "A whale of a book.");
    home.run(&["book", "rate", &id, "none"]).json();
    home.run(&["book", "review", &id, "--clear"]).json();
    let detail = home.run(&["book", "show", &id]).json();
    assert_eq!(detail["stars"], json!(null));
    assert_eq!(detail["review"], json!(null));
    assert_eq!(home.run(&["book", "rate", &id, "6"]).code, 2);
}

#[test]
fn the_details_of_a_book_are_edited() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let report = home
        .run(&[
            "book",
            "edit",
            &id,
            "--title",
            "Moby Dick",
            "--author",
            "Herman Melville",
            "--author",
            "A. Editor",
            "--series",
            "Sea Stories",
            "--series-index",
            "2",
            "--tag",
            "whales",
            "--tag",
            "sea",
            "--publisher",
            "Harper",
            "--description",
            "A long voyage.",
        ])
        .json();
    assert!(
        report["changed"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f == "title")
    );
    let detail = home.run(&["book", "show", &id]).json();
    assert_eq!(detail["title"], "Moby Dick");
    assert_eq!(detail["authors"], json!(["Herman Melville", "A. Editor"]));
    assert_eq!(
        detail["series"],
        json!({"name": "Sea Stories", "index": 2.0})
    );
    assert_eq!(detail["tags"], json!(["whales", "sea"]));
    assert_eq!(detail["publisher"], "Harper");
    assert_eq!(detail["description"], "A long voyage.");

    home.run(&["book", "edit", &id, "--no-series"]).json();
    assert_eq!(
        home.run(&["book", "show", &id]).json()["series"],
        json!(null)
    );
    // An edit without a change is a usage error, not a silent success.
    assert_eq!(home.run(&["book", "edit", &id]).code, 2);
}

#[test]
fn a_removal_needs_yes_and_removes_every_book_named() {
    let home = Home::new();
    let a = home.add(&moby()).to_string();
    let b = home.add(&BookSpec::new("Emma", "Jane Austen")).to_string();
    assert_eq!(home.run(&["book", "remove", &a, &b]).code, 2);
    home.run(&["book", "remove", &a, &b, "--yes"]).json();
    assert_eq!(home.run(&["books"]).json()["total"], 0);
}

#[test]
fn a_book_that_is_not_there_is_not_found() {
    let home = Home::new();
    let run = home.run(&["book", "show", "999"]);
    assert_eq!(run.code, 3);
    assert_eq!(run.error()["error"]["kind"], "not-found");
    let run = home.run(&["book", "show", "Moby"]);
    assert_eq!(run.code, 2);
    let message = run.error()["error"]["message"].as_str().unwrap().to_owned();
    assert!(message.contains("books --search"), "{message}");
}

#[test]
fn shelves_list_rename_and_delete() {
    let home = Home::new();
    let a = home.add(&moby()).to_string();
    let b = home.add(&BookSpec::new("Emma", "Jane Austen")).to_string();
    home.run(&["shelf", "add", "Classics", &a, &b]).json();
    let shelves = home.run(&["shelves"]).json();
    assert_eq!(
        shelves["shelves"],
        json!([{"name": "Classics", "books": 2}])
    );
    home.run(&["shelf", "remove", "Classics", &b]).json();
    home.run(&["shelf", "rename", "Classics", "Old"]).json();
    assert_eq!(
        home.run(&["shelves"]).json()["shelves"],
        json!([{"name": "Old", "books": 1}])
    );
    assert_eq!(home.run(&["shelf", "delete", "Old"]).code, 2);
    home.run(&["shelf", "delete", "Old", "--yes"]).json();
    assert_eq!(home.run(&["shelves"]).json()["shelves"], json!([]));
}

#[test]
fn the_facets_count_authors_and_series() {
    let home = Home::new();
    let mut spec = moby();
    spec.series = Some(("Sea".to_owned(), 1.0));
    home.add(&spec);
    let facets = home.run(&["facets"]).json();
    assert_eq!(
        facets["authors"],
        json!([{"value": "Herman Melville", "books": 1}])
    );
    assert_eq!(facets["series"], json!([{"value": "Sea", "books": 1}]));
    let authors = home.run(&["facets", "authors"]).json();
    assert_eq!(authors, json!([{"value": "Herman Melville", "books": 1}]));
}

#[test]
fn the_library_option_chooses_the_library_by_name_or_id() {
    let home = Home::new();
    let work = home.run(&["library", "create", "Work"]).json();
    let file = home.book_file(&moby());
    home.run(&["--library", "Work", "book", "add", path(&file)])
        .json();
    assert_eq!(home.run(&["books"]).json()["total"], 0);
    assert_eq!(home.run(&["books", "--library", "work"]).json()["total"], 1);
    let id = work["id"].as_str().unwrap();
    assert_eq!(home.run(&["books", "-l", id]).json()["total"], 1);
    let env = ryn_cli::Env {
        library: Some("Work".to_owned()),
        ..ryn_cli::Env::default()
    };
    assert_eq!(home.run_with(&env, &["books"]).json()["total"], 1);
    let missing = home.run(&["books", "--library", "Nope"]);
    assert_eq!(missing.code, 3);
    assert_eq!(missing.error()["error"]["kind"], "not-found");
}

#[test]
fn the_progress_of_a_book_is_recorded() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    home.run(&["book", "progress", &id, "42"]).json();
    let detail = home.run(&["book", "show", &id]).json();
    assert_eq!(detail["progress"], 42.0);
    assert_eq!(home.run(&["book", "progress", &id, "142"]).code, 2);
}

#[test]
fn the_file_of_a_book_is_its_path() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let file = home.run(&["book", "file", &id]).json();
    let path = std::path::PathBuf::from(file["path"].as_str().unwrap());
    assert!(path.exists(), "{}", path.display());
}

#[test]
fn fields_keep_some_keys_of_each_book() {
    let home = Home::new();
    let moby = home.add(&moby());
    let books = home.run(&["books", "--fields", "id,title"]).json();
    assert_eq!(
        books["books"],
        json!([{ "id": moby, "title": "Moby-Dick" }])
    );
    assert_eq!(books["total"], 1);
    let run = home.run(&["books", "--fields", "id,colour"]);
    assert_eq!(run.code, 2);
    let message = run.error()["error"]["message"].as_str().unwrap().to_owned();
    assert!(
        message.contains("colour") && message.contains("title"),
        "{message}"
    );
}

#[test]
fn jsonl_prints_each_item_on_its_own_line() {
    let home = Home::new();
    let moby = home.add(&moby());
    let emma = home.add(&BookSpec::new("Emma", "Jane Austen"));
    let run = home.run(&["books", "--jsonl", "--fields", "id", "--sort", "title"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<serde_json::Value> = run
        .stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines, [json!({ "id": emma }), json!({ "id": moby })]);
    // An empty list prints nothing.
    let none = home.run(&["books", "--search", "nothing like it", "--jsonl"]);
    assert_eq!((none.code, none.stdout.as_str()), (0, ""));
    // The shelves print the shelves, then the smart shelves.
    home.run(&["shelf", "add", "Classics", &moby.to_string()])
        .json();
    let shelves = home.run(&["shelves", "--jsonl"]);
    assert_eq!(shelves.stdout.lines().count(), 1, "{}", shelves.stdout);
}

/// Three books by different authors, by ID.
fn three(home: &Home) -> [u64; 3] {
    [
        home.add(&moby()),
        home.add(&BookSpec::new("Emma", "Jane Austen")),
        home.add(&BookSpec::new("Persuasion", "Jane Austen")),
    ]
}

fn with_input(text: &str) -> ryn_cli::Env {
    ryn_cli::Env {
        input: Some(text.to_owned()),
        ..ryn_cli::Env::default()
    }
}

#[test]
fn a_status_is_set_on_many_books_in_one_command() {
    let home = Home::new();
    let [a, b, c] = three(&home);
    let (a, b, c) = (a.to_string(), b.to_string(), c.to_string());
    let set = home.run(&["book", "status", &a, &b, "read"]).json();
    assert_eq!(
        set,
        json!([
            { "book": a.parse::<u64>().unwrap(), "status": "read" },
            { "book": b.parse::<u64>().unwrap(), "status": "read" },
        ])
    );
    let shown = home.run(&["book", "status", &a, &b, &c]).json();
    assert_eq!(shown[2]["status"], json!(null));
    // A single book keeps its answer.
    assert_eq!(
        home.run(&["book", "status", &c]).json()["status"],
        json!(null)
    );
    // A status without a book is a usage error.
    assert_eq!(home.run(&["book", "status", "read"]).code, 2);
}

#[test]
fn the_ids_come_from_the_standard_input_in_each_form() {
    let home = Home::new();
    let [a, b, c] = three(&home);
    let lines = format!("{a}\n{b}\n");
    home.run_with(&with_input(&lines), &["book", "status", "-", "to-read"])
        .json();
    let array = format!("[{c}]");
    home.run_with(&with_input(&array), &["book", "status", "-", "next-up"])
        .json();
    let statuses = home.run(&["facets", "statuses"]).json();
    assert!(
        statuses.to_string().contains("to-read") && statuses.to_string().contains("next-up"),
        "{statuses}"
    );
    // The output of `--jsonl` goes into a command that takes `-`.
    let listed = home.run(&["books", "--status", "to-read", "--jsonl"]);
    let read = home
        .run_with(
            &with_input(&listed.stdout),
            &["book", "status", "-", "read"],
        )
        .json();
    assert_eq!(read.as_array().unwrap().len(), 2, "{read}");
    // An input without an ID is a usage error.
    let none = home.run_with(
        &with_input("{\"title\":\"x\"}\n"),
        &["book", "status", "-", "read"],
    );
    assert_eq!(none.code, 2);
    let empty = home.run_with(&with_input(""), &["book", "status", "-", "read"]);
    assert_eq!(empty.code, 2);
}

#[test]
fn many_books_are_rated_and_their_progress_recorded() {
    let home = Home::new();
    let [a, b, _] = three(&home);
    let (a, b) = (a.to_string(), b.to_string());
    let rated = home.run(&["book", "rate", &a, &b, "4.5"]).json();
    assert_eq!(rated[1]["stars"], 4.5);
    let progress = home.run(&["book", "progress", &a, &b, "40"]).json();
    assert_eq!(progress[0]["progress"], 40.0);
    assert_eq!(home.run(&["book", "show", &b]).json()["progress"], 40.0);
}

#[test]
fn many_books_are_edited_in_one_write() {
    let home = Home::new();
    let [a, b, c] = three(&home);
    let (a, b, c) = (a.to_string(), b.to_string(), c.to_string());
    let edited = home
        .run(&[
            "book",
            "edit",
            &b,
            &c,
            "--series",
            "Austen",
            "--series-index",
            "1",
            "--add-tag",
            "classic",
        ])
        .json();
    assert_eq!(edited["books_changed"], 2, "{edited}");
    let emma = home.run(&["book", "show", &b]).json();
    let persuasion = home.run(&["book", "show", &c]).json();
    assert_eq!(emma["series"], json!({ "name": "Austen", "index": 1.0 }));
    assert_eq!(
        persuasion["series"],
        json!({ "name": "Austen", "index": 2.0 })
    );
    assert_eq!(persuasion["tags"], json!(["classic"]));
    // A title fits one book only.
    let run = home.run(&["book", "edit", &a, &b, "--title", "Same"]);
    assert_eq!(run.code, 2);
    assert!(run.stderr.contains("--title"), "{}", run.stderr);
    // One book takes an add and a remove too.
    home.run(&[
        "book",
        "edit",
        &a,
        "--add-tag",
        "sea",
        "--title",
        "Moby Dick",
    ])
    .json();
    home.run(&["book", "edit", &b, "--remove-tag", "classic"])
        .json();
    assert_eq!(
        home.run(&["book", "show", &a]).json()["tags"],
        json!(["sea"])
    );
    assert_eq!(home.run(&["book", "show", &b]).json()["tags"], json!([]));
    // A replace and an add of the same list are a usage error.
    let both = home.run(&["book", "edit", &a, "--tag", "x", "--add-tag", "y"]);
    assert_eq!(both.code, 2);
}

/// `--spoilers` and `--no-spoilers` mark the review, with a text or alone.
#[test]
fn a_review_is_marked_as_a_spoiler_and_unmarked() {
    let home = Home::new();
    let id = home.add(&moby()).to_string();
    let set = home
        .run(&["book", "review", &id, "The whale wins.", "--spoilers"])
        .json();
    assert_eq!(set["review"], "The whale wins.");
    assert_eq!(set["spoilers"], true);
    let shown = home.run(&["book", "show", &id]).json();
    assert_eq!(shown["review_spoilers"], true);

    let unmarked = home.run(&["book", "review", &id, "--no-spoilers"]).json();
    assert_eq!(unmarked["spoilers"], false);
    assert!(unmarked.get("review").is_none(), "{unmarked}");
    let shown = home.run(&["book", "show", &id]).json();
    assert_eq!(shown["review_spoilers"], false);
    assert_eq!(shown["review"], "The whale wins.");

    let both = home.run(&["book", "review", &id, "--spoilers", "--no-spoilers"]);
    assert_eq!(both.code, 2);
    assert_eq!(home.run(&["book", "review", &id]).code, 2);
}

/// `--series` without `--series-index` keeps the number of the book in its series.
#[test]
fn a_new_series_name_keeps_the_number_of_the_book() {
    let home = Home::new();
    let mut spec = moby();
    spec.series = Some(("Sea".to_owned(), 3.0));
    let id = home.add(&spec).to_string();
    let series = || home.run(&["book", "show", &id]).json()["series"].clone();

    let edited = home.run(&["book", "edit", &id, "--series", "Sea Stories"]);
    assert_eq!(edited.json()["changed"], json!(["series"]));
    assert_eq!(series(), json!({ "name": "Sea Stories", "index": 3.0 }));
    let same = home.run(&["book", "edit", &id, "--series", "Sea Stories"]);
    assert_eq!(same.json()["changed"], json!([]));

    // A new number alone keeps the name, and a book without a series starts at 1.
    home.run(&["book", "edit", &id, "--series-index", "4"])
        .json();
    assert_eq!(series(), json!({ "name": "Sea Stories", "index": 4.0 }));
    home.run(&["book", "edit", &id, "--no-series"]).json();
    let no_series = home.run(&["book", "edit", &id, "--series-index", "2"]);
    assert_eq!(no_series.code, 2);
    home.run(&["book", "edit", &id, "--series", "Sea"]).json();
    assert_eq!(series(), json!({ "name": "Sea", "index": 1.0 }));
}

/// The core of a home on which another command or the app window makes one edit, once: after
/// the command read the book, or else before the first write of the command.
struct Shared<'a> {
    core: &'a Core,
    other: Mutex<Option<BooksEdit>>,
}

impl Shared<'_> {
    fn other_edit(&self, library: &LibraryId, book: BookId) {
        if let Some(edit) = self.other.lock().unwrap().take() {
            self.core.edit_books(library, &[book], &edit).unwrap();
        }
    }
}

impl PartialBackend for Shared<'_> {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        self.core.libraries()
    }

    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        let read = self.core.book(library, book);
        self.other_edit(library, book);
        read
    }

    fn edit_details(
        &self,
        library: &LibraryId,
        book: BookId,
        edit: &BookEdit,
    ) -> ApiResult<EditReport> {
        self.other_edit(library, book);
        self.core.edit_details(library, book, edit)
    }

    fn edit_books(
        &self,
        library: &LibraryId,
        books: &[BookId],
        edit: &BooksEdit,
    ) -> ApiResult<BooksEditReport> {
        self.other_edit(library, books[0]);
        self.core.edit_books(library, books, edit)
    }
}

/// Runs `book edit` with `options` on a new book with the author Herman Melville, the genre
/// and the tag "old", and number 3 of the series "Sea", while `other` changes the same book.
/// It gives the details of the book after both.
fn edited_at_once(options: &[&str], other: BooksEdit) -> serde_json::Value {
    let home = Home::new();
    let mut spec = moby();
    spec.series = Some(("Sea".to_owned(), 3.0));
    let id = home.add(&spec).to_string();
    home.run(&["book", "edit", &id, "--tag", "old", "--genre", "old"])
        .json();
    let shared = Shared {
        core: home.core.as_ref(),
        other: Mutex::new(Some(other)),
    };
    let args: Vec<String> = [&["book", "edit", &id], options]
        .concat()
        .iter()
        .map(|arg| (*arg).to_owned())
        .collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = ryn_cli::run(&shared, &ryn_cli::Env::default(), &args, &mut out, &mut err);
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&err));
    assert!(shared.other.lock().unwrap().is_none(), "{options:?}");
    home.run(&["book", "show", &id]).json()
}

/// An agent can run many commands at the same time: an add or a remove changes the names that
/// the book has at the write, so no change of another command goes.
#[test]
fn two_edits_of_one_book_at_once_keep_both_changes() {
    let add = |name: &str| Some(NamesChange::Add(vec![name.to_owned()]));
    let tags = || BooksEdit {
        tags: add("whales"),
        ..BooksEdit::default()
    };
    let book = edited_at_once(&["--add-tag", "sea"], tags());
    assert_eq!(book["tags"], json!(["old", "whales", "sea"]));
    let book = edited_at_once(&["--remove-tag", "old", "--title", "Moby Dick"], tags());
    assert_eq!(book["tags"], json!(["whales"]));
    assert_eq!(book["title"], "Moby Dick");

    let genres = BooksEdit {
        genres: add("whales"),
        ..BooksEdit::default()
    };
    let book = edited_at_once(&["--add-genre", "sea"], genres);
    assert_eq!(book["genres"], json!(["old", "whales", "sea"]));

    let authors = BooksEdit {
        authors: add("A. Editor"),
        ..BooksEdit::default()
    };
    let book = edited_at_once(&["--remove-author", "Herman Melville"], authors);
    assert_eq!(book["authors"], json!(["A. Editor"]));
}

/// `--no-tags` wins over `--add-tag`, for one book as for many books.
#[test]
fn no_tags_with_an_added_tag_leaves_no_tag() {
    let home = Home::new();
    let [a, b, c] = three(&home).map(|id| id.to_string());
    home.run(&["book", "edit", &a, &b, &c, "--tag", "old"])
        .json();
    let options = ["--no-tags", "--add-tag", "sea"];
    let one = home.run(&[&["book", "edit", &a], &options[..]].concat());
    assert_eq!(one.json()["changed"], json!(["tags"]));
    home.run(&[&["book", "edit", &b, &c], &options[..]].concat())
        .json();
    for id in [&a, &b, &c] {
        assert_eq!(home.run(&["book", "show", id]).json()["tags"], json!([]));
    }
}

/// The number that another command gives the book stays with a new name of the series, and
/// the name stays with a new number.
#[test]
fn a_series_name_and_a_number_given_at_once_both_stay() {
    let number = BooksEdit {
        number_from: Some(5.0),
        ..BooksEdit::default()
    };
    let book = edited_at_once(&["--series", "Sea Stories"], number);
    assert_eq!(
        book["series"],
        json!({ "name": "Sea Stories", "index": 5.0 })
    );
    let name = BooksEdit {
        series: Some(Some("Sea Stories".to_owned())),
        ..BooksEdit::default()
    };
    let book = edited_at_once(&["--series-index", "5"], name);
    assert_eq!(
        book["series"],
        json!({ "name": "Sea Stories", "index": 5.0 })
    );
}

/// A file that `--if-matched` skips stays in `review`, with the book that it matched.
#[test]
fn a_skipped_file_stays_in_the_review_of_the_answer() {
    let home = Home::new();
    let id = home.add(&moby());
    let mut other = moby();
    other
        .chapters
        .push(vec!["Another chapter of this edition.".into()]);
    let file = home.dir.path().join("other-moby.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(&other)).unwrap();
    let emma = home.book_file(&BookSpec::new("Emma", "Jane Austen"));

    // The book has an EPUB already, so `add-to` skips the file too.
    for action in ["add-to", "skip"] {
        let args = ["book", "add", path(&file), "--if-matched", action];
        let answer = home.run(&args).json();
        assert_eq!(answer["added"], json!([]), "{action}: {answer}");
        assert_eq!(answer["added_to"], json!([]), "{action}: {answer}");
        let review = answer["review"].as_array().unwrap();
        assert_eq!(review.len(), 1, "{action}: {answer}");
        assert_eq!(review[0]["file"], path(&file));
        assert_eq!(review[0]["matches"]["id"], id);
        assert_eq!(review[0]["can_add_to"], false);
    }
    // The other files of the run come in.
    let args = [
        "book",
        "add",
        path(&file),
        path(&emma),
        "--if-matched",
        "skip",
    ];
    let answer = home.run(&args).json();
    assert_eq!(answer["added"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(answer["review"][0]["file"], path(&file));
    // `new` adds the file, so nothing waits.
    let args = ["book", "add", path(&file), "--if-matched", "new"];
    let answer = home.run(&args).json();
    assert_eq!(answer["added"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(answer["review"], json!([]));
}

/// The name of a shelf is exact: another case names no shelf.
#[test]
fn a_shelf_that_is_not_there_is_not_renamed_or_deleted() {
    let home = Home::new();
    let empty = home.run(&["shelf", "delete", "Classics", "--yes"]);
    assert_eq!(empty.code, 3);
    let id = home.add(&moby()).to_string();
    home.run(&["shelf", "add", "Classics", &id]).json();
    for args in [
        &["shelf", "delete", "classics", "--yes"][..],
        &["shelf", "rename", "Nope", "Old"],
        &["shelf", "rename", "Nope", "Nope"],
    ] {
        let run = home.run(args);
        assert_eq!(run.code, 3, "{args:?}: {}{}", run.stdout, run.stderr);
        let error = run.error()["error"].clone();
        assert_eq!(error["kind"], "not-found");
        let message = error["message"].as_str().unwrap();
        assert!(message.contains("Classics"), "{message}");
    }
    assert_eq!(
        home.run(&["shelves"]).json()["shelves"],
        json!([{ "name": "Classics", "books": 1 }])
    );
}
