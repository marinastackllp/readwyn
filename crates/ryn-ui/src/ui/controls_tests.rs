use super::*;

#[test]
fn the_stars_of_a_rating_keep_the_pitch_of_the_board() {
    let size = 13.;
    let pitch = size + STARS_GAP;
    assert_eq!(pitch, 14.);
    assert_eq!(star_glyph(size), 12.);
    assert!(star_glyph(18.) <= 18.);
}

#[test]
fn the_knob_of_an_inactive_switch_covers_its_track() {
    for (t, knob) in [
        (Theme::default_theme(), 0xffffffff),
        (Theme::of(true, Default::default()), 0x74777cff),
    ] {
        assert_eq!(inactive_knob(t), knob, "white at 42 % over the window");
        let mut switch = switch_inactive(t, "switch");
        let style = switch.style();
        assert_eq!(
            style.opacity, None,
            "the opacity of a group fades each layer"
        );
        assert_eq!(style.background, Some(c(faded(t.colors.ctrl_line)).into()));
    }
}
