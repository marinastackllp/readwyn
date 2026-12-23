use super::*;

#[test]
fn the_section_menu_opens_under_its_choice_unless_there_is_more_room_over_it() {
    assert_eq!(section_menu_place(440., 472., 880.), (true, 372.));
    assert_eq!(section_menu_place(484., 516., 880.), (true, 353.));
    assert_eq!(section_menu_place(100., 132., 300.), (true, 157.));
    assert_eq!(section_menu_place(600., 632., 760.), (false, 372.));
    assert_eq!(section_menu_place(300., 332., 400.), (false, 289.));
}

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
