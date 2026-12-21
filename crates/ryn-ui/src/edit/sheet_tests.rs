use super::*;

#[test]
fn the_section_menu_opens_under_its_choice_unless_there_is_more_room_over_it() {
    // Room for the whole menu under the choice.
    assert_eq!(section_menu_place(440., 472., 880.), (true, 372.));
    // Less room under it than the menu needs, but 200 px or more: the menu opens
    // under the choice and ends 8 px over the bottom of the window.
    assert_eq!(section_menu_place(484., 516., 880.), (true, 353.));
    // Less than 200 px under it, but more than over it.
    assert_eq!(section_menu_place(100., 132., 300.), (true, 157.));
    // Little room under it: the menu opens over the choice.
    assert_eq!(section_menu_place(600., 632., 760.), (false, 372.));
    assert_eq!(section_menu_place(300., 332., 400.), (false, 289.));
}

/// The ring of a new cover and of a new spine (`EditDetailsFetched.dc.html`,
/// `EditDetailsSpine.dc.html`): `0 0 0 2px var(--panel), 0 0 0 4px var(--accent)`. CSS
/// paints the first shadow on top, GPUI the last one (`docs/ui/gpui.md`, "Stacked
/// shadows"): the accent comes first, and the gap in `panel` covers its inner 2 px.
#[test]
fn the_ring_of_a_new_cover_shows_the_gap_over_the_accent() {
    let colors = &Theme::default_theme().colors;
    let ring = new_image_ring(colors);
    assert_eq!(ring.len(), 2);
    assert_eq!(ring[0].color, crate::theme::color(colors.accent));
    assert_eq!(ring[0].spread_radius, px(4.));
    assert_eq!(ring[1].color, crate::theme::color(colors.panel));
    assert_eq!(ring[1].spread_radius, px(2.));
}
