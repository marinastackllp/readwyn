//! A title that is a file name ("the-first-six-books-of-euclid-pg21076") gets no finding
//! of Case: "Fix case" would only give it a capital first letter and keep the file name.

use std::collections::{HashMap, HashSet};

use ryn_api::{Format, Timestamp};

use super::*;

fn row(id: u64, title: &str, author: &str) -> HealthRow {
    HealthRow {
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        series: None,
        pubdate: None,
        languages: vec!["eng".into()],
        identifiers: HashMap::new(),
        cover: None,
        description: true,
        publisher: true,
        genre: true,
        page_count: Some(100),
        formats: vec![Format::Epub],
        size: 0,
        volume: None,
        print: None,
        cover_height: None,
        cover_chosen: false,
        cover_settled: false,
        added_at: Timestamp(0),
    }
}

fn case_findings(rows: &[HealthRow]) -> Vec<Found> {
    let found = run(rows, &[], &FileFacts::default(), &HashSet::new());
    found.get(&Check::Case).cloned().unwrap_or_default()
}

#[test]
fn a_title_that_is_a_file_name_gets_no_finding_of_case() {
    let rows = [row(
        1,
        "the-first-six-books-of-the-elements-of-euclid-pg21076",
        "Euclid",
    )];
    assert_eq!(case_findings(&rows), Vec::new());
}

#[test]
fn the_author_of_a_title_that_is_a_file_name_still_counts() {
    let rows = [row(1, "middlemarch-pg145", "GEORGE ELIOT")];
    let found = case_findings(&rows);
    assert_eq!(found.len(), 1);
    assert!(found[0].detail.starts_with("Author"), "{}", found[0].detail);
}

#[test]
fn a_title_in_lower_case_with_spaces_still_counts() {
    let rows = [row(1, "the remains of the day", "Kazuo Ishiguro")];
    assert_eq!(case_findings(&rows).len(), 1);
}
