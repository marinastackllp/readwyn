//! `duplicates merge` of a book that two groups have: the command names the groups and changes
//! nothing, because the ID does not say which group the user means.

mod common;

use common::{Home, path};
use ryn_fixtures::books::{BookSpec, epub};
use serde_json::{Value, json};

/// Adds a book with a text of its own, also if it looks like a book of the library.
fn add(home: &Home, title: &str, isbn: &str, text: &str) -> u64 {
    let mut spec = BookSpec::new(title, "Ursula Vane");
    spec.isbn = Some(isbn.to_owned());
    spec.chapters = vec![vec![text.to_owned()]];
    let file = home.dir.path().join(format!("{text}.epub"));
    std::fs::write(&file, epub(&spec)).unwrap();
    let added = home
        .run(&["book", "add", path(&file), "--if-matched", "new"])
        .json();
    added["added"][0].as_u64().unwrap()
}

/// The strength, the ID, and the books of each listed group.
fn groups(home: &Home) -> Vec<(String, u64, Vec<u64>)> {
    let list = home.run(&["duplicates"]).json();
    let groups = list["groups"].as_array().unwrap();
    let id = |v: &Value| v["id"].as_u64().unwrap();
    groups
        .iter()
        .map(|g| {
            let books = g["books"].as_array().unwrap().iter().map(id).collect();
            (g["strength"].as_str().unwrap().to_owned(), id(g), books)
        })
        .collect()
}

#[test]
fn a_merge_of_a_book_of_two_groups_is_refused_and_keeps_each_book() {
    let home = Home::new();
    // The omnibus has the ISBN of the first volume. The other edition has its title.
    let volume = add(&home, "The Salt Road", "9780441013593", "volume");
    let omnibus = add(&home, "The Salt Cycle", "9780441013593", "omnibus");
    let edition = add(&home, "The Salt Road", "9780142437247", "edition");
    assert_eq!(
        groups(&home),
        [
            ("same-edition".to_owned(), volume, vec![volume, omnibus]),
            ("other-edition".to_owned(), volume, vec![volume, edition]),
        ]
    );

    let shared = volume.to_string();
    for args in [
        &["duplicates", "merge", &shared, "--apply"][..],
        &["duplicates", "merge", &shared],
    ] {
        let refused = home.run(args);
        assert_eq!(
            home.run(&["books"]).json()["total"],
            3,
            "{args:?} removed a book: {}",
            refused.stdout
        );
        assert_eq!(refused.code, 2, "{args:?}: {}", refused.stdout);
        let message = refused.error()["error"]["message"].to_string();
        for group in [
            format!("book merge {volume} {omnibus}`"),
            format!("book merge {volume} {edition}`"),
        ] {
            assert!(message.contains(&group), "{message}");
        }
    }

    // A book of one group alone names that group.
    let merged = home
        .run(&["duplicates", "merge", &edition.to_string(), "--apply"])
        .json();
    assert_eq!(merged["keep"], volume);
    assert_eq!(merged["removed"], json!([edition]));
    assert_eq!(home.run(&["book", "show", &omnibus.to_string()]).code, 0);
}
