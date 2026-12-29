use std::collections::HashSet;

use super::*;
use crate::test_rows::complete_row;

#[test]
fn a_series_number_keeps_its_value_in_a_finding() {
    let past_i64 = format!("1{}", "0".repeat(30));
    for (index, number) in [(2.0, "2"), (2.5, "2.5"), (1e30, past_i64.as_str())] {
        let rows = [(1, "Dune"), (2, "Arrakis")].map(|(id, title)| {
            let mut row = complete_row(id, title, &["Frank Herbert"]);
            row.series = Some(SeriesRef {
                name: "Saga".into(),
                index,
            });
            row
        });
        let found = run(&rows, &[], &FileFacts::default(), &HashSet::new());
        let details: Vec<&str> = found[&Check::SeriesSameNumber]
            .iter()
            .map(|f| f.detail.as_str())
            .collect();
        assert_eq!(
            details,
            [format!("Book {number} of Saga, as “Dune”")],
            "{index}"
        );
    }
}
