//! The scene of the 3D library (`docs/library/3d.md`, "Scene assembly").
//!
//! The layout of a tier (`ryn_library3d::Library3d`: the bays, the place of each book, the
//! labels, the signs, the directories, the objects, the architecture, and the solids)
//! is data. This crate turns it into the scene description of the renderer
//! (`ryn_render3d::Scene`): the meshes of the architecture, the bays, the furniture, the
//! objects, and the plates, one instance for each book with its look and its marker, the
//! sun, and the lamps. It also gives the book in the hand. It is part of the UI layer and
//! has no GPUI dependency; it decides nothing about books.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod art;
pub mod assets;
pub mod build;
pub mod geometry;
pub mod gltf;
pub mod light_cache;
pub mod look;
pub mod plates;
pub mod read;

use std::collections::HashMap;

use ryn_api::{BookId, Library3dBook};
use ryn_library3d::Tier;
use ryn_library3d::layout::{self, Hit, Pick, Route};
use ryn_library3d::movement::{Pose, Vec3, World};
use ryn_library3d::physical::shelf_jitter;
use ryn_library3d::search::SearchIndex;
use ryn_render3d::{BookInstance, MovedBook, Scene, SpineText};

/// The size of a leaf of a book in millimetres: the shape of the pages of the reader on
/// the open book (docs/engine/render3d.md, "The open book").
pub use ryn_render3d::book_mesh::leaf_size;

/// The light of the scene: daylight in the Light scheme, dusk in the Dark scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    Day,
    Dusk,
}

/// The key of the exposure in daylight and at dusk: the radiance that the walls of the room
/// (the light level of the bake, `Scene::level_materials`) show as. In daylight, with a
/// key of 0.36 and the AgX curve, the plaster of a room was a mid grey, and the light read
/// as flat and grey.
pub const DAY_KEY: f32 = 0.5;
pub const DUSK_KEY: f32 = 0.104;
/// At dusk the lamps have a fixed brightness, and a camera exposes for the pools of their
/// light, not for the walls: the exposure is [`DUSK_KEY`] / level to the power
/// [`DUSK_LEVEL_WEIGHT`], times [`DUSK_EXPOSURE`] to the power of the rest. A large hall
/// with few lamps stays darker than a small room that its lamps fill with light. With an
/// exposure of 6, the metering of the view stood at its limit in most views, and a shelf
/// away from the lamps was a dark brown.
pub const DUSK_EXPOSURE: f32 = 9.6;
pub const DUSK_LEVEL_WEIGHT: f32 = 0.55;

/// How much the exposure follows the light of the room of the camera
/// (`ryn_render3d::Settings::room_metering`). At dusk less: a room lit by one lamp stays
/// darker than a room lit by many.
pub const ROOM_METERING: f32 = 0.5;
pub const ROOM_METERING_DUSK: f32 = 0.3;

/// The exposure before the light level is known, and without a bake.
pub const PLAIN_EXPOSURE: f32 = 1.0;
pub const MIN_EXPOSURE: f32 = 0.25;
/// The largest exposure of the scene. A larger exposure that [`exposure`] gives for a low
/// light level clamps to it (`docs/library/3d.md`, "The light").
pub const MAX_EXPOSURE: f32 = 64.0;

/// The exposure of the scene in `light` with the light level `level` of the bake
/// (`Renderer::light_level`), as a camera exposes for the walls of a room: [`DAY_KEY`] /
/// level in daylight; at dusk, a darker picture that follows the level only in part
/// ([`DUSK_EXPOSURE`]). Without a level, [`PLAIN_EXPOSURE`].
pub fn exposure(light: Light, level: Option<f32>) -> f32 {
    let Some(level) = level.filter(|l| *l > 0.0) else {
        return PLAIN_EXPOSURE;
    };
    let e = match light {
        Light::Day => DAY_KEY / level,
        Light::Dusk => {
            (DUSK_KEY / level).powf(DUSK_LEVEL_WEIGHT) * DUSK_EXPOSURE.powf(1.0 - DUSK_LEVEL_WEIGHT)
        }
    };
    e.clamp(MIN_EXPOSURE, MAX_EXPOSURE)
}

pub const DUSK_WHITE_BALANCE: [f32; 3] = [0.82, 1.0, 1.5];

pub const SHADOW_SATURATION: f32 = 0.7;

