//! How many bays and rooms the books of a library need (`docs/library/3d.md`, "The
//! bay" and "The tiers"). The capacity comes from the thickness of the books, not from
//! their number.

use ryn_api::{Genre, Library3dBook};

use crate::order::{Shelved, genre_sections};
use crate::physical::{BookSize, book_size};

pub const BAY_SHELVES: usize = 7;
/// The length of one shelf that books can take, in metres: the bay is 0.9 m wide, with
/// side panels of 2 cm and 1 cm of play.
pub const SHELF_LENGTH: f64 = 0.85;
/// The share of [`SHELF_LENGTH`] that the books of a full shelf fill: 86 %. The rest is the
/// spare space of the shelf.
pub const FILL: f64 = 0.86;
/// The length of books that one bay holds when it is full, in metres: 7 × 0.85 × 0.86 =
/// 5.12 m, about 200 books.
pub const BAY_BOOK_LENGTH: f64 = BAY_SHELVES as f64 * SHELF_LENGTH * FILL;
/// The bays of one book room of the grand hall: 2 on each side wall and 4 on the back
/// wall.
pub const ROOM_BAYS: usize = 8;
pub const MIN_ROOMS_PER_SIDE: usize = 5;
/// The most book rooms on each side of one floor of the grand hall. A library that needs
/// more than twice this number of rooms gets more floors (`docs/library/3d.md`,
/// "Capacity").
pub const MAX_ROOMS_PER_SIDE: usize = 15;

/// The length of shelf that a book takes: its thickness, plus its height × sin 1° for a
/// small lean, plus 1.8 mm for the average gap.
pub fn footprint(size: &BookSize) -> f64 {
    size.thickness + size.height * 1f64.to_radians().sin() + 0.0018
}

/// The number of whole bays that a length of books needs, at least 1.
pub fn bays_for_length(length: f64) -> usize {
    ((length / BAY_BOOK_LENGTH) - 1e-9).ceil().max(1.0) as usize
}

/// The genre sections of a library in shelf order, each with the length of shelf that
/// its books take. `order` is [`crate::order::shelf_order`] of `books`.
pub fn section_lengths(books: &[Library3dBook], order: &[Shelved]) -> Vec<(Genre, f64)> {
    genre_sections(order)
        .into_iter()
        .map(|section| {
            let length = order[section.range]
                .iter()
                .map(|s| footprint(&book_size(&books[s.book], s.genre)))
                .sum();
            (section.key, length)
        })
        .collect()
}

/// The bays that a library needs if its books share bays: the total length of the books
/// in whole bays.
pub fn bays_needed(sections: &[(Genre, f64)]) -> usize {
    bays_for_length(sections.iter().map(|(_, l)| l).sum())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HallSize {
    /// The bays with books. Each genre takes whole bays.
    pub bays: usize,
    pub book_rooms: usize,
    pub floors: usize,
    pub rooms_per_side: usize,
    pub reading_rooms: usize,
}

/// The size of the grand hall for genre sections of these lengths.
///
/// - Each genre is one section, and a section takes whole bays.
/// - A room holds 8 bays; the sections run on from room to room.
/// - A floor has at most 15 rooms on each side, so a library that needs more than 30
///   rooms gets more floors.
/// - Each side of each floor has half of the rooms that the books need on that floor,
///   rounded up, and at least 5.
pub fn hall_size(sections: &[(Genre, f64)]) -> HallSize {
    let bays: usize = sections.iter().map(|(_, l)| bays_for_length(*l)).sum();
    let book_rooms = bays.div_ceil(ROOM_BAYS).max(1);
    let floors = book_rooms.div_ceil(2 * MAX_ROOMS_PER_SIDE).max(1);
    let rooms_per_side = book_rooms.div_ceil(2 * floors).max(MIN_ROOMS_PER_SIDE);
    HallSize {
        bays,
        book_rooms,
        floors,
        rooms_per_side,
        reading_rooms: 2 * rooms_per_side * floors - book_rooms,
    }
}

#[cfg(test)]
#[path = "capacity_tests.rs"]
mod tests;
