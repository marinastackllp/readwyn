use std::collections::HashSet;
use std::f64::consts::PI;

use ryn_api::{Genre, Library3dBook, ReadingStatus};
use ryn_library3d::capacity::{hall_size, section_lengths};
use ryn_library3d::layout::{
    BAY_SHELVES, BAY_WIDTH, BayRole, BoardKind, BoardLineKind, LabelKind, Library3d, Marker,
    NOOK_SHELVES, ObjectKind, Pick, PlaceKind, SIDE, Spot, facing_vector,
};
use ryn_library3d::movement::player::LOOK_SPEED;
use ryn_library3d::movement::{EYE, Event, Key, STEP, Trace, Vec3, World};
use ryn_library3d::order::{family_sections, genre_sections, shelf_order};
use ryn_library3d::tier::Tier;

use crate::common::sweep::check_frames;
use crate::common::{self, Space, built, each_space, hall_of_two_floors, small_hall};

fn shelf_rank(lib: &Library3d, bay: usize, shelf: usize) -> usize {
    match lib.bays[bay].role {
        BayRole::Nook => NOOK_SHELVES.iter().position(|&s| s == shelf).unwrap(),
        _ => lib.bays[bay].shelves.len() - 1 - shelf,
    }
}

fn feet_of(world: &World, eye: Vec3) -> Option<Vec3> {
    let g = world.ground(eye.x, eye.z, eye.y - EYE + STEP)?;
    Some(Vec3::new(eye.x, g, eye.z))
}

#[test]
fn every_book_has_a_place_in_the_order_and_no_bay_is_empty() {
    for Space {
        name: n,
        books,
        lib,
    } in each_space()
    {
        assert_eq!(lib.books.len(), books.len(), "{n}");
        let ids: HashSet<usize> = lib.books.iter().map(|b| b.book).collect();
        assert_eq!(ids.len(), books.len(), "{n}: a book stands at two places");
        // The hall takes the order in the same way, and its many books take long to order again.
        if lib.tier != Tier::Hall {
            assert_eq!(lib.order, shelf_order(&books), "{n}");
        }
        for (pos, b) in lib.books.iter().enumerate() {
            assert_eq!(b.book, lib.order[pos].book);
            assert_eq!(b.genre, lib.order[pos].genre);
        }
        let mut last: Option<(usize, usize, f64)> = None;
        for b in &lib.books {
            let key = (b.bay, shelf_rank(&lib, b.bay, b.shelf), b.x);
            if let Some(prev) = last {
                assert!(
                    (key.0, key.1) > (prev.0, prev.1)
                        || ((key.0, key.1) == (prev.0, prev.1) && key.2 > prev.2),
                    "{n}: {prev:?} then {key:?}"
                );
            }
            last = Some(key);
            let half = (b.size.thickness + b.size.height * b.lean.sin().abs()) / 2.0;
            assert!(
                b.x - half >= SIDE - 1e-4 && b.x + half <= BAY_WIDTH - SIDE + 1e-4,
                "{n}: a book sticks out: {b:?}"
            );
            let book = &books[b.book];
            match book.status {
                Some(ReadingStatus::CurrentlyReading) => {
                    assert!(
                        matches!(b.marker, Marker::Ribbon { .. })
                            && b.pull == 0.04
                            && b.lean == 0.0
                    )
                }
                Some(ReadingStatus::DidNotFinish) => {
                    assert!(matches!(b.marker, Marker::Ribbon { .. }) && b.pull == 0.0)
                }
                Some(ReadingStatus::NextUp) => {
                    assert!(matches!(b.marker, Marker::Slip { accent: true }))
                }
                Some(ReadingStatus::ToRead) => {
                    assert!(matches!(b.marker, Marker::Slip { accent: false }))
                }
                _ => assert_eq!(b.marker, Marker::None),
            }
        }
        for (k, bay) in lib.bays.iter().enumerate() {
            let objects = lib
                .objects
                .iter()
                .any(|o| matches!(o.spot, Spot::Shelf { bay, .. } if bay == k));
            match lib.tier {
                Tier::Gallery | Tier::Hall => {
                    assert!(!bay.books.is_empty(), "{n}: bay {k} is empty")
                }
                _ => assert!(!bay.books.is_empty() || objects, "{n}: bay {k} has nothing"),
            }
            for pos in bay.books.clone() {
                assert_eq!(lib.books[pos].bay, k);
            }
        }
        let shelf_labels = lib
            .labels
            .iter()
            .filter(|l| l.kind == LabelKind::ShelfEdge)
            .count();
        match lib.tier {
            Tier::Nook | Tier::Home => assert_eq!(shelf_labels, family_sections(&lib.order).len()),
            Tier::Gallery => assert_eq!(shelf_labels, genre_sections(&lib.order).len()),
            Tier::Hall => {
                let above: Vec<&str> = lib
                    .labels
                    .iter()
                    .filter(|l| l.kind == LabelKind::AboveBay)
                    .map(|l| l.text.as_str())
                    .collect();
                for s in genre_sections(&lib.order) {
                    assert!(
                        above.contains(&s.key.label()),
                        "{n}: no label for {:?}",
                        s.key
                    );
                }
            }
        }
    }
}