/// The image of a photograph in `light`: the AgX tone map with more contrast and
/// saturation (AgX alone is soft and grey), a lower saturation of the shadows, a vignette
/// and a faint fixed grain, the lens of a camera (a bloom and a softness, no chromatic
/// aberration and no distortion), the room metering, and the metering of the picture. The
/// comment of each field gives its reason.
pub fn settings(light: Light) -> ryn_render3d::Settings {
    // The image of a photograph: a little more contrast, darker corners as a wide lens has
    // them, and a faint grain. At dusk the white balance is about half of the way to the
    // warm lamps, as a photographer balances a room lit by lamps: the plaster near a lamp is
    // a warm white, not an orange brown, the light of the lamps stays a little warm, and the
    // sky outside is a deep blue.
    let white_balance = match light {
        // The sky of the day is a little blue on the plaster.
        Light::Day => [1.0, 1.0, 0.95],
        Light::Dusk => DUSK_WHITE_BALANCE,
    };
    ryn_render3d::Settings {
        // A camera meters the room it stands in, but not all the way: a lit reading room
        // stays brighter than the dark hall around it.
        room_metering: match light {
            Light::Day => ROOM_METERING,
            Light::Dusk => ROOM_METERING_DUSK,
        },
        fine_detail: knob_f32(ryn_knobs::RENDER_FINE_DETAIL, 1.0) > 0.5,
        // And it meters the picture itself, centre-weighted: a close view of a shelf, a
        // dark bay, or the book in the hand at dusk is exposed for what it shows.
        view_metering: knob_f32(
            ryn_knobs::RENDER_VIEW_METERING,
            match light {
                Light::Day => VIEW_METERING,
                Light::Dusk => VIEW_METERING_DUSK,
            },
        ),
        view_key: match light {
            Light::Day => knob_f32(ryn_knobs::RENDER_VIEW_KEY, VIEW_KEY_DAY),
            Light::Dusk => knob_f32(ryn_knobs::RENDER_VIEW_KEY, VIEW_KEY_DUSK),
        },
        // The curve of a photograph: AgX rolls the highlights off over several stops, as
        // film and a good sensor do. With the Neutral curve, a pale spine in a sun patch
        // burnt out to white in blotches.
        tone_map: ryn_render3d::ToneMap::Agx,
        grade: ryn_render3d::Grade {
            white_balance,
            // AgX is soft: a little more contrast and colour, as a photograph has.
            contrast: 1.2,
            saturation: 1.12,
            // The shadows of a photograph are less saturated than its middle tones: the dark
            // corners of a warm room stay a neutral warm, not orange.
            shadow_saturation: knob_f32(ryn_knobs::RENDER_SHADOW_SATURATION, SHADOW_SATURATION),
            vignette: 0.2,
            grain: 0.012,
            // The lens of a camera: a soft glow around the windows and the lamps. No colour
            // fringes: a good lens shows none, and a fringe of one pixel on every edge read
            // as the halo of a sharpened picture. No distortion: the adaptive quality turns
            // the lens off and on, and a distortion would change the framing.
            bloom: knob_f32(ryn_knobs::RENDER_BLOOM, 0.03),
            chromatic_aberration: knob_f32(ryn_knobs::RENDER_CA, 0.0),
            distortion: knob_f32(ryn_knobs::RENDER_DISTORTION, 0.0),
            // The softness of a real lens: with 0.6 the grain of the wood and the weave of
            // the cloths were gone, and below 0.4 the edges of the shelves shimmer in a pan.
            softness: knob_f32(ryn_knobs::RENDER_SOFTNESS, 0.45),
        },
        ..ryn_render3d::Settings::default()
    }
}

/// How much the exposure follows the picture itself (`ryn_render3d::Settings::view_metering`):
/// at dusk more, because a shelf away from the lamps is dark.
pub const VIEW_METERING: f32 = 0.6;
pub const VIEW_METERING_DUSK: f32 = 0.8;
/// The centre-weighted mean of the linear luminance of a view that the metering aims at:
/// a bright room by day, a darker room at dusk, where the lamps make pools of light.
pub const VIEW_KEY_DAY: f32 = 0.28;
pub const VIEW_KEY_DUSK: f32 = 0.115;

