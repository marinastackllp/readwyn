use super::*;

/// `LibraryListOnDevice.dc.html`: five stars at 13 px span 70 px, a pitch of 14 px (the
/// glyph and the 1 px `letter-spacing`). The icon keeps that pitch on every system.
#[test]
fn the_stars_of_a_rating_keep_the_pitch_of_the_board() {
    let size = 13.;
    let pitch = size + STARS_GAP;
    assert_eq!(pitch, 14.);
    assert_eq!(star_glyph(size), 12.);
    assert!(star_glyph(18.) <= 18.);
}
