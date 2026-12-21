use super::*;

fn moved(index: u32) -> MovedDraw {
    MovedDraw {
        index,
        instance: crate::BookInstance::default(),
        open: 0.25,
        lying: 0.0,
        cover: None,
        page: None,
        pages: 0,
        share: 0.5,
        hand: 0.75,
        light_shift: [1.0, 2.0, 3.0],
        under: ([0.0; 4], [0.0; 4]),
    }
}

#[test]
fn the_books_in_their_places_hide_the_moved_books() {
    let draw = hidden_books(&[moved(4), moved(9)]);
    assert_eq!(draw.hidden_count, 2);
    assert_eq!(&draw.hidden[..2], &[4, 9]);
}

#[test]
fn a_moved_book_is_the_book_mesh_with_the_values_of_the_frame() {
    let draw = moved_book(&moved(4));
    assert_eq!((draw.moved, draw.mesh, draw.cover), (1, 1, 0));
    assert_eq!((draw.open, draw.share, draw.hand), (0.25, 0.5, 0.75));
    assert_eq!(draw.light_shift, [1.0, 2.0, 3.0]);
}

#[test]
fn a_range_of_books_joins_the_range_before_it_if_it_follows_it() {
    let mut ranges = Vec::new();
    push_range(&mut ranges, 0, 4);
    push_range(&mut ranges, 4, 4);
    push_range(&mut ranges, 16, 4);
    assert_eq!(ranges, vec![(0, 8), (16, 4)]);
}
