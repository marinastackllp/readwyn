use ryn_api::{Library3dBook, ReadingStatus};
use ryn_library3d::Tier;
use ryn_render3d::{BookInstance, Marker};
use ryn_scene3d::Library3d;

use crate::libraries;

/// Of all lengths, and with each marker.
fn books(n: usize) -> Vec<Library3dBook> {
    let mut books = libraries::books(n);
    for (i, book) in books.iter_mut().enumerate() {
        book.pages = (i % 9 != 0).then_some(40 + ((i * 37) % 900) as u32);
        book.status = match i % 9 {
            0 => Some(ReadingStatus::CurrentlyReading),
            1 => Some(ReadingStatus::NextUp),
            2 => Some(ReadingStatus::ToRead),
            3 => Some(ReadingStatus::DidNotFinish),
            4 => Some(ReadingStatus::Read),
            _ => None,
        };
        book.percent_read = book.status.map(|_| (i * 13 % 100) as f32);
    }
    books
}

type V = [f32; 3];

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn rotate(q: [f32; 4], v: V) -> V {
    let u = [q[0], q[1], q[2]];
    let t = cross(u, v).map(|x| 2.0 * x);
    let c = cross(u, t);
    [
        v[0] + q[3] * t[0] + c[0],
        v[1] + q[3] * t[1] + c[1],
        v[2] + q[3] * t[2] + c[2],
    ]
}

fn overlap(a: &BookInstance, b: &BookInstance) -> f32 {
    let axes = |i: &BookInstance| {
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|e| rotate(i.rotation, e))
    };
    let (aa, ba) = (axes(a), axes(b));
    let mut list: Vec<V> = aa.iter().chain(ba.iter()).copied().collect();
    for x in aa {
        for y in ba {
            let c = cross(x, y);
            if dot(c, c) > 1e-8 {
                list.push(c);
            }
        }
    }
    let d = sub(b.position, a.position);
    let mut least = f32::MAX;
    for axis in list {
        let n = dot(axis, axis).sqrt();
        let axis = axis.map(|x| x / n);
        let r = |i: &BookInstance, ax: &[V; 3]| -> f32 {
            (0..3)
                .map(|k| (dot(ax[k], axis) * i.size[k] * 0.5).abs())
                .sum()
        };
        let o = r(a, &aa) + r(b, &ba) - dot(d, axis).abs();
        least = least.min(o);
    }
    least
}

#[test]
fn no_two_books_on_a_shelf_intersect() {
    for (count, tier) in [
        (200, Tier::Nook),
        (1200, Tier::Home),
        (1500, Tier::Gallery),
        (1500, Tier::Hall),
    ] {
        let library = Library3d::new(books(count), tier);
        let places = &library.layout.books;
        let instances: Vec<BookInstance> =
            (0..library.len()).map(|s| library.instance(s)).collect();
        let mut worst = (0.0f32, 0, 0);
        for i in 0..places.len() {
            for j in i + 1..(i + 4).min(places.len()) {
                if places[j].bay != places[i].bay || places[j].shelf != places[i].shelf {
                    break;
                }
                let o = overlap(&instances[i], &instances[j]);
                if o > worst.0 {
                    worst = (o, i, j);
                }
            }
        }
        assert!(
            worst.0 < 1e-4,
            "{count} books: slots {} and {} overlap by {:.2} mm ({:?} / {:?})",
            worst.1,
            worst.2,
            worst.0 * 1000.0,
            places[worst.1],
            places[worst.2]
        );
    }
}

#[test]
fn a_slip_knows_the_room_above_the_head_of_its_book() {
    let library = Library3d::new(books(1000), Tier::Gallery);
    let mut slips = 0;
    for slot in 0..library.len() {
        let instance = library.instance(slot);
        if !matches!(
            Marker::from_bits(instance.flags),
            Marker::AccentSlip | Marker::PaperSlip
        ) {
            continue;
        }
        slips += 1;
        let p = &library.layout.books[slot];
        let shelf = library.layout.bays[p.bay].shelves[p.shelf];
        let top = p.size.height * p.lean.cos() + p.size.thickness * p.lean.sin().abs();
        let room = Marker::slip_room(instance.flags).expect("a slip has its room");
        assert!(
            (room as f64 - (shelf.clear - top)).abs() < 0.0011,
            "slot {slot}: room {room}, clear {}, top {top}",
            shelf.clear
        );
    }
    assert!(slips > 100);
}
