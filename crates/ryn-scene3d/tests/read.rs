//! "Read" in the 3D library (docs/library/3d.md, "Reading at a table"): the user carries
//! the book to the nearest place to read, sits down, lays it down, and opens its cover (in
//! an armchair, opens it in the hands); then the reader opens. Without a place near, the
//! book opens in the hand. "‹ Back" from the reader plays the read in reverse: the user
//! closes the book, stands up, walks back, and puts the book back on its shelf.

use std::f64::consts::PI;

use ryn_api::{BookId, Genre, Library3dBook, ReadingStatus, Rgb};
use ryn_library3d::Tier;
use ryn_library3d::movement::player::{CROUCH_EYE, TIPTOE_EYE};
use ryn_library3d::movement::{EYE, Input, Player, Pose, STEP, Stance, Vec3};
use ryn_scene3d::read::{Phase, READ_MAX, Read, ReadFrame, Return};
use ryn_scene3d::{Library3d, TAKE_OUT_TIME, quat_rotate};

fn books(n: usize) -> Vec<Library3dBook> {
    (0..n)
        .map(|i| Library3dBook {
            language: None,
            spine_ratio: None,
            id: BookId(i as u64 + 1),
            title: format!("Book {i}"),
            authors: vec![format!("Anna Author{i:03}")],
            surname: format!("Author{i:03}"),
            series: None,
            year: Some(1990),
            pages: Some(120 + ((i * 37) % 700) as u32),
            genre: [Genre::LiteraryFiction, Genre::History, Genre::Fantasy][i % 3],
            genre_chosen: false,
            has_cover: true,
            cover_color: Some(Rgb(120, 60, 40)),
            readable: true,
            status: (i % 4 == 0).then_some(ReadingStatus::ToRead),
            percent_read: None,
        })
        .collect()
}

fn at_book(n: usize) -> (Library3d, usize, Pose) {
    let lib = Library3d::new(books(n), Tier::for_count(n));
    let slot = lib.len() / 2;
    let pose = lib.layout.view_of_book(slot);
    (lib, slot, pose)
}

fn v(p: [f32; 3]) -> Vec3 {
    Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64)
}

fn frames(lib: &Library3d, read: &Read) -> Vec<ReadFrame> {
    let n = (read.duration() * 120.0).ceil() as usize;
    (0..=n)
        .map(|i| lib.read_frame(read, (i as f64 / 120.0).min(read.duration())))
        .collect()
}

fn return_frames(lib: &Library3d, ret: &Return) -> Vec<(f64, ReadFrame)> {
    let n = (ret.duration() * 120.0).ceil() as usize;
    (0..=n)
        .map(|i| {
            let t = (i as f64 / 120.0).min(ret.duration());
            (t, lib.return_frame(ret, t))
        })
        .collect()
}

/// The angles of the middle of the book below the middle of the view, and to its right
/// (degrees).
fn in_view(f: &ReadFrame) -> (f64, f64) {
    let to = v(f.book.position) - f.pose.eye;
    let d = f.pose.direction();
    let right = Vec3::new(-d.z, 0.0, d.x) * (1.0 / d.flat_length());
    let up = Vec3::new(
        right.y * d.z - right.z * d.y,
        right.z * d.x - right.x * d.z,
        right.x * d.y - right.y * d.x,
    );
    let ahead = to.dot(d);
    (
        (-to.dot(up)).atan2(ahead).to_degrees(),
        to.dot(right).atan2(ahead).to_degrees(),
    )
}

fn speed(a: &ReadFrame, b: &ReadFrame) -> f64 {
    (b.pose.eye - a.pose.eye).flat_length() * 120.0
}

fn angle(a: f64, b: f64) -> f64 {
    let d = (b - a).rem_euclid(2.0 * PI);
    if d > PI { d - 2.0 * PI } else { d }
}

