//! A series index at the edges of an `f64` is no index.

mod common;

use common::write_temp;
use ryn_api::Format;
use ryn_fixtures::books::{BookSpec, epub};
use ryn_formats::{MAX_SERIES_INDEX, read_metadata, series_index};

#[test]
fn an_index_outside_the_range_is_one() {
    assert_eq!(series_index(4.5), 4.5);
    assert_eq!(series_index(0.0), 0.0);
    assert_eq!(series_index(MAX_SERIES_INDEX), MAX_SERIES_INDEX);
    for far in [
        1e308,
        -1e308,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        MAX_SERIES_INDEX + 1.0,
    ] {
        assert_eq!(series_index(far), 1.0, "{far}");
    }
}

#[test]
fn a_book_file_with_a_huge_index_keeps_its_series_with_index_one() {
    let mut spec = BookSpec::new("Far Volume", "Zoo Author");
    spec.chapters = vec![vec!["A chapter.".to_owned()]];
    spec.series = Some(("Edge Series".to_owned(), 1e308));
    let (_d, path) = write_temp("Far Volume.epub", &epub(&spec));
    let series = read_metadata(&path, Format::Epub).unwrap().series.unwrap();
    assert_eq!(series.name, "Edge Series");
    assert_eq!(series.index, 1.0);
}
