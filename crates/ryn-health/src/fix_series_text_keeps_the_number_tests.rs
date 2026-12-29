use super::*;

#[test]
fn a_series_number_keeps_its_value_in_the_preview_of_a_fix() {
    let past_i64 = format!("1{}", "0".repeat(30));
    for (index, number) in [(2.0, "2"), (2.5, "2.5"), (1e30, past_i64.as_str())] {
        let series = SeriesRef {
            name: "Saga".into(),
            index,
        };
        assert_eq!(series_text(Some(&series)), format!("Saga, book {number}"));
    }
}
