use ryn_library3d::layout::{
    FurnitureKind, Library3d, ObjectKind, RoomKind, facing_right, facing_vector,
};
use ryn_library3d::movement::Vec3;
use ryn_library3d::tier::Tier;

use crate::common::{self, built};

fn solid_at(lib: &Library3d, p: Vec3) -> bool {
    lib.world.solids().iter().any(|s| {
        p.x > s.min.x
            && p.x < s.max.x
            && p.z > s.min.z
            && p.z < s.max.z
            && p.y + 0.3 > s.min.y
            && p.y + 0.3 < s.max.y
    })
}

#[test]
fn the_home_library_has_a_writing_desk() {
    for n in [600, 1_200] {
        let lib = built(n);
        let desks = lib
            .architecture
            .furniture
            .iter()
            .filter(|f| f.kind == FurnitureKind::Desk)
            .count();
        assert_eq!(desks, 1, "{n} books");
    }
}

#[test]
fn the_rooms_of_the_grand_hall_are_furnished_and_not_mirrored() {
    let lib = common::small_hall();
    let a = &lib.architecture;
    let reading: Vec<_> = a
        .rooms
        .iter()
        .filter(|r| matches!(r.kind, RoomKind::ReadingRoom(_)))
        .collect();
    let book_rooms: Vec<_> = a
        .rooms
        .iter()
        .filter(|r| matches!(r.kind, RoomKind::BookRoom(_)))
        .collect();
    assert!(!reading.is_empty() && !book_rooms.is_empty());
    let inside = |r: &&ryn_library3d::layout::Room, p: Vec3| {
        p.x > r.min.x && p.x < r.max.x && p.z > r.min.z && p.z < r.max.z && p.y >= r.min.y - 0.01
    };
    for r in &reading {
        let here: Vec<_> = a
            .furniture
            .iter()
            .filter(|f| inside(r, f.position))
            .collect();
        assert!(
            here.iter().any(|f| f.kind == FurnitureKind::Desk),
            "a reading room without a desk"
        );
        let mid = (r.min.z + r.max.z) / 2.0;
        let chairs: Vec<Vec3> = here
            .iter()
            .filter(|f| f.kind == FurnitureKind::Armchair)
            .map(|f| f.position)
            .collect();
        let mirrored = chairs.iter().all(|c| {
            chairs
                .iter()
                .any(|d| (d.x - c.x).abs() < 0.05 && ((d.z - mid) + (c.z - mid)).abs() < 0.05)
        });
        assert!(
            !mirrored,
            "the armchairs of a reading room are mirrored: {chairs:?}"
        );
    }
    let with_cabinet = book_rooms
        .iter()
        .filter(|r| {
            a.furniture
                .iter()
                .any(|f| f.kind == FurnitureKind::Cabinet && inside(r, f.position))
        })
        .count();
    assert!(
        with_cabinet * 2 >= book_rooms.len(),
        "{with_cabinet} of {} book rooms have a cabinet",
        book_rooms.len()
    );
}

#[test]
fn the_furniture_on_the_floors_is_solid() {
    for common::Space { name, lib, .. } in common::each_space() {
        for f in &lib.architecture.furniture {
            if matches!(
                f.kind,
                FurnitureKind::Rug
                    | FurnitureKind::Rail
                    | FurnitureKind::Ladder
                    | FurnitureKind::NoticeBoard
            ) {
                continue;
            }
            assert!(
                solid_at(&lib, f.position),
                "{name}: no solid under {:?} at {:?}",
                f.kind,
                f.position
            );
        }
    }
}

fn kinds_in(lib: &Library3d, r: &ryn_library3d::layout::Room) -> Vec<FurnitureKind> {
    lib.architecture
        .furniture
        .iter()
        .filter(|f| {
            let p = f.position;
            p.x >= r.min.x - 0.05
                && p.x <= r.max.x + 0.05
                && p.z >= r.min.z - 0.05
                && p.z <= r.max.z + 0.05
                && p.y >= r.min.y - 0.01
                && p.y < r.max.y
        })
        .map(|f| f.kind)
        .collect()
}

