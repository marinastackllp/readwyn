use super::*;

#[test]
fn the_reference_window_has_six_columns() {
    let (columns, tile) = grid_columns(988., TILE_MIN);
    assert_eq!(columns, 6);
    assert_eq!(tile, 868. / 6.);
    assert_eq!(grid_columns(988., TILE_MIN_LARGE).0, 5);
    assert_eq!(grid_columns(300., TILE_MIN).0, 2);
}

#[test]
fn with_larger_text_the_list_drops_its_last_columns_for_the_title() {
    assert_eq!(shown_columns(300., COLUMNS.into_iter(), false), 5);
    assert_eq!(shown_columns(732., COLUMNS.into_iter(), true), 4);
    assert_eq!(shown_columns(561., COLUMNS.into_iter(), true), 3);
    assert_eq!(shown_columns(528., COLUMNS.into_iter(), true), 2);
}
