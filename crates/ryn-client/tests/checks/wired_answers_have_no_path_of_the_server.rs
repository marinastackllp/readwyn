use std::path::Path;

use ryn_api::calls::*;
use ryn_api::health::Check;
use ryn_api::{
    BookEdit, BookQuery, Level, ReadingStatus, SeriesRef, SmartCondition, SmartField, SmartRule,
    SmartRules, StatsQuery, StatsRange, StatsScope,
};
use serde::Serialize;
use serde_json::Value;

use crate::two_computers::{Computer, small_book};

fn json(answer: &impl Serialize) -> Value {
    serde_json::to_value(answer).unwrap()
}

fn pictures(answer: &Value) -> Vec<&Path> {
    match answer {
        Value::String(text) if text.ends_with(".jpg") => vec![Path::new(text)],
        Value::Array(values) => values.iter().flat_map(pictures).collect(),
        Value::Object(fields) => fields.values().flat_map(pictures).collect(),
        _ => Vec::new(),
    }
}

/// The UI reads each cover path on this computer: a server could name any file of the user.
#[test]
fn sec_no_page_of_another_library_gets_a_cover_path_of_its_server() {
    let (there, here) = (Computer::new(), Computer::new());
    let library = there.client.create_library("Books").unwrap().id;
    let cover = ryn_fixtures::books::cover_jpeg_sized([9, 40, 80], [200, 9, 10], 48, 72);
    let with_the_cover = |title: &str| {
        let mut spec = small_book(title);
        spec.cover = Some(cover.clone());
        spec
    };
    // An add of a second book with the same title waits for a review, so the edit gives the title.
    for (index, title) in [(1.0, "The Long Road"), (2.0, "Untitled")] {
        let book = there.add(&library, &with_the_cover(title));
        let edit = BookEdit {
            title: Some("The Long Road".into()),
            series: Some(Some(SeriesRef {
                name: "Roads".into(),
                index,
            })),
            ..BookEdit::default()
        };
        let client = &there.client;
        client.edit_details(&library, book, &edit).unwrap();
        let read = Some(ReadingStatus::Read);
        client.set_status(&library, book, read).unwrap();
        client.save_word("road", &library, book).unwrap();
    }
    here.pair_with(&there, Level::Admin);

    let client = &here.client;
    let query = BookQuery::default();
    let year = StatsQuery {
        scope: StatsScope::Library(library.clone()),
        range: StatsRange::Year,
        day: None,
        zone: None,
        years_of: None,
    };
    let stats = client.reading_stats(&year).unwrap();
    let review = client.year_review(&year, stats.today.year).unwrap();
    let rows = client.list_books(&library, &query).unwrap();
    let book = client.book(&library, rows[0].id).unwrap();
    let rules = SmartRules {
        rules: vec![SmartRule {
            field: SmartField::DateAdded,
            condition: SmartCondition::InLastDays,
            value: "30".into(),
        }],
        ..SmartRules::default()
    };
    let shelf = client.preview_smart_shelf(&library, &rules);
    let series = client.series_page(&library, "Roads").unwrap();
    let health = client.library_health(&library).unwrap();
    client
        .ignore_finding(&library, rows[0].id, Check::MissingDetails, true)
        .unwrap();
    let details = client.health_findings(&library, Check::MissingDetails);
    let details = details.unwrap();
    assert_eq!(details.ignored_findings.len(), 1);
    let words = client.my_words(None).unwrap();
    let mut other_edition = with_the_cover("The Long Road");
    other_edition.chapters.pop();
    let file = here.paths().home.join("edition.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(&other_edition)).unwrap();
    let added = client.add_books(&library, &[file]).unwrap();

    let of_this_computer = &here.paths().cache_root;
    for (page, answer) in [
        ("the library", json(&rows)),
        ("the book", json(&book)),
        ("the preview of a smart shelf", json(&shelf.unwrap())),
        ("the series", json(&series)),
        ("the statistics", json(&stats)),
        ("the year in review", json(&review)),
        ("the duplicates", json(&health)),
        ("the books without a detail", json(&details)),
        ("My Words", json(&words)),
        ("the review of an add", json(&added)),
    ] {
        let pictures = pictures(&answer);
        assert!(!pictures.is_empty(), "{page}: no cover");
        for path in pictures {
            assert!(path.starts_with(of_this_computer), "{page}: {path:?}");
            assert!(path.is_file(), "{page}: {path:?}");
        }
    }
}
