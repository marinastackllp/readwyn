//! The automated realism checks of the scene (`docs/library/3d.md`, "Realism checks")
//! besides the score of the vision model: no object floats, and the floor is darker at its
//! foot; no two neighbouring boards, planks, or books have the same texture placement; the
//! edges do not shimmer in a slow camera move. Offscreen renders open no window, so these
//! tests run on the host.
//!
//! Set `RYN_REALISM_OUT` to a folder to keep the images of the tests as PNG files.

use std::collections::HashMap;

use ryn_api::{BookId, Genre, Library3dBook, Rgb, SeriesRef};
use ryn_library3d::Tier;
use ryn_render3d::{
    BookInstance, Camera, ColorSpace, Frame, Image, LightBake, Material, Mesh, Planks, Renderer,
    Scene, Settings, SpineAtlasConfig, SpineFonts, Texture,
};
use ryn_scene3d::build::{Rest, Traced, traced};
use ryn_scene3d::{Library3d, Light};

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
                    Some(120 + ((i * 37) % 600) as u32)
                },
                genre: GENRES[(i * 3) % GENRES.len()],
                genre_chosen: false,
                has_cover: i % 4 != 0,
                cover_color: (i % 4 != 0).then(|| Rgb((i * 40 % 256) as u8, 90, 60)),
                readable: true,
                status: None,
                percent_read: None,
            }
        })
        .collect()
}

fn library(n: usize) -> Library3d {
    Library3d::new(books(n), Tier::for_count(n))
}

/// One library of each tier: the reading nook, the home library, the gallery library, and
/// the grand hall (with 6,000 books, the side tables of its rooms have other sizes than with
/// 10,000).
const TIERS: [usize; 5] = [22, 600, 3_000, 6_000, 10_000];

type Tri = [[f32; 3]; 3];

struct Surfaces {
    tris: Vec<Tri>,
    /// The thing of each triangle (`usize::MAX`: none).
    owner: Vec<usize>,
    material: Vec<usize>,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

const CELL: f32 = 0.5;

fn cell(x: f32, z: f32) -> (i32, i32) {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}

impl Surfaces {
    fn new(t: &Traced) -> Surfaces {
        let mut owners: Vec<Vec<usize>> = t
            .meshes
            .iter()
            .map(|m| vec![usize::MAX; m.indices.len() / 3])
            .collect();
        for (k, thing) in t.things.iter().enumerate() {
            for (mesh, range) in &thing.parts {
                owners[*mesh][range.start / 3..range.end / 3].fill(k);
            }
        }
        let mut s = Surfaces {
            tris: Vec::new(),
            owner: Vec::new(),
            material: Vec::new(),
            cells: HashMap::new(),
        };
        for (i, m) in t.meshes.iter().enumerate() {
            // What the bake does not see holds nothing up: the decals, the glass, the glow
            // of a lamp.
            if m.bake_hidden {
                continue;
            }
            for (j, idx) in m.indices.chunks_exact(3).enumerate() {
                let tri: Tri = [0, 1, 2].map(|k| m.positions[idx[k] as usize]);
                s.add(tri, owners[i][j], m.material);
            }
        }
        s
    }

    fn add(&mut self, tri: Tri, owner: usize, material: usize) {
        // A triangle seen from above with no area (a wall) holds nothing up.
        let [a, b, c] = tri;
        let area = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
        if area.abs() < 1e-9 {
            return;
        }
        let id = self.tris.len() as u32;
        self.tris.push(tri);
        self.owner.push(owner);
        self.material.push(material);
        let lo = cell(a[0].min(b[0]).min(c[0]), a[2].min(b[2]).min(c[2]));
        let hi = cell(a[0].max(b[0]).max(c[0]), a[2].max(b[2]).max(c[2]));
        for x in lo.0..=hi.0 {
            for z in lo.1..=hi.1 {
                self.cells.entry((x, z)).or_default().push(id);
            }
        }
    }

    fn at(&self, x: f32, z: f32, not: usize) -> impl Iterator<Item = (f32, usize)> + '_ {
        self.cells
            .get(&cell(x, z))
            .into_iter()
            .flatten()
            .filter_map(move |&id| {
                if self.owner[id as usize] == not {
                    return None;
                }
                let [a, b, c] = self.tris[id as usize];
                let d = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
                let u = ((x - a[0]) * (c[2] - a[2]) - (z - a[2]) * (c[0] - a[0])) / d;
                let v = ((b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0])) / d;
                // A point on an edge counts.
                let e = -1e-4;
                if u < e || v < e || u + v > 1.0 - e {
                    return None;
                }
                let y = a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]);
                Some((y, self.material[id as usize]))
            })
    }

    fn under(&self, x: f32, z: f32, top: f32, not: usize) -> Option<f32> {
        self.at(x, z, not)
            .map(|(y, _)| y)
            .filter(|&y| y <= top)
            .reduce(f32::max)
    }

    fn under_with(&self, x: f32, z: f32, top: f32, not: usize) -> Option<(f32, usize)> {
        self.at(x, z, not)
            .filter(|&(y, _)| y <= top)
            .reduce(|a, b| if b.0 > a.0 { b } else { a })
    }

    fn any(&self, x: f32, z: f32, lo: f32, hi: f32, not: usize) -> bool {
        self.at(x, z, not).any(|(y, _)| y >= lo && y <= hi)
    }
}

