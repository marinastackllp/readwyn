use super::*;

#[test]
fn one_menu_is_open_at_a_time() {
    let mut desk = LibraryDesk::default();
    desk.toggle(Menu::Filter);
    assert_eq!(desk.menu, Some(Menu::Filter));
    desk.toggle(Menu::Sort);
    assert_eq!(desk.menu, Some(Menu::Sort));
    desk.toggle(Menu::Sort);
    assert_eq!(desk.menu, None);
}
