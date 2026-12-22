//! The prints on the walls and the shelves: original artworks of the kinds that hang in a
//! real library, drawn from a seed (`docs/library/3d.md`, "Materials and models"): oil
//! landscapes on canvas, etchings with a plate mark, botanical plates in watercolour,
//! photographs, old maps, colour-field paintings, and linocuts. They copy no real artwork.
//!
//! [`catalogue`] lists the artworks. [`assign`] gives each print of a scene an artwork, so
//! that two prints that show the same artwork stand as far apart as the catalogue allows.
//! [`atlas`] draws the artworks that a scene uses into one texture, each in its own slot.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use parking_lot::Mutex;
use rayon::prelude::*;
use ryn_render3d::{ColorSpace, Texture};

use crate::geometry::hash;

/// The size of one slot of the atlas in pixels: a portrait of 3 × 4. A landscape artwork is
/// drawn turned a quarter in its slot.
pub const SLOT_W: u32 = 288;
pub const SLOT_H: u32 = 384;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArtKind {
    Oil,
    Etching,
    Botanical,
    Photo,
    Map,
    /// A colour-field painting: soft fields of colour on canvas.
    Field,
    Linocut,
}

const KINDS: [ArtKind; 7] = [
    ArtKind::Oil,
    ArtKind::Etching,
    ArtKind::Botanical,
    ArtKind::Photo,
    ArtKind::Map,
    ArtKind::Field,
    ArtKind::Linocut,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Artwork {
    pub kind: ArtKind,
    pub seed: u32,
    pub landscape: bool,
}

pub const PORTRAITS: usize = 42;
pub const LANDSCAPES: usize = 21;

/// All artworks: the portraits, then the landscapes. Neighbours in the list are of different
/// kinds.
pub fn catalogue() -> Vec<Artwork> {
    let mut list = Vec::with_capacity(PORTRAITS + LANDSCAPES);
    for (n, landscape) in [(PORTRAITS, false), (LANDSCAPES, true)] {
        for i in 0..n {
            let kind = KINDS[(i * 3 + usize::from(landscape)) % KINDS.len()];
            let seed = 11 + i as u32 * 37 + if landscape { 5003 } else { 0 };
            list.push(Artwork {
                kind,
                seed,
                landscape,
            });
        }
    }
    list
}

/// The artwork of each print: `prints` gives the middle of each print and whether it is
/// wider than tall. Each print takes an artwork of its orientation that no print near it
/// shows: the artwork whose nearest use is farthest away, and of a kind other than the
/// prints within 4 m where it can. Gives the artworks that the prints use and, for each
/// print, its index in that list. In the grand hall of 60,000 books, two prints with the
/// same artwork hang more than 12 m apart (`crates/ryn-scene3d/tests/dressing.rs`).
pub fn assign(prints: &[([f32; 3], bool)]) -> (Vec<Artwork>, Vec<usize>) {
    let all = catalogue();
    let mut uses: Vec<Vec<[f32; 3]>> = vec![Vec::new(); all.len()];
    let mut chosen = Vec::with_capacity(prints.len());
    let mut kinds_near: Vec<(usize, [f32; 3])> = Vec::new();
    for (i, &(p, landscape)) in prints.iter().enumerate() {
        let dist = |a: [f32; 3], b: [f32; 3]| {
            ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
        };
        let near: Vec<ArtKind> = kinds_near
            .iter()
            .filter(|(_, q)| dist(p, *q) < 4.0)
            .map(|(k, _)| all[*k].kind)
            .collect();
        let start = (hash(i as u32, 77) * all.len() as f32) as usize;
        let mut best = (f32::MIN, 0usize);
        for j in 0..all.len() {
            let k = (start + j) % all.len();
            if all[k].landscape != landscape {
                continue;
            }
            let nearest = uses[k]
                .iter()
                .map(|&q| dist(p, q))
                .fold(1000.0f32, f32::min);
            let score = nearest.min(1000.0)
                + if near.contains(&all[k].kind) {
                    0.0
                } else {
                    6.0
                };
            if score > best.0 {
                best = (score, k);
            }
        }
        uses[best.1].push(p);
        kinds_near.push((best.1, p));
        chosen.push(best.1);
    }
    let mut used: Vec<usize> = chosen.clone();
    used.sort_unstable();
    used.dedup();
    let index: HashMap<usize, usize> = used.iter().enumerate().map(|(i, &k)| (k, i)).collect();
    (
        used.iter().map(|&k| all[k]).collect(),
        chosen.iter().map(|k| index[k]).collect(),
    )
}

fn columns(count: usize) -> u32 {
    (count as f32).sqrt().ceil().max(1.0) as u32
}

/// The texture rectangle (u0, v0, u1, v1) of slot `k` of an atlas of `count` slots, inside a
/// margin of 3 pixels.
pub fn slot(k: usize, count: usize) -> [f32; 4] {
    let cols = columns(count);
    let rows = (count as u32).div_ceil(cols).max(1);
    let (w, h) = ((cols * SLOT_W) as f32, (rows * SLOT_H) as f32);
    let k = k as u32;
    let (x, y) = ((k % cols) * SLOT_W, (k / cols) * SLOT_H);
    [
        (x as f32 + 3.0) / w,
        (y as f32 + 3.0) / h,
        ((x + SLOT_W) as f32 - 3.0) / w,
        ((y + SLOT_H) as f32 - 3.0) / h,
    ]
}

pub fn atlas(arts: &[Artwork]) -> Texture {
    let count = arts.len().max(1);
    let cols = columns(count);
    let rows = (count as u32).div_ceil(cols).max(1);
    let (w, h) = (cols * SLOT_W, rows * SLOT_H);
    let drawn: Vec<std::sync::Arc<Vec<u8>>> = arts.par_iter().map(|&a| drawing(a)).collect();
    let mut rgba = vec![255u8; (w * h * 4) as usize];
    for (k, art) in drawn.iter().enumerate() {
        let k = k as u32;
        let (x0, y0) = ((k % cols) * SLOT_W, (k / cols) * SLOT_H);
        for y in 0..SLOT_H {
            let src = (y * SLOT_W * 3) as usize;
            let dst = (((y0 + y) * w + x0) * 4) as usize;
            for x in 0..SLOT_W as usize {
                rgba[dst + x * 4..dst + x * 4 + 3]
                    .copy_from_slice(&art[src + x * 3..src + x * 3 + 3]);
            }
        }
    }
    Texture {
        compressed: None,
        width: w,
        height: h,
        rgba,
        color_space: ColorSpace::Srgb,
    }
}

/// The drawing of an artwork, made once for the process (the day and the dusk scene share it).
fn drawing(a: Artwork) -> std::sync::Arc<Vec<u8>> {
    static CACHE: OnceLock<Mutex<HashMap<Artwork, std::sync::Arc<Vec<u8>>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(d) = cache.lock().get(&a) {
        return d.clone();
    }
    let d = std::sync::Arc::new(draw(a));
    cache.lock().insert(a, d.clone());
    d
}

/// The texture coordinates of the corners of an artwork in slot `r` (see [`slot`]), in the
/// order of `geometry::quad` for a quad from the bottom left along +x and +y of the print:
/// bottom left, bottom right, top right, top left. A landscape artwork lies turned in its slot.
pub fn corners(r: [f32; 4], landscape: bool) -> [[f32; 2]; 4] {
    if landscape {
        // The top of the artwork runs along the left of the slot, its left side along the
        // bottom of the slot.
        [[r[2], r[3]], [r[2], r[1]], [r[0], r[1]], [r[0], r[3]]]
    } else {
        [[r[0], r[3]], [r[2], r[3]], [r[2], r[1]], [r[0], r[1]]]
    }
}

struct Noise {
    v: Vec<f32>,
}

const NOISE: usize = 256;

fn noise() -> &'static Noise {
    static N: OnceLock<Noise> = OnceLock::new();
    N.get_or_init(|| {
        let mut v = vec![0f32; NOISE * NOISE];
        let mut total = 0.0;
        for (o, period) in [64usize, 32, 16, 8, 4].iter().enumerate() {
            let amp = 0.5f32.powi(o as i32);
            total += amp;
            let cells = NOISE / period;
            let at = |i: usize, j: usize| {
                hash((i % cells) as u32 * 7919 + (j % cells) as u32, o as u32 + 1)
            };
            for y in 0..NOISE {
                for x in 0..NOISE {
                    let (fx, fy) = (x as f32 / *period as f32, y as f32 / *period as f32);
                    let (i, j) = (fx as usize, fy as usize);
                    let (tx, ty) = (fx.fract(), fy.fract());
                    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
                    let a = at(i, j) + (at(i + 1, j) - at(i, j)) * sx;
                    let b = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * sx;
                    v[y * NOISE + x] += amp * (a + (b - a) * sy);
                }
            }
        }
        for x in &mut v {
            *x /= total;
        }
        Noise { v }
    })
}