/// A thing that stands is afloat if no surface lies within this distance under its bottom.
/// The prototype allows 1 cm: a table lamp 1 cm over its table and a cup 5 mm over its
/// saucer passed it, and both gaps show.
const FLOAT_GAP: f32 = 0.004;

/// The bottom of a thing: its vertices up to this height over its lowest point. The lower
/// edge of a cushion that leans on the back of a sofa hangs over the gap behind the seat; a
/// little higher up, the cushion rests on the seat.
const FOOT: f32 = 0.02;

/// A thing whose lowest point lies in something else does not float either: a plant set
/// into the soil of its pot (6 mm), a leg through a rug (1 cm), a cushion pressed into the
/// seat of an armchair (6 cm).
const EMBED: f32 = 0.1;

#[test]
fn no_object_floats() {
    for n in TIERS {
        let lib = library(n);
        let books = (0..lib.len()).map(|s| lib.instance(s)).collect();
        let t = traced(&lib.layout, books, Light::Day);
        let surfaces = Surfaces::new(&t);
        let mut afloat = Vec::new();
        let mut checked = 0;
        for (k, thing) in t.things.iter().enumerate() {
            if thing.rest != Rest::Stands {
                continue;
            }
            let tris = t.triangles(thing);
            if tris.is_empty() {
                continue;
            }
            checked += 1;
            let y0 = tris.iter().flatten().map(|p| p[1]).fold(f32::MAX, f32::min);
            let feet = || tris.iter().flatten().filter(|p| p[1] <= y0 + FOOT);
            let held = feet().any(|p| surfaces.any(p[0], p[2], p[1] - FLOAT_GAP, p[1] + EMBED, k));
            if !held {
                let gap = feet()
                    .filter_map(|p| surfaces.under(p[0], p[2], p[1], k).map(|y| p[1] - y))
                    .fold(f32::MAX, f32::min);
                let foot = tris
                    .iter()
                    .flatten()
                    .find(|p| p[1] == y0)
                    .copied()
                    .unwrap_or_default();
                afloat.push(format!(
                    "{} at {foot:?}: {}",
                    thing.name,
                    if gap == f32::MAX {
                        "nothing under it".to_string()
                    } else {
                        format!("{:.1} cm over the surface", gap * 100.0)
                    }
                ));
            }
        }
        eprintln!("{n} books: {checked} things stand, {} afloat", afloat.len());
        assert!(checked > 10, "{n} books: {checked} things");
        assert!(
            afloat.is_empty(),
            "{n} books: {} things float:\n{}",
            afloat.len(),
            afloat.join("\n")
        );
    }
}

struct Occluders {
    tris: Vec<Tri>,
    cells: HashMap<(i32, i32, i32), Vec<u32>>,
}

const OCCLUDER_CELL: f32 = 0.25;

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let u = [q[0], q[1], q[2]];
    let t = cross(u, v).map(|c| 2.0 * c);
    let ut = cross(u, t);
    [0, 1, 2].map(|k| v[k] + q[3] * t[k] + ut[k])
}

fn hit(o: [f32; 3], d: [f32; 3], [a, b, c]: Tri) -> Option<f32> {
    let (e1, e2) = (sub(b, a), sub(c, a));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 {
        return None;
    }
    let t0 = sub(o, a);
    let u = dot(t0, p) / det;
    let q = cross(t0, e1);
    let v = dot(d, q) / det;
    let t = dot(e2, q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
}

impl Occluders {
    fn new(t: &Traced, books: &[BookInstance]) -> Occluders {
        let mut o = Occluders {
            tris: Vec::new(),
            cells: HashMap::new(),
        };
        for m in &t.meshes {
            if t.materials[m.material].decal {
                continue;
            }
            for idx in m.indices.chunks_exact(3) {
                o.add([0, 1, 2].map(|k| m.positions[idx[k] as usize]));
            }
        }
        for b in books {
            let corner = |i: usize| {
                let s = [0, 1, 2].map(|k| if i >> k & 1 == 1 { 0.5 } else { -0.5 } * b.size[k]);
                let r = rotate(b.rotation, s);
                [0, 1, 2].map(|k| b.position[k] + r[k])
            };
            for (a, b2, c, d) in [
                (0, 1, 3, 2),
                (4, 5, 7, 6),
                (0, 1, 5, 4),
                (2, 3, 7, 6),
                (0, 2, 6, 4),
                (1, 3, 7, 5),
            ] {
                o.add([corner(a), corner(b2), corner(c)]);
                o.add([corner(a), corner(c), corner(d)]);
            }
        }
        o
    }

    fn add(&mut self, tri: Tri) {
        let id = self.tris.len() as u32;
        self.tris.push(tri);
        let c = |p: [f32; 3]| p.map(|v| (v / OCCLUDER_CELL).floor() as i32);
        let lo = c([0, 1, 2].map(|k| tri[0][k].min(tri[1][k]).min(tri[2][k])));
        let hi = c([0, 1, 2].map(|k| tri[0][k].max(tri[1][k]).max(tri[2][k])));
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    self.cells.entry((x, y, z)).or_default().push(id);
                }
            }
        }
    }

    fn clear(&self, o: [f32; 3], p: [f32; 3]) -> bool {
        let d = sub(p, o);
        let len = dot(d, d).sqrt();
        let dir = d.map(|v| v / len);
        let end = len - 0.01;
        // The cells along the ray (Amanatides and Woo).
        let mut c = o.map(|v| (v / OCCLUDER_CELL).floor() as i32);
        let step = dir.map(|v| if v >= 0.0 { 1 } else { -1 });
        let delta = dir.map(|v| (OCCLUDER_CELL / v).abs());
        let mut next = [0, 1, 2].map(|k| {
            let edge = (c[k] + (step[k] > 0) as i32) as f32 * OCCLUDER_CELL;
            if dir[k] == 0.0 {
                f32::MAX
            } else {
                (edge - o[k]) / dir[k]
            }
        });
        loop {
            for &id in self.cells.get(&(c[0], c[1], c[2])).into_iter().flatten() {
                if hit(o, dir, self.tris[id as usize]).is_some_and(|t| t < end) {
                    return false;
                }
            }
            let k = if next[0] < next[1] && next[0] < next[2] {
                0
            } else if next[1] < next[2] {
                1
            } else {
                2
            };
            if next[k] > end {
                return true;
            }
            c[k] += step[k];
            next[k] += delta[k];
        }
    }
}

