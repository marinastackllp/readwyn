//! The libraries and the rooms of the tests of the dressing (`tests/dressing.rs`,
//! `tests/dressing_plain.rs`).

use ryn_api::{BookId, Genre, Library3dBook};
use ryn_library3d::Tier;
use ryn_scene3d::build::{Placed, placements};
use ryn_scene3d::{Library3d, Light};

const GENRES: [Genre; 6] = [
    Genre::LiteraryFiction,
    Genre::MysteryThriller,
    Genre::ScienceFiction,
    Genre::History,
    Genre::Poetry,
    Genre::Other,
];

pub fn books(n: usize) -> Vec<Library3dBook> {
    (0..n)
        .map(|i| {
            let surname = format!("Author{:03}", (i * 7) % 211);
            Library3dBook {
                language: None,
                spine_ratio: None,
                id: BookId(i as u64 + 1),
                title: format!("Book {i}"),
                authors: vec![format!("Anna {surname}")],
                surname,
                series: None,
                year: Some(1950 + (i % 70) as i32),
                pages: Some(120 + ((i * 37) % 600) as u32),
                genre: GENRES[(i * 3) % GENRES.len()],
                genre_chosen: false,
                has_cover: false,
                cover_color: None,
                readable: true,
                status: None,
                percent_read: None,
            }
        })
        .collect()
}

pub fn library(n: usize) -> Library3d {
    Library3d::new(books(n), Tier::for_count(n))
}

pub fn by_room(lib: &Library3d, placed: &[Placed]) -> Vec<Vec<Placed>> {
    lib.layout
        .architecture
        .rooms
        .iter()
        .map(|r| {
            placed
                .iter()
                .filter(|p| {
                    let [x, y, z] = p.at.map(f64::from);
                    x >= r.min.x
                        && x <= r.max.x
                        && z >= r.min.z
                        && z <= r.max.z
                        && y >= r.min.y - 0.05
                        && y <= r.max.y
                })
                .cloned()
                .collect()
        })
        .collect()
}

/// No room shows the same thing twice with the same turn and size, at each size of library.
pub fn assert_no_thing_twice() {
    for n in [22, 600, 3_000, 6_000, 10_000, 60_000] {
        let lib = library(n);
        let placed = placements(&lib.layout, Light::Day);
        assert!(!placed.is_empty(), "{n}: nothing placed");
        for (room, things) in by_room(&lib, &placed).iter().enumerate() {
            for (i, a) in things.iter().enumerate() {
                for b in &things[i + 1..] {
                    // A radiator is a fixture of the building: two of the same can stand
                    // under two windows of a room.
                    // A print shares its artwork only with prints far away (see
                    // `prints_that_share_an_artwork_hang_far_apart`); the grand hall is one
                    // room of up to 100 m.
                    if a.name != b.name || a.name == "radiator" || a.name.starts_with("print ") {
                        continue;
                    }
                    let turn = (a.yaw - b.yaw).rem_euclid(std::f32::consts::TAU);
                    let turn = turn.min(std::f32::consts::TAU - turn);
                    let size = (a.scale / b.scale - 1.0).abs();
                    assert!(
                        turn > 0.03 || size > 0.008,
                        "{n} books, room {room}: {} twice with the same turn and size, at {:?} and {:?}",
                        a.name,
                        a.at,
                        b.at
                    );
                }
            }
        }
    }
}
