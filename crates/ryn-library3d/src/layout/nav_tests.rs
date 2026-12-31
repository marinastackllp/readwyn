use std::sync::OnceLock;

use super::*;
use crate::tier::Tier;
use ryn_api::{Genre, Library3dBook};

const GENRES: [Genre; 6] = [
    Genre::LiteraryFiction,
    Genre::ScienceFiction,
    Genre::History,
    Genre::Fantasy,
    Genre::Poetry,
    Genre::MysteryThriller,
];

fn books(n: usize, genres: &[Genre]) -> Vec<Library3dBook> {
    (0..n)
        .map(|i| {
            crate::order::tests::book(
                i as u64 + 1,
                &format!("Title {i}"),
                &format!("Ann Author{i:05}"),
                genres[i % genres.len()],
            )
        })
        .collect()
}

fn built(tier: Tier, books: &[Library3dBook]) -> Library3d {
    let lib = Library3d::new(books, tier);
    assert_eq!(lib.tier, tier);
    lib
}

/// The thickest spines, so that few books fill many bays.
fn thick(n: usize, genres: &[Genre]) -> Vec<Library3dBook> {
    let mut books = books(n, genres);
    for book in &mut books {
        book.pages = Some(2_000);
    }
    books
}

fn nook() -> &'static Library3d {
    static CELL: OnceLock<Library3d> = OnceLock::new();
    CELL.get_or_init(|| built(Tier::Nook, &books(60, &GENRES)))
}

fn home() -> &'static Library3d {
    static CELL: OnceLock<Library3d> = OnceLock::new();
    CELL.get_or_init(|| built(Tier::Home, &thick(100, &GENRES)))
}

fn gallery() -> &'static Library3d {
    static CELL: OnceLock<Library3d> = OnceLock::new();
    CELL.get_or_init(|| built(Tier::Gallery, &thick(150, &GENRES)))
}

fn hall() -> &'static Library3d {
    static CELL: OnceLock<Library3d> = OnceLock::new();
    CELL.get_or_init(|| built(Tier::Hall, &thick(300, &GENRES)))
}

/// Each genre has bays of its own, so many genres give many rooms.
fn rooms() -> &'static Library3d {
    static CELL: OnceLock<Library3d> = OnceLock::new();
    CELL.get_or_init(|| built(Tier::Hall, &thick(150, &Genre::ALL)))
}

fn all() -> [&'static Library3d; 4] {
    [nook(), home(), gallery(), hall()]
}

fn row_of(lib: &Library3d, slot: usize) -> Vec<usize> {
    let b = &lib.books[slot];
    let mut row: Vec<usize> = (0..lib.books.len())
        .filter(|&p| lib.books[p].bay == b.bay && lib.books[p].shelf == b.shelf)
        .collect();
    row.sort_by(|a, c| lib.books[*a].x.total_cmp(&lib.books[*c].x));
    row
}

#[test]
fn left_and_right_go_from_book_to_book_along_a_shelf() {
    for lib in all() {
        let row = row_of(lib, 0);
        assert!(row.len() > 3, "{:?}: {row:?}", lib.tier);
        for pair in row.windows(2) {
            assert_eq!(lib.nav(pair[0], Move::Right).slot, pair[1]);
            assert_eq!(lib.nav(pair[0], Move::Right).edge, None);
            assert_eq!(lib.nav(pair[1], Move::Left).slot, pair[0]);
        }
    }
}