fn hull(mut pts: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    pts.dedup();
    if pts.len() < 3 {
        return pts;
    }
    let turn = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut h: Vec<[f32; 2]> = Vec::new();
    for pass in 0..2 {
        let start = h.len();
        let it: Box<dyn Iterator<Item = &[f32; 2]>> = if pass == 0 {
            Box::new(pts.iter())
        } else {
            Box::new(pts.iter().rev())
        };
        for &p in it {
            while h.len() >= start + 2 && turn(h[h.len() - 2], h[h.len() - 1], p) <= 0.0 {
                h.pop();
            }
            h.push(p);
        }
        h.pop();
    }
    h
}

/// The distance from `p` to the convex polygon `h` (counter-clockwise): negative inside.
fn distance(h: &[[f32; 2]], p: [f32; 2]) -> f32 {
    if h.len() < 3 {
        return h
            .iter()
            .map(|q| ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt())
            .fold(f32::MAX, f32::min);
    }
    let mut inside = true;
    let mut best = f32::MAX;
    for i in 0..h.len() {
        let (a, b) = (h[i], h[(i + 1) % h.len()]);
        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
        let (px, py) = (p[0] - a[0], p[1] - a[1]);
        if ex * py - ey * px < 0.0 {
            inside = false;
        }
        let t = ((px * ex + py * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        best = best.min(((px - ex * t).powi(2) + (py - ey * t).powi(2)).sqrt());
    }
    if inside { -best } else { best }
}

fn save(image: &Image, name: &str) {
    if let Ok(dir) = std::env::var("RYN_REALISM_OUT") {
        let _ = std::fs::create_dir_all(&dir);
        image
            .save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

/// The camera of a fixed view of the realism checks (`crates/ryn-scene3d/realism/views.json`):
/// level, with a pitch up to 0.4 rad as a shift of the lens.
fn view_camera(lib: &Library3d, name: &str) -> Camera {
    let pose = lib.layout.view(name).expect("a fixed view");
    Camera {
        position: [pose.eye.x as f32, pose.eye.y as f32, pose.eye.z as f32],
        yaw: pose.yaw as f32,
        pitch: pose.pitch as f32,
        ..Camera::default()
    }
    .levelled(0.4)
}

fn renderer(lib: &Library3d, light: Light) -> Renderer {
    let scene = lib.scene(light);
    let mut r = Renderer::with_default_device(&scene, Settings::default()).expect("renderer");
    r.set_light_bake(ryn_scene3d::light_bake(light, None));
    r.wait_for_light();
    let exposure = ryn_scene3d::exposure(light, r.light_level());
    r.set_settings(Settings {
        exposure,
        ..ryn_scene3d::settings(light)
    });
    r
}

fn luma(p: [u8; 4]) -> f32 {
    0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32
}

fn median(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}

/// The pixels of a fixed view where the camera sees the floor at the foot of a thing that
/// stands on a floor (within 4 cm of the edges of its feet), and the floor around it (20 to
/// 35 cm from the hull of the whole thing).
struct Zones {
    name: String,
    inner: Vec<(u32, u32)>,
    outer: Vec<(u32, u32)>,
}

fn contact_zones(lib: &Library3d, camera: Camera, (w, h): (u32, u32)) -> Vec<Zones> {
    let books: Vec<BookInstance> = (0..lib.len()).map(|s| lib.instance(s)).collect();
    let t = traced(&lib.layout, books.clone(), Light::Day);
    let surfaces = Surfaces::new(&t);
    let occluders = Occluders::new(&t, &books);
    let inside = |[px, py]: [f32; 2], m: f32| {
        px >= -m && py >= -m && px <= w as f32 + m && py <= h as f32 + m
    };
    let mut zones = Vec::new();
    for (k, thing) in t.things.iter().enumerate() {
        if thing.rest != Rest::Stands {
            continue;
        }
        let tris = t.triangles(thing);
        if tris.is_empty() {
            continue;
        }
        let y0 = tris.iter().flatten().map(|p| p[1]).fold(f32::MAX, f32::min);
        let top = tris.iter().flatten().map(|p| p[1]).fold(f32::MIN, f32::max);
        let in_view = tris
            .iter()
            .flatten()
            .filter(|p| p[1] <= y0 + 0.02)
            .any(|&p| camera.project(p, w, h).is_some_and(|q| inside(q, 20.0)));
        // Only the things on a floor or a rug: on a shelf, the back of the bay is darker
        // than its front whatever stands there. A rug lies flat: it casts no contact
        // shadow.
        let on_floor = || {
            tris.iter()
                .flatten()
                .filter(|p| p[1] <= y0 + 0.003)
                .any(|p| {
                    surfaces
                        .under_with(p[0], p[2], y0 + 0.01, k)
                        .is_some_and(|(y, m)| {
                            let n = &t.names[m];
                            y >= y0 - 0.02 && (n.starts_with("floor") || n.starts_with("rug"))
                        })
                })
        };
        if !in_view || top - y0 < 0.03 || !on_floor() {
            continue;
        }
        let mut feet: HashMap<(i32, i32), Vec<[[f32; 2]; 2]>> = HashMap::new();
        let key = |x: f32, z: f32| ((x / 0.05).floor() as i32, (z / 0.05).floor() as i32);
        for tri in &tris {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (a, b) = (tri[a], tri[b]);
                if a[1] > y0 + 0.02 || b[1] > y0 + 0.02 {
                    continue;
                }
                let (ka, kb) = (key(a[0], a[2]), key(b[0], b[2]));
                for x in ka.0.min(kb.0)..=ka.0.max(kb.0) {
                    for z in ka.1.min(kb.1)..=ka.1.max(kb.1) {
                        feet.entry((x, z))
                            .or_default()
                            .push([[a[0], a[2]], [b[0], b[2]]]);
                    }
                }
            }
        }
        let to_foot = |x: f32, z: f32| {
            let (cx, cz) = key(x, z);
            let mut best = f32::MAX;
            for i in cx - 1..=cx + 1 {
                for j in cz - 1..=cz + 1 {
                    for [a, b] in feet.get(&(i, j)).into_iter().flatten() {
                        let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
                        let (px, pz) = (x - a[0], z - a[1]);
                        let len = ex * ex + ez * ez;
                        let t = if len > 0.0 {
                            ((px * ex + pz * ez) / len).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        best = best.min(((px - ex * t).powi(2) + (pz - ez * t).powi(2)).sqrt());
                    }
                }
            }
            best
        };
        let all = hull(tris.iter().flatten().map(|p| [p[0], p[2]]).collect());
        let (lo, hi) = all
            .iter()
            .fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| {
                (
                    [lo[0].min(p[0]), lo[1].min(p[1])],
                    [hi[0].max(p[0]), hi[1].max(p[1])],
                )
            });
        let (mut inner, mut outer) = (Vec::new(), Vec::new());
        let step = 0.02;
        let (nx, nz) = (
            ((hi[0] - lo[0] + 0.8) / step) as i32,
            ((hi[1] - lo[1] + 0.8) / step) as i32,
        );
        for i in 0..=nx {
            for j in 0..=nz {
                let (x, z) = (lo[0] - 0.4 + i as f32 * step, lo[1] - 0.4 + j as f32 * step);
                if to_foot(x, z) <= 0.04 {
                    inner.push([x, z]);
                } else if (0.2..=0.35).contains(&distance(&all, [x, z])) {
                    outer.push([x, z]);
                }
            }
        }
        let seen = |points: Vec<[f32; 2]>| -> Vec<(u32, u32)> {
            let every = points.len().div_ceil(600).max(1);
            points
                .into_iter()
                .step_by(every)
                .filter_map(|[x, z]| {
                    let y = surfaces.under(x, z, y0 + 0.01, k)?;
                    if (y - y0).abs() > 0.02 {
                        return None;
                    }
                    let p = [x, y + 0.002, z];
                    let [px, py] = camera.project(p, w, h)?;
                    let ok = px >= 1.0 && py >= 1.0 && px <= (w - 2) as f32 && py <= (h - 2) as f32;
                    (ok && occluders.clear(camera.position, p)).then_some((px as u32, py as u32))
                })
                .collect()
        };
        let (inner, outer) = (seen(inner), seen(outer));
        if inner.len() >= 30 && outer.len() >= 30 {
            zones.push(Zones {
                name: thing.name.clone(),
                inner,
                outer,
            });
        }
    }
    zones
}

fn contact_ratio(image: &Image, z: &Zones) -> f32 {
    let m = |px: &[(u32, u32)]| median(px.iter().map(|&(x, y)| luma(image.pixel(x, y))).collect());
    m(&z.inner) / m(&z.outer).max(1.0)
}

/// The floor at the foot of a thing is at least this much darker than the floor around it.
/// Measured in the reading corners of the home library and the gallery library, by day and
/// at dusk: the chairs, the side tables, the plants, the bookcase, the ladder, and the bays
/// 0.004 to 0.84; a floor lamp with the faint contact shadow of before 0.90 to 1.02, which
/// read as a lamp set on the floor, not standing on it (now 0.76 to 0.83).
const CONTACT: f32 = 0.9;

#[test]
fn the_floor_is_darker_at_the_foot_of_each_thing() {
    for (n, view) in [(600, "chair"), (3_000, "lounge")] {
        let lib = library(n);
        let camera = view_camera(&lib, view);
        let size = (800, 500);
        let zones = contact_zones(&lib, camera, size);
        let names: Vec<&str> = zones.iter().map(|z| z.name.as_str()).collect();
        eprintln!("{n} {view}: {names:?}");
        assert!(zones.len() >= 6, "{n} {view}: {names:?}");
        for light in [Light::Day, Light::Dusk] {
            let mut r = renderer(&lib, light);
            let frame = Frame {
                camera,
                moved_books: &[],
            };
            let image = r
                .render_image_settled(&frame, size.0, size.1)
                .expect("render");
            save(&image, &format!("contact-{n}-{view}-{light:?}"));
            for z in &zones {
                let ratio = contact_ratio(&image, z);
                eprintln!(
                    "{n} {view} {light:?}: {} {ratio:.3} ({} / {} pixels)",
                    z.name,
                    z.inner.len(),
                    z.outer.len()
                );
                assert!(
                    ratio <= CONTACT,
                    "{n} {view} {light:?}: the floor at the foot of {} is {ratio:.3} of the floor around it",
                    z.name
                );
            }
        }
    }
}

struct Face {
    material: usize,
    uv: [[f32; 2]; 4],
    normal: [f32; 3],
    lo: [f32; 3],
    hi: [f32; 3],
}

fn board_faces(t: &Traced) -> Vec<Face> {
    let mut faces = Vec::new();
    for m in &t.meshes {
        let name = t.names[m.material].as_str();
        if !matches!(name, "birch" | "oak") {
            continue;
        }
        for q in m.indices.chunks_exact(6) {
            let b = q[0];
            if q != [b, b + 1, b + 2, b, b + 2, b + 3] {
                continue;
            }
            let p = |k: u32| m.positions[(b + k) as usize];
            let n = cross(sub(p(1), p(0)), sub(p(3), p(0)));
            let len = dot(n, n).sqrt();
            if len < 1e-10 {
                continue;
            }
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for k in 0..4 {
                for a in 0..3 {
                    lo[a] = lo[a].min(p(k)[a]);
                    hi[a] = hi[a].max(p(k)[a]);
                }
            }
            faces.push(Face {
                material: m.material,
                uv: [0, 1, 2, 3].map(|k| m.uvs[(b + k) as usize]),
                normal: n.map(|c| c / len),
                lo,
                hi,
            });
        }
    }
    faces
}

/// Two texture placements are the same if they differ by less than this in u and in v (in
/// units of the texture, which repeats), as in the prototype.
const SAME_PLACEMENT: f32 = 0.02;

fn same_placement(a: [f32; 2], b: [f32; 2]) -> bool {
    (0..2).all(|k| {
        let d = (a[k] - b[k]).rem_euclid(1.0);
        d.min(1.0 - d) < SAME_PLACEMENT
    })
}

/// No two touching boards show the same part of the wood: of their faces that look the same
/// way and touch (within 2 mm), no two show the same part of the texture (the texture
/// coordinates of each corner the same). A run of shelves, sides, stiles, or legs with one
/// placement would show the same figure of the photo again and again.
#[test]
fn no_two_touching_boards_share_a_texture_placement() {
    for n in TIERS {
        let lib = library(n);
        let t = traced(&lib.layout, Vec::new(), Light::Day);
        let faces = board_faces(&t);
        let mut cells: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
        for (i, f) in faces.iter().enumerate() {
            let c = [0, 1, 2].map(|k| (((f.lo[k] + f.hi[k]) / 2.0) / 0.5).floor() as i32);
            cells.entry((c[0], c[1], c[2])).or_default().push(i);
        }
        let mut pairs = 0;
        let mut same = Vec::new();
        for (i, a) in faces.iter().enumerate() {
            let c = [0, 1, 2].map(|k| (((a.lo[k] + a.hi[k]) / 2.0) / 0.5).floor() as i32);
            for dx in -2..=2 {
                for dy in -2..=2 {
                    for dz in -2..=2 {
                        for &j in cells
                            .get(&(c[0] + dx, c[1] + dy, c[2] + dz))
                            .into_iter()
                            .flatten()
                        {
                            if j <= i {
                                continue;
                            }
                            let b = &faces[j];
                            if a.material != b.material || dot(a.normal, b.normal) < 0.999 {
                                continue;
                            }
                            let touch = (0..3)
                                .all(|k| a.lo[k] <= b.hi[k] + 0.002 && b.lo[k] <= a.hi[k] + 0.002);
                            if !touch {
                                continue;
                            }
                            pairs += 1;
                            if (0..4).all(|k| same_placement(a.uv[k], b.uv[k])) {
                                same.push(format!(
                                    "{} faces at {:?}..{:?} and {:?}..{:?} ({:?}, {:?})",
                                    t.names[a.material], a.lo, a.hi, b.lo, b.hi, a.uv[0], b.uv[0]
                                ));
                            }
                        }
                    }
                }
            }
        }
        eprintln!(
            "{n} books: {} faces of boards, {pairs} touching pairs, {} the same",
            faces.len(),
            same.len()
        );
        assert!(pairs > 50, "{n} books: {pairs} pairs");
        assert!(
            same.is_empty(),
            "{n} books: {} pairs:\n{}",
            same.len(),
            same.iter().take(20).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}

/// No two books side by side on a shelf have the same texture placement: the seed of the
/// instance (`SpineStyle::seed`, bits 24 to 31 of `style`) places the noise of the book (the
/// grain of the cover, the tone of the pages, the wear) in the noise texture; no two of the
/// 256 seeds place it within 0.02 of each other.
#[test]
fn no_two_neighbouring_books_share_a_texture_placement() {
    for n in TIERS {
        let lib = library(n);
        let mut pairs = 0;
        let mut same = Vec::new();
        for slot in 1..lib.len() {
            let (a, b) = (&lib.layout.books[slot - 1], &lib.layout.books[slot]);
            if (a.bay, a.shelf) != (b.bay, b.shelf) {
                continue;
            }
            pairs += 1;
            if lib.instance(slot - 1).style >> 24 == lib.instance(slot).style >> 24 {
                same.push(slot);
            }
        }
        eprintln!(
            "{n} books: {pairs} pairs side by side, {} with one seed",
            same.len()
        );
        assert!(pairs > n / 2, "{n} books: {pairs} pairs");
        assert!(
            same.is_empty(),
            "{n} books: the books at {same:?} have the seed of the book before"
        );
    }
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// The hash of the plank shader (`hash21` in `crates/ryn-render3d/shaders/scene.metal`).
fn hash21(p: [f32; 2]) -> f32 {
    let p3 = [
        fract(p[0] * 0.1031),
        fract(p[1] * 0.1031),
        fract(p[0] * 0.1031),
    ];
    let d = p3[0] * (p3[1] + 33.33) + p3[1] * (p3[2] + 33.33) + p3[2] * (p3[0] + 33.33);
    let p3 = p3.map(|v| v + d);
    fract((p3[0] + p3[1]) * p3[2])
}

/// A plank of a floor (`Planks` of `ryn-render3d`), as the plank shader (`plank_at`) lays
/// it: its row and its index in the row, where it starts along u (metres), its length, and
/// its texture placement: the offset across and along the grain (in units of the texture)
/// and whether its wood is mirrored.
#[derive(Clone, Copy, Debug)]
struct Plank {
    row: i32,
    k: i32,
    start: f32,
    length: f32,
    offset: [f32; 2],
    mirrored: bool,
}

fn row_length(p: &Planks, row: i32) -> f32 {
    p.min_length + (p.max_length - p.min_length) * hash21([row as f32, 7.1])
}

fn plank(p: &Planks, row: i32, k: i32) -> Plank {
    let length = row_length(p, row);
    let shift = hash21([row as f32, 3.3]) * length;
    let id = [row as f32, k as f32];
    let h = |o: f32| hash21([id[0] + o, id[1] + o]);
    let size = p.texture_size;
    let u = (row as f32 % 2.0) * 0.45 * size + h(0.17) * 0.4 * size;
    let v = fract(k as f32 * 0.618_034 + h(17.3) * 0.3) * size;
    Plank {
        row,
        k,
        start: k as f32 * length - shift,
        length,
        offset: [u / size, v / size],
        mirrored: h(5.9) > 0.5,
    }
}

fn plank_at(p: &Planks, fu: [f32; 2]) -> (Plank, [f32; 2]) {
    let row = (fu[1] / p.width).floor() as i32;
    let length = row_length(p, row);
    let xs = fu[0] + hash21([row as f32, 3.3]) * length;
    let k = (xs / length).floor() as i32;
    let pl = plank(p, row, k);
    let local = [xs - k as f32 * length, fu[1] - row as f32 * p.width];
    let mut uv = [
        local[1] / p.texture_size + pl.offset[0],
        local[0] * 0.97 / p.texture_size + pl.offset[1],
    ];
    if pl.mirrored {
        uv[1] = -uv[1];
    }
    (pl, uv)
}

fn plank_floors(n: usize) -> Vec<Planks> {
    let lib = library(n);
    let t = traced(&lib.layout, Vec::new(), Light::Day);
    let mut out: Vec<Planks> = Vec::new();
    for m in &t.materials {
        if let Some(p) = m.planks
            && !out.contains(&p)
        {
            out.push(p);
        }
    }
    out
}

/// The CPU copy of the plank layout above is the plank shader: a floor of planks with an
/// emissive texture that encodes its texture coordinates, seen from above, shows at each
/// pixel the texture coordinates that the copy gives for its point of the floor.
#[test]
fn the_planks_of_the_test_are_the_planks_of_the_shader() {
    let planks = plank_floors(22)[0];
    // Red: 0.05 + 0.65 × u, green: the same of v, in linear values, below the shoulder of the
    // tone map.
    let n = 256u32;
    let mut rgba = Vec::new();
    for y in 0..n {
        for x in 0..n {
            let c = |i: u32| ((0.05 + 0.65 * (i as f32 + 0.5) / n as f32) * 255.0).round() as u8;
            rgba.extend([c(x), c(y), 0, 255]);
        }
    }
    let (x0, z0, x1, z1) = (-4.0f32, -4.0f32, 4.0f32, 4.0f32);
    let floor = Mesh {
        uvs: vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]],
        ..Mesh::quad([x0, 0.0, z0], [0.0, 0.0, z1 - z0], [x1 - x0, 0.0, 0.0], 0)
    };
    let floor = Mesh {
        uvs: vec![[x0, z0], [x0, z1], [x1, z1], [x1, z0]],
        ..floor
    };
    let scene = Scene {
        meshes: vec![floor],
        textures: vec![Texture {
            compressed: None,
            width: n,
            height: n,
            rgba,
            color_space: ColorSpace::Linear,
        }],
        materials: vec![Material {
            base_color: [0.0; 3],
            emissive: [1.0; 3],
            emissive_texture: Some(0),
            planks: Some(planks),
            ..Material::default()
        }],
        ..Scene::default()
    };
    let mut r = Renderer::with_default_device(
        &scene,
        Settings {
            ambient_occlusion: false,
            ..Settings::default()
        },
    )
    .expect("renderer");
    r.set_light_bake(LightBake {
        enabled: false,
        ..LightBake::default()
    });
    let camera = Camera {
        position: [0.3, 3.0, 0.2],
        pitch: -1.5,
        ..Camera::default()
    };
    let (w, h) = (640u32, 400u32);
    let image = r
        .render_image(
            &Frame {
                camera,
                moved_books: &[],
            },
            w,
            h,
        )
        .expect("render");
    save(&image, "planks-uv");
    let fwd = camera.forward().to_array();
    let right = cross(fwd, [0.0, 1.0, 0.0]);
    let right = right.map(|c| c / dot(right, right).sqrt());
    let up = cross(right, fwd);
    let t = (camera.fov_y / 2.0).tan();
    let srgb = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let mut by_plank: HashMap<(i32, i32), (u32, u32)> = HashMap::new();
    let mut worst = Vec::new();
    for py in (10..h - 10).step_by(7) {
        for px in (10..w - 10).step_by(7) {
            let (nx, ny) = (
                ((px as f32 + 0.5) / w as f32 * 2.0 - 1.0) * t * w as f32 / h as f32,
                (1.0 - (py as f32 + 0.5) / h as f32 * 2.0) * t,
            );
            let d = [0, 1, 2].map(|k| fwd[k] + right[k] * nx + up[k] * ny);
            let s = -camera.position[1] / d[1];
            let p = [0, 1, 2].map(|k| camera.position[k] + d[k] * s);
            let (pl, uv) = plank_at(&planks, [p[0], p[2]]);
            // Not near the edge of a plank (the groove, the samples of the next plank), and
            // not near the seam of the texture, where its filter mixes both ends.
            let local = [p[0] - pl.start, p[2] - pl.row as f32 * planks.width];
            let edge = local[0]
                .min(pl.length - local[0])
                .min(local[1])
                .min(planks.width - local[1]);
            let seam = |v: f32| {
                let f = fract(v);
                f.min(1.0 - f)
            };
            if edge < 0.02 || seam(uv[0]) < 0.03 || seam(uv[1]) < 0.03 {
                continue;
            }
            let c = image.pixel(px, py);
            let got = [(srgb(c[0]) - 0.05) / 0.65, (srgb(c[1]) - 0.05) / 0.65];
            let want = [fract(uv[0]), fract(uv[1])];
            let err = (0..2)
                .map(|k| (got[k] - want[k]).abs())
                .fold(0.0f32, f32::max);
            let e = by_plank.entry((pl.row, pl.k)).or_default();
            e.0 += 1;
            if err < 0.02 {
                e.1 += 1;
            } else if worst.len() < 10 {
                worst.push(format!("pixel {px} {py}: shader {got:?}, copy {want:?}"));
            }
        }
    }
    // A plank whose hash lies within the precision of a float of a step of `fract` can take
    // the other side of the step in the shader: one plank of the 82 in view.
    let planks_seen = by_plank.values().filter(|(n, _)| *n >= 5).count();
    let wrong = by_plank
        .values()
        .filter(|(n, ok)| *n >= 5 && (*ok as f32) < 0.9 * *n as f32)
        .count();
    eprintln!("planks: {wrong} of {planks_seen} planks differ");
    assert!(planks_seen > 60, "{planks_seen} planks");
    assert!(
        wrong * 40 <= planks_seen,
        "{wrong} of {planks_seen} planks differ:\n{}",
        worst.join("\n")
    );
}

#[test]
fn no_two_neighbouring_planks_share_a_texture_placement() {
    let same =
        |a: &Plank, b: &Plank| a.mirrored == b.mirrored && same_placement(a.offset, b.offset);
    for planks in plank_floors(10_000) {
        let mut pairs = 0;
        let mut found = Vec::new();
        for row in -150..150 {
            let next = row_length(&planks, row + 1);
            let shift = hash21([(row + 1) as f32, 3.3]) * next;
            for k in -40..40 {
                let a = plank(&planks, row, k);
                pairs += 1;
                if same(&a, &plank(&planks, row, k + 1)) {
                    found.push((a.row, a.k, row, k + 1));
                }
                let (from, to) = (a.start, a.start + a.length);
                let j0 = ((from + shift) / next).floor() as i32;
                let j1 = ((to + shift) / next).floor() as i32;
                for j in j0..=j1 {
                    pairs += 1;
                    if same(&a, &plank(&planks, row + 1, j)) {
                        found.push((a.row, a.k, row + 1, j));
                    }
                }
            }
        }
        eprintln!("{planks:?}: {pairs} pairs, {} the same", found.len());
        assert!(found.is_empty(), "{found:?}");
    }
}

/// The flicker of the edges of a slow, even pan: the camera turns by `step` radians a frame
/// for `frames` frames; at the pixels on an edge (a step of the luminance of more than 24 of
/// 255 between the pixels on both sides), the second difference over time of each pixel
/// (the change from frame to frame, less the change of the frame before). An edge that
/// moves smoothly changes its pixels by the same amount each frame (a second difference
/// near 0); an edge that jumps from pixel to pixel, or a highlight that sparkles, flickers.
/// Gives the number of samples, their mean, and their 99th percentile, in steps of 255.
fn shimmer(
    r: &mut Renderer,
    camera: Camera,
    (w, h): (u32, u32),
    frames: usize,
    step: f32,
) -> (usize, f32, f32, Vec<Image>) {
    let mut images = Vec::new();
    for f in 0..frames {
        let camera = Camera {
            yaw: camera.yaw + f as f32 * step,
            ..camera
        };
        images.push(
            r.render_image(
                &Frame {
                    camera,
                    moved_books: &[],
                },
                w,
                h,
            )
            .expect("render"),
        );
    }
    let lums: Vec<Vec<f32>> = images
        .iter()
        .map(|i| {
            i.rgba
                .chunks_exact(4)
                .map(|p| luma([p[0], p[1], p[2], p[3]]))
                .collect()
        })
        .collect();
    let (w, h) = (w as usize, h as usize);
    let mut d = Vec::new();
    for f in 1..frames - 1 {
        let (a, b, c) = (&lums[f - 1], &lums[f], &lums[f + 1]);
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                let g = (b[i + 1] - b[i - 1]).hypot(b[i + w] - b[i - w]);
                if g < 24.0 {
                    continue;
                }
                d.push((a[i] - 2.0 * b[i] + c[i]).abs());
            }
        }
    }
    d.sort_by(f32::total_cmp);
    let mean = d.iter().sum::<f32>() / d.len().max(1) as f32;
    let p99 = d.get(d.len() * 99 / 100).copied().unwrap_or(0.0);
    (d.len(), mean, p99, images)
}

fn fonts() -> SpineFonts {
    SpineFonts::from_dir(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-ui/assets/fonts"),
    )
}

/// The limits of the flicker of the edges in a slow pan (see [`shimmer`]), in steps of 255:
/// the mean and the 99th percentile. Measured at 480 × 300 with a turn of a fifth of a
/// pixel a frame (by day; at dusk all values are lower):
///
/// | Settings | Shelves and the ladder of 1,200 books | A near shelf of 200 books |
/// |---|---|---|
/// | The app (4× MSAA, the lens) | 7.3, 42 | 5.6, 32 |
/// | 4× MSAA, no softness and no bloom of the lens | 10.3, 64 | 8.4, 56 |
/// | 1× MSAA | 15.5, 122 | 11.2, 104 |
/// | 1× MSAA, no softness of the lens | 18.2, 170 | |
/// | A still camera | 0.1, 0.8 | 0.2, 0.9 |
///
/// The limits lie about half way from the app to the aliased picture of 1× MSAA. The
/// prototype measured 8.9 and 66 with 4× MSAA and 18.4 and 162 without, on the gallery of
/// the hall of 60,000 books.
const SHIMMER_MEAN: f32 = 10.0;
const SHIMMER_P99: f32 = 75.0;

/// The edges of the shelves, the books, and the rails do not shimmer in a slow, even pan:
/// the flicker of their pixels stays under the limits, with the settings of the app at its
/// full quality. The same pan with 1× MSAA and no softness of the lens goes over both
/// limits (the measure sees aliasing), and a still camera gives no flicker.
#[test]
fn the_edges_do_not_shimmer_in_a_slow_pan() {
    for (n, view, fov) in [(1_200, "ladder", 55.0f32), (200, "shelf", 44.0)] {
        let lib = library(n);
        let camera = Camera {
            fov_y: fov.to_radians(),
            ..view_camera(&lib, view)
        };
        let size = (480u32, 300u32);
        let mut r = renderer(&lib, Light::Day);
        r.set_spine_texts(lib.spine_texts(), fonts(), SpineAtlasConfig::default())
            .expect("spine texts");
        let first = Frame {
            camera,
            moved_books: &[],
        };
        r.render_image_settled(&first, size.0, size.1)
            .expect("render");
        // The exposure of the first frame holds over the pan: the metering of the picture
        // would change it a little from frame to frame.
        let app = r.settings();
        let app = Settings {
            exposure: app.exposure * r.view_metering().1,
            view_metering: 0.0,
            ..app
        };
        r.set_settings(app);
        let step = 2.0 * (camera.fov_y / 2.0).tan() / size.1 as f32 / 5.0;
        let (count, mean, p99, images) = shimmer(&mut r, camera, size, 12, step);
        save(&images[0], &format!("shimmer-{n}-{view}"));
        eprintln!("{n} {view}: {count} samples, mean {mean:.2}, p99 {p99:.1}");
        assert!(count > 10_000, "{n} {view}: {count} samples");
        assert!(
            mean <= SHIMMER_MEAN && p99 <= SHIMMER_P99,
            "{n} {view}: the edges shimmer (mean {mean:.2}, p99 {p99:.1})"
        );
        let (_, still, _, _) = shimmer(&mut r, camera, size, 4, 0.0);
        assert!(
            still < 1.0,
            "{n} {view}: a still camera flickers ({still:.2})"
        );
        if view == "ladder" {
            r.set_settings(Settings {
                msaa_samples: 1,
                grade: ryn_render3d::Grade {
                    softness: 0.0,
                    ..app.grade
                },
                ..app
            });
            let (_, mean, p99, _) = shimmer(&mut r, camera, size, 12, step);
            eprintln!("{n} {view}, aliased: mean {mean:.2}, p99 {p99:.1}");
            assert!(
                mean > SHIMMER_MEAN && p99 > SHIMMER_P99,
                "the measure misses the aliasing of 1× MSAA (mean {mean:.2}, p99 {p99:.1})"
            );
        }
    }
}
