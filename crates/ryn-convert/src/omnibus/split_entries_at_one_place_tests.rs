//! The outline of a split offers one entry for each place: an entry that starts where an
//! earlier one starts is not splittable (a table of contents nested 200,000 levels deep).

use ryn_fixtures::books::{BookSpec, epub};

use super::*;

#[test]
fn an_entry_at_the_place_of_an_earlier_entry_is_not_splittable() {
    let mut spec = BookSpec::new("Levels", "An Author");
    spec.chapters = vec![
        vec!["First part.".to_owned()],
        vec!["Second part.".to_owned()],
    ];
    spec.toc = vec![(0, "One".into()), (0, "Again".into()), (1, "Two".into())];
    let outline = outline(&epub(&spec)).unwrap();
    let splittable: Vec<(&str, bool)> = outline
        .entries
        .iter()
        .map(|e| (e.label.as_str(), e.splittable))
        .collect();
    assert_eq!(splittable, [("One", true), ("Again", false), ("Two", true)]);
    // The entries that the outline offers split the book.
    let parts = outline
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.splittable)
        .map(|(entry, e)| SplitPart {
            entry,
            book: NewBook {
                title: e.label.clone(),
                authors: vec!["An Author".into()],
                series: None,
                uid: format!("urn:uuid:{}", e.label),
            },
        })
        .collect();
    let books = split(&epub(&spec), &SplitOptions { parts }).unwrap();
    assert_eq!(books.len(), 2);
}
