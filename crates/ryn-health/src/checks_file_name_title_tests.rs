use std::collections::HashSet;

use super::*;
use crate::test_rows::complete_row;

fn case_findings(rows: &[HealthRow]) -> Vec<Found> {
    let found = run(rows, &[], &FileFacts::default(), &HashSet::new());
    found.get(&Check::Case).cloned().unwrap_or_default()
}

#[test]
fn a_title_that_is_a_file_name_gets_no_finding_of_case() {
    let rows = [complete_row(
        1,
        "the-first-six-books-of-the-elements-of-euclid-pg21076",
        &["Euclid"],
    )];
    assert_eq!(case_findings(&rows), Vec::new());
}

#[test]
fn the_author_of_a_title_that_is_a_file_name_still_counts() {
    let rows = [complete_row(1, "middlemarch-pg145", &["GEORGE ELIOT"])];
    let found = case_findings(&rows);
    assert_eq!(found.len(), 1);
    assert!(found[0].detail.starts_with("Author"), "{}", found[0].detail);
}

#[test]
fn a_title_in_lower_case_with_spaces_still_counts() {
    let rows = [complete_row(
        1,
        "the remains of the day",
        &["Kazuo Ishiguro"],
    )];
    assert_eq!(case_findings(&rows).len(), 1);
}