/// A value of the look from `knob`, for the experiments of the realism checks, else
/// `default`.
fn knob_f32(knob: ryn_knobs::Knob, default: f32) -> f32 {
    knob.var().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// The radius of the light of a lamp in the bake (`ryn_render3d::LightBake::lamp_radius`):
/// the open bottom of a shade is 20 to 40 cm wide, and the shadow of a chair on the floor
/// under a lamp is soft. With 4 cm the shadows were hard blotches of the texels.
pub const LAMP_RADIUS: f32 = 0.2;

/// The configuration of the light bake of the scenes (`docs/library/3d.md`, "The
/// light"), with the cache folder `cache_dir`. The probes stand 0.3 m apart: the furniture
/// and the plants on the floor (the models of chairs, tables, plants) take their light,
/// because a light map of a detailed model is blotchy. A grid 0.5 m apart let the light of
/// a sun patch leak onto a chair beside it. The filter of the bake has 3 steps
/// (`denoise_steps`): with fewer, the large plaster walls are mottled.
pub fn light_bake(cache_dir: Option<std::path::PathBuf>) -> ryn_render3d::LightBake {
    ryn_render3d::LightBake {
        cache_dir,
        probe_spacing: 0.3,
        denoise_steps: 3,
        lamp_radius: LAMP_RADIUS,
        ..ryn_render3d::LightBake::default()
    }
}

/// A unit quaternion (x, y, z, w).
pub type Quat = [f64; 4];

pub fn quat_axis(axis: Vec3, angle: f64) -> Quat {
    let (s, c) = (angle / 2.0).sin_cos();
    [axis.x * s, axis.y * s, axis.z * s, c]
}

pub fn quat_frame(right: Vec3, up: Vec3, normal: Vec3) -> Quat {
    let (m00, m01, m02) = (right.x, up.x, normal.x);
    let (m10, m11, m12) = (right.y, up.y, normal.y);
    let (m20, m21, m22) = (right.z, up.z, normal.z);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [(m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s]
    };
    let n = q.iter().map(|v| v * v).sum::<f64>().sqrt();
    q.map(|v| v / n)
}

pub fn quat_slerp(a: Quat, b: Quat, t: f64) -> Quat {
    let mut dot: f64 = (0..4).map(|i| a[i] * b[i]).sum();
    let mut b = b;
    if dot < 0.0 {
        dot = -dot;
        b = b.map(|v| -v);
    }
    let (wa, wb) = if dot > 0.9995 {
        (1.0 - t, t)
    } else {
        let theta = dot.acos();
        let s = theta.sin();
        (((1.0 - t) * theta).sin() / s, (t * theta).sin() / s)
    };
    let q: [f64; 4] = std::array::from_fn(|i| a[i] * wa + b[i] * wb);
    let n = q.iter().map(|v| v * v).sum::<f64>().sqrt();
    q.map(|v| v / n)
}

pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
    let u = Vec3::new(q[0], q[1], q[2]);
    let cross = |a: Vec3, b: Vec3| {
        Vec3::new(
            a.y * b.z - a.z * b.y,
            a.z * b.x - a.x * b.z,
            a.x * b.y - a.y * b.x,
        )
    };
    let t = cross(u, v) * 2.0;
    v + t * q[3] + cross(u, t)
}

pub const SLIDE_TIME: f64 = 0.3;
pub const BRING_TIME: f64 = 0.45;
pub const TAKE_OUT_TIME: f64 = SLIDE_TIME + BRING_TIME;
pub const SLIDE: f64 = 0.2;
/// The distance of a book in the hand from the eye.
pub const HOLD: f64 = 0.5;
/// The farthest thing that a click reaches.
pub const REACH: f64 = 12.0;
/// A book in the hand that reaches into a solid takes its light this far in front of the
/// solid, on the way from the eye.
pub const LIGHT_MARGIN: f64 = 0.05;

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn f3(v: Vec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}

/// The 3D library of one visit: the books, their layout, and the search index. The scene
/// book with the index `slot` is the book at the position `slot` of the shelf order.
pub struct Library3d {
    /// The tier of the layout: the tier asked for, or a larger one if the books do not
    /// fit in it.
    pub tier: Tier,
    pub books: Vec<Library3dBook>,
    pub layout: layout::Library3d,
    pub search: SearchIndex,
    slots: HashMap<BookId, usize>,
    seeds: Vec<u8>,
}

impl Library3d {
    pub fn new(books: Vec<Library3dBook>, tier: Tier) -> Library3d {
        let layout = layout::Library3d::new(&books, tier);
        let search = SearchIndex::new(&books, &layout.order);
        let slots = layout
            .order
            .iter()
            .enumerate()
            .map(|(slot, s)| (books[s.book].id, slot))
            .collect();
        let seeds = seeds(&books, &layout);
        Library3d {
            tier: layout.tier,
            books,
            layout,
            search,
            slots,
            seeds,
        }
    }