/// A user can choose a larger tier than the library needs, and a tier can be too small for thick
/// books.
#[test]
fn a_larger_tier_has_no_empty_bay_and_a_tier_that_is_too_small_grows() {
    let books = common::library(600);
    for tier in [Tier::Gallery, Tier::Hall] {
        let lib = Library3d::new(&books, tier);
        assert_eq!(lib.tier, tier);
        assert!(lib.bays.iter().all(|b| !b.books.is_empty()), "{tier:?}");
    }
    let grown = Library3d::new(&books, Tier::Nook);
    assert_eq!(grown.tier, Tier::Home);
    assert_eq!(grown.books.len(), 600);
}

#[test]
fn the_nook_starts_at_eye_height_then_goes_down_then_up() {
    let lib = built(22);
    assert_eq!(lib.bays.len(), 1);
    assert_eq!(lib.books[0].shelf, 4, "the books start on shelf 5 of 7");
    let used: HashSet<usize> = lib.books.iter().map(|b| b.shelf).collect();
    assert!(used.len() <= 2);
    assert!(
        lib.objects
            .iter()
            .any(|o| o.kind == ObjectKind::Plant && matches!(o.spot, Spot::Shelf { .. }))
    );
    assert_eq!(lib.bookends.len(), family_sections(&lib.order).len());
    let full = built(200);
    let used: HashSet<usize> = full.books.iter().map(|b| b.shelf).collect();
    assert!(used.len() >= 6);
    let order: Vec<usize> = full
        .books
        .iter()
        .map(|b| b.shelf)
        .fold(Vec::new(), |mut v, s| {
            if v.last() != Some(&s) {
                v.push(s);
            }
            v
        });
    assert_eq!(order, NOOK_SHELVES[..order.len()]);
}

#[test]
fn the_home_library_fills_the_middle_bays_then_the_wall_then_the_upper_tier() {
    for n in [200, 600] {
        let books = common::library(n);
        let lib = Library3d::new(&books, Tier::Home);
        let bays: HashSet<usize> = lib.books.iter().map(|b| b.bay).collect();
        assert!(bays.iter().all(|&b| (1..=4).contains(&b)), "{bays:?}");
        assert_eq!(lib.books[0].shelf, 6, "the books start at shelf 7");
        assert_eq!(lib.books[0].bay, 1);
        for k in [0, 5] {
            assert!(lib.bays[k].books.is_empty());
            assert!(
                lib.objects
                    .iter()
                    .any(|o| o.spot == Spot::Shelf { bay: k, shelf: 0 })
            );
        }
    }
    let lib = built(1_200);
    let lower: HashSet<usize> = lib
        .books
        .iter()
        .filter(|b| b.bay < 6)
        .map(|b| b.bay)
        .collect();
    let upper: HashSet<usize> = lib
        .books
        .iter()
        .filter(|b| b.bay >= 6)
        .map(|b| b.bay)
        .collect();
    assert_eq!(lower.len(), 6);
    if !upper.is_empty() {
        for k in 0..6 {
            let shelves: HashSet<usize> = lib
                .books
                .iter()
                .filter(|b| b.bay == k)
                .map(|b| b.shelf)
                .collect();
            assert_eq!(
                shelves.len(),
                BAY_SHELVES,
                "the upper tier holds books only when the lower bays are full"
            );
        }
    }
    assert!(
        lib.architecture
            .furniture
            .iter()
            .any(|f| matches!(f.kind, ryn_library3d::layout::FurnitureKind::Ladder))
    );
}

#[test]
fn the_upper_tier_of_a_home_library_is_dressed_where_it_holds_no_books() {
    for n in [300, 600, 1_000] {
        let lib = built(n);
        for k in 6..12 {
            if lib.books.iter().any(|b| b.bay == k) {
                continue;
            }
            let objects = lib
                .objects
                .iter()
                .filter(|o| matches!(o.spot, Spot::Shelf { bay, .. } if bay == k))
                .count();
            assert!(
                objects >= 2,
                "{n} books: column {} holds {objects} objects",
                k - 6
            );
        }
    }
}

#[test]
fn the_gallery_has_wide_aisles_and_grows_with_its_books() {
    let mut lengths = Vec::new();
    for n in [1_201, 3_000, 5_000] {
        let lib = built(n);
        let (narrowest, a, b) = lib.aisles()[0].clone();
        assert!(
            narrowest >= 2.5,
            "{n}: {narrowest:.2} m between {a} and {b}"
        );
        assert!(
            (lib.bounds.1.x - lib.bounds.0.x - 9.0).abs() < 1e-9,
            "the room is 9 m wide"
        );
        let sides: Vec<i8> = lib.places.iter().map(|p| p.side).collect();
        let first_right = sides.iter().position(|&s| s < 0).unwrap_or(sides.len());
        assert!(sides[first_right..].iter().all(|&s| s < 0));
        let zs: Vec<f64> = lib.places.iter().map(|p| p.centre.z).collect();
        assert!(zs[..first_right].windows(2).all(|w| w[1] > w[0]));
        assert!(zs[first_right..].windows(2).all(|w| w[1] < w[0]));
        assert_eq!(lib.signs.len(), lib.places.len());
        for (p, s) in lib.places.iter().zip(&lib.signs) {
            assert!(!p.runs.is_empty() && !s.lines.is_empty() && s.lines.len() <= 3);
            assert!(
                s.lines[0].contains(ryn_library3d::signs::short_label(p.runs[0].genre))
                    || s.lines[0].contains(p.runs[0].genre.label())
            );
        }
        let w = lib.waypoints();
        assert_eq!(w.places.len(), lib.places.len());
        assert!(!w.crossings.is_empty());
        lengths.push((n, lib.length(), lib.bays.len()));
    }
    assert!(lengths.windows(2).all(|w| w[1].1 > w[0].1), "{lengths:?}");
    assert!(
        (7..=11).contains(&lengths[0].2) && (27..=34).contains(&lengths[2].2),
        "{lengths:?}"
    );
}

