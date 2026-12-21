//! The places to read (`docs/library/3d.md`, "Reading at a table"): every tier has a
//! table, a desk, or a side table within reach of every bay; the way there goes through
//! no solid; the seat looks down at the book on the top; and nothing else stands where the
//! open book lies.

use ryn_library3d::layout::{
    FurnitureKind, Library3d, READ_REACH, ReadRoute, Spot, Surface,
    reading::{CLEAR_ALONG, READING_TABLE_HALF},
};
use ryn_library3d::movement::{EYE, Pose, Sit, VIEW_FOV_DEGREES, Vec3, Walk};
use ryn_library3d::tier::Tier;

mod common;

const SIZES: [usize; 8] = [22, 200, 600, 1_200, 3_000, 5_000, 10_000, 60_000];

fn built(n: usize) -> Library3d {
    Library3d::new(&common::library(n), Tier::for_count(n))
}

/// The view of the first book of each bay with books: where the user stands when they
/// take a book out and click "Read".
fn bay_views(lib: &Library3d) -> Vec<(usize, Vec3)> {
    lib.bays
        .iter()
        .enumerate()
        .filter(|(_, b)| !b.books.is_empty())
        .map(|(i, b)| (i, lib.view_of_book(b.books.start).eye))
        .collect()
}

/// The walk of a read from `from` to the stand point, with the book in the hand, and the
/// sit down from there to the seat.
fn walk(lib: &Library3d, from: Vec3, route: &ReadRoute) -> (Walk, Sit) {
    let place = &lib.reading_places[route.place];
    let start = Pose::looking_at(from, route.route.waypoints[0]);
    let ways = &route.route.waypoints[..route.route.waypoints.len() - 1];
    let w = Walk::new(start, ways, place.seated().yaw);
    let sit = Sit::down(w.end(), place.seated());
    (w, sit)
}

#[test]
fn every_tier_has_a_place_to_read_within_reach_of_every_bay() {
    for n in SIZES {
        let lib = built(n);
        assert!(!lib.reading_places.is_empty(), "{n}: no place to read");
        let allowed: &[Surface] = match lib.tier {
            Tier::Nook => &[Surface::SideTable],
            Tier::Home => &[Surface::SideTable, Surface::Desk],
            Tier::Gallery | Tier::Hall => &[Surface::ReadingTable, Surface::Desk],
        };
        for p in &lib.reading_places {
            assert!(allowed.contains(&p.surface), "{n}: {:?}", p.surface);
        }
        let mut longest: f64 = 0.0;
        for (bay, from) in bay_views(&lib) {
            let route = lib
                .route_to_read(from)
                .unwrap_or_else(|| panic!("{n}: no place to read near bay {bay} ({from:?})"));
            assert!(
                route.length <= READ_REACH,
                "{n}: bay {bay}: {}",
                route.length
            );
            longest = longest.max(route.length);
        }
        println!(
            "{n} books ({:?}): the longest walk to a table {longest:.1} m",
            lib.tier
        );
    }
}

#[test]
fn the_way_to_a_place_to_read_goes_through_no_solid() {
    for n in SIZES {
        let lib = built(n);
        for (bay, from) in bay_views(&lib) {
            let route = lib.route_to_read(from).unwrap();
            let place = &lib.reading_places[route.place];
            let (w, sit) = walk(&lib, from, &route);
            let steps = (w.duration() / 0.01).ceil() as usize;
            for i in 0..=steps {
                let eye = w.pose_at(w.duration() * i as f64 / steps as f64).eye;
                assert!(
                    !lib.world.contains(eye) && lib.world.is_free(eye.x, eye.z, place.floor_y),
                    "{n}: bay {bay}: the walk passes through a solid at {eye:?}"
                );
            }
            assert!(w.end().eye.distance(place.stand) < 1e-9);
            for i in 0..=100 {
                let eye = sit.pose_at(sit.duration() * i as f64 / 100.0).eye;
                assert!(
                    !lib.world.contains(eye),
                    "{n}: bay {bay}: the sit passes through a solid at {eye:?}"
                );
            }
        }
    }
}