    pub fn len(&self) -> usize {
        self.layout.books.len()
    }

    pub fn is_empty(&self) -> bool {
        self.layout.books.is_empty()
    }

    pub fn world(&self) -> &World {
        &self.layout.world
    }

    pub fn book(&self, slot: usize) -> &Library3dBook {
        &self.books[self.layout.books[slot].book]
    }

    pub fn slot_of(&self, id: BookId) -> Option<usize> {
        self.slots.get(&id).copied()
    }

    pub fn section(&self, slot: usize) -> ryn_api::Genre {
        self.layout.books[slot].genre
    }

    pub fn entrance(&self) -> Pose {
        self.layout.spawn
    }

    fn shelf_rotation(&self, slot: usize) -> Quat {
        let t = self.layout.book_transform(slot);
        quat_frame(t.right, t.up, t.normal)
    }

    pub fn instance(&self, slot: usize) -> BookInstance {
        let p = &self.layout.books[slot];
        let book = self.book(slot);
        let mut look = look::look(book, p.genre, &p.size);
        look.style.seed = self.seeds[slot];
        let marker = look::marker(&p.marker, p.pull, p.inset);
        let t = self.layout.book_transform(slot);
        // The room above the head of the book, for a slip: it stays under the shelf above.
        let shelf = self.layout.bays[p.bay].shelves[p.shelf];
        let top = p.size.height * p.lean.cos() + p.size.thickness * p.lean.sin().abs();
        let room = (shelf.clear - top) as f32;
        BookInstance {
            position: f3(t.centre),
            occlusion: 0.75,
            rotation: self.shelf_rotation(slot).map(|v| v as f32),
            size: f3(t.size),
            roughness: look.roughness,
            color: look.color,
            style: look.style.bits(),
            band_color: look.band_color,
            flags: marker.bits_with_room(room),
            atlas_rect: [-1.0; 4],
        }
    }

    pub fn scene(&self, light: Light) -> Scene {
        let books = (0..self.len()).map(|slot| self.instance(slot)).collect();
        build::scene(&self.layout, books, light)
    }

    pub fn spine_texts(&self) -> Vec<SpineText> {
        (0..self.len())
            .map(|slot| look::spine_text(self.book(slot)))
            .collect()
    }

    /// Takes the status and the progress of `books` (by book ID) for the markers. Gives
    /// the slots whose status or progress changed.
    pub fn update_reading(&mut self, books: &[Library3dBook]) -> Vec<usize> {
        let mut changed = Vec::new();
        for b in books {
            let Some(slot) = self.slot_of(b.id) else {
                continue;
            };
            let index = self.layout.books[slot].book;
            let mine = &mut self.books[index];
            if mine.status == b.status && mine.percent_read == b.percent_read {
                continue;
            }
            let was_reading = stands_forward(mine);
            mine.status = b.status;
            mine.percent_read = b.percent_read;
            let jitter = shelf_jitter(mine);
            let p = &mut self.layout.books[slot];
            p.marker = layout::marker_of(mine);
            p.inset = jitter.inset;
            p.pull = jitter.pull;
            if stands_forward(mine) {
                p.lean = 0.0;
            } else if was_reading {
                p.lean = jitter.lean(false);
            }
            changed.push(slot);
        }
        changed
    }

    /// Takes the status and the progress of `books` (see [`Library3d::update_reading`])
    /// and gives the new instance of each changed book, for `Renderer::update_books`: a
    /// change after the reader needs no new renderer.
    pub fn book_updates(&mut self, books: &[Library3dBook]) -> Vec<(u32, BookInstance)> {
        self.update_reading(books)
            .into_iter()
            .map(|slot| (slot as u32, self.instance(slot)))
            .collect()
    }

    pub fn pick(&self, origin: Vec3, dir: Vec3) -> Option<Pick> {
        self.layout
            .pick(origin, dir, REACH)
            .map(|Hit { pick, .. }| pick)
    }

    pub fn route_to_book(&self, from: Vec3, slot: usize) -> Route {
        self.layout.route_to_book(from, slot)
    }

    pub fn route_to_place(&self, from: Vec3, place: usize) -> Option<Route> {
        self.layout.route_to_place(from, place)
    }