#[test]
fn right_crosses_into_the_next_bay_and_stops_at_the_end_of_the_row() {
    for lib in all() {
        let mut slot = 0;
        let mut bays = vec![lib.books[slot].bay];
        let mut steps = 0;
        loop {
            let moved = lib.nav(slot, Move::Right);
            steps += 1;
            assert!(steps < 5_000, "{:?}: no end", lib.tier);
            match moved.edge {
                None => {
                    assert_eq!(lib.books[moved.slot].bay, lib.books[slot].bay);
                    assert!(lib.books[moved.slot].x > lib.books[slot].x);
                }
                Some(Edge::Crossed) => {
                    assert_ne!(lib.books[moved.slot].bay, lib.books[slot].bay);
                    assert_eq!(
                        lib.bays[lib.books[moved.slot].bay].place,
                        lib.bays[bays[0]].place
                    );
                    bays.push(lib.books[moved.slot].bay);
                }
                Some(Edge::RowEnd) => {
                    assert_eq!(moved.slot, slot);
                    break;
                }
                other => panic!("{:?}: {other:?}", lib.tier),
            }
            slot = moved.slot;
        }
        let mut back = slot;
        loop {
            let moved = lib.nav(back, Move::Left);
            if moved.edge == Some(Edge::RowEnd) {
                break;
            }
            back = moved.slot;
        }
        assert_eq!(lib.books[back].bay, bays[0], "{:?}", lib.tier);
        if lib.tier != Tier::Nook {
            assert!(bays.len() > 1, "{:?}", lib.tier);
        }
    }
}

#[test]
fn up_and_down_go_from_shelf_to_shelf_and_stop_at_the_top_and_the_bottom() {
    let climb = |lib: &Library3d, mut slot: usize| {
        let mut ups = 0;
        loop {
            let moved = lib.nav(slot, Move::Up);
            if moved.edge == Some(Edge::Top) {
                assert_eq!(moved.slot, slot);
                return (slot, ups);
            }
            assert_eq!(moved.edge, None);
            let (a, b) = (&lib.books[slot], &lib.books[moved.slot]);
            let y =
                |p: &BookPlacement| lib.bays[p.bay].origin.y + lib.bays[p.bay].shelves[p.shelf].y;
            assert!(y(b) > y(a), "{:?}", lib.tier);
            slot = moved.slot;
            ups += 1;
            assert!(ups < 20);
        }
    };
    for lib in all() {
        let (mut slot, _) = climb(lib, 0);
        let mut downs = 0;
        loop {
            let moved = lib.nav(slot, Move::Down);
            if moved.edge == Some(Edge::Bottom) {
                break;
            }
            slot = moved.slot;
            downs += 1;
            assert!(downs < 20);
        }
        assert!(downs > 1, "{:?}", lib.tier);
        assert_eq!(climb(lib, slot).1, downs, "{:?}", lib.tier);
    }
    let lib = home();
    let moved = lib.nav(0, Move::Down);
    let row = row_of(lib, moved.slot);
    let x = lib.books[0].x;
    let best = row
        .iter()
        .map(|&p| (lib.books[p].x - x).abs())
        .fold(f64::MAX, f64::min);
    assert!(((lib.books[moved.slot].x - x).abs() - best).abs() < 1e-9);
}

#[test]
fn the_page_keys_go_from_place_to_place() {
    let lib = rooms();
    let mut slot = 0;
    let mut places = vec![lib.bays[lib.books[0].bay].place];
    loop {
        let moved = lib.nav(slot, Move::NextPlace);
        match moved.edge {
            Some(Edge::Door) => {
                let place = lib.bays[lib.books[moved.slot].bay].place;
                assert!(place > *places.last().unwrap());
                assert!(
                    lib.books[..moved.slot]
                        .iter()
                        .all(|b| lib.bays[b.bay].place != place)
                );
                places.push(place);
                slot = moved.slot;
            }
            Some(Edge::LastPlace) => break,
            other => panic!("{other:?}"),
        }
    }
    assert!(places.len() > 3, "{places:?}");
    let first = lib.nav(slot, Move::PreviousPlace);
    assert_eq!(first.edge, Some(Edge::Door));
    assert_eq!(lib.nav(0, Move::PreviousPlace).edge, Some(Edge::FirstPlace));
    assert!(gallery().nav(0, Move::NextPlace).edge == Some(Edge::Door));
    assert_eq!(nook().nav(0, Move::NextPlace).edge, Some(Edge::OneRoom));
    assert_eq!(home().nav(0, Move::PreviousPlace).edge, Some(Edge::OneRoom));
}