#[test]
fn the_hall_has_the_rooms_and_floors_of_its_capacity() {
    for (books, floors) in [(1_200, 1), (14_000, 2)] {
        let books = common::thick_library(books);
        let lib = Library3d::new(&books, Tier::Hall);
        assert_eq!(lib.floors(), floors);
        let size = hall_size(&section_lengths(&books, &lib.order));
        let stocked: Vec<_> = lib
            .places
            .iter()
            .filter(|p| p.kind == PlaceKind::Room)
            .collect();
        assert_eq!(lib.bays.len(), size.bays);
        assert_eq!(stocked.len(), size.book_rooms);
        assert_eq!(lib.floors(), size.floors);
        assert_eq!(lib.places.len(), 2 * size.rooms_per_side * size.floors);
        for f in 0..lib.floors() {
            for side in [1, -1] {
                let count = lib
                    .places
                    .iter()
                    .filter(|p| p.floor == f && p.side == side)
                    .count();
                assert_eq!(count, size.rooms_per_side);
            }
        }
        let first_reading = lib
            .places
            .iter()
            .position(|p| p.kind == PlaceKind::ReadingRoom);
        if let Some(k) = first_reading {
            assert!(
                lib.places[k..]
                    .iter()
                    .all(|p| p.kind == PlaceKind::ReadingRoom)
            );
        }
        for p in &stocked {
            assert!(p.bays.len() <= 8);
            for (k, b) in p.bays.clone().enumerate() {
                assert_eq!(lib.bays[b].role, BayRole::Room(k));
                assert_eq!(lib.bays[b].floor, p.floor);
            }
        }
        for w in lib.places.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            if a.floor == b.floor {
                assert!(
                    b.centre.z > a.centre.z + 1.0
                        || (b.centre.z == a.centre.z && a.side == 1 && b.side == -1)
                );
            }
        }
        let dir = lib.directory.as_ref().unwrap();
        assert_eq!(dir.floors.len(), lib.floors());
        let entrance = lib
            .boards
            .iter()
            .filter(|b| b.kind == BoardKind::Entrance)
            .count();
        let at_stair = lib
            .boards
            .iter()
            .filter(|b| matches!(b.kind, BoardKind::Floor(_)))
            .count();
        assert_eq!(entrance, 1);
        assert_eq!(at_stair, if lib.floors() > 1 { lib.floors() } else { 0 });
        for (i, s) in lib.signs.iter().enumerate() {
            if lib.places[i].kind == PlaceKind::Room {
                assert!(
                    s.lines[0].starts_with(&format!("{} · ", i + 1)),
                    "{:?}",
                    s.lines
                );
            } else {
                assert_eq!(s.lines, ["Reading room"]);
            }
        }
        if floors == 2 {
            assert_eq!(lib.architecture.flights.len(), 2);
            assert!(lib.architecture.railings.len() >= 4);
        }
    }
}

#[test]
fn a_book_whose_user_chose_a_section_stands_in_that_section() {
    let mut books = common::library(3_000);
    let pick = books
        .iter()
        .position(|b| b.genre == Genre::Fantasy && b.series.is_none())
        .unwrap();
    books[pick].genre = Genre::Poetry;
    books[pick].genre_chosen = true;
    let lib = Library3d::new(&books, Tier::Gallery);
    let pos = lib.books.iter().position(|b| b.book == pick).unwrap();
    assert_eq!(lib.books[pos].genre, Genre::Poetry);
    let section = genre_sections(&lib.order)
        .into_iter()
        .find(|s| s.key == Genre::Poetry)
        .unwrap();
    assert!(section.range.contains(&pos));
    let place = lib.bays[lib.books[pos].bay].place.unwrap();
    assert!(
        lib.places[place]
            .runs
            .iter()
            .any(|r| r.genre == Genre::Poetry)
    );
}

#[test]
fn the_same_books_give_the_same_layout() {
    for (n, tier) in [
        (200, Tier::Nook),
        (1_201, Tier::Gallery),
        (1_201, Tier::Hall),
    ] {
        let first = common::library(n);
        let a = Library3d::new(&first, tier);
        let mut books = first.clone();
        books.reverse();
        let b = Library3d::new(&books, tier);
        let ids = |lib: &Library3d, list: &[Library3dBook]| -> Vec<(u64, usize, usize, u64)> {
            lib.books
                .iter()
                .map(|p| (list[p.book].id.0, p.bay, p.shelf, p.x.to_bits()))
                .collect()
        };
        assert_eq!(ids(&a, &first), ids(&b, &books), "{tier:?}");
        assert_eq!(a.signs, b.signs);
        assert_eq!(a.objects, b.objects);
        assert_eq!(a.architecture, b.architecture);
    }
}

