//! Colours are linear RGB unless a field says otherwise. Lengths are in metres.

#[derive(Clone, Debug, Default)]
pub struct Scene {
    /// Merge the meshes of one material: each mesh is one draw.
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
    pub textures: Vec<Texture>,
    pub books: Vec<BookInstance>,
    pub sun: Option<Sun>,
    pub lamps: Vec<Lamp>,
    pub environment: Environment,
    pub background: [f32; 3],
    /// `None`: `background` from every direction.
    pub sky: Option<Sky>,
    /// (min, max). The light level of the bake counts only the surfaces inside them, so that the
    /// sunlit outer faces of the walls do not darken the exposure. Empty: every surface.
    pub interior: Vec<([f32; 3], [f32; 3])>,
    pub level_materials: Vec<usize>,
    pub reflection_probes: Vec<ReflectionProbe>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReflectionProbe {
    pub capture: [f32; 3],
    /// (min, max) of the walls, the floor, and the ceiling: a reflected ray ends on it.
    pub bounds: ([f32; 3], [f32; 3]),
    /// (min, max) of the surfaces that take this probe. Where boxes overlap, the smaller box wins.
    pub influence: ([f32; 3], [f32; 3]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
    pub ground: [f32; 3],
}

/// The most lamps that light one frame directly.
pub const MAX_LAMPS: usize = 8;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// (0, 0) is the top left of the image.
    pub uvs: Vec<[f32; 2]>,
    /// `None`: the light map uses `uvs`.
    pub light_map_uvs: Option<Vec<[f32; 2]>>,
    /// Baked occlusion: it multiplies the indirect light. With the baked light it is not used.
    pub colors: Option<Vec<[f32; 3]>>,
    /// Counter-clockwise seen from the front.
    pub indices: Vec<u32>,
    pub material: usize,
    pub lighting: MeshLighting,
    pub light_map_density: f32,
    /// Linear, from 0 to 2. `None`: white.
    pub tints: Option<Vec<[f32; 3]>>,
    /// At each vertex: its distance in metres from one corner of its face along the two edges of
    /// the face (a, b), then the lengths of the two edges. `None`: sharp edges.
    pub edges: Option<Vec<[f32; 4]>>,
    /// Not in the bake, and it casts no shadow: for example the glass of a window.
    pub bake_hidden: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MeshLighting {
    #[default]
    LightMap,
    /// For small, detailed objects, where a light map costs many texels. The mesh still casts
    /// shadows and bounces light in the bake.
    Probes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub base_color: [f32; 3],
    pub base_color_texture: Option<usize>,
    pub roughness: f32,
    pub metalness: f32,
    /// Linear, with +y up in the image (the OpenGL convention).
    pub normal_texture: Option<usize>,
    pub normal_scale: f32,
    pub emissive: [f32; 3],
    pub emissive_texture: Option<usize>,
    /// 0 for a surface whose light a lamp of the scene already gives (the glow under a shade).
    pub bake_emission: f32,
    /// Linear RGB, on the second UV set. It replaces the diffuse light of the environment.
    pub light_map: Option<usize>,
    pub light_map_intensity: f32,
    pub double_sided: bool,
    /// Linear, as in glTF: occlusion (R), roughness (G), metalness (B).
    pub orm_texture: Option<usize>,
    /// The cut-out meshes have a pipeline of their own: a `discard` in the shared mesh pipeline
    /// turns off the hidden-surface removal of an Apple GPU for the whole pass.
    pub alpha_cutoff: Option<f32>,
    pub bevel: f32,
    pub variation: f32,
    /// The emissive texture is an equirectangular panorama: x is the azimuth from +x toward +z,
    /// from the left edge, and y starts straight up at the top. `turn` (about +y) and `lift`
    /// (upward) are in radians.
    pub view_panorama: Option<ViewPanorama>,
    /// The largest luminance of a window view at the exposure of the frame. Lower at dusk, so that
    /// the view is a deep blue, not a burnt-out pale one.
    pub view_pull: f32,
    /// The largest luminance of the glow at the exposure of the frame: the shade of a lamp keeps
    /// the falloff of its texture, however far the metering lifts a dark room.
    pub glow_pull: Option<f32>,
    /// The texture coordinates are then metres on a floor.
    pub planks: Option<Planks>,
    /// A decal multiplies the colour under it by mix(1, `base_color`, the red channel of the
    /// base-colour texture).
    pub decal: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewPanorama {
    pub turn: f32,
    pub lift: f32,
}

/// Rows of `width` along v, planks along u, in metres. The textures cover `texture_size`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planks {
    pub width: f32,
    pub min_length: f32,
    pub max_length: f32,
    pub texture_size: f32,
    pub tone: f32,
}

impl Default for Material {
    fn default() -> Self {
        Material {
            base_color: [0.8, 0.8, 0.8],
            base_color_texture: None,
            roughness: 0.8,
            metalness: 0.0,
            normal_texture: None,
            normal_scale: 1.0,
            emissive: [0.0; 3],
            emissive_texture: None,
            bake_emission: 1.0,
            light_map: None,
            light_map_intensity: 1.0,
            double_sided: false,
            orm_texture: None,
            alpha_cutoff: None,
            bevel: 0.0,
            variation: 0.0,
            view_panorama: None,
            view_pull: 1.2,
            glow_pull: None,
            planks: None,
            decal: false,
        }
    }
}

/// RGBA8, rows from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub color_space: ColorSpace,
    /// `rgba` is then empty.
    pub compressed: Option<Compressed>,
}

/// ASTC with blocks of 4 × 4 texels (LDR, sRGB or linear by [`Texture::color_space`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Compressed {
    pub levels: Vec<Vec<u8>>,
    pub mean: [f32; 3],
}

