use super::*;

#[test]
fn the_section_menu_opens_under_its_choice_unless_there_is_more_room_over_it() {
    assert_eq!(section_menu_place(440., 472., 880.), (true, 372.));
    assert_eq!(section_menu_place(484., 516., 880.), (true, 353.));
    assert_eq!(section_menu_place(100., 132., 300.), (true, 157.));
    assert_eq!(section_menu_place(600., 632., 760.), (false, 372.));
    assert_eq!(section_menu_place(300., 332., 400.), (false, 289.));
}
