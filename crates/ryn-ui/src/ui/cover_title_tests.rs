use super::*;

#[test]
fn a_title_word_wider_than_a_narrow_cover_gets_a_smaller_size() {
    let size = cover_title_size(94., 90.);
    assert!(size < 17., "{size}");
    assert!(94. * size / 17. <= 90., "{size}");
    assert_eq!(cover_title_size(80., 90.), 17.);
    assert_eq!(cover_title_size(0., 90.), 17.);
    assert_eq!(cover_title_size(400., 90.), 11.);
}
