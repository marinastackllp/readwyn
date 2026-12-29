use super::*;

#[test]
fn a_new_book_holds_its_place_in_the_series() {
    for (index, position) in [
        (3.0, "3"),
        (-0.0, "0"),
        (1.5, "1.5"),
        (1e19, "10000000000000000000"),
        (-1e19, "-10000000000000000000"),
    ] {
        let book = NewBook {
            series: Some(("Zoo".into(), index)),
            ..NewBook::default()
        };
        let series = &metadata(&book, &[], &[]).properties[0];
        assert_eq!(series.value, "Zoo");
        let place = ("group-position".to_owned(), position.to_owned(), None);
        assert!(series.refines.contains(&place), "{index}: {series:?}");
    }
}
