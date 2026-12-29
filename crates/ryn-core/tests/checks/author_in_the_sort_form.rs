use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, LibraryId, SortKey};
use ryn_fixtures::{BookSpec, books};

fn add(env: &Env, library: &LibraryId, title: &str, author: &str) -> BookId {
    let file = env.file(
        &format!("{title}.epub"),
        &books::epub(&BookSpec::new(title, author)),
    );
    let report = env.core.add_books(library, &[file]).unwrap();
    assert_eq!(report.failed, []);
    assert_eq!(report.added.len(), 1, "{report:?}");
    report.added[0]
}

#[test]
fn twain_in_the_sort_form_shows_as_mark_twain_and_sorts_under_twain() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    let sawyer = add(&env, &home, "Tom Sawyer", "Twain, Mark");
    let riders = add(&env, &home, "Riders of the Purple Sage", "Zane Grey");
    let query = BookQuery {
        sort: SortKey::Author,
        descending: false,
        ..BookQuery::default()
    };
    let rows = env.core.list_books(&home, &query).unwrap();
    let order: Vec<BookId> = rows.iter().map(|row| row.id).collect();
    assert_eq!(order, [riders, sawyer], "Twain sorts after Grey");
    assert_eq!(rows[1].authors, ["Mark Twain"]);
}

#[test]
fn austen_in_the_sort_form_and_jane_austen_are_one_author() {
    let env = Env::new();
    let home = env.core.create_library("Home").unwrap().id;
    add(&env, &home, "Pride and Prejudice", "Austen, Jane");
    add(&env, &home, "Persuasion", "Jane Austen");
    let facets = env.core.facets(&home).unwrap();
    let authors: Vec<(&str, u32)> = facets
        .authors
        .iter()
        .map(|a| (a.value.as_str(), a.count))
        .collect();
    assert_eq!(authors, [("Jane Austen", 2)]);
}