#[test]
fn every_book_can_be_reached() {
    for Space { name: n, lib, .. } in each_space() {
        let world = &lib.world;
        // The first and the last book of each shelf are the nearest to the walls and the furniture.
        let ends = (0..lib.books.len()).filter(|&pos| {
            let shelf = |k: usize| lib.books.get(k).map(|b| (b.bay, b.shelf));
            pos == 0 || shelf(pos) != shelf(pos - 1) || shelf(pos) != shelf(pos + 1)
        });
        let ends = ends.step_by(if lib.floors() > 1 { 3 } else { 1 });
        for pos in ends {
            let view = lib.view_of_book(pos);
            let end = view.eye;
            let target = lib.book_centre(pos);
            if pos % 101 == 0 {
                let route = lib.route_to_book(lib.spawn.eye, pos);
                assert_eq!(route.waypoints.last(), Some(&end));
                assert_eq!(route.target, target);
            }
            let bay = &lib.bays[lib.books[pos].bay];
            let floor_y = if lib.tier == Tier::Hall {
                bay.origin.y
            } else {
                0.0
            };
            assert!(
                (end.y - floor_y - EYE).abs() < 1e-9,
                "{n}: book {pos}: the view is not at eye height"
            );
            let feet = Vec3::new(end.x, floor_y, end.z);
            assert!(
                world.is_free(feet.x, feet.z, feet.y) && !world.is_inside(feet),
                "{n}: book {pos}: the view {end:?} is inside a solid"
            );
            assert_eq!(
                world.ground(feet.x, feet.z, floor_y + STEP),
                Some(floor_y),
                "{n}: book {pos}: no floor under the view"
            );
            let to_book = target - end;
            assert!(
                to_book.length() < 2.6,
                "{n}: book {pos}: {:.2} m away",
                to_book.length()
            );
            assert!(to_book.dot(bay.normal) < 0.0);
        }
    }
}

fn check_glide(lib: &Library3d, from: Vec3, route: &ryn_library3d::layout::Route, label: &str) {
    let start = ryn_library3d::movement::Pose::looking_at(from, route.target);
    let ryn_library3d::movement::Transition::Glide(glide) = route.transition(start, false) else {
        panic!("not a glide");
    };
    let steps = (glide.duration() / 0.03).ceil() as usize;
    for i in 0..=steps {
        let pose = glide.pose_at(glide.duration() * i as f64 / steps as f64);
        let feet = feet_of(&lib.world, pose.eye)
            .unwrap_or_else(|| panic!("{label}: no floor under {:?}", pose.eye));
        assert!(
            pose.eye.y - feet.y <= EYE + 0.4,
            "{label}: the camera floats at {:?}",
            pose.eye
        );
        assert!(
            !lib.world.is_inside(feet),
            "{label}: the glide passes through a solid at {:?}",
            pose.eye
        );
    }
}

#[test]
fn glides_pass_through_no_solid() {
    let mut glides = 0;
    for (n, lib) in [
        ("a nook of 22 books", built(22)),
        ("a home of 600 books", built(600)),
        ("the smallest gallery", built(1_201)),
        ("a hall", small_hall()),
    ] {
        let lib = &lib;
        let seats = lib.reading_places.iter().map(|p| p.stand);
        let starts: Vec<Vec3> = std::iter::once(lib.spawn.eye)
            .chain(lib.views.iter().map(|(_, p)| p.eye))
            .filter(|e| {
                feet_of(&lib.world, *e).is_some_and(|f| {
                    lib.world.is_free(f.x, f.z, f.y) && (e.y - f.y - EYE).abs() < 0.01
                })
            })
            .chain(seats.step_by((lib.reading_places.len() / 4).max(1)))
            .collect();
        for (i, from) in starts.iter().enumerate() {
            for pos in (i * 7 % lib.books.len()..lib.books.len()).step_by(lib.books.len() / 2) {
                let route = lib.route_to_book(*from, pos);
                let label = format!("{n}: from {from:?} to book {pos}");
                check_glide(lib, *from, &route, &label);
                glides += 1;
            }
            for place in (i % 9..lib.places.len()).step_by(9) {
                if let Some(route) = lib.route_to_place(*from, place) {
                    let label = format!("{n}: from {from:?} to place {place}");
                    check_glide(lib, *from, &route, &label);
                    glides += 1;
                }
            }
        }
    }
    assert!(glides > 100, "{glides}");
}

/// It is 4 cm wider than the walker, and the armchair stands on the straight line.
#[test]
fn a_glide_in_a_home_finds_the_way_between_the_ladder_and_the_side_table() {
    let lib = &built(1_200);
    let from = lib.spawn.eye;
    let right_of_the_ladder = (0..lib.books.len())
        .filter(|&pos| lib.view_of_book(pos).eye.x > 2.0)
        .step_by(29);
    let mut glides = 0;
    for pos in right_of_the_ladder {
        let label = format!("to book {pos}");
        check_glide(lib, from, &lib.route_to_book(from, pos), &label);
        glides += 1;
    }
    assert!(glides > 3, "{glides}");
}

