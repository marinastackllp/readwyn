use super::*;

#[test]
fn the_reference_window_has_six_columns() {
    // 1280 px less the sidebar (236) and the body padding (2 x 28).
    let (columns, tile) = grid_columns(988., TILE_MIN);
    assert_eq!(columns, 6);
    // `.grid`: `1fr` columns, not rounded.
    assert_eq!(tile, 868. / 6.);
    assert_eq!(grid_columns(988., TILE_MIN_LARGE).0, 5);
    assert_eq!(grid_columns(300., TILE_MIN).0, 2);
}

#[test]
fn with_larger_text_the_list_drops_its_last_columns_for_the_title() {
    // Without Larger text the table keeps its five columns.
    assert_eq!(shown_columns(300., &COLUMNS, false), 5);
    // 1024 px at 125 %: 732 px of table. With "Added" the title would have 136 px, so
    // "Added" goes.
    assert_eq!(shown_columns(732., &COLUMNS, true), 4);
    // 853 px at 150 %: 561 px; Status, Progress, and Rating stay.
    assert_eq!(shown_columns(561., &COLUMNS, true), 3);
    // 640 px at 200 % with the rail: 528 px; Status and Progress stay.
    assert_eq!(shown_columns(528., &COLUMNS, true), 2);
}
