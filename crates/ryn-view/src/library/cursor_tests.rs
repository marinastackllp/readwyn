use super::*;

#[test]
fn the_arrow_keys_move_the_cursor_through_a_grid_of_four_columns() {
    // 10 books in rows of 4: the cursor at book 5 (row 2, column 2).
    let step = |key| cursor_step(5, 10, 4, true, key);
    assert_eq!(step("left"), Some(4));
    assert_eq!(step("right"), Some(6));
    assert_eq!(step("up"), Some(1));
    assert_eq!(step("down"), Some(9));
    assert_eq!(step("home"), Some(0));
    assert_eq!(step("end"), Some(9));
    assert_eq!(step("pageup"), Some(0));
    assert_eq!(step("pagedown"), Some(9));
    assert_eq!(step("x"), None);
}

#[test]
fn the_cursor_stops_at_the_ends_and_the_list_has_one_column() {
    assert_eq!(cursor_step(0, 10, 4, true, "left"), Some(0));
    assert_eq!(cursor_step(9, 10, 4, true, "right"), Some(9));
    assert_eq!(cursor_step(8, 10, 4, true, "down"), Some(9));
    // The list: up and down move one row, left and right are not keys of the cursor.
    assert_eq!(cursor_step(3, 10, 1, false, "down"), Some(4));
    assert_eq!(cursor_step(3, 10, 1, false, "left"), None);
    assert_eq!(cursor_step(0, 0, 4, true, "down"), None);
}