#[test]
fn a_glide_to_another_floor_goes_by_the_stair() {
    let lib = &hall_of_two_floors();
    let w = lib.waypoints();
    assert_eq!(w.stairs_up.len(), 1);
    assert_eq!(w.places.len(), lib.places.len());
    for p in &w.stairs_up[0] {
        let feet = feet_of(&lib.world, *p).unwrap();
        assert!(
            !lib.world.is_inside(feet) && p.y - feet.y <= EYE + 0.2,
            "{p:?}"
        );
    }
    assert!((w.stairs_up[0].last().unwrap().y - (4.8 + EYE)).abs() < 1e-9);
    let top = lib
        .books
        .iter()
        .rposition(|b| lib.bays[b.bay].floor == 1)
        .unwrap();
    let up = lib.route_to_book(lib.spawn.eye, top);
    let end = *up.waypoints.last().unwrap();
    assert!((end.y - (4.8 + EYE)).abs() < 1e-9);
    let stair = lib.architecture.flights[0];
    let by_stair = |from: Vec3, pts: &[Vec3]| {
        let mut prev = from;
        pts.iter().all(|&p| {
            let ok = (p.y - prev.y).abs() < 0.01 || (p.z >= stair.min.z - 2.7 && p.x.abs() <= 2.6);
            prev = p;
            ok
        })
    };
    assert!(by_stair(lib.spawn.eye, &up.waypoints), "{:?}", up.waypoints);
    check_glide(lib, lib.spawn.eye, &up, "up the stair");
    let down = lib.route_to_book(end, 0);
    assert!((down.waypoints.last().unwrap().y - EYE).abs() < 1e-9);
    assert!(by_stair(end, &down.waypoints), "{:?}", down.waypoints);
    check_glide(lib, end, &down, "down the stair");
    let landing = Vec3::new(
        (stair.min.x + stair.max.x) / 2.0,
        2.4 + EYE,
        stair.max.z + 1.1,
    );
    for (book, label) in [(top, "from the landing up"), (0, "from the landing down")] {
        let route = lib.route_to_book(landing, book);
        assert!(by_stair(landing, &route.waypoints), "{:?}", route.waypoints);
        check_glide(lib, landing, &route, label);
    }
    let board = lib
        .boards
        .iter()
        .find(|b| b.kind == BoardKind::Entrance)
        .unwrap();
    let line = board
        .lines
        .iter()
        .rfind(|l| l.kind == BoardLineKind::Line)
        .unwrap();
    let route = lib
        .route_to_place(lib.spawn.eye, line.place.unwrap())
        .unwrap();
    assert_eq!(lib.places[line.place.unwrap()].floor, 1);
    check_glide(
        lib,
        lib.spawn.eye,
        &route,
        "to the last room of the directory",
    );
}

#[test]
fn the_stair_is_walkable_up_and_down() {
    let lib = &hall_of_two_floors();
    let world = &lib.world;
    let a = lib.architecture.flights[0];
    let b = lib.architecture.flights[1];
    let xa = (a.min.x + a.max.x) / 2.0;
    let landing = a.max.z + 1.1;
    let turn = Event::Look(PI / LOOK_SPEED, 0.0);
    let up = Trace {
        world: "hall".into(),
        start: Vec3::new(xa, 0.0, a.min.z - 1.5),
        yaw_deg: 180.0,
        events: vec![
            (0.0, Event::Down(vec![Key::W])),
            (5.0, Event::Up(vec![Key::W])),
            (5.5, Event::Down(vec![Key::A])),
            (7.25, Event::Up(vec![Key::A])),
            (7.6, turn.clone()),
            (7.8, Event::Down(vec![Key::W])),
            (12.5, Event::Up(vec![Key::W])),
        ],
        end: 13.5,
    };
    for hz in [60.0, 120.0] {
        let frames = up.replay(world, hz, LOOK_SPEED, |_, dt| dt);
        check_frames(world, &frames, hz, "up the stair");
        let end = frames.last().unwrap().feet;
        assert!((end.y - 4.8).abs() < 1e-6, "{end:?}");
        assert!(end.z < b.min.z && end.x > 0.0, "{end:?}");
        let top = frames.iter().map(|f| f.feet.y).fold(0.0, f64::max);
        assert!((top - 4.8).abs() < 1e-6);
    }
    let xb = (b.min.x + b.max.x) / 2.0;
    let down = Trace {
        world: "hall".into(),
        start: Vec3::new(xb, 4.8, b.min.z - 1.0),
        yaw_deg: 180.0,
        events: vec![
            (0.0, Event::Down(vec![Key::W])),
            (4.4, Event::Up(vec![Key::W])),
            (4.9, Event::Down(vec![Key::D])),
            (6.65, Event::Up(vec![Key::D])),
            (7.0, turn),
            (7.2, Event::Down(vec![Key::W])),
            (11.8, Event::Up(vec![Key::W])),
        ],
        end: 12.8,
    };
    for hz in [60.0, 120.0] {
        let frames = down.replay(world, hz, LOOK_SPEED, |_, dt| dt);
        check_frames(world, &frames, hz, "down the stair");
        let end = frames.last().unwrap().feet;
        assert!(end.y.abs() < 1e-6 && end.z < a.min.z, "{end:?}");
        let mid = frames.iter().map(|f| f.feet.y).fold(9.0, f64::min);
        assert!(mid.abs() < 1e-6);
        let landing_y = frames
            .iter()
            .filter(|f| f.feet.z > landing - 0.5)
            .map(|f| f.feet.y)
            .fold(0.0, f64::max);
        assert!((landing_y - 2.4).abs() < 1e-6, "{landing_y}");
    }
}