impl Texture {
    pub fn rgba(width: u32, height: u32, rgba: Vec<u8>, color_space: ColorSpace) -> Texture {
        Texture {
            width,
            height,
            rgba,
            color_space,
            compressed: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorSpace {
    Srgb,
    Linear,
}

/// The layout of the GPU buffer. x of the box is the thickness, y the height, z the depth. The
/// spine faces +z, the front cover +x.
/// `style` holds [`SpineStyle::bits`], and `flags` holds [`Marker::bits`]. The renderer owns the
/// bits of [`SpineImageKind::MASK`] in `style` and [`FLAG_NO_PRINT`] in `flags`: the caller leaves
/// them 0.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct BookInstance {
    pub position: [f32; 3],
    /// From 0 (dark) to 1 (none). With the baked light it is not used.
    pub occlusion: f32,
    pub rotation: [f32; 4],
    pub size: [f32; 3],
    pub roughness: f32,
    pub color: [f32; 3],
    pub style: u32,
    pub band_color: [f32; 3],
    pub flags: u32,
    /// (u0, v0, u1, v1) of the title in the atlas; u0 < 0: none. The renderer owns it.
    pub atlas_rect: [f32; 4],
}

impl Default for BookInstance {
    fn default() -> Self {
        BookInstance {
            position: [0.0; 3],
            occlusion: 1.0,
            rotation: [0.0, 0.0, 0.0, 1.0],
            size: [0.03, 0.2, 0.13],
            roughness: 0.6,
            color: [0.5, 0.1, 0.1],
            style: 0,
            band_color: [0.8, 0.7, 0.4],
            flags: 0,
            atlas_rect: [-1.0, -1.0, -1.0, -1.0],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    /// From the scene toward the sun.
    pub direction: [f32; 3],
    pub color: [f32; 3],
    /// The irradiance on a surface that faces the sun: a white diffuse surface reflects `intensity
    /// / π`.
    pub intensity: f32,
    pub shadow: Option<SunShadow>,
}

/// Walls and floors must have a thickness: light leaks at the edge between two flat quads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunShadow {
    pub center: [f32; 3],
    pub radius: f32,
    pub map_size: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub position: [f32; 3],
    pub color: [f32; 3],
    /// The irradiance at 1 m.
    pub intensity: f32,
    pub range: f32,
    pub kind: LampKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LampKind {
    Point,
    /// `inner_angle` and `outer_angle` are half angles in radians.
    Spot {
        direction: [f32; 3],
        inner_angle: f32,
        outer_angle: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Environment {
    pub probe: Option<[f32; 3]>,
    pub intensity: f32,
    pub ambient: [f32; 3],
    pub size: u32,
}

impl Default for Environment {
    fn default() -> Self {
        Environment {
            probe: None,
            intensity: 1.0,
            ambient: [0.0; 3],
            size: 128,
        }
    }
}

impl Mesh {
    /// The front faces along u × v.
    pub fn quad(corner: [f32; 3], u: [f32; 3], v: [f32; 3], material: usize) -> Mesh {
        use crate::math::Vec3;
        let (c, u, v) = (Vec3::from(corner), Vec3::from(u), Vec3::from(v));
        let n = u.cross(v).normalize().to_array();
        Mesh {
            positions: vec![
                c.to_array(),
                (c + u).to_array(),
                (c + u + v).to_array(),
                (c + v).to_array(),
            ],
            normals: vec![n; 4],
            uvs: vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            light_map_uvs: None,
            colors: None,
            indices: vec![0, 1, 2, 0, 2, 3],
            material,
            ..Mesh::default()
        }
    }

    pub fn cuboid(center: [f32; 3], size: [f32; 3], material: usize) -> Mesh {
        let [cx, cy, cz] = center;
        let [hx, hy, hz] = size.map(|s| s * 0.5);
        let (x0, x1, y0, y1, z0, z1) = (cx - hx, cx + hx, cy - hy, cy + hy, cz - hz, cz + hz);
        let (sx, sy, sz) = (size[0], size[1], size[2]);
        let faces = [
            Mesh::quad([x0, y0, z1], [sx, 0.0, 0.0], [0.0, sy, 0.0], material),
            Mesh::quad([x1, y0, z0], [-sx, 0.0, 0.0], [0.0, sy, 0.0], material),
            Mesh::quad([x1, y0, z1], [0.0, 0.0, -sz], [0.0, sy, 0.0], material),
            Mesh::quad([x0, y0, z0], [0.0, 0.0, sz], [0.0, sy, 0.0], material),
            Mesh::quad([x0, y1, z1], [sx, 0.0, 0.0], [0.0, 0.0, -sz], material),
            Mesh::quad([x0, y0, z0], [sx, 0.0, 0.0], [0.0, 0.0, sz], material),
        ];
        let mut mesh = Mesh {
            material,
            ..Mesh::default()
        };
        for face in &faces {
            mesh.append(face);
        }
        mesh
    }

    pub fn append(&mut self, other: &Mesh) {
        let base = self.positions.len() as u32;
        let n = other.positions.len();
        let old = self.positions.len();
        self.positions.extend_from_slice(&other.positions);
        self.normals.extend_from_slice(&other.normals);
        let uvs = |m: &Mesh, len: usize| {
            if m.uvs.is_empty() {
                vec![[0.0; 2]; len]
            } else {
                m.uvs.clone()
            }
        };
        if !(self.uvs.is_empty() && other.uvs.is_empty()) {
            let mut mine = uvs(self, old);
            mine.extend(uvs(other, n));
            self.uvs = mine;
        }
        if self.light_map_uvs.is_some() || other.light_map_uvs.is_some() {
            let mut mine = self.light_map_uvs.take().unwrap_or_else(|| uvs(self, old));
            mine.extend(other.light_map_uvs.clone().unwrap_or_else(|| uvs(other, n)));
            self.light_map_uvs = Some(mine);
        }
        if self.colors.is_some() || other.colors.is_some() {
            let mut mine = self.colors.take().unwrap_or_else(|| vec![[1.0; 3]; old]);
            mine.extend(other.colors.clone().unwrap_or_else(|| vec![[1.0; 3]; n]));
            self.colors = Some(mine);
        }
        if self.tints.is_some() || other.tints.is_some() {
            let mut mine = self.tints.take().unwrap_or_else(|| vec![[1.0; 3]; old]);
            mine.extend(other.tints.clone().unwrap_or_else(|| vec![[1.0; 3]; n]));
            self.tints = Some(mine);
        }
        if self.edges.is_some() || other.edges.is_some() {
            let mut mine = self.edges.take().unwrap_or_else(|| vec![[0.0; 4]; old]);
            mine.extend(other.edges.clone().unwrap_or_else(|| vec![[0.0; 4]; n]));
            self.edges = Some(mine);
        }
        self.indices.extend(other.indices.iter().map(|i| i + base));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bands {
    #[default]
    None = 0,
    Lines = 1,
    Head = 2,
    HeadTail = 3,
    Raised = 4,
    Tail = 5,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CoverMaterial {
    #[default]
    Paper = 0,
    Cloth = 1,
    Leather = 2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ink {
    #[default]
    Band = 0,
    Light = 1,
    Dark = 2,
    Gold = 3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Typeface {
    #[default]
    Serif = 0,
    SerifBold = 1,
    Sans = 2,
    SerifLight = 3,
}

/// The macros `STYLE_*` of `shaders/scene.metal` read the bits of [`SpineStyle::bits`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpineStyle {
    pub bands: Bands,
    pub material: CoverMaterial,
    pub hardcover: bool,
    pub jacket: bool,
    pub foil: bool,
    pub ink: Ink,
    pub typeface: Typeface,
    pub caps: bool,
    pub flat_back: bool,
    pub wear: u8,
    pub fade: u8,
    pub seed: u8,
}

impl SpineStyle {
    pub fn bits(&self) -> u32 {
        (self.bands as u32)
            | (self.material as u32) << 4
            | (self.hardcover as u32) << 6
            | (self.jacket as u32) << 7
            | (self.foil as u32) << 8
            | (self.ink as u32) << 9
            | (self.typeface as u32) << 11
            | (self.caps as u32) << 13
            | (self.flat_back as u32) << 14
            | (self.wear.min(15) as u32) << 16
            | (self.fade.min(15) as u32) << 20
            | (self.seed as u32) << 24
    }

    pub fn from_bits(bits: u32) -> SpineStyle {
        SpineStyle {
            bands: match bits & 7 {
                1 => Bands::Lines,
                2 => Bands::Head,
                3 => Bands::HeadTail,
                4 => Bands::Raised,
                5 => Bands::Tail,
                _ => Bands::None,
            },
            material: match (bits >> 4) & 3 {
                1 => CoverMaterial::Cloth,
                2 => CoverMaterial::Leather,
                _ => CoverMaterial::Paper,
            },
            hardcover: bits >> 6 & 1 != 0,
            jacket: bits >> 7 & 1 != 0,
            foil: bits >> 8 & 1 != 0,
            ink: match (bits >> 9) & 3 {
                1 => Ink::Light,
                2 => Ink::Dark,
                3 => Ink::Gold,
                _ => Ink::Band,
            },
            typeface: match (bits >> 11) & 3 {
                1 => Typeface::SerifBold,
                2 => Typeface::Sans,
                3 => Typeface::SerifLight,
                _ => Typeface::Serif,
            },
            caps: bits >> 13 & 1 != 0,
            flat_back: bits >> 14 & 1 != 0,
            wear: (bits >> 16 & 15) as u8,
            fade: (bits >> 20 & 15) as u8,
            seed: (bits >> 24) as u8,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Marker {
    #[default]
    None,
    /// `lead` is the length in metres that lies on the shelf in front of the spine before the
    /// ribbon hangs: 0 for a book that stands forward, a little more than the inset for a book in
    /// line. At most 0.255.
    Ribbon {
        progress: f32,
        lead: f32,
    },
    AccentSlip,
    PaperSlip,
}

impl Marker {
    pub fn bits(&self) -> u32 {
        match *self {
            Marker::None => 0,
            Marker::Ribbon { progress, lead } => {
                let p = (progress.clamp(0.0, 1.0) * 255.0).round() as u32;
                let l = (lead.clamp(0.0, 0.255) * 1000.0).round() as u32;
                1 | p << 8 | l << 16
            }
            Marker::AccentSlip => 2,
            Marker::PaperSlip => 3,
        }
    }

    pub fn from_bits(bits: u32) -> Marker {
        match bits & 3 {
            1 => Marker::Ribbon {
                progress: (bits >> 8 & 255) as f32 / 255.0,
                lead: (bits >> 16 & 255) as f32 / 1000.0,
            },
            2 => Marker::AccentSlip,
            3 => Marker::PaperSlip,
            _ => Marker::None,
        }
    }

    pub fn bits_with_room(&self, room: f32) -> u32 {
        match self {
            Marker::AccentSlip | Marker::PaperSlip => {
                let mm = (room * 1000.0).round().clamp(1.0, 255.0) as u32;
                self.bits() | mm << 24
            }
            _ => self.bits(),
        }
    }

    pub fn slip_room(bits: u32) -> Option<f32> {
        let mm = bits >> 24;
        (bits & 2 != 0 && mm > 0).then(|| mm as f32 / 1000.0)
    }

    pub fn ribbon_length(progress: f32) -> f32 {
        0.012 + 0.045 * progress.clamp(0.0, 1.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpineText {
    pub title: String,
    pub surname: String,
    pub author: String,
    pub series_number: Option<String>,
    pub direction: SpineDirection,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpineDirection {
    #[default]
    TopToBottom,
    /// The number in the series, a title across the spine, and the mark of the imprint keep their
    /// places and stand upright.
    BottomToTop,
    Upright,
    Blank,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpineImageKind {
    Ground,
    Printed,
}

impl SpineImageKind {
    /// [`SpineStyle::bits`] leaves these bits 0. The renderer sets them when the image of a book
    /// arrives.
    pub const MASK: u32 = 1 << 3 | 1 << 15;

    pub fn bits(kind: Option<SpineImageKind>) -> u32 {
        match kind {
            None => 0,
            Some(SpineImageKind::Ground) => 1 << 3,
            Some(SpineImageKind::Printed) => 1 << 15,
        }
    }

    pub fn from_bits(style: u32) -> Option<SpineImageKind> {
        match style & SpineImageKind::MASK {
            0x8 => Some(SpineImageKind::Ground),
            0x8000 => Some(SpineImageKind::Printed),
            _ => None,
        }
    }
}

/// A bit of [`BookInstance::flags`] that the renderer sets for [`SpineDirection::Blank`]: a far
/// spine gets no print blocks.
pub const FLAG_NO_PRINT: u32 = 1 << 2;

#[derive(Clone, Debug, PartialEq)]
pub struct SpineImage {
    pub kind: SpineImageKind,
    pub image: Texture,
    pub ink: [f32; 3],
    pub panel: Option<[f32; 3]>,
}

/// The worker thread of the spines calls it, never the thread of the frames.
pub trait SpineImages: Send + Sync {
    /// In the order of `books`. `None`: the book keeps the spine of its style.
    fn images(&self, books: &[u32]) -> Vec<Option<SpineImage>>;
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;

/// The instanced draws hide a moved book, and a draw of its own shows it: the book buffer does not
/// change, so a frame in flight never reads a half-written buffer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovedBook {
    pub index: u32,
    pub instance: BookInstance,
    /// From 0 (on the shelf) to 1 (in the hand). The depth of a book in the hand goes toward the
    /// near plane, so that it still shows when the user stands against a bay.
    pub hand: f32,
    /// From the book to the point where its light is sampled, in the open: inside a bay, the
    /// irradiance probes are invalid and the bay shades the sun.
    pub light_shift: [f32; 3],
    /// In radians; 0 is closed. With nothing read, a little more than π lets the fore-edge of the
    /// board rest on the table.
    pub open: f32,
    /// The strength (0 to 1) of the contact shadow on the surface; 0 for a book in the air.
    pub lying: f32,
    /// Draws the first printed page on the worker thread. Set it from the first frame of the read,
    /// so that the page is ready when the cover opens.
    pub pages: bool,
    /// From 0 to 1. The renderer uses it only when the texture of the pages of the reader is ready,
    /// so that the shape and the pages change together.
    pub share: f32,
}

impl MovedBook {
    pub fn new(index: u32, instance: BookInstance) -> MovedBook {
        MovedBook {
            index,
            instance,
            hand: 0.0,
            light_shift: [0.0; 3],
            open: 0.0,
            lying: 0.0,
            pages: false,
            share: 0.0,
        }
    }

    pub fn in_hand(self, hand: f32, light_shift: [f32; 3]) -> MovedBook {
        MovedBook {
            hand: hand.clamp(0.0, 1.0),
            light_shift,
            ..self
        }
    }

    pub fn opened(self, open: f32, lying: f32) -> MovedBook {
        MovedBook {
            open,
            lying: lying.clamp(0.0, 1.0),
            pages: true,
            ..self
        }
    }

    pub fn at_share(self, share: f32) -> MovedBook {
        MovedBook {
            share: if share.is_finite() {
                share.clamp(0.0, 1.0)
            } else {
                0.0
            },
            ..self
        }
    }
}
