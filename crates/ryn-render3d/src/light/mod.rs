//! Baked global illumination (docs/engine/render3d.md, "Baked light").
//!
//! The rooms do not change while the user walks, so the renderer bakes their light once:
//! a light map for the static meshes, eight samples for each book, and a grid of
//! irradiance probes for the moved book and for the meshes of [`MeshLighting::Probes`].
//! A background thread unwraps the meshes, builds the ray-tracing hierarchy, and bakes on
//! its own command queue in short chunks. The result goes into a cache file named
//! by a hash of the scene, so that the next open of the same scene loads it.
//!
//! The result holds the daylight that bounces in the room, the softly darker corners, shelf
//! backs, and undersides, the warm light near pale wood, the soft sun patches, the contact
//! shadows, and at dusk the light of each lamp around it. The parts:
//!
//! - The light map, for the meshes of [`MeshLighting::LightMap`]: one HDR atlas. RGB: the
//!   diffuse light of everything but the direct sun (the sky, the bounces, the lamps, the
//!   emissive surfaces). A: the visibility of the sun, from 0 to 1, with soft edges.
//! - The book samples, for each book in its place: a few samples of the same content on the
//!   spine, the head, the covers, and the fore-edge ([`BOOK_SAMPLES`]; `smooth_book_samples`).
//! - The irradiance probes, for the moved book, the markers of a moved book, and the meshes
//!   of [`MeshLighting::Probes`]: a grid over the scene, at least
//!   [`LightBake::probe_spacing`] apart. A probe has the light from six directions, without
//!   the direct sun, and a validity. A probe inside a solid has the validity 0 and gives no
//!   light.
//! - The light level, for the exposure (`Renderer::light_level`).
//!
//! A frame with the baked light uses the shadow map for the surfaces that face the sun (the
//! crisp shadows), the moved book, and the meshes of [`MeshLighting::Probes`].

pub mod bvh;
pub mod unwrap;

pub(crate) mod baker;

use std::path::{Path, PathBuf};

use ryn_parse::bytes::Cursor;

use crate::math::{Aabb, Vec3, rotate};
use crate::{BookInstance, ColorSpace, Lamp, Mesh, MeshLighting, Scene, Sun};

/// The version of the bake: a change of the bake changes it, so that old cache files are
/// not used.
const BAKE_VERSION: u32 = 11;

/// The samples of the baked light of one book (see `book_light` in `shaders/common.h`).
pub const BOOK_SAMPLES: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct LightBake {
    /// False: no bake; the light comes from the probe cube map and the shadow map.
    pub enabled: bool,
    /// The folder of the cache files. `None`: no cache; each renderer bakes again.
    pub cache_dir: Option<PathBuf>,
    /// The texels per metre of the light maps (a mesh can set its own).
    pub texels_per_metre: f32,
    /// The largest light map in texels. If the meshes need more, all densities scale down.
    pub max_texels: u32,
    /// The rays of each texel and probe direction in the first bounce; a book sample has
    /// half as many. Each later bounce has half as many as the bounce before (at least 32):
    /// its light is smoother.
    pub samples: u32,
    pub bounces: u32,
    /// The share of the light of the bounces that the bake keeps (1: all, as the physics
    /// gives it). Below 1, the direct light of the lamps stands out more against the fill
    /// of the room, as a photographer keeps the fill low with flags.
    pub indirect: f32,
    /// The shadow rays of each point toward the sun (and half as many toward each lamp).
    pub shadow_samples: u32,
    /// The angular radius of the sun in radians: the softness of the sun's shadows.
    pub sun_radius: f32,
    /// The radius of a lamp in metres: the softness of the lamps' shadows.
    pub lamp_radius: f32,
    /// The smallest distance between two irradiance probes in metres.
    pub probe_spacing: f32,
    /// Use Metal ray tracing if the GPU has it; false: the software tracer of the renderer
    /// (as on a GPU without ray tracing).
    pub hardware_ray_tracing: bool,
    /// The steps of the edge-aware filter of the light map: step k reaches 2^(k+1) texels.
    /// More steps smooth the noise of a fine light map (many texels per metre) further.
    pub denoise_steps: u32,
}