fn sweep(lib: &Library3d, label: &str, spacing: f64) -> usize {
    let world = &lib.world;
    let (lo, hi) = lib.bounds;
    let mut starts = Vec::new();
    for f in 0..lib.floors() {
        let y = f as f64 * 4.8;
        let mut x = lo.x + 0.4;
        while x < hi.x {
            let mut z = lo.z + 0.4;
            while z < hi.z {
                if world.ground(x, z, y + 0.01) == Some(y)
                    && world.is_free(x, z, y)
                    && !world.is_inside(Vec3::new(x, y, z))
                {
                    starts.push(Vec3::new(x, y, z));
                }
                z += spacing;
            }
            x += spacing;
        }
    }
    let threads = 8;
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..threads)
            .map(|t| {
                let starts = &starts;
                scope.spawn(move || {
                    let mut runs = 0;
                    for (k, start) in starts.iter().enumerate().skip(t).step_by(threads) {
                        for dir in 0..8 {
                            let run = (k + dir) % 3 == 0;
                            let mut keys = vec![Key::W];
                            if run {
                                keys.push(Key::Shift);
                            }
                            let trace = Trace {
                                world: label.into(),
                                start: *start,
                                yaw_deg: 45.0 * dir as f64 + 7.0 * (k % 5) as f64,
                                events: vec![(0.0, Event::Down(keys))],
                                end: 2.5,
                            };
                            let hz = if k % 2 == 0 { 60.0 } else { 120.0 };
                            let frames = trace.replay(world, hz, LOOK_SPEED, |_, dt| dt);
                            check_frames(
                                world,
                                &frames,
                                hz,
                                &format!("{label}: start {start:?}, {dir}"),
                            );
                            runs += 1;
                        }
                    }
                    runs
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).sum()
    })
}

#[test]
fn collision_sweep_of_each_tier() {
    for (name, lib, spacing) in [
        ("a nook", built(22), 0.35),
        ("a home", built(600), 0.4),
        ("a gallery", built(1_201), 0.7),
        ("a hall", small_hall(), 1.2),
        ("a hall of two floors", hall_of_two_floors(), 2.6),
    ] {
        let runs = sweep(&lib, name, spacing);
        assert!(runs > 300, "{name}: {runs}");
    }
}

#[test]
fn the_crosshair_picks_the_low_and_the_high_shelves_in_a_crouch_and_on_tiptoe() {
    use ryn_library3d::movement::player::{CROUCH_EYE, TIPTOE_EYE};
    use ryn_library3d::movement::{Input, Player, Pose, Stance};
    for (n, lib) in [("a home", built(600)), ("a hall", small_hall())] {
        let world = &lib.world;
        let (mut low, mut high) = (0, 0);
        for pos in (0..lib.books.len()).step_by(7) {
            let t = lib.book_transform(pos);
            let spine = t.centre + t.normal * (t.size.z / 2.0);
            let at = spine + t.normal * 0.7;
            let Some(floor) = world.ground(at.x, at.z, spine.y - 0.2) else {
                continue;
            };
            let rise = spine.y - floor;
            let (key, stance, eye) = if rise < 0.6 {
                (Key::C, Stance::Crouch, CROUCH_EYE)
            } else if rise > 1.85 {
                (Key::V, Stance::Tiptoe, TIPTOE_EYE)
            } else {
                continue;
            };
            if !world.is_free(at.x, at.z, floor) || world.ceiling(at.x, at.z, floor).is_some() {
                continue;
            }
            let yaw = (t.normal.x).atan2(t.normal.z);
            let mut p = Player::new(world, Vec3::new(at.x, floor, at.z), yaw);
            let mut input = Input::default();
            key.apply(&mut input, true);
            p.update(world, &input, 1.0 / 60.0);
            for _ in 0..90 {
                p.update(world, &Input::default(), 1.0 / 60.0);
            }
            assert_eq!(p.stance(), stance, "{n}: book {pos}");
            let from = p.pose().eye;
            assert!(
                (from.y - floor - eye).abs() < 2e-3,
                "{n}: book {pos}: {from:?}"
            );
            let aim = Pose::looking_at(from, spine);
            let hit = lib
                .pick(from, aim.direction(), 6.0)
                .unwrap_or_else(|| panic!("{n}: nothing under the crosshair for book {pos}"));
            let Pick::Book(got) = hit.pick else {
                panic!("{n}: {:?} under the crosshair for book {pos}", hit.pick);
            };
            assert!(got.abs_diff(pos) <= 2, "{n}: book {got} for book {pos}");
            if key == Key::C {
                low += 1;
            } else {
                high += 1;
            }
        }
        assert!(low >= 5 && high >= 5, "{n}: {low} low, {high} high");
    }
}