impl Noise {
    fn at(&self, x: f32, y: f32) -> f32 {
        let (x, y) = (x.rem_euclid(NOISE as f32), y.rem_euclid(NOISE as f32));
        let (i, j) = (x as usize % NOISE, y as usize % NOISE);
        let (i1, j1) = ((i + 1) % NOISE, (j + 1) % NOISE);
        let (tx, ty) = (x.fract(), y.fract());
        let g = |a: usize, b: usize| self.v[b * NOISE + a];
        let a = g(i, j) + (g(i1, j) - g(i, j)) * tx;
        let b = g(i, j1) + (g(i1, j1) - g(i, j1)) * tx;
        // Stretch the middle of the distribution: four octaves gather near 0.5.
        (0.5 + (a + (b - a) * ty - 0.5) * 1.8).clamp(0.0, 1.0)
    }
}

type Rgb = [f32; 3];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn scale(a: Rgb, k: f32) -> Rgb {
    a.map(|v| v * k)
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn rgb(c: [u8; 3]) -> Rgb {
    c.map(|v| v as f32 / 255.0)
}

struct Ctx {
    seed: u32,
    n: &'static Noise,
    aspect: f32,
    /// The pixel size in the units of u (across) and v (down).
    px: f32,
}

impl Ctx {
    fn r(&self, i: u32) -> f32 {
        hash(self.seed.wrapping_mul(7919).wrapping_add(101), i)
    }
    /// The noise at (u, v) of the artwork, `fu` and `fv` texels of the table per unit, at
    /// an offset and a turn of its own (`salt`). The table repeats: along the axes of the
    /// artwork, its repeats lined up as bands across a canvas.
    fn n(&self, u: f32, v: f32, fu: f32, fv: f32, salt: u32) -> f32 {
        let (s, c) = (0.45 + 0.6 * self.r(3000 + salt)).sin_cos();
        let (x, y) = (u * fu, v * fv);
        self.n.at(
            c * x - s * y + self.r(1000 + salt) * 256.0,
            s * x + c * y + self.r(2000 + salt) * 256.0,
        )
    }
    /// The noise at (u, v) with features about `su` across and `sv` down (in units of the
    /// width and the height of the artwork).
    fn f(&self, u: f32, v: f32, su: f32, sv: f32, salt: u32) -> f32 {
        self.n(u, v, 64.0 / su, 64.0 / sv, salt)
    }
    fn grain(&self, px: u32, py: u32, salt: u32) -> f32 {
        hash(px + py * 977 + salt * 131_071, self.seed) - 0.5
    }
}

fn draw(a: Artwork) -> Vec<u8> {
    let (w, h) = if a.landscape {
        (SLOT_H, SLOT_W)
    } else {
        (SLOT_W, SLOT_H)
    };
    let ctx = Ctx {
        seed: a.seed,
        n: noise(),
        aspect: w as f32 / h as f32,
        px: 1.0 / w as f32,
    };
    let mut out = vec![0u8; (SLOT_W * SLOT_H * 3) as usize];
    for sy in 0..SLOT_H {
        for sx in 0..SLOT_W {
            // The pixel of the artwork in the slot: a landscape artwork is turned so that
            // its top runs along the left of the slot.
            let (x, y) = if a.landscape {
                (SLOT_H - 1 - sy, sx)
            } else {
                (sx, sy)
            };
            let (u, v) = ((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
            let c = match a.kind {
                ArtKind::Oil => oil(&ctx, u, v, x, y),
                ArtKind::Etching => etching(&ctx, u, v, x, y),
                ArtKind::Botanical => botanical(&ctx, u, v, x, y),
                ArtKind::Photo => photo(&ctx, u, v, x, y),
                ArtKind::Map => map(&ctx, u, v, x, y),
                ArtKind::Field => field(&ctx, u, v, x, y),
                ArtKind::Linocut => linocut(&ctx, u, v, x, y),
            };
            let i = ((sy * SLOT_W + sx) * 3) as usize;
            for (k, ch) in c.iter().enumerate() {
                out[i + k] = (ch.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
    out
}

fn weave(x: u32, y: u32) -> f32 {
    let a = ((x as f32) * 2.1).sin() * ((y as f32) * 2.1).sin();
    1.0 + 0.015 * a
}

fn spruces(c: &Ctx, u: f32, base: f32, count: f32, height: f32, salt: u32) -> f32 {
    let k = u * count + c.r(salt) * 50.0;
    let cell = k.floor();
    let t = k.fract();
    let hh = height * (0.45 + 0.55 * hash(cell as u32, c.seed ^ salt));
    let centre = 0.5 + 0.3 * (hash(cell as u32 + 17, c.seed ^ salt) - 0.5);
    let reach = (1.0 - ((t - centre).abs() * 2.2).min(1.0)).max(0.0);
    // The tiers of branches make the outline ragged.
    let tiers = 0.85 + 0.15 * ((1.0 - reach) * 9.0 + cell).sin().abs();
    base - hh * reach.powf(1.6) * tiers
}

/// The colours of a landscape in oil: sky top, sky at the horizon, cloud, cloud shadow,
/// far hills, near hills, forest, meadow, dark meadow.
const OIL: [[[u8; 3]; 9]; 4] = [
    [
        [92, 128, 168],
        [226, 214, 186],
        [248, 242, 228],
        [160, 164, 178],
        [126, 146, 164],
        [86, 108, 98],
        [36, 56, 42],
        [176, 172, 98],
        [92, 112, 58],
    ],
    [
        [104, 130, 156],
        [232, 198, 146],
        [246, 228, 200],
        [168, 146, 138],
        [140, 136, 142],
        [118, 102, 72],
        [56, 54, 36],
        [198, 150, 78],
        [118, 84, 44],
    ],
    [
        [138, 158, 178],
        [222, 224, 224],
        [240, 240, 238],
        [170, 176, 188],
        [158, 168, 182],
        [126, 136, 148],
        [42, 52, 52],
        [232, 234, 238],
        [170, 178, 192],
    ],
    [
        [64, 80, 116],
        [236, 172, 116],
        [242, 192, 150],
        [118, 100, 118],
        [92, 92, 118],
        [66, 70, 78],
        [28, 34, 34],
        [118, 108, 68],
        [58, 58, 38],
    ],
];

/// The colour of a landscape in oil at (u, v), without the marks of the brush, and whether
/// the strokes run across (sky, water) or up (forest).
fn oil_scene(c: &Ctx, u: f32, v: f32) -> (Rgb, bool) {
    let pal = OIL[(c.r(1) * 4.0) as usize % 4].map(rgb);
    let [top, hor, cloud, cshadow, far, near, forest, meadow, dark] = pal;
    let horizon = 0.46 + 0.14 * c.r(2);
    let lake = c.r(3) < 0.5;
    let ua = u * c.aspect;
    let mut col = mix(top, hor, (v / horizon).clamp(0.0, 1.0).powf(1.3));
    let d = c.f(ua, v, 0.5, 0.16, 3) + 0.25 * (c.f(ua, v, 0.12, 0.05, 4) - 0.5);
    let dens = smooth(0.5, 0.7, d) * smooth(horizon + 0.02, horizon * 0.15, v);
    let under = smooth(0.45, 0.75, c.f(ua, v - 0.035, 0.5, 0.16, 3));
    let cl = mix(
        cloud,
        cshadow,
        (1.0 - under) * 0.8 + 0.2 * smooth(0.0, horizon, v),
    );
    col = mix(col, cl, dens * 0.95);
    let mut across = true;
    let far_line = horizon - 0.02 - 0.09 * c.f(ua, 0.0, 0.45, 1.0, 5);
    if v > far_line {
        col = mix(far, hor, 0.25 * smooth(far_line + 0.04, far_line, v));
    }
    let near_line = horizon + 0.005 - 0.05 * c.f(ua, 0.0, 0.3, 1.0, 6);
    if v > near_line {
        col = mix(near, far, 0.2);
    }
    let base = horizon + 0.03;
    let tree_top = spruces(c, ua, base, 14.0 + 10.0 * c.r(7), 0.07 + 0.05 * c.r(8), 9);
    let tree_top = tree_top.min(spruces(c, ua, base + 0.01, 23.0, 0.045, 10));
    let shore = base + 0.012 + 0.01 * c.f(ua, 0.0, 0.08, 1.0, 11);
    if v > tree_top && v < shore {
        let g = c.f(ua, v, 0.03, 0.05, 12);
        col = scale(
            mix(forest, near, 0.15 * (1.0 - (v - tree_top) / 0.12)),
            0.72 + 0.55 * g,
        );
        across = false;
    }
    if c.r(13) < 0.55 {
        let hx = 0.15 + 0.6 * c.r(14);
        let (hw, hh) = (0.05 + 0.02 * c.r(15), 0.028);
        let foot = shore + 0.004;
        let (dx, dy) = (ua - hx * c.aspect, foot - v);
        if dx.abs() < hw && dy > 0.0 && dy < hh {
            col = if dx.abs() > hw - 0.004 {
                rgb([228, 222, 210])
            } else if dy > hh * 0.35 && dy < hh * 0.7 && (dx * 60.0).sin() > 0.6 {
                rgb([236, 226, 196])
            } else {
                rgb([142, 46, 32])
            };
        }
        if dy >= hh && dy < hh + (hw + 0.006 - dx.abs()) * 0.55 {
            col = rgb([52, 44, 42]);
        }
    }
    if v >= shore {
        let depth = (v - shore) / (1.0 - shore);
        if lake && depth < 0.55 {
            let mv = shore - (v - shore);
            let (mirror, _) = if mv > 0.0 {
                oil_scene_sky(c, ua, mv, &pal, horizon)
            } else {
                (top, true)
            };
            let tree_m = spruces(c, ua, base, 14.0 + 10.0 * c.r(7), 0.07 + 0.05 * c.r(8), 9)
                .min(spruces(c, ua, base + 0.01, 23.0, 0.045, 10));
            let in_trees = mv > tree_m;
            let m = if in_trees { forest } else { mirror };
            let ripple = c.f(ua, v, 0.25, 0.006, 14);
            col = scale(m, 0.7 + 0.25 * ripple);
            col = mix(col, scale(top, 0.8), 0.2 * smooth(0.6, 0.9, ripple));
        } else {
            let patch = c.f(ua, v, 0.18, 0.06, 15);
            let sun = smooth(0.55, 0.7, c.f(ua, v, 0.4, 0.15, 16));
            col = mix(dark, meadow, patch * 0.7 + sun * 0.4);
            col = scale(col, 1.05 - 0.35 * depth);
            if depth > 0.5 {
                let blade = c.f(ua, v, 0.006, 0.05, 17);
                col = scale(col, 0.8 + 0.4 * blade);
            }
            across = depth < 0.4;
        }
    }
    (col, across)
}

fn oil_scene_sky(c: &Ctx, ua: f32, v: f32, pal: &[Rgb; 9], horizon: f32) -> (Rgb, bool) {
    let [top, hor, cloud, cshadow, ..] = *pal;
    let mut col = mix(top, hor, (v / horizon).clamp(0.0, 1.0).powf(1.3));
    let d = c.f(ua, v, 0.5, 0.16, 3) + 0.25 * (c.f(ua, v, 0.12, 0.05, 4) - 0.5);
    let dens = smooth(0.5, 0.7, d) * smooth(horizon + 0.02, horizon * 0.15, v);
    col = mix(col, mix(cloud, cshadow, 0.4), dens * 0.9);
    (col, true)
}

fn oil(c: &Ctx, u: f32, v: f32, x: u32, y: u32) -> Rgb {
    let (col, across) = oil_scene(c, u, v);
    // The dabs of the brush, longer along the stroke, each of one colour: the nearest of the
    // scattered middles. Dabs on a plain grid drew bands across the canvas.
    let (cu, cv) = if across {
        (0.034, 0.011)
    } else {
        (0.012, 0.03)
    };
    let (gu, gv) = (u / cu, v / (cv * c.aspect));
    let (mut near, mut du, mut dv) = (f32::MAX, u, v);
    for i in -1..=1 {
        for j in -1..=1 {
            let (iu, iv) = (gu.floor() + i as f32, gv.floor() + j as f32);
            let k = (iu as i32 * 7919 + iv as i32 * 131) as u32;
            let (pu, pv) = (iu + hash(k, c.seed), iv + hash(k, c.seed ^ 0x5bd1));
            let d = (pu - gu).powi(2) + (pv - gv).powi(2);
            if d < near {
                (near, du, dv) = (d, pu * cu, pv * cv * c.aspect);
            }
        }
    }
    let (dab, _) = oil_scene(c, du, dv);
    let mut col = mix(col, dab, 0.8);
    let stroke = if across {
        c.f(u, v, 0.06, 0.014, 18)
    } else {
        c.f(u, v, 0.014, 0.05, 19)
    };
    col = scale(col, 0.95 + 0.1 * stroke);
    col = mix(col, rgb([214, 188, 132]), 0.06);
    scale(col, weave(x, y) * (1.0 + 0.03 * c.grain(x, y, 1)))
}

fn tone(c: &Ctx, u: f32, v: f32) -> f32 {
    let ua = u * c.aspect;
    let subject = (c.r(19) * 4.0) as u32;
    let horizon = 0.56 + 0.1 * c.r(20);
    let mut t = 0.04 + 0.2 * smooth(horizon, 0.0, v) * (1.0 - v);
    let cl = c.f(ua, v, 0.5, 0.15, 21);
    t += 0.12 * smooth(0.55, 0.75, cl) * smooth(horizon, 0.1, v);
    match subject {
        3 => {
            // Mountains: ridges with sharp peaks, snow on the light side, a lake below.
            let ridge = horizon
                - 0.25 * (1.0 - (c.f(ua, 0.0, 0.35, 1.0, 22) - 0.5).abs() * 2.0).powf(1.5)
                - 0.05;
            if v > ridge && v < horizon {
                let lit = c.f(ua, v, 0.08, 0.08, 23);
                t = if v < ridge + 0.04 && lit > 0.5 {
                    0.12
                } else {
                    0.45 + 0.35 * lit
                };
            }
            if v >= horizon {
                let mv = 2.0 * horizon - v;
                t = if mv > ridge { 0.4 } else { 0.18 };
                t += 0.15 * (c.f(ua, v, 0.3, 0.008, 24) - 0.5);
                if v > horizon + 0.22 {
                    t = 0.55 + 0.2 * c.f(ua, v, 0.1, 0.1, 25);
                }
            }
            return t.clamp(0.0, 1.0);
        }
        2 => {
            // A bridge of stone with one arch over a river between banks of trees.
            let water = horizon + 0.02;
            if v > horizon - 0.06 && v < water {
                t = 0.55 + 0.3 * c.f(ua, v, 0.05, 0.05, 26);
            }
            if v >= water {
                let rip = c.f(ua, v, 0.4, 0.01, 27);
                t = 0.25 + 0.3 * rip;
            }
            let (bx0, bx1) = (0.15 * c.aspect, 0.85 * c.aspect);
            let deck = horizon - 0.12;
            if ua > bx0 && ua < bx1 && v > deck && v < water + 0.02 {
                let mid = (bx0 + bx1) / 2.0;
                let span = (bx1 - bx0) * 0.32;
                let rx = (ua - mid) / span;
                let arch = water + 0.02 - (1.0 - rx * rx).max(0.0).sqrt() * 0.13;
                if !(rx.abs() < 1.0 && v > arch) {
                    let course = ((v * 70.0).fract() < 0.1) as u8 as f32;
                    t = 0.45 + 0.2 * course + 0.1 * c.f(ua, v, 0.03, 0.03, 28);
                } else {
                    t = 0.88;
                }
            }
            return t.clamp(0.0, 1.0);
        }
        _ => {}
    }
    let hills = horizon - 0.07 * c.f(ua, 0.0, 0.4, 1.0, 29);
    if v > hills {
        t = 0.3 + 0.12 * c.f(ua, v, 0.1, 0.1, 30);
    }
    if v > horizon {
        t = 0.38 + 0.35 * (v - horizon) + 0.25 * (c.f(ua, v, 0.15, 0.05, 31) - 0.5);
    }
    if subject == 1 {
        // A cottage with a pitched roof, a door and windows, and a fence.
        let (hx, foot) = (0.3 + 0.4 * c.r(32), horizon + 0.06);
        let (hw, hh) = (0.16, 0.12);
        let dx = (ua - hx * c.aspect).abs();
        if dx < hw && v < foot && v > foot - hh {
            let wy = (foot - v) / hh;
            let window =
                (dx > 0.03 && dx < 0.07 && wy > 0.45 && wy < 0.75) || (dx < 0.02 && wy < 0.6);
            t = if window {
                0.9
            } else {
                0.32 + 0.25 * ((ua * 160.0).fract() < 0.18) as u8 as f32
            };
        }
        let roof = foot - hh - (hw + 0.03 - dx) * 0.7;
        if dx < hw + 0.03 && v <= foot - hh && v > roof {
            t = 0.75 + 0.15 * ((v * 120.0).fract() < 0.3) as u8 as f32;
        }
        let fence = foot + 0.04;
        if v > fence - 0.04
            && v < fence
            && ((ua * 40.0).fract() < 0.12 || (v - (fence - 0.025)).abs() < 0.003)
        {
            t = 0.85;
        }
    }
    // A tree: a trunk and a crown of several clumps, lit from the upper left.
    let tx = if subject == 1 {
        0.82
    } else {
        0.25 + 0.5 * c.r(33)
    } * c.aspect;
    let base = horizon + 0.07 + 0.08 * c.r(34);
    let crown_y = base - 0.3 - 0.08 * c.r(35);
    let trunk_w = 0.012 + 0.008 * c.r(36);
    let rt = ((v - crown_y) / (base - crown_y)).clamp(0.0, 1.0);
    if (ua - tx).abs() < trunk_w * (1.0 + 0.8 * rt * rt) && v < base && v > crown_y {
        t = 0.82 + 0.1 * ((ua - tx) / trunk_w).max(0.0);
    }
    let mut inside = 0.0f32;
    let mut shade = 0.0f32;
    for k in 0..7u32 {
        let a = k as f32 * 2.4 + c.r(37) * 6.0;
        let rr = 0.08 * (k as f32).sqrt() * (0.8 + 0.4 * c.r(40 + k));
        let (bx, by) = (tx + a.cos() * rr * 1.3, crown_y + a.sin() * rr * 0.8);
        let rad = 0.09 + 0.04 * c.r(50 + k);
        let (dx, dy) = (ua - bx, v - by);
        let d = (dx * dx + dy * dy).sqrt() - rad - 0.035 * (c.f(ua, v, 0.05, 0.05, 60) - 0.5);
        if d < 0.0 {
            inside = 1.0;
            shade = shade.max(smooth(-0.6 * rad, 0.4 * rad, dx * 0.7 + dy));
        }
    }
    if inside > 0.0 {
        t = 0.5 + 0.38 * shade + 0.18 * (c.f(ua, v, 0.03, 0.03, 61) - 0.5);
    }
    t.clamp(0.0, 1.0)
}

fn etching(c: &Ctx, u: f32, v: f32, x: u32, y: u32) -> Rgb {
    let paper = mix(rgb([240, 232, 214]), rgb([232, 226, 212]), c.r(40));
    let ink = if c.r(41) < 0.6 {
        rgb([46, 36, 30])
    } else {
        rgb([30, 32, 38])
    };
    let pm = 0.05;
    let pmv = pm * c.aspect;
    let bottom_pm = 0.87;
    let mut col = paper;
    let in_plate = u > pm && u < 1.0 - pm && v > pmv && v < bottom_pm;
    if in_plate {
        col = scale(paper, 0.955 + 0.02 * c.f(u, v, 0.3, 0.3, 39));
    }
    let ed = (u - pm)
        .abs()
        .min((u - (1.0 - pm)).abs())
        .min((v - pmv).abs())
        .min((v - bottom_pm).abs());
    if ed < c.px * 1.3
        && u > pm - c.px * 2.0
        && u < 1.0 - pm + c.px * 2.0
        && v > pmv - c.px * 2.0
        && v < bottom_pm + c.px * 2.0
    {
        col = scale(paper, 0.85);
    }
    let im = 0.1;
    let (iu0, iu1, iv0, iv1) = (im, 1.0 - im, im * c.aspect + 0.01, 0.8);
    if u > iu0 && u < iu1 && v > iv0 && v < iv1 {
        let (lu, lv) = ((u - iu0) / (iu1 - iu0), (v - iv0) / (iv1 - iv0));
        let t = tone(c, lu, lv);
        let spacing = 0.0075;
        let wob = (c.f(u, v, 0.08, 0.08, 42) - 0.5) * 0.008;
        let hatch = |angle: f32, level: f32| -> f32 {
            let d = (u * c.aspect * angle.cos() + v * angle.sin() + wob) / spacing;
            let f = (d.fract() - 0.5).abs() * 2.0;
            let width = ((t - level) / (1.0 - level)).clamp(0.0, 1.0);
            smooth(width + 0.15, width - 0.15, f)
        };
        let mut amount = hatch(0.8, 0.05).max(hatch(-0.55, 0.42) * 0.95);
        amount = amount.max(hatch(0.05, 0.7));
        if hash(x * 31 + y * 7, c.seed) < (t - 0.2).clamp(0.0, 0.3) * 0.4 {
            amount = amount.max(0.8);
        }
        if (u - iu0).min(iu1 - u).min(v - iv0).min(iv1 - v) < c.px * 1.5 {
            amount = 1.0;
        }
        col = mix(col, ink, amount * 0.92);
    }
    let title = marks(c, u, v, 0.5, 0.835, 0.34, 0.012, 50);
    col = mix(col, ink, title * 0.8);
    let sign = marks(c, u, v, 0.8, 0.91, 0.16, 0.01, 60);
    col = mix(col, rgb([120, 118, 116]), sign * 0.7);
    let num = marks(c, u, v, 0.18, 0.91, 0.07, 0.01, 70);
    col = mix(col, rgb([120, 118, 116]), num * 0.7);
    scale(col, 1.0 + 0.04 * c.grain(x, y, 2))
}

/// A line of small marks like hand-written or printed text: centred at (cu, cv), `len` long
/// and `h` high. Gives the ink from 0 to 1.
#[allow(clippy::too_many_arguments)]
fn marks(c: &Ctx, u: f32, v: f32, cu: f32, cv: f32, len: f32, h: f32, salt: u32) -> f32 {
    if (u - cu).abs() > len / 2.0 || (v - cv).abs() > h / 2.0 {
        return 0.0;
    }
    let along = (u - (cu - len / 2.0)) / len;
    let w = along * 9.0 + c.r(salt) * 3.0;
    let word = w.floor();
    let in_word = (w.fract() < 0.8) as u8 as f32;
    let letter = (along * 70.0).fract();
    let stroke = smooth(0.35, 0.15, (letter - 0.5).abs());
    let height = 0.6 + 0.4 * hash(word as u32 + salt, c.seed);
    let inside = smooth(
        0.5 * height + 0.08,
        0.5 * height - 0.08,
        ((v - cv) / h).abs(),
    );
    in_word * stroke * inside
}

fn botanical(c: &Ctx, u: f32, v: f32, x: u32, y: u32) -> Rgb {
    let paper = mix(rgb([243, 237, 222]), rgb([236, 229, 212]), c.r(60));
    let ink = rgb([62, 58, 48]);
    const LEAVES: [[u8; 3]; 5] = [
        [110, 138, 96],
        [92, 122, 104],
        [128, 140, 84],
        [84, 112, 92],
        [120, 128, 108],
    ];
    const BLOOMS: [[u8; 3]; 6] = [
        [196, 92, 102],
        [224, 184, 78],
        [140, 108, 168],
        [232, 226, 214],
        [178, 64, 58],
        [96, 112, 172],
    ];
    let leaf = rgb(LEAVES[(c.r(61) * 5.0) as usize % 5]);
    let bloom = rgb(BLOOMS[(c.r(62) * 6.0) as usize % 6]);
    let berries = c.r(63) < 0.3;
    let mut col = scale(paper, 0.97 + 0.05 * c.f(u, v, 0.4, 0.4, 59));
    let mut line = 0f32;
    let stems = 1 + (c.r(64) < 0.45) as u32;
    let ua = u * c.aspect;
    for s in 0..stems {
        let (v0, v1) = (0.14 + 0.1 * s as f32, 0.84);
        let amp = 0.03 + 0.04 * c.r(65 + s);
        let lean = (s as f32 - 0.5 * (stems - 1) as f32) * 0.12;
        let stem_x = |vv: f32| {
            let k = (v1 - vv) / (v1 - v0);
            0.5 + lean * k + amp * ((vv * (3.0 + 3.0 * c.r(66 + s)) + c.r(67 + s) * TAU).sin()) * k
        };
        let sx = stem_x(v);
        if v > v0 && v < v1 {
            let d = (u - sx).abs() * c.aspect;
            col = mix(col, scale(leaf, 0.8), smooth(0.006, 0.003, d));
            line = line.max(smooth(0.0035, 0.0015, (d - 0.004).abs()));
        }
        let count = 5 + (c.r(68 + s) * 5.0) as u32;
        let narrow = c.r(69) < 0.4;
        for k in 0..count {
            let ly = v0 + 0.1 + (v1 - v0 - 0.16) * (k as f32 + 0.5) / count as f32;
            let side = if (k + s) % 2 == 0 { 1.0 } else { -1.0 };
            let length =
                (0.09 + 0.08 * c.r(70 + k + s * 20)) * (1.0 - 0.35 * (k as f32 / count as f32));
            let width = length
                * if narrow {
                    0.22
                } else {
                    0.42 + 0.12 * c.r(90 + k)
                };
            let ang = side * (0.45 + 0.5 * c.r(110 + k + s * 20));
            let (bx, by) = (stem_x(ly) * c.aspect, ly);
            let (dx, dy) = (ua - bx, v - by);
            let along = dx * ang.sin() - dy * ang.cos();
            let across = dx * ang.cos() + dy * ang.sin();
            let a = along / length;
            if !(-0.02..=1.02).contains(&a) {
                continue;
            }
            let across = across - side * 0.25 * length * a * a;
            let half = width
                * (PI * a.clamp(0.0, 1.0))
                    .sin()
                    .powf(if narrow { 0.6 } else { 0.9 })
                * 0.5;
            let e = across.abs() / half.max(1e-4);
            if e < 1.0 {
                let g = c.f(ua, v, 0.012, 0.012, 130 + k);
                let lit = 0.12 * across.signum() * side;
                let wash = scale(leaf, 0.86 + 0.24 * g - 0.22 * smooth(0.55, 1.0, e) + lit);
                col = mix(col, wash, 0.9);
                line = line.max(smooth(0.0022, 0.0008, across.abs()) * 0.6);
                let vein = ((a * 8.0 - e * 1.4).fract() - 0.5).abs();
                line = line.max(smooth(0.07, 0.02, vein) * 0.3 * (1.0 - e));
            }
            line = line.max(smooth(0.07, 0.0, (e - 1.0).abs()) * smooth(0.0, 0.02, half) * 0.9);
        }
        let (fx, fy) = (stem_x(v0) * c.aspect, v0);
        let (dx, dy) = (ua - fx, v - fy);
        let r = (dx * dx + dy * dy).sqrt();
        if berries {
            for k in 0..11u32 {
                let a = k as f32 * 2.4;
                let rr = 0.02 + 0.04 * (k as f32 / 11.0).sqrt();
                let (bx, by) = (a.cos() * rr, a.sin() * rr * 0.8 + 0.01);
                let d = ((dx - bx).powi(2) + (dy - by).powi(2)).sqrt();
                let rad = 0.014 + 0.004 * hash(k, c.seed);
                if d < rad {
                    let hl = smooth(
                        rad * 0.6,
                        0.0,
                        ((dx - bx + 0.005).powi(2) + (dy - by + 0.005).powi(2)).sqrt(),
                    );
                    col = mix(
                        scale(bloom, 0.7 + 0.25 * (d / rad)),
                        rgb([250, 240, 230]),
                        hl * 0.5,
                    );
                }
                line = line.max(smooth(0.0016, 0.0, (d - rad).abs()) * 0.8);
            }
        } else {
            let petals = 5.0 + (c.r(140 + s) * 5.0).floor();
            let ang = dy.atan2(dx);
            let rad = 0.055 + 0.03 * c.r(150 + s);
            let lobe = (ang * petals / 2.0 + c.r(151) * 3.0).sin().abs();
            let edge = rad * (0.5 + 0.5 * lobe.powf(0.5));
            if r < edge {
                let g = c.f(ua, v, 0.015, 0.015, 152);
                let vein = smooth(0.15, 0.0, ((ang * petals * 3.0).sin()).abs()) * 0.1;
                col = mix(
                    col,
                    scale(bloom, 0.8 + 0.2 * g + 0.2 * (r / edge) - vein),
                    0.9,
                );
                if r < rad * 0.22 {
                    col = mix(
                        rgb([196, 150, 60]),
                        rgb([120, 90, 40]),
                        hash(x * 13 + y, c.seed) * 0.6,
                    );
                }
            }
            line = line.max(smooth(0.002, 0.0, (r - edge).abs()) * 0.8);
        }
    }
    col = mix(col, ink, line);
    let num = marks(c, u, v, 0.86, 0.06, 0.08, 0.012, 100);
    let cap = marks(c, u, v, 0.5, 0.9, 0.42, 0.014, 110);
    let cap2 = marks(c, u, v, 0.5, 0.93, 0.26, 0.01, 120);
    col = mix(col, ink, num.max(cap) * 0.75);
    col = mix(col, rgb([110, 104, 92]), cap2 * 0.7);
    scale(col, 1.0 + 0.035 * c.grain(x, y, 3))
}

fn photo(c: &Ctx, u: f32, v: f32, x: u32, y: u32) -> Rgb {
    let scene = (c.r(130) * 4.0) as u32;
    let ua = u * c.aspect;
    let mut l: f32;
    match scene {
        0 => {
            // A misty shore: a forest across the lake, soft in the mist, mirrored.
            let horizon = 0.48 + 0.1 * c.r(131);
            let mv = if v > horizon { 2.0 * horizon - v } else { v };
            l = 0.74 + 0.16 * (mv / horizon);
            let far = spruces(c, ua, horizon - 0.035, 9.0, 0.05, 132);
            let near = spruces(
                c,
                ua,
                horizon - 0.02,
                16.0 + 6.0 * c.r(133),
                0.08 + 0.05 * c.r(134),
                135,
            );
            if mv > far {
                l = l.min(0.6 + 0.1 * c.f(ua, mv, 0.05, 0.05, 136));
            }
            if mv > near {
                l = 0.28
                    + 0.14 * c.f(ua, mv, 0.02, 0.04, 137)
                    + 0.25 * smooth(near + 0.06, near, mv) * 0.4;
            }
            l += 0.18
                * smooth(horizon - 0.04, horizon + 0.01, v)
                * smooth(horizon + 0.08, horizon, v);
            if v > horizon {
                l = l * 0.82 + 0.1 * (c.f(ua, v, 0.3, 0.004, 138) - 0.5) + 0.06;
            }
        }
        1 => {
            // A coast: clouds, the sea, and rocks in front.
            let horizon = 0.42 + 0.12 * c.r(140);
            if v < horizon {
                l = 0.6 + 0.28 * (v / horizon);
                let cl = c.f(ua, v, 0.45, 0.14, 141);
                l += 0.25 * smooth(0.5, 0.75, cl);
                l -= 0.15
                    * smooth(0.55, 0.8, c.f(ua, v + 0.04, 0.45, 0.14, 141))
                    * (1.0 - smooth(0.5, 0.75, cl));
            } else {
                let w = c.f(ua, v, 0.4, 0.006, 142);
                l = 0.36 + 0.3 * (1.0 - (v - horizon) / (1.0 - horizon)) + 0.18 * (w - 0.5);
                l += 0.25 * smooth(0.7, 0.85, w) * smooth(horizon + 0.2, horizon, v);
            }
            let rock = c.f(ua, v, 0.2, 0.1, 143) + (v - 0.86) * 2.2;
            if rock > 0.55 && v > horizon + 0.12 {
                let lit = c.f(ua, v - 0.01, 0.04, 0.04, 144);
                l = 0.08 + 0.35 * lit * smooth(0.55, 0.62, rock);
            }
        }
        2 => {
            // A lake with a wooded island, mirrored in the still water.
            let horizon = 0.5 + 0.08 * c.r(150);
            let mv = if v > horizon { 2.0 * horizon - v } else { v };
            l = 0.66 + 0.22 * (mv / horizon);
            let cl = c.f(ua, mv, 0.4, 0.12, 151);
            l += 0.22 * smooth(0.55, 0.8, cl);
            let ix = (0.3 + 0.4 * c.r(152)) * c.aspect;
            let iw = (0.2 + 0.15 * c.r(153)) * c.aspect;
            let reach = 1.0 - ((ua - ix) / iw).powi(2);
            if reach > 0.0 {
                let top = spruces(
                    c,
                    ua,
                    horizon - 0.025 * reach.sqrt(),
                    22.0,
                    0.1 * reach.sqrt() + 0.01,
                    154,
                );
                if mv > top && mv <= horizon {
                    l = 0.12 + 0.12 * c.f(ua, mv, 0.02, 0.03, 155);
                }
            }
            if v > horizon {
                l = l * 0.85 + 0.08 * (c.f(ua, v, 0.3, 0.004, 156) - 0.5);
            }
        }
        _ => {
            // A field in winter: snow, a line of trees far away, and fence posts.
            let horizon = 0.55 + 0.1 * c.r(160);
            l = 0.72 + 0.2 * (v / horizon);
            let top = spruces(c, ua, horizon - 0.02, 18.0, 0.05, 161);
            if v > top {
                l = 0.35 + 0.15 * c.f(ua, v, 0.02, 0.05, 162);
            }
            if v > horizon {
                l = 0.86 - 0.1 * (v - horizon) + 0.08 * (c.f(ua, v, 0.3, 0.05, 163) - 0.5);
                let post = ua * 9.0 + c.r(164);
                let py = horizon + 0.12 + 0.25 * (u - 0.5).abs();
                let ph = 0.05 + 0.04 * (1.0 - u);
                if (post.fract() - 0.5).abs() < 0.04 && v > py - ph && v < py {
                    l = 0.15;
                }
                if (v - (py - ph * 0.7)).abs() < 0.002 {
                    l = 0.3;
                }
            }
        }
    }
    let (cx, cy) = (u - 0.5, v - 0.5);
    l *= 1.0 - 0.4 * (cx * cx + cy * cy);
    l = l.clamp(0.0, 1.0);
    l = l * l * (3.0 - 2.0 * l) * 0.8 + l * 0.2;
    l += 0.06 * c.grain(x, y, 4);
    let tone = (c.r(170) * 3.0) as u32;
    match tone {
        0 => [l, l, l],
        1 => [l * 1.07, l * 0.98, l * 0.84],
        _ => [l * 0.96, l * 1.0, l * 1.03],
    }
}

fn map(c: &Ctx, u: f32, v: f32, x: u32, y: u32) -> Rgb {
    let paper = mix(rgb([226, 212, 178]), rgb([234, 222, 192]), c.r(170));
    let ink = rgb([70, 52, 36]);
    let stain = c.f(u, v, 0.3, 0.3, 171);
    let mut col = scale(paper, 0.9 + 0.14 * stain);
    let ua = u * c.aspect;
    let (border, inner) = (0.05, 0.075);
    let bv = |m: f32| m * c.aspect;
    let in_map = u > inner && u < 1.0 - inner && v > bv(inner) && v < 1.0 - bv(inner);
    let mut line = 0f32;
    if in_map {
        let land = c.f(ua, v, 0.5, 0.5, 172)
            + 0.15 * (c.f(ua, v, 0.12, 0.12, 173) - 0.5)
            + 0.12 * (c.r(174) - 0.5);
        let d = land - 0.5;
        if d > 0.0 {
            let region = c.f(ua, v, 0.35, 0.35, 175);
            let wash = mix(rgb([216, 196, 150]), rgb([186, 196, 150]), region);
            col = mix(col, scale(wash, 0.94 + 0.12 * stain), 0.65);
            if d > 0.1 {
                let (gu, gv) = ((ua * 70.0).fract(), (v * 55.0).fract());
                let hill = smooth(0.06, 0.02, ((gu - 0.5).abs() - (0.5 - gv) * 0.6).abs())
                    * (gv < 0.5) as u8 as f32;
                line = line.max(hill * smooth(0.1, 0.18, d) * 0.6);
            }
            let river = (c.f(ua, v, 0.25, 0.25, 176) - 0.5).abs();
            line = line.max(smooth(0.01, 0.003, river) * smooth(0.02, 0.06, d) * 0.85);
            let (tu, tv) = ((ua * 9.0).floor(), (v * 9.0).floor());
            if hash(tu as u32 * 31 + tv as u32, c.seed) < 0.15 && d > 0.04 {
                let (cx, cy) = ((tu + 0.5) / 9.0, (tv + 0.5) / 9.0);
                let r = ((ua - cx).powi(2) + (v - cy).powi(2)).sqrt();
                line = line.max(smooth(0.0025, 0.0, (r - 0.007).abs()));
                line = line.max(
                    marks(
                        c,
                        ua,
                        v,
                        cx + 0.05,
                        cy,
                        0.06,
                        0.009,
                        tu as u32 * 7 + tv as u32,
                    ) * 0.8,
                );
            }
        } else {
            let band = (-d * 55.0).fract();
            let near = smooth(-0.12, 0.0, d);
            col = mix(col, rgb([194, 204, 190]), 0.4 * near + 0.1);
            line = line.max(smooth(0.18, 0.04, (band - 0.5).abs()) * near * 0.5);
        }
        line = line.max(smooth(0.005, 0.0, d.abs()));
        let g = |t: f32| (t.fract()).min(1.0 - t.fract());
        line = line.max(smooth(c.px * 1.2, 0.0, g(u * 4.0) / 4.0) * 0.35);
        line = line.max(smooth(c.px * 1.2, 0.0, g(v * 4.0 / c.aspect) / 4.0 * c.aspect) * 0.35);
        let (rx, ry) = (
            (0.22 + 0.56 * (c.r(177) < 0.5) as u8 as f32) * c.aspect,
            0.26,
        );
        let (dx, dy) = (ua - rx, v - ry);
        let r = (dx * dx + dy * dy).sqrt();
        let a = dy.atan2(dx);
        let star = 0.075
            * (0.22 + 0.78 * (a * 2.0).cos().abs().powf(10.0))
                .max(0.12 + 0.4 * (a * 2.0 + PI / 2.0).cos().abs().powf(10.0));
        if r < star {
            col = mix(
                col,
                if ((a + PI) * 8.0 / TAU).floor() as i32 % 2 == 0 {
                    ink
                } else {
                    scale(paper, 1.05)
                },
                0.85,
            );
        }
        line = line.max(smooth(0.0022, 0.0, (r - 0.05).abs()) * 0.8);
        let (tx0, tx1, ty0, ty1) = (0.54, 0.88, 0.8, 0.9);
        if u > tx0 && u < tx1 && v > ty0 && v < ty1 {
            col = scale(paper, 1.03);
            let t = marks(c, u, v, (tx0 + tx1) / 2.0, 0.835, 0.26, 0.016, 178).max(marks(
                c,
                u,
                v,
                (tx0 + tx1) / 2.0,
                0.87,
                0.18,
                0.01,
                179,
            ));
            line = line.max(t);
        }
        let e = (u - tx0)
            .abs()
            .min((u - tx1).abs())
            .min((v - ty0).abs())
            .min((v - ty1).abs());
        if u > tx0 - 0.002 && u < tx1 + 0.002 && v > ty0 - 0.002 && v < ty1 + 0.002 {
            line = line.max(smooth(c.px * 1.2, 0.0, e));
        }
    }
    for m in [border, inner] {
        let e = (u - m)
            .abs()
            .min((u - 1.0 + m).abs())
            .min((v - bv(m)).abs())
            .min((v - 1.0 + bv(m)).abs());
        if u > m - 0.003 && u < 1.0 - m + 0.003 && v > bv(m) - 0.003 && v < 1.0 - bv(m) + 0.003 {
            line = line.max(smooth(c.px * 1.4, 0.0, e));
        }
    }
    let side = (u > border && u < inner) || (u > 1.0 - inner && u < 1.0 - border);
    let ends = (v > bv(border) && v < bv(inner)) || (v > 1.0 - bv(inner) && v < 1.0 - bv(border));
    if side && v > bv(inner) && v < 1.0 - bv(inner) && (v * 24.0).floor() as i32 % 2 == 0 {
        col = mix(col, ink, 0.75);
    }
    if ends && u > inner && u < 1.0 - inner && (u * 24.0).floor() as i32 % 2 == 0 {
        col = mix(col, ink, 0.75);
    }
    col = mix(col, ink, line);
    scale(col, 1.0 + 0.04 * c.grain(x, y, 5))
}

fn field(c: &Ctx, u: f32, v: f32, x: u32, y: u32) -> Rgb {
    const PALETTES: [[[u8; 3]; 4]; 5] = [
        [[214, 204, 186], [176, 98, 70], [62, 74, 88], [196, 160, 98]],
        [
            [226, 220, 206],
            [104, 128, 138],
            [156, 170, 150],
            [64, 60, 68],
        ],
        [
            [208, 196, 176],
            [134, 74, 64],
            [204, 150, 96],
            [92, 100, 84],
        ],
        [
            [222, 216, 204],
            [88, 102, 126],
            [182, 186, 180],
            [146, 98, 78],
        ],
        [
            [200, 190, 170],
            [70, 84, 72],
            [166, 132, 92],
            [214, 200, 168],
        ],
    ];
    let pal = PALETTES[(c.r(190) * 5.0) as usize % 5].map(rgb);
    let fu = u + 0.012 * (c.f(u, v, 0.03, 0.08, 191) - 0.5);
    let fv = v + 0.012 * (c.f(u, v, 0.08, 0.03, 192) - 0.5);
    let ground = scale(pal[0], 0.95 + 0.1 * c.f(u, v, 0.2, 0.2, 193));
    let mut col = ground;
    match (c.r(194) * 3.0) as u32 {
        0 => {
            let n = 2 + (c.r(195) * 2.0) as usize;
            let gap = 0.05;
            let span = 1.0 - 2.0 * 0.08 - gap * (n - 1) as f32;
            let mut at = 0.08;
            for k in 0..n {
                let hgt = span / n as f32 * (0.7 + 0.6 * c.r(196 + k as u32));
                let (y0, y1) = (at, (at + hgt).min(0.92));
                at = y1 + gap;
                let inside = smooth(-0.006, 0.006, (fu - 0.07).min(0.93 - fu))
                    * smooth(-0.006, 0.006, (fv - y0).min(y1 - fv));
                let tone = 0.88 + 0.24 * c.f(u, v, 0.15, 0.15, 200 + k as u32);
                col = mix(
                    col,
                    scale(pal[1 + (k + c.seed as usize) % 3], tone),
                    inside * 0.95,
                );
            }
        }
        1 => {
            // Two large panels of thin paint that overlap.
            for k in 0..2u32 {
                let (x0, y0) = (0.08 + 0.3 * c.r(201 + k), 0.08 + 0.35 * c.r(203 + k));
                let (x1, y1) = (
                    x0 + 0.45 + 0.15 * c.r(205 + k),
                    y0 + 0.4 + 0.15 * c.r(207 + k),
                );
                let inside = smooth(-0.008, 0.008, (fu - x0).min(x1.min(0.93) - fu))
                    * smooth(-0.008, 0.008, (fv - y0).min(y1.min(0.92) - fv));
                let tone = 0.85 + 0.3 * c.f(u, v, 0.12, 0.2, 209 + k);
                col = mix(col, scale(pal[1 + k as usize], tone), inside * 0.72);
            }
        }
        _ => {
            // A disc over a horizon.
            let horizon = 0.55 + 0.15 * c.r(204);
            if fv > horizon {
                col = scale(pal[1], 0.9 + 0.2 * c.f(u, v, 0.12, 0.04, 205));
            }
            let (dx, dy) = ((fu - 0.3 - 0.4 * c.r(206)) * c.aspect, fv - horizon + 0.08);
            if (dx * dx + dy * dy).sqrt() < 0.18 + 0.05 * c.r(207) {
                col = scale(pal[2], 0.92 + 0.16 * c.f(u, v, 0.1, 0.1, 208));
            }
            if (fv - horizon).abs() < 0.006 {
                col = pal[3];
            }
        }
    }
    let s = c.f(u, v, 0.1, 0.008, 210);
    col = scale(col, 0.92 + 0.16 * s);
    scale(col, weave(x, y))
}

fn linocut(c: &Ctx, u: f32, v: f32, x: u32, y: u32) -> Rgb {
    let paper = rgb([238, 232, 218]);
    const INKS: [([u8; 3], [u8; 3]); 4] = [
        ([34, 38, 44], [182, 74, 56]),
        ([28, 44, 52], [214, 168, 72]),
        ([40, 36, 34], [104, 140, 120]),
        ([24, 34, 58], [196, 112, 86]),
    ];
    let (dark, colour) = INKS[(c.r(220) * 4.0) as usize % 4];
    let (dark, colour) = (rgb(dark), rgb(colour));
    let m = 0.07;
    if u < m || u > 1.0 - m || v < m * c.aspect || v > 0.86 {
        let t = marks(c, u, v, 0.78, 0.91, 0.18, 0.01, 221);
        return mix(paper, rgb([110, 110, 110]), t * 0.7);
    }
    let (lu, lv) = (
        (u - m) / (1.0 - 2.0 * m),
        (v - m * c.aspect) / (0.86 - m * c.aspect),
    );
    let la = lu * c.aspect;
    let cut = |salt: u32, along_x: bool| -> f32 {
        let (a, b) = if along_x { (lv, la) } else { (la, lv) };
        let k = a * 55.0 + 0.6 * (c.f(la, lv, 0.2, 0.2, salt) - 0.5);
        let s = (k.fract() - 0.5).abs();
        let row = k.floor();
        let gap = ((b * 9.0 + hash(row as u32, c.seed ^ salt) * 5.0).fract() < 0.6) as u8 as f32;
        smooth(0.2, 0.1, s) * gap * smooth(0.55, 0.62, c.f(la, lv, 0.12, 0.12, salt + 1))
    };
    let scene = (c.r(222) * 3.0) as u32;
    let mut col: Rgb;
    match scene {
        0 => {
            // Birches: white trunks with dark marks against a dark wood, a coloured sky.
            let sky = lv < 0.25 + 0.05 * c.f(la, 0.0, 0.2, 1.0, 223);
            col = if sky { mix(paper, colour, 0.85) } else { dark };
            if !sky && cut(224, false) > 0.5 {
                col = paper;
            }
            for k in 0..6u32 {
                let tx = (0.06 + 0.88 * (k as f32 + c.r(225 + k) * 0.7) / 6.0) * c.aspect;
                let w = 0.02 + 0.025 * c.r(235 + k);
                let bend = 0.02 * (lv * 3.0 + k as f32).sin();
                if (la - tx - bend).abs() < w {
                    let mark = c.f(la, lv, 0.02, 0.012, 245 + k);
                    col = if mark > 0.66 { dark } else { paper };
                }
            }
        }
        1 => {
            // Waves under a sun.
            let (sx, sy) = ((0.3 + 0.4 * c.r(250)) * c.aspect, 0.2);
            let r = ((la - sx).powi(2) + (lv - sy).powi(2)).sqrt();
            col = if r < 0.11 { colour } else { paper };
            if r > 0.13 && r < 0.2 && ((la - sx).atan2(lv - sy) * 12.0).sin() > 0.7 {
                col = colour;
            }
            let wave =
                lv - 0.45 - 0.05 * (la * 12.0 + c.r(251) * 6.0).sin() - 0.03 * (la * 29.0).sin();
            if wave > 0.0 {
                let band = (wave * 16.0 + 0.3 * (la * 20.0).sin()).fract();
                col = if band < 0.6 { dark } else { colour };
                if cut(252, true) > 0.6 {
                    col = paper;
                }
            }
        }
        _ => {
            // Hills in layers.
            col = mix(paper, colour, 0.25);
            for k in 0..4u32 {
                let base = 0.35 + k as f32 * 0.16;
                let top = base - 0.08 * (la * (3.0 + k as f32) + c.r(260 + k) * 6.0).sin();
                if lv > top {
                    col = if k % 2 == 0 { dark } else { colour };
                    if cut(270 + k, true) > 0.5 {
                        col = paper;
                    }
                }
            }
        }
    }
    if col != paper && c.f(la, lv, 0.02, 0.02, 280) > 0.8 {
        col = mix(col, paper, 0.45);
    }
    scale(col, 1.0 + 0.03 * c.grain(x, y, 6))
}

#[cfg(test)]
#[path = "art_tests.rs"]
mod tests;
