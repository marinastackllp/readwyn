use super::*;

#[test]
fn the_cover_shrinks_before_the_column_and_the_column_stops_at_720() {
    assert_eq!(book_columns(1280.), (240., 680.));
    assert_eq!(book_columns(960.), (180., 420.));
    assert_eq!(book_columns(1600.), (240., 720.));
}

#[test]
fn larger_text_gives_the_column_its_room_with_a_smaller_cover() {
    assert_eq!(book_layout(1024., true).columns, (168., 524.));
    assert_eq!(book_layout(1024., true).pad, 32.);
    assert_eq!(book_layout(1280., false).columns, book_columns(1280.));
}

#[test]
fn with_larger_text_the_page_stacks_when_the_column_would_be_narrow() {
    assert!(!book_layout(1024., true).stacked);
    let at_150 = book_layout(853., true);
    assert!(at_150.stacked);
    assert_eq!(at_150.columns, (120., 553.));
    let at_200 = book_layout(640., true);
    assert!(at_200.stacked);
    assert_eq!(at_200.columns, (120., 520.));
    assert!(!book_layout(960., false).stacked);
}
