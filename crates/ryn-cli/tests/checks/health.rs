use crate::common::{Home, moby, path};
use ryn_api::calls::*;
use ryn_api::{BookId, Timestamp};
use ryn_fixtures::books::BookSpec;
use ryn_http::{FakeHttp, Method, Response};
use ryn_store::Event;
use serde_json::{Value, json};

fn wrong_case(home: &Home) -> u64 {
    home.add(&BookSpec::new("the remains of the day", "Kazuo Ishiguro"))
}

fn twice(home: &Home) -> (u64, u64) {
    let first = home.add(&moby());
    let mut other = moby();
    other
        .chapters
        .push(vec!["Another chapter of this edition.".into()]);
    let file = home.dir.path().join("other-moby.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(&other)).unwrap();
    let added = home
        .run(&["book", "add", path(&file), "--if-matched", "new"])
        .json();
    (first, added["added"][0].as_u64().unwrap())
}

fn ids(list: &Value) -> Vec<u64> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|b| b["id"].as_u64().unwrap())
        .collect()
}

#[test]
fn a_finding_has_an_id_and_its_fix_is_previewed_then_applied() {
    let home = Home::new();
    let book = wrong_case(&home);
    let health = home.run(&["health"]).json();
    let case = health["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["check"] == "case")
        .unwrap()
        .clone();
    assert_eq!(case["count"], 1);
    assert_eq!(case["fix"], "fix-case");

    let findings = home.run(&["health", "findings", "case"]).json();
    let id = format!("case:{book}");
    assert_eq!(findings["findings"][0]["id"], id.as_str());
    assert_eq!(findings["findings"][0]["book"]["id"], book);

    let preview = home.run(&["health", "fix", &id]).json();
    assert_eq!(preview["applied"], false);
    assert_eq!(preview["changes"][0]["after"], "The Remains of the Day");
    let title = home.run(&["book", "show", &book.to_string()]).json()["title"].clone();
    assert_eq!(title, "the remains of the day");

    let applied = home.run(&["health", "fix", "case", "--apply"]).json();
    assert_eq!(applied["applied"], true);
    let title = home.run(&["book", "show", &book.to_string()]).json()["title"].clone();
    assert_eq!(title, "The Remains of the Day");
}

#[test]
fn two_fixes_that_give_a_book_different_titles_are_refused_and_change_nothing() {
    let home = Home::new();
    let book = home.add(&BookSpec::new("DUNE (DUNE CHRONICLES #1)", "Frank Herbert"));
    let show = || home.run(&["book", "show", &book.to_string()]).json();
    let (case, series) = (format!("case:{book}"), format!("series-in-title:{book}"));
    for args in [
        &["health", "fix", "case", "series-in-title", "--apply"][..],
        &["health", "fix", &case, &series, "--apply"],
        &["health", "fix", &case, &series],
    ] {
        let refused = home.run(args);
        let now = show();
        assert_eq!(now["title"], "DUNE (DUNE CHRONICLES #1)", "{args:?}: {now}");
        assert_eq!(now["series"], Value::Null, "{args:?}: {now}");
        assert_eq!(refused.code, 2, "{args:?}: {}", refused.stdout);
        let message = refused.error()["error"]["message"].to_string();
        for part in [args[2], args[3], "title", &book.to_string()] {
            assert!(message.contains(part), "{part}: {message}");
        }
    }

    home.run(&["health", "fix", "case", &case, "--apply"])
        .json();
    home.run(&["health", "fix", &series, "--apply"]).json();
    let now = show();
    assert_eq!(now["title"], "Dune");
    assert_eq!(now["series"]["name"], "Dune Chronicles", "{now}");
}

#[test]
fn a_finding_is_ignored_and_shown_again() {
    let home = Home::new();
    let book = wrong_case(&home);
    let id = format!("case:{book}");
    let ignored = home.run(&["health", "ignore", &id]).json();
    assert_eq!(
        ignored,
        json!({ "findings": [id.clone()], "ignored": true })
    );
    let findings = home.run(&["health", "findings", "case"]).json();
    assert_eq!(findings["findings"], json!([]));
    assert_eq!(findings["ignored_findings"][0]["id"], id.as_str());
    home.run(&["health", "ignore", &id, "--undo"]).json();
    let findings = home.run(&["health", "findings", "case"]).json();
    assert_eq!(findings["findings"][0]["id"], id.as_str());
}

#[test]
fn a_wrong_check_or_finding_is_a_usage_error() {
    let home = Home::new();
    let book = wrong_case(&home);
    for args in [
        &["health", "findings", "colour"][..],
        &["health", "ignore", "case"],
        &["health", "ignore", "case:abc"],
        &["health", "fix", "missing-details"],
    ] {
        let run = home.run(args);
        assert_eq!(run.code, 2, "{args:?}: {}", run.stderr);
    }
    let message = home.run(&["health", "findings", "colour"]).error()["error"]["message"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(message.contains("series-gap"), "{message}");
    let _ = book;
}

#[test]
fn a_group_of_duplicates_is_merged_into_its_first_book() {
    let home = Home::new();
    let (first, second) = twice(&home);
    let count = || home.run(&["health"]).json()["duplicate_count"].clone();
    assert_eq!(count(), 1);
    let groups = home.run(&["duplicates"]).json();
    assert_eq!(groups["groups"].as_array().unwrap().len(), 1);
    let group = &groups["groups"][0];
    let books = ids(&group["books"]);
    assert!(books.contains(&first) && books.contains(&second), "{group}");
    assert_eq!(group["id"], books[0]);

    let plan = home
        .run(&["duplicates", "merge", &second.to_string()])
        .json();
    assert_eq!(plan["applied"], false);
    assert_eq!(plan["keep"], books[0]);
    assert!(plan["plan"]["formats"].is_array());
    assert_eq!(home.run(&["books"]).json()["total"], 2);

    let merged = home
        .run(&["duplicates", "merge", &second.to_string(), "--apply"])
        .json();
    assert_eq!(merged["applied"], true);
    assert_eq!(merged["removed"], json!([books[1]]));
    assert_eq!(home.run(&["books"]).json()["total"], 1);
    assert_eq!(home.run(&["duplicates"]).json()["groups"], json!([]));
    assert_eq!(count(), 0);
}

#[test]
fn book_merge_keeps_the_first_book_and_removes_the_others() {
    let home = Home::new();
    let (first, second) = twice(&home);
    let plan = home
        .run(&["book", "merge", &second.to_string(), &first.to_string()])
        .json();
    assert_eq!(plan["keep"], second);
    assert_eq!(plan["applied"], false);
    home.run(&[
        "book",
        "merge",
        &second.to_string(),
        &first.to_string(),
        "--apply",
        "--file",
        &format!("epub={second}"),
    ])
    .json();
    let books = home.run(&["books"]).json();
    assert_eq!(ids(&books["books"]), vec![second]);
    assert_eq!(
        home.run(&["book", "merge", &second.to_string(), &second.to_string()])
            .code,
        2
    );
}

#[test]
fn a_merge_that_takes_a_file_from_a_book_without_it_is_refused_and_keeps_each_book() {
    let home = Home::new();
    let with_pdf = home.dir.path().join("moby.pdf");
    std::fs::write(&with_pdf, ryn_fixtures::books::pdf(&moby())).unwrap();
    let pdf = home.run(&["book", "add", path(&with_pdf)]).json()["added"][0]
        .as_u64()
        .unwrap();
    let with_epub = home.book_file(&moby());
    let epub = home
        .run(&["book", "add", path(&with_epub), "--if-matched", "new"])
        .json()["added"][0]
        .as_u64()
        .unwrap();
    let (keep, other) = (pdf.to_string(), epub.to_string());
    for file in [
        format!("epub={pdf}"),
        format!("pdf={epub}"),
        "epub=999".to_owned(),
    ] {
        for apply in [&["--apply"][..], &[]] {
            let mut args = vec!["book", "merge", &keep, &other, "--file", &file];
            args.extend(apply);
            let refused = home.run(&args);
            assert_eq!(
                home.run(&["books"]).json()["total"],
                2,
                "{args:?} removed a book: {}",
                refused.stdout
            );
            assert_eq!(refused.code, 2, "{args:?}: {}", refused.stdout);
        }
    }
    let file = format!("epub={epub}");
    home.run(&["book", "merge", &keep, &other, "--file", &file, "--apply"])
        .json();
    let kept = home.run(&["book", "show", &keep]).json();
    let formats = kept["formats"].to_string().to_lowercase();
    assert!(
        formats.contains("epub") && formats.contains("pdf"),
        "{kept}"
    );
}

#[test]
fn a_merge_asks_for_the_progress_if_the_kept_book_is_at_0_percent_and_another_is_further() {
    for takes_the_other in [false, true] {
        let home = Home::new();
        let (first, second) = twice(&home);
        let (keep, other) = (first.to_string(), second.to_string());
        home.run(&["book", "progress", &keep, "0"]).json();
        home.run(&["book", "progress", &other, "59"]).json();
        let plan = home.run(&["book", "merge", &keep, &other]).json();
        let choice = &plan["plan"]["progress"];
        assert_eq!(choice["books"][0]["book"], first, "{plan}");
        assert_eq!(choice["books"][1]["book"], second, "{plan}");

        for progress in [&[][..], &["--progress", "999"]] {
            let mut args = vec!["book", "merge", &keep, &other, "--apply"];
            args.extend(progress);
            let refused = home.run(&args);
            assert_eq!(refused.code, 2, "{args:?}: {}", refused.stdout);
            assert_eq!(home.run(&["books"]).json()["total"], 2, "{args:?}");
        }
        let of = if takes_the_other { &other } else { &keep };
        home.run(&["book", "merge", &keep, &other, "--progress", of, "--apply"])
            .json();
        let kept = home.run(&["book", "show", &keep]).json();
        let wanted = if takes_the_other { 59.0 } else { 0.0 };
        assert_eq!(kept["progress"].as_f64(), Some(wanted), "{kept}");
    }
}

#[test]
fn books_that_are_no_duplicates_never_match_until_unignored() {
    let home = Home::new();
    let (first, second) = twice(&home);
    let (a, b) = (first.to_string(), second.to_string());
    let set = home.run(&["duplicates", "ignore", &a, &b]).json();
    assert_eq!(set["not_duplicates"], true);
    assert_eq!(home.run(&["duplicates"]).json()["groups"], json!([]));
    home.run(&["duplicates", "unignore", &a, &b]).json();
    assert_eq!(
        home.run(&["duplicates"]).json()["groups"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(home.run(&["duplicates", "ignore", &a]).code, 2);
    assert_eq!(home.run(&["duplicates", "merge", "999"]).code, 3);
}

#[test]
fn a_group_past_the_end_of_the_list_is_merged_by_the_id_of_its_book() {
    let home = Home::new();
    let pairs = ryn_api::health::MAX_GROUPS as u64 + 1;
    let events: Vec<Event> = (1..=pairs * 2)
        .map(|id| Event::BookAdded {
            book: BookId(id),
            title: format!("Volume {:04}", id.div_ceil(2)),
            authors: vec!["Ursula Vane".into()],
            added_at: Timestamp(id as i64),
        })
        .collect();
    let library = home.core.libraries().unwrap().remove(0);
    let log = library.data_folder.join("log");
    std::fs::create_dir_all(&log).unwrap();
    let lines: String = events
        .iter()
        .zip(1..)
        .map(|(event, seq)| ryn_store::log::encode_line(seq, Timestamp(1), "owner-1", event))
        .collect();
    std::fs::write(log.join("000001.jsonl"), lines).unwrap();

    let (first, last) = (pairs * 2 - 1, pairs * 2);
    let list = home.run(&["duplicates"]).json();
    assert_eq!(list["count"], pairs);
    let groups = list["groups"].as_array().unwrap();
    assert!(
        groups.iter().all(|g| !ids(&g["books"]).contains(&last)),
        "the list has the last group"
    );

    let merged = home
        .run(&["duplicates", "merge", &last.to_string(), "--apply"])
        .json();
    assert_eq!(merged["keep"], first);
    assert_eq!(merged["removed"], json!([last]));
    assert_eq!(home.run(&["books"]).json()["total"], pairs * 2 - 1);
    assert_eq!(home.run(&["duplicates"]).json()["count"], pairs - 1);
}

#[test]
fn the_library_is_checked_compacted_and_ordered() {
    let home = Home::new();
    home.add(&moby());
    let checked = home.run(&["library", "check"]).json();
    assert!(checked["files_read"].is_u64(), "{checked}");
    let compacted = home.run(&["library", "compact"]).json();
    assert_eq!(compacted["state"], "done", "{compacted}");
    let first = home.run(&["libraries"]).json()[0]["name"]
        .as_str()
        .unwrap()
        .to_owned();
    home.run(&["library", "create", "Work"]).json();
    let ordered = home.run(&["library", "order", "Work", &first]).json();
    assert_eq!(ordered[0]["name"], "Work");
    assert_eq!(ordered[1]["name"], first.as_str());
    assert_eq!(home.run(&["library", "order", "Nothing"]).code, 3);
}

#[test]
fn a_fetch_of_details_and_covers_runs_as_a_job_and_its_review_applies() {
    const COVER: &str = "https://books.google.com/books/content?id=g1";
    let jpeg = ryn_fixtures::books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], 400, 600);
    let http = FakeHttp::new();
    http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes?q=",
        Response::ok(format!(
            r#"{{"totalItems":1,"items":[{{"id":"g1","volumeInfo":{{
                "title":"Moby-Dick","authors":["Herman Melville"],"imageLinks":{{"thumbnail":"{COVER}"}}}}}}]}}"#
        )),
    );
    http.on(Method::Get, COVER, Response::ok(jpeg.clone()));
    let home = Home::with_metadata_sources(std::sync::Arc::new(http));
    let id = home.add(&moby());
    let book = id.to_string();

    let job = home.run(&["details", "fetch", &book]).json();
    assert_eq!(job["state"], "done", "{job}");
    let job = job["id"].to_string();
    let wrong = home.run(&["details", "apply", &job, "--field", "colour"]);
    assert_eq!(wrong.code, 2);
    assert_eq!(home.run(&["details", "found", "999999"]).code, 3);

    let job = home.run(&["covers", "find", &book]).json();
    assert_eq!(job["state"], "done", "{job}");
    let job = job["id"].to_string();
    let found = home.run(&["covers", "found", &job]).json();
    assert_eq!(found["changes"][0]["book"], id, "{found}");
    let applied = home.run(&["covers", "apply", &job]).json();
    assert_eq!(applied["covers_replaced"], 1, "{applied}");
    let library = home.core.libraries().unwrap()[0].id.clone();
    let detail = home.core.book(&library, BookId(id)).unwrap();
    let cover = std::fs::read(detail.row.cover_path.unwrap()).unwrap();
    assert!(cover == jpeg, "another cover");

    let started = home.run(&["details", "fetch", &book, "--no-wait"]).json();
    assert!(started["id"].is_u64());
}

