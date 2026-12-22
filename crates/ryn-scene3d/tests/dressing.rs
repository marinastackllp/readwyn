//! The dressing of the rooms (`docs/library/3d.md`, "Materials and models"): one view never
//! shows the same thing twice with the same turn and size; the chairs, the lamps, and the
//! things on the tables vary; everything on a floor touches it with a contact shadow.

#[path = "support/dressing.rs"]
mod support;

use std::collections::{HashMap, HashSet};

use ryn_scene3d::Light;
use ryn_scene3d::build::{Placed, placements};
use support::library;

#[test]
fn no_room_shows_the_same_thing_twice_with_the_same_turn_and_size() {
    support::assert_no_thing_twice();
}

#[test]
fn the_chairs_lamps_and_things_on_the_tables_vary() {
    for n in [3_000, 10_000] {
        let lib = library(n);
        let placed = placements(&lib.layout, Light::Day);
        let kinds = |prefix: &str| -> HashSet<&str> {
            placed
                .iter()
                .filter(|p| p.name.starts_with(prefix))
                .map(|p| p.name.as_str())
                .collect()
        };
        assert!(
            kinds("chair").len() >= 3,
            "{n}: chairs {:?}",
            kinds("chair")
        );
        assert!(
            kinds("table lamp").len() >= 3,
            "{n}: table lamps {:?}",
            kinds("table lamp")
        );
        let on_tables = kinds("on table");
        assert!(on_tables.len() >= 5, "{n}: on the tables {on_tables:?}");
    }
}

#[test]
fn the_chairs_of_a_table_stand_as_people_leave_them() {
    let lib = library(3_000);
    let placed = placements(&lib.layout, Light::Day);
    let chairs: Vec<&Placed> = placed
        .iter()
        .filter(|p| p.name.starts_with("chair"))
        .collect();
    assert!(chairs.len() >= 8);
    // Not in rows: the turns of the chairs that face the same way spread over at least 20°.
    let mut by_side: HashMap<i32, Vec<f32>> = HashMap::new();
    for c in &chairs {
        let side = (c.yaw.sin() * 2.0).round() as i32;
        by_side.entry(side).or_default().push(c.yaw);
    }
    for (side, yaws) in by_side {
        if yaws.len() < 4 {
            continue;
        }
        let lo = yaws.iter().copied().fold(f32::MAX, f32::min);
        let hi = yaws.iter().copied().fold(f32::MIN, f32::max);
        assert!(hi - lo > 0.35, "side {side}: the chairs stand in a row");
    }
}

#[test]
fn every_radiator_stands_against_a_wall() {
    for n in [22, 200, 600, 1_200, 3_000, 10_000, 60_000] {
        let lib = library(n);
        let placed = placements(&lib.layout, Light::Day);
        let pieces: Vec<_> = lib
            .layout
            .architecture
            .walls
            .iter()
            .flat_map(|w| w.pieces())
            .collect();
        let radiators: Vec<&Placed> = placed.iter().filter(|p| p.name == "radiator").collect();
        for r in radiators {
            let back = [
                r.at[0] - r.yaw.sin() * 0.12,
                r.at[1],
                r.at[2] - r.yaw.cos() * 0.12,
            ]
            .map(f64::from);
            let inside = pieces.iter().any(|(lo, hi)| {
                back[0] >= lo.x - 0.01
                    && back[0] <= hi.x + 0.01
                    && back[1] >= lo.y
                    && back[1] <= hi.y
                    && back[2] >= lo.z - 0.01
                    && back[2] <= hi.z + 0.01
            });
            assert!(
                inside,
                "{n} books: a radiator at {:?} has no wall behind it",
                r.at
            );
        }
    }
}

/// A radiator under a window takes the part of the wall beside the bookcase: at the full
/// width it stood through the bookcase.
#[test]
fn no_radiator_stands_in_a_bookcase() {
    use ryn_library3d::layout::FurnitureKind;
    let mut checked = 0;
    for n in [22, 600, 3_000, 10_000, 60_000] {
        let lib = library(n);
        let placed = placements(&lib.layout, Light::Day);
        for r in placed.iter().filter(|p| p.name == "radiator") {
            let along = [r.yaw.cos(), -r.yaw.sin()];
            for f in &lib.layout.architecture.furniture {
                if f.kind != FurnitureKind::Bookcase {
                    continue;
                }
                checked += 1;
                let (sin, cos) = (f.facing as f32).sin_cos();
                let half = [f.size.x as f32 / 2.0, f.size.z as f32 / 2.0];
                for k in 0..=20 {
                    let t = (k as f32 / 20.0 - 0.5) * r.scale;
                    let d = [
                        r.at[0] + along[0] * t - f.position.x as f32,
                        r.at[2] + along[1] * t - f.position.z as f32,
                    ];
                    let local = [d[0] * cos - d[1] * sin, d[0] * sin + d[1] * cos];
                    let inside = local[0].abs() < half[0] && local[1].abs() < half[1];
                    let level = (r.at[1] - f.position.y as f32).abs() < 1.5;
                    assert!(!(inside && level), "{n} books: a radiator at {:?}", r.at);
                }
            }
        }
    }
    assert!(checked > 0, "no radiator and bookcase");
}

#[test]
fn prints_that_share_an_artwork_hang_far_apart() {
    for n in [10_000, 60_000] {
        let lib = library(n);
        let placed = placements(&lib.layout, Light::Day);
        let prints: Vec<&Placed> = placed
            .iter()
            .filter(|p| p.name.starts_with("print "))
            .collect();
        assert!(prints.len() > 20, "{n}: {} prints", prints.len());
        for (i, a) in prints.iter().enumerate() {
            for b in &prints[i + 1..] {
                if a.name != b.name {
                    continue;
                }
                let d = (0..3)
                    .map(|k| (a.at[k] - b.at[k]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                assert!(
                    d > 12.0,
                    "{n} books: {} at {:?} and {:?}, {d:.1} m apart",
                    a.name,
                    a.at,
                    b.at
                );
            }
        }
        let kinds: HashSet<&str> = prints
            .iter()
            .map(|p| p.name.split(' ').nth(1).unwrap_or(""))
            .collect();
        assert!(kinds.len() >= 6, "{n}: kinds {kinds:?}");
    }
}
