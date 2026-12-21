//! The bases of the bookcases (`docs/library/3d.md`, "The bay"): each bay and each
//! bookcase, rack of magazines, and card catalogue that stands on a floor shows a solid
//! face from the floor up to its lowest shelf across its width, set back at most 2 cm from
//! the front of its sides. A deeper recess shows the floor between the sides from a crouch,
//! and the piece reads as raised on two legs.

use ryn_api::{BookId, Genre, Library3dBook};
use ryn_library3d::Tier;
use ryn_library3d::layout::{BAY_WIDTH, BOARD, BayRole, FurnitureKind, SIDE};
use ryn_scene3d::build::{Traced, traced};
use ryn_scene3d::{Library3d, Light};

const GENRES: [Genre; 6] = [
    Genre::LiteraryFiction,
    Genre::MysteryThriller,
    Genre::ScienceFiction,
    Genre::History,
    Genre::Poetry,
    Genre::Other,
];

fn books(n: usize) -> Vec<Library3dBook> {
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

const TIERS: [usize; 6] = [22, 200, 1_200, 3_000, 10_000, 60_000];

const MAX_RECESS: f64 = 0.02;

type V = [f64; 3];

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn nearest_hit(tris: &[[[f32; 3]; 3]], from: V, dir: V) -> Option<f64> {
    let mut best: Option<f64> = None;
    for t in tris {
        let [a, b, c] = t.map(|p| p.map(f64::from));
        let (e1, e2) = (sub(b, a), sub(c, a));
        let p = cross(dir, e2);
        let det = dot(e1, p);
        if det.abs() < 1e-12 {
            continue;
        }
        let s = sub(from, a);
        let u = dot(s, p) / det;
        if !(-1e-6..=1.0 + 1e-6).contains(&u) {
            continue;
        }
        let q = cross(s, e1);
        let w = dot(dir, q) / det;
        if w < -1e-6 || u + w > 1.0 + 1e-6 {
            continue;
        }
        let d = dot(e2, q) / det;
        if d > 0.0 && best.is_none_or(|b| d < b) {
            best = Some(d);
        }
    }
    best
}

struct Piece {
    name: String,
    front: V,
    right: V,
    out: V,
    inner: (f64, f64),
    base: f64,
    tris: Vec<[[f32; 3]; 3]>,
}

fn pieces(lib: &Library3d, t: &Traced) -> Vec<Piece> {
    let l = &lib.layout;
    let mut out = Vec::new();
    let bays = t.things.iter().filter(|th| th.name == "bay");
    assert_eq!(bays.clone().count(), l.bays.len(), "a thing for each bay");
    for (bay, thing) in l.bays.iter().zip(bays) {
        if matches!(bay.role, BayRole::HomeUpper(_)) {
            continue;
        }
        let p = bay.point(BAY_WIDTH / 2.0, 0.0, 0.0);
        out.push(Piece {
            name: format!("bay {:?}", bay.role),
            front: [p.x, p.y, p.z],
            right: [bay.right.x, bay.right.y, bay.right.z],
            out: [bay.normal.x, bay.normal.y, bay.normal.z],
            inner: (-BAY_WIDTH / 2.0 + SIDE, BAY_WIDTH / 2.0 - SIDE),
            base: bay.shelves[0].y - BOARD,
            tris: t.triangles(thing),
        });
    }
    for kind in [
        FurnitureKind::Bookcase,
        FurnitureKind::MagazineRack,
        FurnitureKind::Cabinet,
    ] {
        let name = format!("{kind:?}");
        let things = t.things.iter().filter(|th| th.name == name);
        let furniture = l.architecture.furniture.iter().filter(|f| f.kind == kind);
        assert_eq!(
            things.clone().count(),
            furniture.clone().count(),
            "a thing for each {name}"
        );
        for (f, thing) in furniture.zip(things) {
            let (s, c) = f.facing.sin_cos();
            let (hw, hd) = (f.size.x / 2.0, f.size.z / 2.0);
            out.push(Piece {
                name: format!("{name} at {:?}", f.position),
                front: [f.position.x + s * hd, f.position.y, f.position.z + c * hd],
                right: [c, 0.0, -s],
                out: [s, 0.0, c],
                // The sides of a piece of furniture are at most 2.4 cm thick.
                inner: (-hw + 0.025, hw - 0.025),
                // Each piece has its lowest shelf, drawer, or door at 8 cm or higher.
                base: 0.08,
                tris: t.triangles(thing),
            });
        }
    }
    out
}

#[test]
fn every_bookcase_has_a_closed_base() {
    let mut open = Vec::new();
    let mut count = 0;
    for n in TIERS {
        let lib = Library3d::new(books(n), Tier::for_count(n));
        let t = traced(&lib.layout, Vec::new(), Light::Day);
        let pieces = pieces(&lib, &t);
        assert!(
            pieces.iter().any(|p| p.name.starts_with("bay")),
            "{n}: no bay"
        );
        count += pieces.len();
        for p in &pieces {
            let mut worst = 0.0f64;
            for i in 0..=10 {
                let x = p.inner.0 + 0.005 + (p.inner.1 - p.inner.0 - 0.01) * i as f64 / 10.0;
                for j in 0..=4 {
                    let y = 0.005 + (p.base - 0.01) * j as f64 / 4.0;
                    let from = [0, 1, 2].map(|k| p.front[k] + p.right[k] * x + p.out[k] * 0.5);
                    let from = [from[0], from[1] + y, from[2]];
                    let dir = p.out.map(|c| -c);
                    let recess = nearest_hit(&p.tris, from, dir).map_or(f64::INFINITY, |d| d - 0.5);
                    worst = worst.max(recess);
                }
            }
            if worst > MAX_RECESS + 1e-4 {
                open.push(format!("{n} books: {} (recess {:.3} m)", p.name, worst));
            }
        }
    }
    assert!(
        open.is_empty(),
        "{} of {count} pieces have an open or deep base:\n{}",
        open.len(),
        open.join("\n")
    );
}