impl Default for LightBake {
    fn default() -> Self {
        LightBake {
            enabled: true,
            cache_dir: None,
            texels_per_metre: 16.0,
            max_texels: 2048 * 2048,
            samples: 256,
            bounces: 3,
            indirect: 1.0,
            shadow_samples: 48,
            sun_radius: 0.02,
            lamp_radius: 0.04,
            probe_spacing: 0.5,
            hardware_ray_tracing: true,
            denoise_steps: 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LightStatus {
    /// No bake: [`LightBake::enabled`] is false.
    Off,
    /// The bake runs; `progress` from 0 to 1.
    Baking {
        progress: f32,
    },
    Ready {
        from_cache: bool,
        millis: f64,
    },
    /// The bake failed; the renderer draws without it.
    Failed(String),
}

/// A material as the bake sees it: the mean colour of its textures, and whether it emits.
#[derive(Clone, Debug)]
pub(crate) struct BakeMaterial {
    pub albedo: [f32; 3],
    pub emissive: [f32; 3],
    pub double_sided: bool,
    /// The material has its own light map: its meshes get no baked light map.
    pub own_light_map: bool,
    /// A decal: the bake does not see it.
    pub decal: bool,
}

/// What the bake reads of the scene: a copy for the bake thread.
#[derive(Clone, Debug)]
pub(crate) struct BakeInput {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<BakeMaterial>,
    pub books: Vec<BookInstance>,
    pub sun: Option<Sun>,
    pub lamps: Vec<Lamp>,
    pub sky: [f32; 3],
    /// The sky by direction: zenith, horizon, ground. `None`: `sky` everywhere.
    pub sky_gradient: Option<crate::Sky>,
    pub interior: Vec<([f32; 3], [f32; 3])>,
    /// The materials that the light level counts (empty: all).
    pub level_materials: Vec<usize>,
    pub config: LightBake,
}

/// The kind of baked light of each mesh: 0 none, 1 the light map, 2 the probes.
pub(crate) const LIGHT_NONE: u32 = 0;
pub(crate) const LIGHT_MAP: u32 = 1;
pub(crate) const LIGHT_PROBES: u32 = 2;

impl BakeInput {
    pub fn from_scene(scene: &Scene, config: LightBake) -> BakeInput {
        let means: Vec<[f32; 3]> = scene.textures.iter().map(mean_color).collect();
        let tex = |t: Option<usize>| t.and_then(|i| means.get(i).copied()).unwrap_or([1.0; 3]);
        let materials = scene
            .materials
            .iter()
            .map(|m| {
                let b = tex(m.base_color_texture);
                let e = tex(m.emissive_texture);
                // A metal has no diffuse light: it reflects in a lobe. The bake keeps a quarter
                // of its colour for the light that a rough metal spreads.
                let metal = (m.metalness * tex(m.orm_texture)[2]).clamp(0.0, 1.0);
                let diffuse = 1.0 - 0.75 * metal;
                BakeMaterial {
                    albedo: std::array::from_fn(|i| {
                        (m.base_color[i] * b[i] * diffuse).clamp(0.0, 0.95)
                    }),
                    emissive: std::array::from_fn(|i| m.emissive[i] * e[i] * m.bake_emission),
                    double_sided: m.double_sided,
                    own_light_map: m.light_map.is_some(),
                    decal: m.decal,
                }
            })
            .collect();
        BakeInput {
            meshes: scene.meshes.clone(),
            materials,
            books: scene.books.clone(),
            sun: scene.sun,
            lamps: scene.lamps.clone(),
            sky: scene.background,
            sky_gradient: scene.sky,
            interior: scene.interior.clone(),
            level_materials: scene.level_materials.clone(),
            config,
        }
    }

    /// True if the bake does not see the mesh: [`Mesh::bake_hidden`], or a decal.
    pub fn hidden(&self, m: &Mesh) -> bool {
        m.bake_hidden || self.materials.get(m.material).is_some_and(|x| x.decal)
    }

    pub fn lighting(&self) -> Vec<u32> {
        self.meshes
            .iter()
            .map(|m| {
                if self.hidden(m) {
                    return LIGHT_NONE;
                }
                let own = self
                    .materials
                    .get(m.material)
                    .is_some_and(|x| x.own_light_map);
                match (own, m.lighting) {
                    (true, _) => LIGHT_NONE,
                    (false, MeshLighting::LightMap) => LIGHT_MAP,
                    (false, MeshLighting::Probes) => LIGHT_PROBES,
                }
            })
            .collect()
    }

    /// The hash of everything that changes the bake: the key of the cache file.
    pub fn hash(&self) -> u128 {
        let mut h = Hasher::new();
        let c = &self.config;
        h.u32(BAKE_VERSION);
        h.f32s(&[
            c.texels_per_metre,
            c.sun_radius,
            c.lamp_radius,
            c.probe_spacing,
            c.indirect,
        ]);
        h.u32s(&[
            c.max_texels,
            c.samples,
            c.bounces,
            c.shadow_samples,
            c.denoise_steps,
        ]);
        h.u32(self.meshes.len() as u32);
        for m in &self.meshes {
            h.u32(m.positions.len() as u32);
            for p in &m.positions {
                h.f32s(p);
            }
            h.u32s(&m.indices);
            h.u32s(&[m.material as u32, m.lighting as u32, m.bake_hidden as u32]);
            h.f32(m.light_map_density);
        }
        h.u32(self.materials.len() as u32);
        for m in &self.materials {
            h.f32s(&m.albedo);
            h.f32s(&m.emissive);
            h.u32s(&[
                m.double_sided as u32,
                m.own_light_map as u32,
                m.decal as u32,
            ]);
        }
        h.u32(self.books.len() as u32);
        for b in &self.books {
            h.f32s(&b.position);
            h.f32s(&b.rotation);
            h.f32s(&b.size);
            h.f32s(&b.color);
        }
        match &self.sun {
            Some(s) => {
                h.u32(1);
                h.f32s(&s.direction);
                h.f32s(&s.color);
                h.f32(s.intensity);
            }
            None => h.u32(0),
        }
        h.u32(self.lamps.len() as u32);
        for l in &self.lamps {
            h.f32s(&l.position);
            h.f32s(&l.color);
            h.f32s(&[l.intensity, l.range]);
            if let crate::LampKind::Spot {
                direction,
                inner_angle,
                outer_angle,
            } = l.kind
            {
                h.f32s(&direction);
                h.f32s(&[inner_angle, outer_angle]);
            }
        }
        h.f32s(&self.sky);
        if let Some(g) = &self.sky_gradient {
            h.f32s(&g.zenith);
            h.f32s(&g.horizon);
            h.f32s(&g.ground);
        }
        h.u32s(
            &self
                .level_materials
                .iter()
                .map(|&m| m as u32)
                .collect::<Vec<_>>(),
        );
        h.u32(self.interior.len() as u32);
        for (a, b) in &self.interior {
            h.f32s(a);
            h.f32s(b);
        }
        h.finish()
    }

    pub fn bounds(&self) -> Aabb {
        let mut b = Aabb::EMPTY;
        for m in &self.meshes {
            for p in &m.positions {
                b.add_point((*p).into());
            }
        }
        for book in &self.books {
            b.union(&Aabb::of_rotated_box(
                book.position.into(),
                book.rotation,
                book.size.into(),
            ));
        }
        b
    }

    /// The grid of the irradiance probes: over the bounds, at most 32,768 probes.
    pub fn probe_grid(&self) -> ProbeLayout {
        let b = self.bounds();
        if b.is_empty() {
            return ProbeLayout::default();
        }
        let size = b.max - b.min;
        let volume = (size.x.max(0.1) * size.y.max(0.1) * size.z.max(0.1)) as f64;
        let spacing = (self.config.probe_spacing.max(0.05) as f64)
            .max((volume / 32768.0).cbrt() * 1.05) as f32;
        let n = |s: f32| ((s / spacing).ceil() as u32 + 1).max(2);
        ProbeLayout {
            origin: b.min.to_array(),
            spacing,
            dims: [n(size.x), n(size.y), n(size.z)],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ProbeLayout {
    pub origin: [f32; 3],
    pub spacing: f32,
    pub dims: [u32; 3],
}

impl ProbeLayout {
    pub fn count(&self) -> usize {
        self.dims.iter().map(|&d| d as usize).product()
    }

    pub fn position(&self, i: usize) -> [f32; 3] {
        let [nx, ny, _] = self.dims.map(|d| d as usize);
        let (x, y, z) = (i % nx, i / nx % ny, i / (nx * ny));
        [
            self.origin[0] + x as f32 * self.spacing,
            self.origin[1] + y as f32 * self.spacing,
            self.origin[2] + z as f32 * self.spacing,
        ]
    }
}

/// The directions of the six values of a probe: +x, -x, +y, -y, +z, -z.
pub(crate) const PROBE_DIRECTIONS: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

/// The sample points of a book in its box (-0.5 to 0.5), with their normals: four on the
/// spine from the tail to the head, the head, the front and the back cover near the spine
/// and the head (the part that shows),
/// and the fore-edge.
pub(crate) const BOOK_POINTS: [([f32; 3], [f32; 3]); BOOK_SAMPLES] = [
    ([0.0, -0.4, 0.5], [0.0, 0.0, 1.0]),
    ([0.0, -0.133_333_33, 0.5], [0.0, 0.0, 1.0]),
    ([0.0, 0.133_333_33, 0.5], [0.0, 0.0, 1.0]),
    ([0.0, 0.4, 0.5], [0.0, 0.0, 1.0]),
    ([0.0, 0.5, 0.3], [0.0, 1.0, 0.0]),
    ([0.5, 0.3, 0.42], [1.0, 0.0, 0.0]),
    ([-0.5, 0.3, 0.42], [-1.0, 0.0, 0.0]),
    ([0.0, 0.0, -0.5], [0.0, 0.0, -1.0]),
];

pub(crate) fn book_point(b: &BookInstance, k: usize) -> ([f32; 3], [f32; 3]) {
    let (local, normal) = BOOK_POINTS[k];
    let p = Vec3::from(b.position)
        + rotate(
            b.rotation,
            Vec3::new(
                local[0] * b.size[0],
                local[1] * b.size[1],
                local[2] * b.size[2],
            ),
        );
    (p.to_array(), rotate(b.rotation, normal.into()).to_array())
}

/// The baked light as plain data: the cache file holds it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BakedData {
    pub width: u32,
    pub height: u32,
    /// RGBA half floats: rgb the diffuse light without the sun (irradiance / π), a the
    /// sun's visibility.
    pub atlas: Vec<u16>,
    /// RGBA half floats, [`BOOK_SAMPLES`] for each book.
    pub books: Vec<u16>,
    pub probes: ProbeLayout,
    /// RGBA half floats, six for each probe: rgb the light from a direction, a the
    /// validity of the probe.
    pub probe_data: Vec<u16>,
    /// The median light of the light-mapped surfaces by area, the sun included: the radiance of a
    /// white diffuse surface (luminance).
    pub level: f32,
    /// Half floats, one for each book: how far the surface under the book reaches in front of
    /// its spine, in metres (0 to 0.032). The contact shadow covers that strip. A book over
    /// the edge of a shelf has the reach 0: no shadow in the air.
    pub contacts: Vec<u16>,
    /// The light level of each box of [`crate::Scene::interior`], as `level` (0: no surface
    /// of the box counts).
    pub room_levels: Vec<f32>,
}

const MAGIC: &[u8; 8] = b"RYNLIGHT";

/// The cache file `light-<hash>.bin` in `dir`. The hash covers the version of the bake
/// ([`BAKE_VERSION`]) and every input that changes the result. [`BakedData::save`] writes a
/// new file beside the old one and renames it, so that a reader never sees half a file.
/// [`BakedData::load`] does not use a file of another version, and the bake thread does not
/// use a file with sizes that do not match the scene. The unwrap runs again on a cache hit
/// (it is deterministic and fast). The bake does not.
pub(crate) fn cache_path(dir: &Path, hash: u128) -> PathBuf {
    dir.join(format!("light-{hash:032x}.bin"))
}

impl BakedData {
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let mut bytes = Vec::with_capacity(64 + 2 * (self.atlas.len() + self.books.len()));
        bytes.extend_from_slice(MAGIC);
        for v in [
            BAKE_VERSION,
            self.width,
            self.height,
            self.books.len() as u32,
            self.probes.dims[0],
            self.probes.dims[1],
            self.probes.dims[2],
        ] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        for v in [
            self.probes.origin[0],
            self.probes.origin[1],
            self.probes.origin[2],
            self.probes.spacing,
            self.level,
        ] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        for part in [&self.atlas, &self.books, &self.probe_data, &self.contacts] {
            bytes.extend_from_slice(&(part.len() as u32).to_le_bytes());
            for v in part.iter() {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
        }
        bytes.extend_from_slice(&(self.room_levels.len() as u32).to_le_bytes());
        for v in &self.room_levels {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Write a new file, then rename it: a reader never sees half a file.
        let tmp = path.with_extension(format!("tmp{}", std::process::id()));
        std::fs::write(&tmp, &bytes)?;
        std::fs::rename(&tmp, path)
    }

    pub fn load(path: &Path) -> Option<BakedData> {
        let bytes = std::fs::read(path).ok()?;
        let mut reader = Cursor::new(&bytes);
        if reader.take(8)? != MAGIC {
            return None;
        }
        let version = reader.le_u32()?;
        if version != BAKE_VERSION {
            return None;
        }
        let width = reader.le_u32()?;
        let height = reader.le_u32()?;
        let _books = reader.le_u32()?;
        let dims = [reader.le_u32()?, reader.le_u32()?, reader.le_u32()?];
        let mut f = [0f32; 5];
        for v in &mut f {
            *v = f32::from_bits(reader.le_u32()?);
        }
        let mut parts = Vec::new();
        for _ in 0..4 {
            let n = reader.le_u32()? as usize;
            let raw = reader.take(2 * n)?;
            parts.push(
                raw.chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect::<Vec<u16>>(),
            );
        }
        let rooms = reader.le_u32()? as usize;
        let mut room_levels = Vec::with_capacity(rooms);
        for _ in 0..rooms {
            room_levels.push(f32::from_bits(reader.le_u32()?));
        }
        let contacts = parts.pop()?;
        let probe_data = parts.pop()?;
        let books = parts.pop()?;
        let atlas = parts.pop()?;
        let texels = (width as usize)
            .checked_mul(height as usize)
            .and_then(|n| n.checked_mul(4))?;
        if atlas.len() != texels {
            return None;
        }
        Some(BakedData {
            width,
            height,
            atlas,
            books,
            probes: ProbeLayout {
                origin: [f[0], f[1], f[2]],
                spacing: f[3],
                dims,
            },
            probe_data,
            level: f[4],
            contacts,
            room_levels,
        })
    }
}

/// The mean linear colour of a texture (a sample of at most about 65,000 pixels).
fn mean_color(t: &crate::Texture) -> [f32; 3] {
    if let Some(c) = &t.compressed {
        return c.mean;
    }
    let n = (t.width as usize * t.height as usize).max(1);
    let step = (n / 65536).max(1);
    let mut sum = [0f64; 3];
    let mut count = 0f64;
    for px in t.rgba.chunks_exact(4).step_by(step) {
        for c in 0..3 {
            let v = px[c] as f32 / 255.0;
            sum[c] += match t.color_space {
                ColorSpace::Srgb => crate::tone_map::srgb_decode(v),
                ColorSpace::Linear => v,
            } as f64;
        }
        count += 1.0;
    }
    sum.map(|s| (s / count.max(1.0)) as f32)
}

/// FNV-1a over 32-bit words in two lanes with different offsets: 128 bits.
struct Hasher {
    a: u64,
    b: u64,
}

impl Hasher {
    fn new() -> Hasher {
        Hasher {
            a: 0xcbf2_9ce4_8422_2325,
            b: 0x6c62_272e_07bb_0142,
        }
    }

    fn u32(&mut self, v: u32) {
        const P: u64 = 0x0000_0100_0000_01b3;
        self.a = (self.a ^ v as u64).wrapping_mul(P);
        self.b = (self.b ^ (v as u64).rotate_left(17) ^ 0x9e37_79b9).wrapping_mul(P);
    }

    fn u32s(&mut self, v: &[u32]) {
        for &x in v {
            self.u32(x);
        }
    }

    fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }

    fn f32s(&mut self, v: &[f32]) {
        for &x in v {
            self.f32(x);
        }
    }

    fn finish(&self) -> u128 {
        (self.a as u128) << 64 | self.b as u128
    }
}

/// A 32-bit float as a 16-bit float (round to nearest even).
pub(crate) fn f32_to_f16(v: f32) -> u16 {
    let x = v.to_bits();
    let sign = ((x >> 16) & 0x8000) as u16;
    let exp = ((x >> 23) & 0xff) as i32;
    let mant = x & 0x007f_ffff;
    if exp == 255 {
        return sign | 0x7c00 | if mant != 0 { 0x200 } else { 0 };
    }
    let e = exp - 127 + 15;
    if e >= 31 {
        return sign | 0x7c00;
    }
    if e <= 0 {
        if e < -10 {
            return sign;
        }
        let m = mant | 0x0080_0000;
        let shift = (14 - e) as u32;
        let half = 1u32 << (shift - 1);
        let rest = m & ((1 << shift) - 1);
        let mut r = m >> shift;
        if rest > half || (rest == half && r & 1 == 1) {
            r += 1;
        }
        return sign | r as u16;
    }
    let h = sign as u32 | (e as u32) << 10 | mant >> 13;
    let rest = mant & 0x1fff;
    let up = rest > 0x1000 || (rest == 0x1000 && h & 1 != 0);
    (h + up as u32) as u16
}

pub(crate) fn f16_to_f32(h: u16) -> f32 {
    let sign = ((h & 0x8000) as u32) << 16;
    let exp = ((h >> 10) & 0x1f) as u32;
    let mant = (h & 0x3ff) as u32;
    let bits = if exp == 0 {
        if mant == 0 {
            sign
        } else {
            let mut e = 0i32;
            let mut m = mant;
            while m & 0x400 == 0 {
                m <<= 1;
                e += 1;
            }
            sign | ((127 - 15 + 1 - e) as u32) << 23 | (m & 0x3ff) << 13
        }
    } else if exp == 31 {
        sign | 0x7f80_0000 | mant << 13
    } else {
        sign | (exp + 127 - 15) << 23 | mant << 13
    };
    f32::from_bits(bits)
}

/// Mixes the light samples of each book (`BOOK_SAMPLES` for each, in the order of `books`)
/// with those of the books beside it on its shelf: half its own, a quarter of each
/// neighbour. A book sample has few rays, and the noise between them made neighbours on one
/// shelf bright and dark at random; real books beside each other get about the same light.
/// A neighbour is the book before or after in the order whose foot stands within 3 cm of the
/// same height and whose centre is at most 2 cm farther than their two half thicknesses.
pub(crate) fn smooth_book_samples(books: &[BookInstance], samples: &mut [[f32; 4]]) {
    let n = BOOK_SAMPLES;
    if samples.len() < books.len() * n {
        return;
    }
    let near = |a: &BookInstance, b: &BookInstance| {
        let foot = |x: &BookInstance| x.position[1] - x.size[1] / 2.0;
        let (dx, dz) = (a.position[0] - b.position[0], a.position[2] - b.position[2]);
        (foot(a) - foot(b)).abs() < 0.03
            && (dx * dx + dz * dz).sqrt() < (a.size[0] + b.size[0]) / 2.0 + 0.02
    };
    let old = samples[..books.len() * n].to_vec();
    for i in 0..books.len() {
        let mut nbrs = Vec::with_capacity(2);
        if i > 0 && near(&books[i], &books[i - 1]) {
            nbrs.push(i - 1);
        }
        if i + 1 < books.len() && near(&books[i], &books[i + 1]) {
            nbrs.push(i + 1);
        }
        let own = 1.0 - 0.25 * nbrs.len() as f32;
        for k in 0..n {
            let mut v = old[i * n + k].map(|x| x * own);
            for &j in &nbrs {
                for c in 0..4 {
                    v[c] += 0.25 * old[j * n + k][c];
                }
            }
            samples[i * n + k] = v;
        }
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mod_huge_atlas_panic_tests.rs"]
mod huge_atlas_panic_tests;