fn no_jump(what: &str, a: &ReadFrame, b: &ReadFrame) {
    // At most 2.6 m/s for the camera (the step of a sit down), 9.6 m/s for the book (the
    // take-out that goes on while the camera turns), 7° of cover, a turn of the view of
    // 400° a second, and 11° of turn of the book.
    let step = a.pose.eye.distance(b.pose.eye);
    assert!(
        step < 0.022,
        "{what}: the camera jumps {step:.3} m at {:?}",
        b.phase
    );
    let turn = angle(a.pose.yaw, b.pose.yaw).abs();
    assert!(
        turn < 0.06,
        "{what}: the view turns {:.1}° at {:?}",
        turn.to_degrees(),
        b.phase
    );
    let moved = v(a.book.position).distance(v(b.book.position));
    assert!(
        moved < 0.08,
        "{what}: the book jumps {moved:.3} m at {:?}",
        b.phase
    );
    assert!((b.open - a.open).abs() < 0.12, "{what}: the cover jumps");
    let dot = (0..4)
        .map(|i| a.book.rotation[i] * b.book.rotation[i])
        .sum::<f32>();
    assert!(
        dot.abs() > 0.995,
        "{what}: the book turns at once at {:?}: {dot:.3}",
        b.phase
    );
}

#[test]
fn a_read_at_a_place_nearby_takes_about_four_seconds() {
    for n in [22, 150, 600, 3_000, 10_000] {
        let (lib, slot, pose) = at_book(n);
        let read = lib.read(slot, pose, TAKE_OUT_TIME, false);
        assert!(read.at_table(), "{n}: no place near the book");
        let d = read.duration();
        let place = read.place.unwrap();
        let walk = (place.stand - pose.eye).flat_length();
        println!(
            "{n}: {walk:.1} m to the stand point of the {:?}, the read {d:.2} s",
            place.surface
        );
        assert!((3.3..=4.7).contains(&d), "{n}: {d:.2} s");
        assert!(d <= READ_MAX);
    }
}

#[test]
fn the_walk_goes_at_a_human_pace_with_the_book_carried_low_in_the_view() {
    for n in [22, 150, 600, 3_000, 10_000] {
        let (lib, slot, pose) = at_book(n);
        let read = lib.read(slot, pose, TAKE_OUT_TIME, false);
        let all = frames(&lib, &read);
        let walk_end = (read.sit_start() * 120.0) as usize;
        let mut top: f64 = 0.0;
        let mut carried = 0;
        for i in 1..walk_end {
            let (a, b) = (&all[i - 1], &all[i]);
            top = top.max(speed(a, b));
            let t = i as f64 / 120.0;
            // Over the last metre the view comes down to the place (see below).
            if t < read.walk_begin() + 0.35 || t > read.sit_start() - 0.6 {
                continue;
            }
            let (below, right) = in_view(b);
            assert!(
                (14.0..34.0).contains(&below) && (6.0..32.0).contains(&right),
                "{n}: {t:.2} s: the book {below:.0}° below and {right:.0}° right of the middle"
            );
            let pitch = b.pose.pitch.to_degrees();
            assert!(
                (-14.0..-3.0).contains(&pitch),
                "{n}: {t:.2} s: pitch {pitch:.0}°"
            );
            assert_eq!(b.hand, 1.0);
            carried += 1;
        }
        // Up to the lay, also while the view comes down to the place and the user sits down,
        // the book stays low in the view: it does not float in the middle over the table.
        let lay = (read.lay_start() * 120.0) as usize;
        for (i, f) in all
            .iter()
            .enumerate()
            .take(lay)
            .skip(((read.walk_begin() + 0.35) * 120.0) as usize)
        {
            let (below, _) = in_view(f);
            assert!(
                below > 12.0,
                "{n}: {:.2} s: the book {below:.0}° below the middle",
                i as f64 / 120.0
            );
        }
        let end = &all[walk_end];
        assert!(end.pose.pitch < -0.25, "{n}: {}", end.pose.pitch);
        println!("{n}: the top speed of the walk {top:.2} m/s");
        assert!((0.8..=1.45).contains(&top), "{n}: {top:.2} m/s");
        assert!(carried > 40, "{n}: {carried} frames of the carry");
    }
}

