use ryn_library3d::Tier;
use ryn_scene3d::build::{Placed, placements};
use ryn_scene3d::{Library3d, Light};

#[path = "books.rs"]
mod library_books;

use library_books::books;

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

pub fn assert_no_thing_twice() {
    for n in [22, 600, 3_000, 6_000, 10_000, 60_000] {
        let lib = library(n);
        let placed = placements(&lib.layout, Light::Day);
        assert!(!placed.is_empty(), "{n}: nothing placed");
        for (room, things) in by_room(&lib, &placed).iter().enumerate() {
            for (i, a) in things.iter().enumerate() {
                for b in &things[i + 1..] {
                    // Two of the same radiator can stand under two windows of a room.
                    // `prints_that_share_an_artwork_hang_far_apart` checks the prints.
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
