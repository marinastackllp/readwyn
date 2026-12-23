use ryn_api::{Genre, Library3dBook};

use crate::order::{Shelved, genre_sections};
use crate::physical::{BookSize, book_size};

pub const BAY_SHELVES: usize = 7;
/// In metres: a bay is 0.9 m wide, less two side panels of 2 cm and 1 cm of play.
pub const SHELF_LENGTH: f64 = 0.85;
pub const FILL: f64 = 0.86;
pub const BAY_BOOK_LENGTH: f64 = BAY_SHELVES as f64 * SHELF_LENGTH * FILL;
pub const ROOM_BAYS: usize = 8;
pub const MIN_ROOMS_PER_SIDE: usize = 5;
/// A library that needs more than twice this number of rooms gets more floors.
pub const MAX_ROOMS_PER_SIDE: usize = 15;

/// In metres: a small lean of 1°, and 1.8 mm for the average gap.
pub fn footprint(size: &BookSize) -> f64 {
    size.thickness + size.height * 1f64.to_radians().sin() + 0.0018
}

pub fn bays_for_length(length: f64) -> usize {
    ((length / BAY_BOOK_LENGTH) - 1e-9).ceil().max(1.0) as usize
}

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

pub fn bays_needed(sections: &[(Genre, f64)]) -> usize {
    bays_for_length(sections.iter().map(|(_, l)| l).sum())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HallSize {
    pub bays: usize,
    pub book_rooms: usize,
    pub floors: usize,
    pub rooms_per_side: usize,
    pub reading_rooms: usize,
}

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
