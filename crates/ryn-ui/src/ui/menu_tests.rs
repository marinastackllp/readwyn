use super::*;

#[test]
fn the_second_line_of_an_item_is_paler_than_its_first() {
    for dark in [false, true] {
        let t = Theme::of(dark, ryn_api::Accent::Cobalt);
        let paler = c(t.colors.on_accent).opacity(0.75);
        // "Remove from device · Kobo Clara 2E" of `BookMenu.dc.html`.
        let red = c(t.colors.negative).opacity(0.75);
        assert_eq!(second_line_inks(t, true), (red, paler));
        // The highlighted item of `EditDetailsSection.dc.html`.
        assert_eq!(second_line_inks(t, false), (c(t.colors.ink_2), paler));
    }
}

// The submenus that open on a rest of the pointer (`docs/ui/components.md`, "ui::menu").

fn pt(x: f32, y: f32) -> Point<Pixels> {
    gpui::point(px(x), px(y))
}

/// A submenu of 200 × 180 px whose top left corner is at (`x`, 100).
fn submenu_at(x: f32) -> Bounds<Pixels> {
    Bounds::new(pt(x, 100.), gpui::size(px(200.), px(180.)))
}

/// The parents of the menu of a book: Status, Add to shelf, and Your rating.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sub {
    Status,
    Shelves,
    Rating,
}

/// A pointer that rests on Status: its submenu opened at the right of the menu.
fn status_open() -> SubmenuPointer<Sub> {
    let mut p = SubmenuPointer::default();
    let moved = p.moved(pt(200., 110.), MenuPlace::Parent(Sub::Status), None, false);
    assert!(p.rested(moved.rest.expect("a rest").token));
    p
}

#[test]
fn the_safe_triangle_points_to_a_submenu_at_the_right() {
    let t = SafeTriangle::new(pt(250., 110.), submenu_at(300.));
    // Toward the near edge, from the top corner to the bottom corner.
    assert!(t.contains(pt(270., 110.)));
    assert!(t.contains(pt(295., 260.)));
    assert!(t.contains(pt(299., 105.)));
    // Down the menu, away from the submenu, and behind the apex.
    assert!(!t.contains(pt(255., 200.)));
    assert!(!t.contains(pt(240., 110.)));
    // Past the near edge: in the submenu, not in the triangle.
    assert!(!t.contains(pt(310., 150.)));
}

#[test]
fn the_safe_triangle_points_to_the_left_when_the_submenu_opens_at_the_left() {
    let t = SafeTriangle::new(pt(250., 110.), submenu_at(20.));
    assert!(t.contains(pt(230., 110.)));
    assert!(t.contains(pt(222., 260.)));
    assert!(!t.contains(pt(270., 110.)));
    assert!(!t.contains(pt(245., 200.)));
}

#[test]
fn a_rest_of_150_ms_on_an_item_opens_its_submenu_without_the_focus() {
    let mut p = SubmenuPointer::default();
    let moved = p.moved(pt(200., 110.), MenuPlace::Parent(Sub::Status), None, false);
    let rest = moved.rest.expect("a rest");
    assert_eq!(rest.wait, SUBMENU_REST);
    assert_eq!(SUBMENU_REST, std::time::Duration::from_millis(150));
    assert_eq!(p.open(), None, "no submenu before the rest");
    assert!(p.rested(rest.token));
    assert_eq!(p.open(), Some(Sub::Status));
    assert!(
        !p.focused(),
        "a submenu that the pointer opens keeps the focus in the menu"
    );
}

#[test]
fn a_move_before_the_end_of_the_rest_starts_it_again() {
    let mut p = SubmenuPointer::default();
    let first = p.moved(pt(200., 110.), MenuPlace::Parent(Sub::Status), None, false);
    let second = p.moved(pt(201., 111.), MenuPlace::Parent(Sub::Status), None, false);
    assert!(!p.rested(first.rest.expect("a rest").token));
    assert_eq!(p.open(), None);
    assert!(p.rested(second.rest.expect("a rest").token));
    assert_eq!(p.open(), Some(Sub::Status));
}

#[test]
fn a_move_inside_the_triangle_does_not_switch_the_submenu() {
    let mut p = status_open();
    let menu_right = submenu_at(300.);
    p.moved(
        pt(250., 110.),
        MenuPlace::Parent(Sub::Status),
        Some(menu_right),
        false,
    );
    // Down and right over Add to shelf, toward the last status.
    let moved = p.moved(
        pt(265., 140.),
        MenuPlace::Parent(Sub::Shelves),
        Some(menu_right),
        false,
    );
    assert!(
        p.aiming(),
        "the items that the pointer crosses take no highlight"
    );
    let rest = moved.rest.expect("the wait in the triangle");
    assert_eq!(rest.wait, SUBMENU_AIM_WAIT);
    assert_eq!(SUBMENU_AIM_WAIT, std::time::Duration::from_millis(300));
    // The pointer moves on before the wait ends: the submenu stays.
    let moved = p.moved(
        pt(280., 170.),
        MenuPlace::Parent(Sub::Rating),
        Some(menu_right),
        false,
    );
    assert!(!p.rested(rest.token));
    // It reaches the submenu: the focus goes into it.
    p.moved(pt(310., 260.), MenuPlace::Submenu, Some(menu_right), false);
    assert!(!p.rested(moved.rest.expect("a wait").token));
    assert_eq!(p.open(), Some(Sub::Status));
    assert!(
        p.focused(),
        "the focus moves into a submenu that the pointer enters"
    );
    assert!(!p.aiming());
}