#[test]
fn the_user_sits_down_along_a_curve_and_the_view_comes_down_to_the_book() {
    for n in [22, 600, 3_000, 10_000] {
        let (lib, slot, pose) = at_book(n);
        let read = lib.read(slot, pose, TAKE_OUT_TIME, false);
        let place = read.place.unwrap();
        let all = frames(&lib, &read);
        let start = (read.sit_start() * 120.0).ceil() as usize;
        let seated = all
            .iter()
            .position(|f| f.pose.eye.distance(place.eye) < 1e-6)
            .expect("the seat");
        let time = (seated - start) as f64 / 120.0;
        assert!(
            (0.7..=1.4).contains(&time),
            "{n}: the sit takes {time:.2} s"
        );
        for w in all[start..=seated].windows(2) {
            assert!(
                w[1].pose.eye.y <= w[0].pose.eye.y + 1e-9,
                "{n}: the eye goes up"
            );
        }
        assert!(
            all[seated].pose.pitch < -0.25,
            "{n}: {}",
            all[seated].pose.pitch
        );
        let quarter = &all[start + (seated - start) / 4];
        assert!(place.stand.y - quarter.pose.eye.y < 0.12, "{n}");
    }
}

#[test]
fn the_book_lies_down_on_the_table_and_its_cover_opens() {
    for n in [600, 3_000, 10_000] {
        let (lib, slot, pose) = at_book(n);
        let read = lib.read(slot, pose, TAKE_OUT_TIME, false);
        let place = read.place.unwrap();
        assert!(!place.in_hands(), "{n}: {:?}", place.surface);
        let all = frames(&lib, &read);
        let first = &all[0];
        let hand = lib.taken_out(slot, &pose, TAKE_OUT_TIME);
        assert_eq!(first.book.position, hand.position, "{n}");
        assert_eq!(first.open, 0.0);
        assert_eq!(first.pose, pose);
        let mut order: Vec<Phase> = Vec::new();
        for f in &all {
            if order.last() != Some(&f.phase) {
                order.push(f.phase);
            }
        }
        assert_eq!(
            order,
            [
                Phase::Walk,
                Phase::Lay,
                Phase::Open,
                Phase::Enter,
                Phase::Done
            ],
            "{n}"
        );
        let opened = all.iter().find(|f| f.phase == Phase::Open).unwrap();
        let size = v(opened.book.size);
        let centre = v(opened.book.position);
        let q = opened.book.rotation.map(f64::from);
        let up = quat_rotate(q, Vec3::new(1.0, 0.0, 0.0));
        assert!(up.y > 0.999, "{n}: the front cover faces {up:?}");
        let bottom = centre.y - size.x / 2.0;
        assert!(
            (bottom - place.spot.y).abs() < 0.003,
            "{n}: {bottom} on {}",
            place.spot.y
        );
        let spine = centre + quat_rotate(q, Vec3::new(0.0, 0.0, size.z / 2.0));
        assert!((spine - place.spot).flat_length() < 0.005, "{n}: {spine:?}");
        let head = quat_rotate(q, Vec3::new(0.0, 1.0, 0.0));
        assert!(head.dot(place.facing) > 0.999);
        assert_eq!(opened.lying, 1.0);
        assert_eq!(opened.hand, 0.0);
        let last = all.iter().rfind(|f| f.phase == Phase::Enter).unwrap();
        assert!(last.open as f64 > PI, "{n}: {}", last.open);
        assert!((last.open as f64) < PI + 0.45);
        let mut prev = 0.0f32;
        for f in &all {
            assert!(f.open >= prev, "{n}: the cover closes again");
            prev = f.open;
        }
        let full = all.iter().position(|f| f.open >= last.open - 1e-6).unwrap();
        let wash = all.iter().position(|f| f.wash > 0.0).unwrap();
        let still = (wash - full) as f64 / 120.0;
        assert!(
            (0.2..0.4).contains(&still),
            "{n}: {still:.2} s on the open pages"
        );
        let seated = all.iter().find(|f| f.phase == Phase::Open).unwrap();
        assert!(seated.pose.eye.distance(place.eye) < 1e-6, "{n}");
        assert!(seated.pose.pitch < -0.5, "{n}: {}", seated.pose.pitch);
        let end = all.last().unwrap();
        assert!(end.pose.eye.distance(place.spot) < place.eye.distance(place.spot) * 0.7);
        assert_eq!(end.wash, 1.0);
        assert!(all.iter().all(|f| f.black == 0.0));
        assert!(
            all.iter()
                .filter(|f| f.phase != Phase::Enter && f.phase != Phase::Done)
                .all(|f| f.wash == 0.0)
        );
    }
}