#[test]
fn a_ray_picks_the_book_under_the_crosshair_and_the_signs() {
    for Space { name: n, lib, .. } in each_space() {
        let step = (lib.books.len() / 40).max(1);
        let mut picked = 0;
        for pos in (0..lib.books.len()).step_by(step) {
            let t = lib.book_transform(pos);
            let spine = t.centre + t.normal * (t.size.z / 2.0);
            let hit = lib.pick(spine + t.normal * 0.6, t.normal * -1.0, 6.0);
            assert_eq!(
                hit.map(|h| h.pick),
                Some(Pick::Book(pos)),
                "{n}: book {pos}"
            );
            // At an angle, the crosshair can fall on a neighbour that stands in front of the book.
            let eye = lib.view_of_book(pos).eye;
            let d = spine - eye;
            let hit = lib
                .pick(eye, d * (1.0 / d.length()), 6.0)
                .unwrap_or_else(|| panic!("{n}: nothing under the crosshair for book {pos}"));
            let Pick::Book(got) = hit.pick else {
                panic!("{n}: {:?} under the crosshair for book {pos}", hit.pick);
            };
            assert!(got.abs_diff(pos) <= 2, "{n}: book {got} for book {pos}");
            picked += 1;
        }
        assert!(picked >= 20);
        for (i, sign) in lib.signs.iter().enumerate().step_by(3) {
            let eye = sign.position + facing_vector(sign.facing) * 3.0 - Vec3::new(0.0, 0.8, 0.0);
            let d = sign.position - eye;
            let hit = lib.pick(eye, d * (1.0 / d.length()), 6.0).unwrap();
            assert_eq!(hit.pick, Pick::Sign(i), "{n}: the sign of place {i}");
        }
        for (b, board) in lib.boards.iter().enumerate() {
            for (k, line) in board
                .lines
                .iter()
                .enumerate()
                .filter(|(_, l)| l.kind == BoardLineKind::Line)
            {
                let (u, w) = (
                    (line.rect[0] + line.rect[2]) / 2.0,
                    (line.rect[1] + line.rect[3]) / 2.0,
                );
                let right = ryn_library3d::layout::facing_right(board.facing);
                let point = board.position
                    + right * (u - board.width / 2.0)
                    + Vec3::new(0.0, board.height / 2.0 - w, 0.0);
                let eye = point + facing_vector(board.facing) * 1.5;
                let d = point - eye;
                let hit = lib.pick(eye, d * (1.0 / d.length()), 6.0).unwrap();
                assert_eq!(
                    hit.pick,
                    Pick::DirectoryLine {
                        board: b,
                        line: k,
                        place: line.place.unwrap()
                    }
                );
            }
        }
    }
}

#[test]
fn the_views_of_the_prototype_and_the_spawn() {
    for Space { name: n, lib, .. } in each_space() {
        let names: Vec<&str> = lib.views.iter().map(|(n, _)| *n).collect();
        let hall = [
            "overview",
            "far",
            "room",
            "inside",
            "near",
            "table",
            "reading",
            "nave",
            "directory",
        ];
        let expected: Vec<&str> = match (lib.tier, lib.floors()) {
            (Tier::Nook, _) => vec!["overview", "shelf", "near", "chair"],
            (Tier::Home, _) => vec!["overview", "shelf", "near", "chair", "ladder"],
            (Tier::Gallery, _) => vec![
                "overview", "run", "near", "aisle", "table", "lounge", "back", "window",
            ],
            (Tier::Hall, 1) => hall.to_vec(),
            (Tier::Hall, _) => [
                &hall[..],
                &[
                    "up",
                    "gallery",
                    "stairfoot",
                    "stair",
                    "landing",
                    "bridge",
                    "stairdir",
                    "floordir",
                    "upper",
                ],
            ]
            .concat(),
        };
        assert_eq!(names, expected, "{n}");
        // A view may stand closer to furniture than the player can.
        let feet = lib.spawn.eye - Vec3::new(0.0, EYE, 0.0);
        assert!(
            lib.world.is_free(feet.x, feet.z, feet.y) && !lib.world.is_inside(feet),
            "{n}: the spawn is in a solid"
        );
        for (name, pose) in &lib.views {
            let e = pose.eye;
            let inside = lib.world.solids().iter().any(|s| {
                e.x > s.min.x
                    && e.x < s.max.x
                    && e.z > s.min.z
                    && e.z < s.max.z
                    && e.y > s.min.y
                    && e.y < s.top_under(e.x, e.z)
            });
            assert!(
                !inside,
                "{n}: the camera of the view {name} is inside a solid: {e:?}"
            );
            assert!(
                feet_of(&lib.world, e).is_some(),
                "{n}: the view {name} has no floor"
            );
        }
        assert!(lib.view("overview").is_some());
    }
}

#[test]
fn the_space_has_its_architecture_furniture_and_lights() {
    for Space { name: n, lib, .. } in each_space() {
        let a = &lib.architecture;
        assert!(a.sun.direction.y > 0.3 && (a.sun.direction.length() - 1.0).abs() < 1e-9);
        assert!(!a.windows.is_empty() && !a.walls.is_empty() && !a.slabs.is_empty());
        assert!(!a.furniture.is_empty() && !a.lamps.is_empty() && !a.rooms.is_empty());
        assert!(!a.doors.is_empty());
        for w in &a.windows {
            let inside = a.walls.iter().any(|wall| {
                wall.openings.iter().any(|o| {
                    let along = if wall.along_x() {
                        w.centre.x
                    } else {
                        w.centre.z
                    };
                    along > o.from && along < o.to && w.centre.y > o.bottom && w.centre.y < o.top
                })
            });
            assert!(inside, "{n}: {w:?}");
        }
        let (lo, hi) = lib.bounds;
        for o in &lib.objects {
            let p = o.position;
            assert!(
                p.x >= lo.x - 0.5 && p.x <= hi.x + 0.5 && p.z >= lo.z - 0.5 && p.z <= hi.z + 0.5,
                "{n}: {o:?}"
            );
        }
    }
}