#[test]
fn a_stop_inside_the_triangle_counts_as_a_rest_on_the_item_under_the_pointer() {
    let mut p = status_open();
    let right = submenu_at(300.);
    p.moved(
        pt(250., 110.),
        MenuPlace::Parent(Sub::Status),
        Some(right),
        false,
    );
    let moved = p.moved(
        pt(270., 150.),
        MenuPlace::Parent(Sub::Rating),
        Some(right),
        false,
    );
    assert!(p.aiming());
    assert!(p.rested(moved.rest.expect("the wait").token));
    assert_eq!(p.open(), Some(Sub::Rating));
    assert!(
        !p.aiming(),
        "the item under the pointer takes the highlight"
    );
}

#[test]
fn a_move_out_of_the_triangle_onto_another_item_takes_the_normal_rest() {
    let mut p = status_open();
    let right = submenu_at(300.);
    p.moved(
        pt(250., 110.),
        MenuPlace::Parent(Sub::Status),
        Some(right),
        false,
    );
    // Straight down the menu: out of the triangle.
    let moved = p.moved(
        pt(250., 170.),
        MenuPlace::Parent(Sub::Rating),
        Some(right),
        false,
    );
    assert!(!p.aiming());
    let rest = moved.rest.expect("a rest");
    assert_eq!(rest.wait, SUBMENU_REST);
    // Back up toward the submenu: the triangle is gone, and the rest stays normal.
    let moved = p.moved(
        pt(265., 140.),
        MenuPlace::Parent(Sub::Shelves),
        Some(right),
        false,
    );
    assert_eq!(moved.rest.expect("a rest").wait, SUBMENU_REST);
    assert!(p.rested(moved.rest.expect("a rest").token));
    assert_eq!(p.open(), Some(Sub::Shelves));
}

#[test]
fn a_rest_on_another_item_closes_the_submenu() {
    let mut p = status_open();
    let moved = p.moved(
        pt(200., 300.),
        MenuPlace::Item,
        Some(submenu_at(300.)),
        false,
    );
    assert!(p.rested(moved.rest.expect("a rest").token));
    assert_eq!(p.open(), None);
}

#[test]
fn a_rest_on_an_item_without_a_submenu_does_nothing_while_none_is_open() {
    let mut p = SubmenuPointer::<Sub>::default();
    let moved = p.moved(pt(200., 300.), MenuPlace::Item, None, false);
    assert!(moved.rest.is_none());
}

#[test]
fn the_submenu_stays_while_the_pointer_is_outside_the_menus() {
    let mut p = status_open();
    let moved = p.moved(
        pt(900., 600.),
        MenuPlace::Outside,
        Some(submenu_at(300.)),
        false,
    );
    assert!(moved.rest.is_none());
    assert_eq!(p.open(), Some(Sub::Status));
}

#[test]
fn a_pointer_that_leaves_the_menu_ends_the_rest() {
    let mut p = SubmenuPointer::default();
    let moved = p.moved(pt(200., 110.), MenuPlace::Parent(Sub::Rating), None, false);
    p.moved(pt(900., 600.), MenuPlace::Outside, None, false);
    assert!(!p.rested(moved.rest.expect("a rest").token));
    assert_eq!(p.open(), None);
}

#[test]
fn a_scroll_under_a_still_pointer_opens_no_submenu() {
    let mut p = SubmenuPointer::default();
    p.moved(pt(200., 300.), MenuPlace::Item, None, false);
    // The items scroll: Status comes under the pointer, which does not move.
    let moved = p.moved(pt(200., 300.), MenuPlace::Parent(Sub::Status), None, false);
    assert!(moved.rest.is_none());
    assert_eq!(p.open(), None);
}

#[test]
fn a_press_opens_the_submenu_at_once_with_the_focus_and_a_second_press_keeps_it() {
    let mut p = SubmenuPointer::default();
    p.press(Sub::Shelves);
    assert_eq!(p.open(), Some(Sub::Shelves));
    assert!(p.focused());
    p.press(Sub::Shelves);
    assert_eq!(
        p.open(),
        Some(Sub::Shelves),
        "a press on the open item keeps it open"
    );
}

#[test]
fn a_press_on_an_item_ends_its_rest() {
    let mut p = SubmenuPointer::default();
    let moved = p.moved(pt(200., 110.), MenuPlace::Parent(Sub::Rating), None, false);
    p.press(Sub::Rating);
    assert!(!p.rested(moved.rest.expect("a rest").token));
    assert_eq!(p.open(), Some(Sub::Rating));
}

#[test]
fn right_gives_the_focus_to_a_submenu_that_the_pointer_opened() {
    let mut p = status_open();
    assert!(!p.focused());
    p.press(Sub::Status);
    assert_eq!(p.open(), Some(Sub::Status));
    assert!(p.focused());
}

#[test]
fn a_submenu_with_a_field_in_use_stays_under_a_drifting_pointer() {
    let mut p = SubmenuPointer::default();
    p.press(Sub::Shelves);
    // The user types in "New shelf"; the pointer drifts over Your rating.
    let moved = p.moved(pt(200., 170.), MenuPlace::Parent(Sub::Rating), None, true);
    assert!(moved.rest.is_none());
    assert_eq!(p.open(), Some(Sub::Shelves));
    assert!(
        p.aiming(),
        "Your rating takes no highlight beside Add to shelf"
    );
}

#[test]
fn close_ends_the_submenu_and_its_rest() {
    let mut p = SubmenuPointer::default();
    p.press(Sub::Status);
    let moved = p.moved(pt(200., 170.), MenuPlace::Parent(Sub::Rating), None, false);
    p.close();
    assert_eq!(p.open(), None);
    assert!(!p.focused());
    assert!(!p.rested(moved.rest.expect("a rest").token));
}
