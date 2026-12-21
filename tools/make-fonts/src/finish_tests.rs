use super::*;

#[test]
fn trailing_glyphs_with_the_last_advance_need_no_long_metric() {
    assert_eq!(long_count(&[500, 600, 600, 600]), 2);
    assert_eq!(long_count(&[500, 600, 20]), 3);
    assert_eq!(long_count(&[0]), 1);
}
