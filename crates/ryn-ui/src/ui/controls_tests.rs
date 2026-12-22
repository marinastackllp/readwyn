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

/// `.sw.inactive { opacity: .42 }` fades the switch as one picture: the white knob covers the
/// track. In the app the track showed through the knob (2026-12-22). In the Light theme the
/// knob is white on the white window.
#[test]
fn the_knob_of_an_inactive_switch_covers_its_track() {
    let light = Theme::default_theme();
    assert_eq!(over(faded(SWITCH_KNOB), light.colors.win), 0xffffffff);
    for t in [light, Theme::of(true, Default::default())] {
        let knob = over(faded(SWITCH_KNOB), t.colors.win);
        assert_eq!(knob & 0xff, 0xff, "the knob is opaque");
        let mut switch = switch_inactive(t, "switch");
        let style = switch.style();
        assert_eq!(
            style.opacity, None,
            "the opacity of a group fades each layer"
        );
        assert_eq!(style.background, Some(c(faded(t.colors.ctrl_line)).into()));
    }
}
