use super::*;

#[test]
fn mut_a_whole_series_number_has_no_sign_of_zero_or_saturation() {
    assert_eq!(series_number(3.0), "3");
    assert_eq!(series_number(-0.0), "0");
    assert_eq!(series_number(1.5), "1.5");
    assert_eq!(series_number(1e20), "100000000000000000000");
}
