use ryn_api::{BookId, Format, SeriesRef, Timestamp};
use ryn_test_rules::cpu::assert_linear;

use super::*;

fn row(id: u64, shelves: Vec<String>) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec!["Anthony Trollope".into(), "Anthony Trollope".into()],
        series: None,
        status: None,
        shelves,
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(id as i64),
        languages: Vec::new(),
        formats: Vec::new(),
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

fn shelves(count: usize) -> Vec<String> {
    (0..count).map(|i| format!("Collection {i}")).collect()
}

#[test]
fn sec_facets_count_each_value_of_a_book_once() {
    let mut many = shelves(3_000);
    many.extend(shelves(3_000));
    let rows = [
        row(1, many),
        row(2, vec!["Collection 7".into(), "Collection 7".into()]),
    ];
    let facets = of_rows(&rows);
    assert_eq!(facets.total, 2);
    assert_eq!(facets.shelves.len(), 3_000);
    let count = |value: &str| {
        facets
            .shelves
            .iter()
            .find(|v| v.value == value)
            .map(|v| v.count)
    };
    assert_eq!(count("Collection 0"), Some(1));
    assert_eq!(count("Collection 7"), Some(2));
    assert_eq!(count("Collection 2999"), Some(1));
    assert_eq!(
        facets.authors,
        [FacetValue {
            value: "Anthony Trollope".into(),
            count: 2,
        }]
    );
}

#[test]
fn each_filter_counts_its_books() {
    let dune = BookRow {
        status: Some(ReadingStatus::CurrentlyReading),
        series: Some(SeriesRef {
            name: "Dune".into(),
            index: 1.0,
        }),
        languages: vec!["eng".into()],
        formats: vec![Format::Epub],
        ..row(1, Vec::new())
    };
    let saga = BookRow {
        status: Some(ReadingStatus::CurrentlyReading),
        languages: vec!["eng".into(), "fra".into()],
        formats: vec![Format::Cbz],
        ..row(2, Vec::new())
    };
    let value = |value: &str, count| FacetValue {
        value: value.into(),
        count,
    };
    let facets = of_rows(&[dune.clone(), dune.clone(), saga]);
    assert_eq!(facets.statuses, [(ReadingStatus::CurrentlyReading, 3)]);
    assert_eq!(facets.series, [value("Dune", 2)]);
    assert_eq!(facets.languages, [value("eng", 3), value("fra", 1)]);
    assert_eq!(facets.kinds, [(BookKind::Comic, 1), (BookKind::Ebook, 2)]);
    assert_eq!(of_rows(&[dune]).kinds, [(BookKind::Ebook, 1)]);
}

#[test]
fn sec_facets_of_a_book_on_many_shelves_scale_linearly() {
    let rows = |size| [row(1, shelves(size))];
    assert_linear("the count of the shelves of a book", 500, rows, |rows| {
        of_rows(&rows)
    });
}
