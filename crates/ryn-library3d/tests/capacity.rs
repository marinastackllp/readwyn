//! The bays, rooms, and floors that large libraries need (`docs/library/3d.md`,
//! "The tiers").

mod common;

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
    println!("10,000 books: {hall:?}; {shared} bays if the genres shared bays");
    assert_eq!(hall.book_rooms, 9, "{hall:?}");
    assert_eq!(hall.floors, 1);
    assert_eq!(hall.rooms_per_side, 5);
    // A bay holds about 200 books.
    let per_bay = 10_000.0 / shared as f64;
    assert!((170.0..230.0).contains(&per_bay), "{per_bay} books per bay");
}

#[test]
fn forty_thousand_books_fill_about_thirty_rooms() {
    let (hall, _) = hall_for(40_000);
    println!("40,000 books: {hall:?}");
    assert!((27..=33).contains(&hall.book_rooms), "{hall:?}");
    assert_eq!(hall.floors, hall.book_rooms.div_ceil(30));
}

#[test]
fn sixty_thousand_books_need_two_floors() {
    let (hall, _) = hall_for(60_000);
    println!("60,000 books: {hall:?}");
    assert_eq!(hall.floors, 2, "{hall:?}");
    assert!(hall.rooms_per_side <= 15);
}