#[test]
fn in_an_armchair_the_book_opens_in_the_hands() {
    for n in [22, 150] {
        let (lib, slot, pose) = at_book(n);
        let read = lib.read(slot, pose, TAKE_OUT_TIME, false);
        let place = read.place.unwrap();
        assert!(place.in_hands(), "{n}: {:?}", place.surface);
        let all = frames(&lib, &read);
        let opened = all.iter().rfind(|f| f.phase == Phase::Open).unwrap();
        assert!(opened.pose.eye.distance(place.eye) < 1e-6, "{n}");
        let to = v(opened.book.position) - place.eye;
        assert!(
            (0.3..0.55).contains(&to.length()),
            "{n}: {:.2} m",
            to.length()
        );
        assert!(to.y < -0.1, "{n}: the book below the eye");
        let q = opened.book.rotation.map(f64::from);
        let face = quat_rotate(q, Vec3::new(1.0, 0.0, 0.0));
        assert!(face.dot(to * (-1.0 / to.length())) > 0.95, "{n}: {face:?}");
        assert!(opened.open as f64 > 2.5, "{n}: {}", opened.open);
        assert_eq!(opened.lying, 0.0);
        let (below, right) = in_view(opened);
        assert!(
            (-2.0..15.0).contains(&below) && right.abs() < 12.0,
            "{n}: {below:.0}° {right:.0}°"
        );
    }
}

#[test]
fn the_book_and_the_camera_move_without_a_jump() {
    for n in [22, 150, 600, 3_000, 10_000] {
        let (lib, slot, pose) = at_book(n);
        // A click on "Read" before the book reached the hand: the take-out goes on.
        for take in [0.4, TAKE_OUT_TIME] {
            let read = lib.read(slot, pose, take, false);
            let all = frames(&lib, &read);
            for w in all.windows(2) {
                no_jump(&format!("{n} read, take {take}"), &w[0], &w[1]);
            }
            let ret = lib.return_from(&read, false);
            let all = return_frames(&lib, &ret);
            for w in all.windows(2) {
                no_jump(&format!("{n} return, take {take}"), &w[0].1, &w[1].1);
            }
        }
    }
}

#[test]
fn without_a_table_near_the_book_opens_in_the_hand() {
    let (lib, slot, pose) = at_book(150);
    // One storey up there is no floor of the nook, and so no table.
    let high = Pose {
        eye: pose.eye + Vec3::new(0.0, 4.8, 0.0),
        ..pose
    };
    let read = lib.read(slot, high, TAKE_OUT_TIME, false);
    assert!(!read.at_table());
    let d = read.duration();
    assert!((1.0..=1.7).contains(&d), "{d}");
    let all = frames(&lib, &read);
    assert!(
        all.iter()
            .filter(|f| f.phase != Phase::Enter && f.phase != Phase::Done)
            .all(|f| f.pose == high)
    );
    let open = all.iter().rfind(|f| f.phase == Phase::Open).unwrap();
    assert!(open.open > 2.5, "{}", open.open);
    let to_book = v(open.book.position) - high.eye;
    assert!(to_book.length() < 0.6);
    assert!(to_book.dot(high.direction()) > 0.3);
    assert_eq!(all.last().unwrap().wash, 1.0);
    let ret = lib.return_from(&read, false);
    let back = return_frames(&lib, &ret);
    assert!((0.9..=1.8).contains(&ret.duration()), "{}", ret.duration());
    assert_eq!(back[0].1.wash, 1.0);
    let (_, last) = back.last().unwrap();
    assert_eq!(last.pose, high);
    let shelf = lib.instance(slot);
    assert_eq!(last.book.position, shelf.position);
    assert_eq!(last.open, 0.0);
    assert_eq!(last.wash, 0.0);
}