#[test]
fn the_seat_looks_down_at_the_book_on_the_top_of_its_furniture() {
    for n in SIZES {
        let lib = built(n);
        for p in &lib.reading_places {
            let f = &lib.architecture.furniture[p.furniture];
            let top = match f.kind {
                FurnitureKind::ReadingTable { .. } => f.position.y + 0.76,
                FurnitureKind::Desk => f.position.y + f.size.y,
                FurnitureKind::SideTable => f.position.y + f.size.y.max(0.45),
                other => panic!("{n}: a place to read on {other:?}"),
            };
            assert!((p.spot.y - top).abs() < 1e-9, "{n}: {p:?}");
            assert!((p.spot - f.position).flat_length() < f.size.z.max(f.size.x) / 2.0);
            assert!(
                !lib.world.contains(p.eye),
                "{n}: the seat is in a solid: {p:?}"
            );
            assert!((p.stand.y - p.floor_y - EYE).abs() < 1e-9);
            assert!(lib.world.is_free(p.stand.x, p.stand.z, p.floor_y));
            assert!((p.stand - p.eye).flat_length() < 2.2, "{n}: {p:?}");
            if f.kind == FurnitureKind::SideTable {
                // In the armchair beside the side table, the book open in the hands.
                assert!(p.hold.is_some(), "{n}: {p:?}");
                continue;
            }
            assert_eq!(p.hold, None);
            assert_eq!(p.book(), p.spot);
            let pose = Pose::looking_at(p.eye, p.spot);
            let down = -pose.pitch.to_degrees();
            assert!(
                (35.0..60.0).contains(&down),
                "{n}: {down:.0}° down at {p:?}"
            );
            let d = p.eye.distance(p.spot);
            assert!((0.55..0.85).contains(&d), "{n}: {d:.2} m from the book");
            let flat = Vec3::new(p.spot.x - p.eye.x, 0.0, p.spot.z - p.eye.z);
            assert!(flat.dot(p.facing) > 0.0);
        }
    }
}

/// At a side table (the reading nook and the home library) the reader sits in the armchair
/// beside it, as a person sits back in an armchair: the eye about 1.1 m above the floor,
/// over the seat and in front of the back, looking the way the armchair faces. The book
/// opens in the hands, at reading distance in front of the eye, a little low, not on the
/// low side table: from the old seat over the table, the view looked down at the table at
/// about 45 degrees, and it did not read as a person in an armchair.
#[test]
fn at_a_side_table_the_reader_sits_in_the_armchair_with_the_book_in_the_hands() {
    let mut seen = 0;
    for n in [22, 200, 600, 1_200] {
        let lib = built(n);
        for p in lib
            .reading_places
            .iter()
            .filter(|p| p.surface == Surface::SideTable)
        {
            seen += 1;
            let chair = lib
                .architecture
                .furniture
                .iter()
                .filter(|c| c.kind == FurnitureKind::Armchair)
                .min_by(|a, b| {
                    (a.position - p.eye)
                        .flat_length()
                        .total_cmp(&(b.position - p.eye).flat_length())
                })
                .expect("an armchair");
            let facing = Vec3::new(chair.facing.sin(), 0.0, chair.facing.cos());
            assert!(
                (p.eye - chair.position).flat_length() < 0.2,
                "{n}: {p:?} {chair:?}"
            );
            let height = p.eye.y - p.floor_y;
            assert!(
                (1.0..1.2).contains(&height),
                "{n}: the eye {height:.2} m above the floor"
            );
            assert!(
                p.facing.dot(facing) > 0.99,
                "{n}: {:?} {facing:?}",
                p.facing
            );
            // The book in the hands: in front of the eye, at reading distance, a little low.
            let hold = p.hold.unwrap();
            assert_eq!(p.book(), hold);
            let to = hold - p.eye;
            let d = to.length();
            assert!(
                (0.35..0.5).contains(&d),
                "{n}: the book {d:.2} m from the eye"
            );
            let down = (-to.y / to.flat_length()).atan().to_degrees();
            assert!(
                (20.0..40.0).contains(&down),
                "{n}: the book {down:.0}° below the eye"
            );
            assert!(to.dot(facing) > 0.3);
            let pose = p.seated();
            let pitch = -pose.pitch.to_degrees();
            assert!((12.0..35.0).contains(&pitch), "{n}: {pitch:.0}° down");
            let off = (pose.direction().dot(to * (1.0 / d))).acos().to_degrees();
            assert!(
                off < 15.0,
                "{n}: the book {off:.0}° off the middle of the view"
            );
        }
    }
    assert!(seen >= 3, "{seen}");
}

