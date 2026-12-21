use super::*;

#[test]
fn a_title_word_wider_than_a_narrow_cover_gets_a_smaller_size() {
    // Stats "Books finished": a cover of 118 px has 90 px for the title, and the
    // first word of "பொன்னியின் செல்வன்" is 94 px at 17 px.
    let size = cover_title_size(94., 90.);
    assert!(size < 17., "{size}");
    assert!(94. * size / 17. <= 90., "{size}");
    assert_eq!(cover_title_size(80., 90.), 17.);
    assert_eq!(cover_title_size(0., 90.), 17.);
    assert_eq!(cover_title_size(400., 90.), 11.);
}