#[test]
fn the_location_of_a_book_names_its_place_bay_shelf_and_number() {
    let lib = hall();
    let slot = lib.books.len() / 2;
    let loc = lib.location(slot);
    let b = &lib.books[slot];
    let bay = &lib.bays[b.bay];
    let place = bay.place.unwrap();
    assert_eq!(loc.section, b.genre);
    assert_eq!(loc.place, Some((PlaceKind::Room, lib.places[place].number)));
    assert_eq!(
        loc.bay,
        Some(BayName {
            index: b.bay - lib.places[place].bays.start,
            upper: false
        })
    );
    assert_eq!(loc.shelf, bay.shelves.len() - b.shelf);
    let row = row_of(lib, slot);
    assert_eq!(loc.of, row.len());
    assert_eq!(loc.book, row.iter().position(|&p| p == slot).unwrap() + 1);
    assert!(!loc.families);
    let loc = nook().location(0);
    assert_eq!((loc.place, loc.bay), (None, None));
    assert!(loc.families);
    let lib = home();
    let loc = lib.location(0);
    let BayRole::Home(n) = lib.bays[lib.books[0].bay].role else {
        panic!("not a bay of the wall");
    };
    assert_eq!(
        loc.bay,
        Some(BayName {
            index: n,
            upper: false
        })
    );
    assert_eq!(
        gallery().location(0).place.map(|p| p.0),
        Some(PlaceKind::Run)
    );
}

#[test]
fn the_book_in_front_is_the_book_in_view_or_the_nearest() {
    for lib in all() {
        let slot = lib.books.len() / 3;
        let view = lib.view_of_book(slot);
        assert_eq!(lib.book_in_front(&view), Some(slot), "{:?}", lib.tier);
        let up = Pose { pitch: 1.4, ..view };
        let near = lib.book_in_front(&up).unwrap();
        assert_eq!(lib.books[near].bay, lib.books[slot].bay, "{:?}", lib.tier);
    }
}

#[test]
fn the_pan_of_a_cue_follows_the_side_of_the_thing() {
    let pose = Pose {
        eye: Vec3::new(0.0, 1.65, 0.0),
        yaw: 0.0,
        pitch: 0.0,
    };
    assert!((pan(&pose, Vec3::new(3.0, 1.65, 0.0)) - 1.0).abs() < 1e-9);
    assert!((pan(&pose, Vec3::new(-3.0, 1.0, 0.0)) + 1.0).abs() < 1e-9);
    assert!(pan(&pose, Vec3::new(0.0, 1.0, -3.0)).abs() < 1e-9);
    let half = pan(&pose, Vec3::new(1.0, 1.65, -1.0));
    assert!(half > 0.6 && half < 0.8, "{half}");
    assert_eq!(pan(&pose, pose.eye), 0.0);
}

#[test]
fn a_move_to_a_near_book_eases_or_cuts_and_a_far_move_glides() {
    let lib = rooms();
    let slot = lib.books.len() / 2;
    let from = lib.view_of_book(slot);
    let next = lib.nav(slot, Move::Right).slot;
    let to = lib.view_of_book(next);
    match lib.step_to_book(from, next, false) {
        Step::Move(Transition::Glide(g)) => {
            assert!(g.duration() <= 0.6);
            assert!(g.pose_at(g.duration()).eye.distance(to.eye) < 1e-9);
        }
        other => panic!("{other:?}"),
    }
    match lib.step_to_book(from, next, true) {
        Step::Cut(pose) => assert!(pose.eye.distance(to.eye) < 1e-9),
        other => panic!("{other:?}"),
    }
    let far = lib.nav(slot, Move::NextPlace).slot;
    match lib.step_to_book(from, far, false) {
        Step::Move(Transition::Glide(g)) => assert!(g.duration() > 1.0),
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        lib.step_to_book(from, far, true),
        Step::Move(Transition::Fade(_))
    ));
}
