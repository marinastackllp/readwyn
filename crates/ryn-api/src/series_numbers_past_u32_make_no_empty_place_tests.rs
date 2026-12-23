//! A number of a series past the last `u32` makes no empty place: the place would end at
//! the last `u32`, not at the number before the book.

use crate::{BookId, SeriesRef, Timestamp};

use super::*;

fn book(id: u64, number: f64) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec!["Anthony Trollope".into()],
        series: Some(SeriesRef {
            name: "Barsetshire".into(),
            index: number,
        }),
        status: None,
        shelves: Vec::new(),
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

/// The places of `numbers`: "1", or "-2..9" for an empty place.
fn shown(numbers: &[f64]) -> Vec<String> {
    let rows = numbers
        .iter()
        .enumerate()
        .map(|(i, n)| book(i as u64 + 1, *n))
        .collect();
    page("Barsetshire", rows)
        .places
        .into_iter()
        .map(|place| match place {
            SeriesPlace::Book { number, .. } => number.to_string(),
            SeriesPlace::Missing { from, to } => format!("-{from}..{to}"),
        })
        .collect()
}

#[test]
fn a_number_past_the_last_u32_makes_no_empty_place() {
    assert_eq!(shown(&[1.0, 5_000_000_000.0]), ["1", "5000000000"]);
}

#[test]
fn a_series_that_starts_past_the_last_u32_makes_no_empty_place() {
    assert_eq!(
        shown(&[5_000_000_000.0, 5_000_000_002.0]),
        ["5000000000", "5000000002"]
    );
}

#[test]
fn the_last_u32_still_has_its_empty_places() {
    assert_eq!(
        shown(&[1.0, 4_294_967_295.0]),
        ["1", "-2..4294967294", "4294967295"]
    );
}