/// The seated view at a reading table ends at the near edge of the top: the floor under a
/// long table lies in the deep shade of the top and of the bench or the chairs pushed
/// under it, where a reader sees their own lap. Seen from the eye of the seat, it was a
/// black band across the bottom of the picture. The open book stays in the view.
#[test]
fn the_seated_view_at_a_reading_table_shows_no_floor_under_the_top() {
    let half = VIEW_FOV_DEGREES.to_radians() / 2.0;
    for n in [3_000, 10_000] {
        let lib = built(n);
        for p in lib
            .reading_places
            .iter()
            .filter(|p| p.surface == Surface::ReadingTable)
        {
            let pose = p.seated();
            // The lowest ray of the view meets the plane of the top on the top, inside its
            // near edge (0.23 m from the spot toward the reader).
            let down = -(pose.pitch - half);
            let reach = (p.eye.y - p.spot.y) / down.tan();
            let to_spot = (p.spot - p.eye).flat_length();
            let edge = to_spot - (READING_TABLE_HALF - 0.27);
            assert!(
                reach >= edge - 1e-6,
                "{n}: the floor shows: {reach:.3} m to the bottom of the view, {edge:.3} m to the edge"
            );
            // The open book, 0.13 m to each side of the spot along the view, is in it.
            for along in [-0.13, 0.13] {
                let q = p.spot + p.facing * along;
                let a = ((p.eye.y - q.y) / (q - p.eye).flat_length()).atan();
                assert!(
                    (a + pose.pitch).abs() < half * 0.9,
                    "{n}: the book at {along} is out of the view"
                );
            }
        }
    }
}

#[test]
fn nothing_else_stands_where_the_open_book_lies() {
    for n in SIZES {
        let lib = built(n);
        for o in lib.objects.iter().filter(|o| o.spot == Spot::Table) {
            for p in &lib.reading_places {
                assert!(
                    !p.covers(o.position, o.size.x.max(o.size.z) / 2.0),
                    "{n}: a {:?} at {:?} on the place to read at {:?}",
                    o.kind,
                    o.position,
                    p.spot
                );
            }
        }
        for p in &lib.reading_places {
            let f = &lib.architecture.furniture[p.furniture];
            if f.kind == FurnitureKind::SideTable {
                continue;
            }
            let near_edge = p.spot - p.facing * CLEAR_ALONG;
            let local = near_edge - f.position;
            let across_table = local.flat_length();
            assert!(across_table < f.size.x.max(f.size.z), "{n}: {p:?}");
        }
    }
}

#[test]
fn far_from_every_table_or_on_another_floor_there_is_no_place_to_read() {
    let lib = built(200);
    let from = lib.view_of_book(0).eye;
    assert!(lib.route_to_read(from).is_some());
    // The same place one storey up: no floor of the nook there.
    assert!(lib.route_to_read(from + Vec3::new(0.0, 4.8, 0.0)).is_none());
    assert!(
        lib.route_to_read(from + Vec3::new(40.0, 0.0, 0.0))
            .is_none()
    );
}

/// The walk to a place to read goes at a human pace: a stand point 1.5 to 3 m away takes
/// about 2 s, the farthest, behind the user, at most about 7.3 s.
#[test]
fn the_walk_to_a_place_nearby_takes_about_two_to_three_seconds_and_the_farthest_at_most_seven_and_a_half()
 {
    let start = Pose::looking_at(Vec3::new(0.0, EYE, 0.0), Vec3::new(0.0, EYE, -1.0));
    for (length, low, high) in [(1.5, 1.4, 2.2), (3.0, 2.2, 3.1)] {
        let near = Walk::new(start, &[Vec3::new(0.0, EYE, -length)], 0.0);
        let d = near.duration();
        assert!((low..high).contains(&d), "{length} m: {d:.2} s");
    }
    let far = Walk::new(start, &[Vec3::new(0.0, EYE, READ_REACH)], 0.0);
    assert!(far.duration() <= 7.5, "{}", far.duration());
}