#[test]
fn with_reduce_motion_the_view_fades_to_the_open_book_and_back() {
    for n in [22, 600] {
        let (lib, slot, pose) = at_book(n);
        let read = lib.read(slot, pose, TAKE_OUT_TIME, true);
        let place = read.place.unwrap();
        let d = read.duration();
        assert!(d < 1.2, "{d}");
        let all = frames(&lib, &read);
        for f in &all {
            let at_start = f.pose == pose;
            let seated = f.pose.eye.distance(place.eye) < 1e-6;
            assert!(at_start || seated || f.phase == Phase::Enter || f.phase == Phase::Done);
            if !at_start {
                assert!(f.open as f64 > 2.5, "{:?}", f.phase);
            }
        }
        // The cut is under the black of the fade.
        for w in all.windows(2) {
            if w[0].pose != w[1].pose && w[1].phase != Phase::Enter && w[1].phase != Phase::Done {
                assert!(w[0].black > 0.9 && w[1].black > 0.9);
            }
        }
        assert_eq!(all.last().unwrap().wash, 1.0);
        assert_eq!(all.last().unwrap().black, 0.0);
        let ret = lib.return_from(&read, true);
        assert!(ret.duration() < 1.0, "{}", ret.duration());
        let back = return_frames(&lib, &ret);
        assert_eq!(back[0].1.wash, 1.0);
        assert!(back[0].1.pose.eye.distance(place.eye) < 1e-6);
        let clear = back.iter().find(|(_, f)| f.wash == 0.0).unwrap();
        assert!(clear.0 <= 0.31 && clear.1.black < 0.05, "{clear:?}");
        for w in back.windows(2) {
            if w[0].1.pose != w[1].1.pose {
                assert!(
                    w[0].1.black > 0.9 && w[1].1.black > 0.9,
                    "a cut in the clear"
                );
            }
        }
        let (_, last) = back.last().unwrap();
        assert_eq!(last.pose, pose);
        assert_eq!(last.black, 0.0);
        assert_eq!(last.book.position, lib.instance(slot).position);
    }
}

#[test]
fn back_from_the_reader_the_read_plays_in_reverse_to_the_shelf() {
    for n in [22, 150, 600, 3_000, 10_000] {
        let (lib, slot, view) = at_book(n);
        let world = lib.world();
        let floor = world
            .ground(view.eye.x, view.eye.z, view.eye.y - EYE + STEP)
            .expect("a floor");
        for eye in [EYE, CROUCH_EYE, TIPTOE_EYE] {
            let pose = Pose {
                eye: Vec3::new(view.eye.x, floor + eye, view.eye.z),
                ..view
            };
            let read = lib.read(slot, pose, TAKE_OUT_TIME, false);
            let place = read.place.unwrap();
            let opened = lib.read_frame(&read, read.duration());
            let ret = lib.return_from(&read, false);
            assert_eq!(ret.from, pose);
            let all = return_frames(&lib, &ret);
            let d = ret.duration();
            println!("{n} eye {eye}: the return {d:.2} s");
            assert!((3.3..=5.2).contains(&d), "{n}: {d:.2} s");
            let (_, first) = &all[0];
            assert_eq!(first.wash, 1.0);
            assert_eq!(first.pose, opened.pose);
            assert_eq!(first.book.position, opened.book.position);
            assert_eq!(first.open, opened.open);
            let clear = all.iter().find(|(_, f)| f.wash == 0.0).unwrap();
            assert!((0.25..=0.35).contains(&clear.0), "{n}: {:.2} s", clear.0);
            assert!(clear.1.pose.eye.distance(place.eye) < 1e-6);
            let closed = all.iter().find(|(_, f)| f.open == 0.0).unwrap();
            assert!(closed.0 < 1.0, "{n}: {:.2}", closed.0);
            let mut prev = first.open;
            for (_, f) in &all {
                assert!(f.open <= prev);
                prev = f.open;
            }
            let mut top: f64 = 0.0;
            let mut carried = 0;
            for w in all.windows(2) {
                let (t, b) = (w[1].0, &w[1].1);
                if !ret.walking(t) {
                    continue;
                }
                top = top.max(speed(&w[0].1, b));
                if t < ret.walk_begin() + 0.3 || t > ret.walk_end() - 1.0 {
                    continue;
                }
                let (below, right) = in_view(b);
                assert!(
                    (14.0..34.0).contains(&below) && (6.0..32.0).contains(&right),
                    "{n}: {t:.2} s: the book {below:.0}° below and {right:.0}° right"
                );
                carried += 1;
            }
            assert!((0.8..=1.45).contains(&top), "{n}: {top:.2} m/s");
            assert!(carried > 30, "{n}: {carried}");
            let (_, last) = all.last().unwrap();
            assert_eq!(last.pose, pose, "{n} {eye}");
            let shelf = lib.instance(slot);
            assert_eq!(last.book.position, shelf.position);
            assert_eq!(last.book.rotation, shelf.rotation);
            assert_eq!(last.hand, 0.0);
            assert_eq!(last.wash, 0.0);
            assert_eq!(last.open, 0.0);
            assert!(all.iter().all(|(_, f)| f.black == 0.0));
            let player = Player::take_over(world, last.pose);
            assert_eq!(player.pose().eye, pose.eye);
        }
    }
}

