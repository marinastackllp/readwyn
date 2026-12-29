use super::*;

fn moved(index: u32) -> MovedDraw {
    MovedDraw {
        index,
        instance: crate::BookInstance::default(),
        open: 0.0,
        lying: 0.0,
        cover: None,
        page: None,
        pages: 0,
        share: 0.0,
        hand: 0.0,
        light_shift: [0.0; 3],
        under: ([0.0; 4], [0.0; 4]),
    }
}

#[test]
fn the_books_in_their_places_hide_the_moved_books() {
    let draw = hidden_books(&[moved(4), moved(9)]);
    assert_eq!(draw.moved, 0);
    assert_eq!(&draw.hidden[..draw.hidden_count as usize], &[4, 9]);
}

#[test]
fn a_range_of_books_joins_the_range_before_it_if_it_follows_it() {
    let mut ranges = Vec::new();
    push_range(&mut ranges, 0, 4);
    push_range(&mut ranges, 4, 4);
    push_range(&mut ranges, 16, 4);
    assert_eq!(ranges, vec![(0, 8), (16, 4)]);
}
