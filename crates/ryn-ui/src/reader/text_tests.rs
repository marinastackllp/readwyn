use super::app_sample_halves;

#[test]
fn the_app_sample_splits_the_sample_of_the_language() {
    assert_eq!(app_sample_halves("Aa"), ("A", "a"));
    assert_eq!(app_sample_halves("가가"), ("가", "가"));
    assert_eq!(app_sample_halves(""), ("", ""));
}