#[test]
fn a_movement_key_stands_the_reader_up_and_the_book_goes_back() {
    let (lib, slot, pose) = at_book(600);
    let read = lib.read(slot, pose, TAKE_OUT_TIME, false);
    let place = read.place.unwrap();
    let t = read.walk_begin() + 0.5;
    let early = lib.read_frame(&read, t);
    let stop = lib.cancel_read(&read, t);
    assert!(stop.stand_up.is_none());
    assert_eq!(stop.pose, early.pose);
    let t = read.duration() - 0.5;
    let stop = lib.cancel_read(&read, t);
    let glide = stop.stand_up.expect("a stand-up");
    assert!(glide.duration() < 0.8);
    assert_eq!(stop.pose.eye, place.stand);
    assert!(stop.pose.pitch.abs() < 0.3);
    let at = lib.read_frame(&read, t);
    let shelf = lib.instance(slot);
    let start = lib.returning(slot, &at.book, at.open, 0.0);
    assert_eq!(start.0.position, at.book.position);
    assert_eq!(start.1, at.open);
    let end = lib.returning(slot, &at.book, at.open, 1.0);
    assert!(v(end.0.position).distance(v(shelf.position)) < 1e-6);
    assert_eq!(end.1, 0.0);
    let ret = lib.return_from(&read, false);
    let stop = lib.cancel_return(&ret, 0.5);
    assert!(stop.stand_up.is_some());
    assert_eq!(stop.pose.eye, place.stand);
    let t = ret.walk_begin() + 0.5;
    let stop = lib.cancel_return(&ret, t);
    assert!(stop.stand_up.is_none());
    assert_eq!(stop.pose, lib.return_frame(&ret, t).pose);
}

#[test]
fn nothing_of_the_dressing_stands_where_the_open_book_lies() {
    for n in [150, 600, 3_000, 10_000] {
        let lib = Library3d::new(books(n), Tier::for_count(n));
        let places = &lib.layout.reading_places;
        assert!(!places.is_empty(), "{n}");
        for thing in ryn_scene3d::build::placements(&lib.layout, ryn_scene3d::Light::Day) {
            let at = Vec3::new(thing.at[0] as f64, thing.at[1] as f64, thing.at[2] as f64);
            for p in places {
                assert!(
                    !p.covers(at, 0.0),
                    "{n}: {} at {at:?} on the place to read at {:?}",
                    thing.name,
                    p.spot
                );
            }
        }
    }
}

