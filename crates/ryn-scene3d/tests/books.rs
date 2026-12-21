//! The books of the scene as physical objects (docs/library/3d.md, "The books" and
//! "Markers"): no two books intersect, and no marker passes through the shelf above.

use ryn_api::{BookId, Genre, Library3dBook, ReadingStatus, Rgb, SeriesRef};
use ryn_library3d::Tier;
use ryn_render3d::{BookInstance, Marker};
use ryn_scene3d::Library3d;

const GENRES: [Genre; 8] = [
    Genre::LiteraryFiction,
    Genre::MysteryThriller,
    Genre::ScienceFiction,
    Genre::Fantasy,
    Genre::YoungAdult,
    Genre::Poetry,
    Genre::History,
    Genre::Other,
];

fn books(n: usize) -> Vec<Library3dBook> {
    (0..n)
        .map(|i| {
            let surname = format!("Author{:03}", (i * 7) % 211);
            let status = match i % 9 {
                0 => Some(ReadingStatus::CurrentlyReading),
                1 => Some(ReadingStatus::NextUp),
                2 => Some(ReadingStatus::ToRead),
                3 => Some(ReadingStatus::DidNotFinish),
                4 => Some(ReadingStatus::Read),
                _ => None,
            };
            Library3dBook {
                language: None,
                spine_ratio: None,
                id: BookId(i as u64 + 1),
                title: format!("Book {i}"),
                authors: vec![format!("Anna {surname}")],
                surname,
                series: (i % 5 == 0).then(|| SeriesRef {
                    name: format!("Series {}", i % 13),
                    index: (i % 4 + 1) as f64,
                }),
                year: Some(1950 + (i % 70) as i32),
                pages: if i % 9 == 0 {
                    None
                } else {
                    Some(40 + ((i * 37) % 900) as u32)
                },
                genre: GENRES[(i * 3) % GENRES.len()],
                genre_chosen: false,
                has_cover: true,
                cover_color: Some(Rgb((i * 40 % 256) as u8, 90, 60)),
                readable: true,
                status,
                percent_read: status.map(|_| (i * 13 % 100) as f32),
            }
        })
        .collect()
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

/// How deep two book boxes overlap (metres): the smallest overlap over the 15 separating
/// axes; 0 or less if they do not touch.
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
        (3000, Tier::Gallery),
        (10000, Tier::Hall),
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
    let library = Library3d::new(books(3000), Tier::Gallery);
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
