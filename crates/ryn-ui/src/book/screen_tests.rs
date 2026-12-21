use super::*;

#[test]
fn the_cover_shrinks_before_the_column_and_the_column_stops_at_720() {
    // 1280 px: 964 px of room; the cover keeps 240 px.
    assert_eq!(book_columns(1280.), (240., 680.));
    // 960 px: 644 px of room; the cover shrinks to 180 px.
    assert_eq!(book_columns(960.), (180., 420.));
    assert_eq!(book_columns(1600.), (240., 720.));
}

#[test]
fn larger_text_gives_the_column_its_room_with_a_smaller_cover() {
    // Larger text lays out 1280 px at 1024 px (`BookLarger.dc.html`): 32 px in from each
    // side and between the columns, and a cover of 168 px.
    assert_eq!(book_layout(1024., true).columns, (168., 524.));
    assert_eq!(book_layout(1024., true).pad, 32.);
    assert_eq!(book_layout(1280., false).columns, book_columns(1280.));
}

#[test]
fn with_larger_text_the_page_stacks_when_the_column_would_be_narrow() {
    // 125 % keeps the cover beside the column.
    assert!(!book_layout(1024., true).stacked);
    // 150 % (853 px, the sidebar of 236 px): 553 px of room; 168 px of cover and 32 px
    // would leave 353 px. The cover of 120 px stands beside the title, and the column
    // takes the room (`BookLarger150.dc.html`).
    let at_150 = book_layout(853., true);
    assert!(at_150.stacked);
    assert_eq!(at_150.columns, (120., 553.));
    // 200 % (640 px, the rail of 56 px): 520 px of room.
    let at_200 = book_layout(640., true);
    assert!(at_200.stacked);
    assert_eq!(at_200.columns, (120., 520.));
    // Without Larger text the page never stacks.
    assert!(!book_layout(960., false).stacked);
}