/// The seated view of the places to read of every tier, in both lights, with the book open
/// on the top: the bottom of the picture is not a black band (a mean of at least 8 of 255;
/// the floor under a desk at dusk is about 11). Under a long reading table of the grand
/// hall at dusk it was 0 to 2 of 255 (the floor under the top, darkened twice:
/// by the light map and by a contact shadow over the whole top).
#[test]
fn the_seated_view_has_no_black_band_at_the_bottom() {
    use ryn_render3d::{Camera, Frame, Renderer, Settings};
    use ryn_scene3d::Light;
    let (w, h) = (320u32, 200u32);
    for n in [150, 600, 3_000, 10_000] {
        let lib = Library3d::new(books(n), Tier::for_count(n));
        let places = &lib.layout.reading_places;
        let mut picked: Vec<usize> = (0..3).map(|k| k * (places.len() - 1) / 2).collect();
        picked.dedup();
        for light in [Light::Day, Light::Dusk] {
            let scene = lib.scene(light);
            let mut r =
                Renderer::with_default_device(&scene, Settings::default()).expect("renderer");
            r.set_light_bake(ryn_scene3d::light_bake(light, None));
            r.wait_for_light();
            let exposure = ryn_scene3d::exposure(light, r.light_level());
            r.set_settings(Settings {
                exposure,
                ..ryn_scene3d::settings(light)
            });
            for &i in &picked {
                let place = &places[i];
                let pose = place.seated();
                let camera = Camera {
                    position: [pose.eye.x as f32, pose.eye.y as f32, pose.eye.z as f32],
                    yaw: pose.yaw as f32,
                    pitch: pose.pitch as f32,
                    fov_y: (ryn_library3d::movement::VIEW_FOV_DEGREES as f32).to_radians(),
                    ..Camera::default()
                };
                let moved = [lib.open_at(lib.len() / 2, place)];
                let image = r
                    .render_image_settled(
                        &Frame {
                            camera,
                            moved_books: &moved,
                        },
                        w,
                        h,
                    )
                    .expect("render");
                if let Ok(dir) = std::env::var("RYN_RENDER3D_OUT") {
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = image.save_png(
                        &std::path::Path::new(&dir).join(format!("seated-{n}-{light:?}-{i}.png")),
                    );
                }
                let rows = h / 25;
                let mut sum = 0.0;
                for y in h - rows..h {
                    for x in 0..w {
                        let p = image.pixel(x, y);
                        sum += 0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32;
                    }
                }
                let bottom = sum / (rows * w) as f32;
                println!(
                    "{n} {light:?} place {i} ({:?}): the bottom {bottom:.1}",
                    place.surface
                );
                assert!(
                    bottom >= 8.0,
                    "{n} {light:?}: a black band at the bottom of the seated view at {:?} {i}: {bottom:.1}",
                    place.surface
                );
            }
        }
    }
}

#[test]
fn back_from_the_reader_the_user_stands_where_they_clicked_read_also_in_a_crouch() {
    // "‹ Back" puts the user at the pose of the click (`Read::from`). A click in a crouch
    // at a low shelf put the feet under the floor: the user fell out of the building, and
    // the view showed only the colour behind the rooms.
    for n in [22, 600, 3_000, 10_000] {
        let lib = Library3d::new(books(n), Tier::for_count(n));
        let world = lib.world();
        for slot in (0..lib.len()).step_by((lib.len() / 12).max(1)) {
            let pose = lib.layout.view_of_book(slot);
            let floor = world
                .ground(pose.eye.x, pose.eye.z, pose.eye.y - EYE + STEP)
                .expect("a floor under the view");
            for (eye, stance) in [(CROUCH_EYE, Stance::Crouch), (TIPTOE_EYE, Stance::Tiptoe)] {
                let from = Pose {
                    eye: Vec3::new(pose.eye.x, floor + eye, pose.eye.z),
                    ..pose
                };
                let read = lib.read(slot, from, TAKE_OUT_TIME, false);
                let mut player = Player::take_over(world, read.from);
                assert_eq!(player.pose().eye, from.eye, "{n} {slot}");
                for _ in 0..240 {
                    player.update(world, &Input::default(), 1.0 / 120.0);
                }
                assert!(player.on_ground(), "{n} {slot} {stance:?}");
                assert_eq!(player.stance(), stance, "{n} {slot}");
                let p = player.pose().eye;
                assert!(
                    (p.y - floor - eye).abs() < 0.01 && (p - from.eye).flat_length() < 0.3,
                    "{n} {slot} {stance:?}: {p:?}, the click at {:?}",
                    from.eye
                );
            }
        }
    }
}