/// From `prototypes/library-3d/REPORT.md`, "Counts". The generators differ, so only the structure
/// is compared.
#[test]
fn the_structure_matches_the_prototype() {
    for (n, bays, places) in [
        (1_201, 9, 4),
        (3_000, 19, 6),
        (5_000, 31, 8),
        (10_000, 70, 9),
    ] {
        let lib = built(n);
        let ours = lib
            .places
            .iter()
            .filter(|p| p.kind != PlaceKind::ReadingRoom)
            .count();
        let close = |a: usize, b: usize| (a as f64 - b as f64).abs() <= (b as f64 * 0.05).max(2.0);
        assert!(close(lib.bays.len(), bays), "{n}: {} bays", lib.bays.len());
        assert!(close(ours, places), "{n}: {ours} places");
        assert_eq!(lib.floors(), 1, "{n}");
    }
}

#[test]
fn the_time_of_a_layout_grows_in_line_with_the_library() {
    ryn_test_rules::cpu::assert_linear("a layout", 1_500, common::library, |books| {
        Library3d::new(&books, Tier::Hall)
    });
}

#[test]
fn a_book_with_a_very_large_page_count_fits_on_its_shelf_and_in_its_room() {
    for (count, tier) in [(20, Tier::Nook), (300, Tier::Home)] {
        for pages in [20_000, 200_000, 306_406_157, u32::MAX] {
            let mut books = common::library(count);
            let long = count / 2;
            books[long].pages = Some(pages);
            let lib = Library3d::new(&books, tier);
            assert_eq!(lib.tier, tier, "{pages} pages");
            for b in &lib.books {
                let half = b.size.thickness / 2.0;
                assert!(
                    b.x - half >= SIDE - 1e-4 && b.x + half <= BAY_WIDTH - SIDE + 1e-4,
                    "{tier:?}, {pages} pages: a book sticks out: {b:?}"
                );
            }
            let position = lib.books.iter().position(|b| b.book == long).unwrap();
            let eye = lib.view_of_book(position).eye;
            let (lo, hi) = lib.bounds;
            assert!(
                (lo.x..=hi.x).contains(&eye.x) && (lo.z..=hi.z).contains(&eye.z),
                "{tier:?}, {pages} pages: the view {eye:?} is outside the room"
            );
        }
    }
}

#[test]
fn the_sign_of_the_last_authors_gives_their_surnames_and_not_a_title() {
    for (count, tier) in [(3_000, Tier::Gallery), (5_000, Tier::Hall)] {
        let mut books = common::library(count);
        let letters: Vec<char> = ('A'..='Z').collect();
        for (i, book) in books.iter_mut().enumerate() {
            book.genre = Genre::ScienceFiction;
            book.series = None;
            book.surname = format!("{}ora", letters[i * letters.len() / count]);
        }
        let last = books.last_mut().unwrap();
        last.title = "Beowulf in Space".into();
        last.authors = vec!["Unknown".into()];
        last.surname = String::new();
        let lib = Library3d::new(&books, tier);
        let signs: Vec<String> = lib
            .places
            .iter()
            .filter(|p| !p.runs.is_empty())
            .map(|p| p.sign.join(" "))
            .collect();
        assert!(signs.len() > 1, "{signs:?}");
        assert!(signs[0].contains("Science fiction A–"), "{signs:?}");
        assert!(signs.last().unwrap().ends_with("–Z"), "{signs:?}");
    }
}

#[test]
fn the_sign_of_a_place_without_authors_shows_no_letters() {
    for (count, tier) in [(3_000, Tier::Gallery), (5_000, Tier::Hall)] {
        let mut books = common::library(count);
        for (i, book) in books.iter_mut().enumerate() {
            book.genre = Genre::ScienceFiction;
            book.series = None;
            if i < count / 2 {
                book.surname = format!("{}ora", if i < count / 4 { 'A' } else { 'M' });
            } else {
                book.title = format!("{} in Space", if i % 2 == 0 { "Beowulf" } else { "Yvain" });
                book.authors = vec!["Unknown".into()];
                book.surname = String::new();
            }
        }
        let lib = Library3d::new(&books, tier);
        let signs: Vec<String> = lib
            .places
            .iter()
            .filter(|p| !p.runs.is_empty())
            .map(|p| p.sign.join(" "))
            .collect();
        assert!(signs[0].contains("Science fiction A–"), "{signs:?}");
        assert!(
            signs.last().unwrap().ends_with("Science fiction"),
            "{signs:?}"
        );
        assert!(
            !signs.iter().any(|s| s.contains('B') || s.contains('Y')),
            "{tier:?}: a title is on a sign: {signs:?}"
        );
    }
}
