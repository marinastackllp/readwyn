use super::*;

/// The fifth capture check, `settings-larger`: at Larger text, a line of 1 px of the page
/// white showed between the sidebar and the body of the Dark picture. The box of the
/// picture has the window colour of its scheme under both fills, so no gap between them
/// shows another colour.
#[test]
fn a_theme_picture_has_the_window_colour_of_its_scheme_under_its_fills() {
    let t = Theme::default_theme();
    let accent = Accent::default();
    for (scheme, dark) in [(Scheme::Light, false), (Scheme::Dark, true)] {
        for on in [false, true] {
            let mut frame = picture_frame(t, scheme, accent, on);
            assert_eq!(
                frame.style().background,
                Some(c(Theme::of(dark, accent).colors.win).into()),
                "{scheme:?}, chosen {on}"
            );
        }
    }
    let mut system = picture_frame(t, Scheme::System, accent, false);
    assert_eq!(system.style().background, None);
}
