//! The smart shelves through `readwyn-cli`: their rules as JSON, the preview, the save, the
//! list of their books, and the deletion (the module doc of `crates/ryn-cli/src/smart.rs`).

mod common;

use common::{Home, moby};
use ryn_fixtures::books::BookSpec;
use serde_json::{Value, json};

const READ: &str =
    r#"{"matching":"all","rules":[{"field":"status","condition":"is","value":"read"}]}"#;

fn with_input(text: &str) -> ryn_cli::Env {
    ryn_cli::Env {
        input: Some(text.to_owned()),
        ..ryn_cli::Env::default()
    }
}

/// A home with Moby-Dick read and Emma not started.
fn two_books(home: &Home) -> (u64, u64) {
    let moby = home.add(&moby());
    let emma = home.add(&BookSpec::new("Emma", "Jane Austen"));
    home.run(&["book", "status", &moby.to_string(), "read"])
        .json();
    (moby, emma)
}

fn ids(list: &Value) -> Vec<u64> {
    list["books"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["id"].as_u64().unwrap())
        .collect()
}

#[test]
fn rules_are_previewed_saved_shown_and_their_books_listed() {
    let home = Home::new();
    let (moby, _) = two_books(&home);
    let preview = home
        .run_with(
            &with_input(READ),
            &["smart-shelf", "preview", "--rules", "-"],
        )
        .json();
    assert_eq!(preview["books_matched"], 1);
    assert_eq!(ids(&preview), vec![moby]);

    let saved = home
        .run_with(
            &with_input(READ),
            &["smart-shelf", "save", "Finished", "--rules", "-"],
        )
        .json();
    assert_eq!(saved["name"], "Finished");
    assert_eq!(saved["created"], true);
    assert_eq!(saved["books"], 1);

    let shown = home.run(&["smart-shelf", "show", "finished"]).json();
    assert_eq!(shown["id"], saved["id"]);
    assert_eq!(
        shown["rules"],
        json!({"matching": "all", "rules": [{"field": "status", "condition": "is", "value": "read"}]})
    );
    let listed = home.run(&["books", "--smart-shelf", "Finished"]).json();
    assert_eq!(ids(&listed), vec![moby]);
    // The smart shelf is in `shelves` too.
    let shelves = home.run(&["shelves"]).json();
    assert_eq!(shelves["smart_shelves"][0]["name"], "Finished");
}

/// The output of `smart-shelf show` goes back into `smart-shelf save`: an agent reads the
/// rules, changes them, and saves them. A save of a name that exists changes that shelf.
#[test]
fn the_output_of_show_saves_back_with_a_change() {
    let home = Home::new();
    let (_, emma) = two_books(&home);
    let first = home
        .run_with(
            &with_input(READ),
            &["smart-shelf", "save", "Shelf", "--rules", "-"],
        )
        .json();
    let mut shown = home.run(&["smart-shelf", "show", "Shelf"]).json();
    shown["rules"]["rules"][0]["condition"] = json!("is-not");
    let changed = home
        .run_with(
            &with_input(&shown.to_string()),
            &[
                "smart-shelf",
                "save",
                "Shelf",
                "--rules",
                "-",
                "--name",
                "Unread",
            ],
        )
        .json();
    assert_eq!(changed["id"], first["id"]);
    assert_eq!(changed["name"], "Unread");
    assert_eq!(changed["created"], false);
    let listed = home.run(&["books", "--smart-shelf", "Unread"]).json();
    assert_eq!(ids(&listed), vec![emma]);
}

#[test]
fn rules_from_a_file_are_read() {
    let home = Home::new();
    two_books(&home);
    let file = home.dir.path().join("rules.json");
    std::fs::write(&file, READ).unwrap();
    let preview = home
        .run(&["smart-shelf", "preview", "--rules", file.to_str().unwrap()])
        .json();
    assert_eq!(preview["books_matched"], 1);
}

#[test]
fn a_rule_that_says_nothing_is_a_usage_error_that_names_the_choices() {
    let home = Home::new();
    let run = |rules: &str| {
        home.run_with(
            &with_input(rules),
            &["smart-shelf", "preview", "--rules", "-"],
        )
    };
    let field = run(r#"{"rules":[{"field":"colour","condition":"is","value":"red"}]}"#);
    assert_eq!(field.code, 2);
    let message = field.error()["error"]["message"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(message.contains("status"), "{message}");
    let condition = run(r#"{"rules":[{"field":"pages","condition":"is","value":"3"}]}"#);
    assert_eq!(condition.code, 2);
    let message = condition.error()["error"]["message"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(message.contains("is-under"), "{message}");
    let value = run(r#"{"rules":[{"field":"status","condition":"is","value":"half"}]}"#);
    assert_eq!(value.code, 2);
    assert_eq!(run(r#"{"rules":[]}"#).code, 2);
    assert_eq!(run("not json").code, 2);
    // Without --rules, there is nothing to preview.
    assert_eq!(home.run(&["smart-shelf", "preview"]).code, 2);
}

#[test]
fn a_misspelt_matching_is_a_usage_error_and_keeps_the_saved_rules() {
    let home = Home::new();
    two_books(&home);
    let save = ["smart-shelf", "save", "Finished", "--rules", "-"];
    home.run_with(&with_input(READ), &save).json();
    let misspelt = with_input(&READ.replace("all", "Any"));
    for args in [&["smart-shelf", "preview", "--rules", "-"][..], &save] {
        let run = home.run_with(&misspelt, args);
        assert_eq!(run.code, 2, "{args:?}: {}", run.stdout);
        let error = run.error();
        let message = error["error"]["message"].as_str().unwrap();
        assert!(message.contains("all, any"), "{message}");
    }
    let shown = home.run(&["smart-shelf", "show", "Finished"]).json();
    assert_eq!(shown["rules"]["matching"], "all");
    assert_eq!(shown["books"], 1);
}

#[test]
fn a_smart_shelf_that_is_not_there_is_not_found() {
    let home = Home::new();
    for args in [
        &["smart-shelf", "show", "Nothing"][..],
        &["smart-shelf", "delete", "Nothing", "--yes"],
        &["books", "--smart-shelf", "Nothing"],
    ] {
        let run = home.run(args);
        assert_eq!(run.code, 3, "{args:?}");
        assert_eq!(run.error()["error"]["kind"], "not-found");
    }
}

#[test]
fn a_smart_shelf_is_deleted_with_yes() {
    let home = Home::new();
    two_books(&home);
    home.run_with(
        &with_input(READ),
        &["smart-shelf", "save", "Finished", "--rules", "-"],
    )
    .json();
    assert_eq!(home.run(&["smart-shelf", "delete", "Finished"]).code, 2);
    let deleted = home
        .run(&["smart-shelf", "delete", "Finished", "--yes"])
        .json();
    assert_eq!(deleted["deleted"]["name"], "Finished");
    assert_eq!(home.run(&["smart-shelf", "show", "Finished"]).code, 3);
}
