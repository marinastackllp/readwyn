use super::*;
use gpui::px;

fn bounds(top: f32, height: f32) -> gpui::Bounds<gpui::Pixels> {
    gpui::Bounds::new(
        gpui::point(px(0.), px(top)),
        gpui::size(px(100.), px(height)),
    )
}

#[test]
fn a_menu_of_the_second_row_ends_over_the_whole_bar() {
    let places = BarBounds::default();
    assert_eq!(places.menu_above(), BAR_MENU_ABOVE);
    places.bar.set(Some(bounds(700., 78.)));
    places.button.set(Some(bounds(708., 28.)));
    assert_eq!(places.menu_above(), BAR_MENU_ABOVE);
    places.button.set(Some(bounds(742., 28.)));
    assert_eq!(places.menu_above(), 8. + 42.);
}

#[test]
fn the_books_keep_room_for_the_whole_bar() {
    let places = BarBounds::default();
    assert_eq!(places.books_bottom(), 24. + 44. + 8.);
    places.bar.set(Some(bounds(700., 78.)));
    assert_eq!(places.books_bottom(), 24. + 78. + 8.);
}
