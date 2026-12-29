use crate::common;

use ryn_library3d::capacity::{HallSize, bays_needed, hall_size, section_lengths};
use ryn_library3d::order::shelf_order;

fn hall_for(total: usize) -> (HallSize, usize) {
    let books = common::sample_library(total);
    assert_eq!(books.len(), total);
    let order = shelf_order(&books);
    let sections = section_lengths(&books, &order);
    (hall_size(&sections), bays_needed(&sections))
}

#[test]
fn ten_thousand_books_fill_nine_rooms() {
    let (hall, shared) = hall_for(10_000);
    assert_eq!(hall.book_rooms, 9, "{hall:?}");
    assert_eq!(hall.floors, 1);
    assert_eq!(hall.rooms_per_side, 5);
    let per_bay = 10_000.0 / shared as f64;
    assert!((170.0..230.0).contains(&per_bay), "{per_bay} books per bay");
}