    /// The instance of the book at `slot` while the user takes it out: `t` seconds after
    /// the click, with the camera at `eye`. The book slides out of the shelf, then comes
    /// to [`HOLD`] in front of the eye with its front cover toward the user.
    pub fn taken_out(&self, slot: usize, eye: &Pose, t: f64) -> BookInstance {
        let mut instance = self.instance(slot);
        let tr = self.layout.book_transform(slot);
        let shelf_q = self.shelf_rotation(slot);
        let slid = tr.centre + tr.normal * SLIDE;
        let (pos, q) = if t <= SLIDE_TIME {
            (tr.centre.lerp(slid, smooth(t / SLIDE_TIME)), shelf_q)
        } else {
            let k = smooth((t - SLIDE_TIME) / BRING_TIME);
            let (hold, hold_q) = hold_pose(eye);
            (slid.lerp(hold, k), quat_slerp(shelf_q, hold_q, k))
        };
        instance.position = f3(pos);
        instance.rotation = q.map(|v| v as f32);
        instance
    }
}

impl Library3d {
    /// The book at `slot` as the renderer moves it while the user takes it out: the
    /// instance of [`Library3d::taken_out`], in the hand as it comes to the hand, so that
    /// it draws in front of the room (a cupboard or a bay next to the eye does not hide it),
    /// and lit by the light on the way from the eye in front of the first solid
    /// (docs/engine/render3d.md, "Moved books").
    pub fn moved_book(&self, slot: usize, eye: &Pose, t: f64) -> MovedBook {
        let instance = self.taken_out(slot, eye, t);
        let hand = smooth((t - SLIDE_TIME) / BRING_TIME);
        self.held(slot, instance, eye, hand)
    }

    /// The book `instance` of `slot` for the renderer, `hand` (0 to 1) in the hand of the
    /// camera at `eye`: it draws in front of the room as it comes to the hand, and takes the
    /// light on the way from the eye in front of the first solid.
    pub fn held(&self, slot: usize, instance: BookInstance, eye: &Pose, hand: f64) -> MovedBook {
        let [x, y, z] = instance.position.map(f64::from);
        let book = Vec3::new(x, y, z);
        let length = eye.eye.distance(book);
        let shift = match self.world().segment_hit(eye.eye, book) {
            Some(share) if length > 1e-9 => {
                let free = (share * length - LIGHT_MARGIN).max(0.0) / length;
                (eye.eye.lerp(book, free) - book) * hand
            }
            _ => Vec3::ZERO,
        };
        MovedBook::new(slot as u32, instance).in_hand(hand as f32, f3(shift))
    }
}

/// Where a book in the hand is, and its rotation: in front of the eye, a little left of
/// the middle (the panel of the book is on the right), with the front cover (+x of the
/// book) toward the user.
pub fn hold_pose(eye: &Pose) -> (Vec3, Quat) {
    let (sy, cy) = eye.yaw.sin_cos();
    let forward = Vec3::new(-sy, 0.0, -cy);
    let right = Vec3::new(cy, 0.0, -sy);
    let (sp, cp) = eye.pitch.sin_cos();
    let look = Vec3::new(-sy * cp, sp, -cy * cp);
    let pos = eye.eye + look * HOLD - right * 0.07 - Vec3::new(0.0, 0.01, 0.0);
    // The +x axis of the book points back to the eye: a turn about y by the angle that
    // takes +x to -forward.
    let to_eye = forward * -1.0;
    let angle = (-to_eye.z).atan2(to_eye.x);
    (pos, quat_axis(Vec3::new(0.0, 1.0, 0.0), angle))
}

/// The seed of the look of each book in the shelf order (`SpineStyle::seed`): the seed of
/// its ID, or another one if the book before it on its shelf has that seed. The seed places
/// the noise of the book (its grain, the tone of its pages, its wear): two books side by
/// side with one seed showed the same grain (`docs/library/3d.md`, "Realism checks").
fn seeds(books: &[Library3dBook], layout: &layout::Library3d) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(layout.books.len());
    for (slot, p) in layout.books.iter().enumerate() {
        let mut seed = look::look(&books[p.book], p.genre, &p.size).style.seed;
        let before = slot.checked_sub(1).map(|s| &layout.books[s]);
        if before.is_some_and(|q| (q.bay, q.shelf) == (p.bay, p.shelf)) && out[slot - 1] == seed {
            seed = seed.wrapping_add(97);
        }
        out.push(seed);
    }
    out
}

/// True for the book being read: it stands forward and straight.
fn stands_forward(book: &Library3dBook) -> bool {
    book.status == Some(ryn_api::ReadingStatus::CurrentlyReading)
}