#[test]
fn a_fix_with_a_wrong_key_of_fields_changes_nothing() {
    let home = Home::new();
    let book = wrong_case(&home).to_string();
    let title = || home.run(&["book", "show", &book]).json()["title"].clone();
    for fields in ["book,colour", ","] {
        let run = home.run(&["health", "fix", "case", "--apply", "--fields", fields]);
        assert_eq!(run.code, 2, "{fields}: {}", run.stderr);
        assert_eq!(title(), "the remains of the day", "{fields}");
    }
    let fields = "before,authors,series";
    let fixed = home
        .run(&["health", "fix", "case", "--apply", "--fields", fields])
        .json();
    assert_eq!(
        fixed["changes"],
        json!([{ "before": "the remains of the day", "authors": [], "series": null }])
    );
    assert_eq!(title(), "The Remains of the Day");
}

#[test]
fn details_apply_counts_the_stored_fields_as_fields() {
    let http = FakeHttp::new();
    http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes?q=",
        Response::ok(
            r#"{"totalItems":1,"items":[{"id":"g1","volumeInfo":{
                "title":"Emma","authors":["Jane Austen"],
                "description":"A young woman makes matches.","categories":["Fiction"],"pageCount":474}}]}"#,
        ),
    );
    let home = Home::with_metadata_sources(std::sync::Arc::new(http));
    let book = home.add(&BookSpec::new("Emma", "Jane Austen"));
    let job = home.run(&["details", "fetch", &book.to_string()]).json();
    let applied = home
        .run(&["details", "apply", &job["id"].to_string()])
        .json();
    let picked = applied["picked"].as_array().unwrap().len();
    assert!(picked >= 2, "{applied}");
    assert_eq!(applied["fields_stored"], picked, "{applied}");
    assert_eq!(applied.get("books_changed"), None, "{applied}");
}