#[test]
fn the_reading_rooms_are_lived_in_and_differ_from_their_neighbours() {
    // About four and six rooms with books: the reading rooms are in other places.
    for n in [1_200, 2_400] {
        let lib = Library3d::new(&common::thick_library(n), Tier::Hall);
        let rooms: Vec<_> = lib
            .architecture
            .rooms
            .iter()
            .filter(|r| matches!(r.kind, RoomKind::ReadingRoom(_)))
            .collect();
        assert!(!rooms.is_empty(), "{n}");
        let mut plans = Vec::new();
        for r in &rooms {
            let k = kinds_in(&lib, r);
            let has = |kind: FurnitureKind| k.contains(&kind);
            let long_table = k
                .iter()
                .any(|f| matches!(f, FurnitureKind::ReadingTable { .. }));
            assert!(has(FurnitureKind::Sofa) || long_table, "{n}: {k:?}");
            for kind in [
                FurnitureKind::CoatStand,
                FurnitureKind::UmbrellaStand,
                FurnitureKind::NoticeBoard,
                FurnitureKind::Desk,
                FurnitureKind::Bookcase,
            ] {
                assert!(has(kind), "{n}: no {kind:?} in a reading room: {k:?}");
            }
            assert!(
                has(FurnitureKind::MagazineRack) || has(FurnitureKind::Trolley),
                "{n}: {k:?}"
            );
            assert!(k.len() >= 10, "{n}: only {} pieces: {k:?}", k.len());
            plans.push((r, k));
        }
        for (a, ka) in &plans {
            for (b, kb) in &plans {
                let next = (a.min.z - b.max.z).abs() < 0.5
                    && (a.min.x - b.min.x).abs() < 0.1
                    && a.floor == b.floor;
                if next {
                    let mut sa = ka.clone();
                    let mut sb = kb.clone();
                    let key = |f: &FurnitureKind| format!("{f:?}");
                    sa.sort_by_key(key);
                    sb.sort_by_key(key);
                    assert_ne!(
                        sa, sb,
                        "{n}: two reading rooms side by side have the same plan"
                    );
                }
            }
        }
    }
}

#[test]
fn the_walls_of_the_hall_and_the_galleries_vary() {
    let lib = common::hall_of_two_floors();
    let a = &lib.architecture;
    let hall = a.rooms.iter().find(|r| r.kind == RoomKind::Hall).unwrap();
    for floor in 0..2 {
        let y = floor as f64 * 4.8;
        for side in [-1.0, 1.0] {
            let mut along: Vec<(f64, FurnitureKind)> = a
                .furniture
                .iter()
                .filter(|f| {
                    (f.position.y - y).abs() < 0.01
                        && f.position.x * side > hall.max.x - 1.2
                        && f.position.z < 85.0
                        && !matches!(f.kind, FurnitureKind::Rug | FurnitureKind::FloorLamp)
                })
                .map(|f| (f.position.z, f.kind))
                .collect();
            along.sort_by(|p, q| p.0.total_cmp(&q.0));
            let kinds: std::collections::HashSet<String> =
                along.iter().map(|(_, k)| format!("{k:?}")).collect();
            assert!(kinds.len() >= 4, "floor {floor}, side {side}: {kinds:?}");
        }
    }
}

#[test]
fn no_furniture_hides_a_print() {
    let mut prints = 0;
    for common::Space { name, lib, .. } in common::each_space() {
        for o in lib.objects.iter().filter(|o| o.kind == ObjectKind::Print) {
            prints += 1;
            let out = facing_vector(o.facing);
            let along = facing_right(o.facing);
            for f in &lib.architecture.furniture {
                let (front, side) = (facing_vector(f.facing), facing_right(f.facing));
                for (a, up) in [
                    (-0.4, -0.4),
                    (0.4, -0.4),
                    (0.0, 0.0),
                    (-0.4, 0.4),
                    (0.4, 0.4),
                ] {
                    let mut p = o.position + along * (a * o.size.x) + out * 0.1 - f.position;
                    p.y += up * o.size.y;
                    let hidden = p.dot(side).abs() < f.size.x / 2.0
                        && p.dot(front).abs() < f.size.z / 2.0
                        && (0.0..f.size.y).contains(&p.y);
                    assert!(
                        !hidden,
                        "{name}: the {:?} at {:?} stands before the print at {:?}",
                        f.kind, f.position, o.position
                    );
                }
            }
        }
    }
    assert!(prints > 50, "{prints}");
}
