//! The scene description: plain data that the scene logic fills and the renderer reads and
//! uploads once, in `Renderer::new` (docs/engine/render3d.md, "The scene description").
//!
//! Colours are linear RGB, not sRGB, unless a field says otherwise. Lengths are in metres.

#[derive(Clone, Debug, Default)]
pub struct Scene {
    /// Static meshes. Merge the meshes of one material into one mesh: each mesh is one draw.
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
    pub textures: Vec<Texture>,
    pub books: Vec<BookInstance>,
    pub sun: Option<Sun>,
    /// Point and spot lamps, any number. The bake uses all; each frame lights the books and
    /// the meshes directly with the [`MAX_LAMPS`] that matter most for its camera
    /// (docs/engine/render3d.md, "Lamps").
    pub lamps: Vec<Lamp>,
    pub environment: Environment,
    /// The colour where nothing is drawn, in linear HDR values. Without [`Scene::sky`], it
    /// is also the light of the sky in the bake.
    pub background: [f32; 3],
    /// The light of the sky in the bake, by the direction of a ray that leaves the scene.
    /// `None`: `background` from every direction.
    pub sky: Option<Sky>,
    /// The boxes (min, max) of the rooms. The light level of the bake
    /// ([`crate::Renderer::light_level`]) counts only the surfaces inside them, so that the
    /// sunlit outer faces of the walls do not darken the exposure. Empty: every surface.
    pub interior: Vec<([f32; 3], [f32; 3])>,
    /// The materials whose surfaces the light level counts, for example the walls: a camera
    /// exposes for the walls of a room. Empty: every material.
    pub level_materials: Vec<usize>,
    /// The reflection probes of the rooms (docs/engine/render3d.md, "Reflection probes"): the
    /// meshes reflect the room they stand in, with the baked light. Empty: every mesh
    /// reflects the one probe of [`Scene::environment`].
    pub reflection_probes: Vec<ReflectionProbe>,
}

/// A reflection probe of one room or one part of a long room: the renderer draws the room
/// from `capture` into a cube map, with the baked light, and a surface inside `influence`
/// reflects it, corrected for the parallax of the walls of `bounds`. The method is the
/// parallax-corrected cube map of Lagarde and Zanuttini ("Local image-based lighting with
/// parallax-corrected cubemaps", 2012). One environment probe shows the reflections of one
/// point: in the grand hall, the floor of a room far from that point reflects another room,
/// and the ratio of the baked light to the light of the probe (`shade_one` in
/// `shaders/common.h`) removes most of that reflection. The shader darkens the specular light
/// of a reflection probe by the same ratio. The cube maps are one cube array, one slice of 6
/// faces for each probe, with one mip for each roughness (the GGX filter of the environment).
///
/// The renderer draws the probes after the bake: a frame in a window draws one probe
/// (`REFL_PER_FRAME`), the nearest to the camera first, and an offscreen render draws all
/// of them at once. These frames feed the adaptive quality as all other frames. A probe
/// leaves out the emissive meshes other than the windows (the lit shades and bulbs). A
/// smooth mesh with the baked light (or a window) takes the probe of the cell of a point in
/// front of its surface (`local_reflection` in `shaders/common.h`). A rough surface (plaster,
/// fabric), a book, and a point without a drawn probe take the environment probe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReflectionProbe {
    pub capture: [f32; 3],
    /// The box (min, max) of the walls, the floor, and the ceiling that the cube map shows:
    /// a reflected ray ends on it.
    pub bounds: ([f32; 3], [f32; 3]),
    /// The box (min, max) of the surfaces that take this probe. Where boxes overlap, the
    /// smaller box wins.
    pub influence: ([f32; 3], [f32; 3]),
}

/// The radiance of the sky by direction, for the bake: from `zenith` straight up to
/// `horizon`, and below the horizon to `ground` (the light that the ground outside reflects).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
    pub ground: [f32; 3],
}

/// The most lamps that light one frame directly.
pub const MAX_LAMPS: usize = 8;

/// A static triangle mesh of one material. All vertex arrays have the length of
/// `positions`.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Texture coordinates of the base colour, normal, and emissive maps. (0, 0) is the top
    /// left of the image. Empty: all zero.
    pub uvs: Vec<[f32; 2]>,
    /// Texture coordinates of the light map. `None`: the light map uses `uvs`.
    pub light_map_uvs: Option<Vec<[f32; 2]>>,
    /// Baked occlusion as a colour that multiplies the indirect light (white: none). With the
    /// baked light it is not used: the bake has it.
    pub colors: Option<Vec<[f32; 3]>>,
    /// Triangles, counter-clockwise seen from the front.
    pub indices: Vec<u32>,
    pub material: usize,
    /// How the baked light reaches the mesh (docs/engine/render3d.md, "Baked light").
    pub lighting: MeshLighting,
    /// The texels per metre of the light map of this mesh. 0: the default of
    /// [`crate::LightBake::texels_per_metre`].
    pub light_map_density: f32,
    /// A colour that multiplies the base colour at each vertex (linear, from 0 to 2), for
    /// example the tone of each board. One material then serves many boards of a slightly
    /// different tone: one draw, not one draw for each tone. The bake uses the tint too.
    /// `None`: white.
    pub tints: Option<Vec<[f32; 3]>>,
    /// The rounded edges of the faces (docs/engine/render3d.md, "Bevelled edges"): at each vertex,
    /// its distance in metres from one corner of its face along the two edges of the face
    /// (a, b), and the lengths of the two edges. The normal turns toward an edge within
    /// [`Material::bevel`] of it. `None`: sharp edges.
    pub edges: Option<Vec<[f32; 4]>>,
    /// The bake does not see the mesh, and it casts no shadow: for example the glass of a
    /// window, which the light of the sky passes. The mesh gets no baked light.
    pub bake_hidden: bool,
}

/// How a static mesh gets its baked light (docs/engine/render3d.md, "Baked light").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MeshLighting {
    /// A light map: the renderer unwraps the mesh and bakes the light of each texel. For
    /// architecture and furniture: walls, floors, bays, tables.
    #[default]
    LightMap,
    /// The irradiance probes. For small, detailed objects (plants, ceramics) where a light
    /// map costs many texels. The mesh still casts shadows and bounces light in the bake.
    Probes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub base_color: [f32; 3],
    /// An sRGB texture that multiplies `base_color`.
    pub base_color_texture: Option<usize>,
    pub roughness: f32,
    pub metalness: f32,
    /// A tangent-space normal map (linear, +y up in the image: OpenGL convention).
    pub normal_texture: Option<usize>,
    pub normal_scale: f32,
    /// Emitted light in linear HDR values.
    pub emissive: [f32; 3],
    /// An sRGB texture that multiplies `emissive`.
    pub emissive_texture: Option<usize>,
    /// The factor of the emission in the light bake (docs/engine/render3d.md, "Baked light"): 0 for
    /// a surface that only shows a light whose light a lamp of the scene already gives (the
    /// glow under a shade), 1 for a surface that lights the room itself (a lit linen shade).
    pub bake_emission: f32,
    /// Baked indirect light (linear RGB), on the second UV set. It replaces the diffuse
    /// light of the environment.
    pub light_map: Option<usize>,
    pub light_map_intensity: f32,
    /// Draw the back faces too, with the normal turned to the viewer.
    pub double_sided: bool,
    /// A linear texture of occlusion (R), roughness (G), and metalness (B), as in glTF: the
    /// roughness and the metalness multiply `roughness` and `metalness`, the occlusion
    /// multiplies the indirect light.
    pub orm_texture: Option<usize>,
    /// Fragments whose base-colour alpha is below this value are not drawn (leaves). The
    /// cut-out meshes draw after all other opaque meshes, in a pipeline of their own: a
    /// `discard` in the shared mesh pipeline turns off the hidden-surface removal of an
    /// Apple GPU for the whole pass.
    pub alpha_cutoff: Option<f32>,
    /// The radius in metres of the rounded edges of meshes with [`Mesh::edges`]. Where the
    /// rounding is narrower than a pixel, it widens to 1.5 pixels and fades with the square
    /// of its share of that width. The bevel uses the tangent frame of the normal map (from
    /// the screen-space derivatives).
    pub bevel: f32,
    /// Large-scale variation of the surface (docs/engine/render3d.md, "Variation"): the base colour
    /// and the roughness change by a noise over metres and over centimetres in world space,
    /// so that no two parts of a wall or a floor look the same: a value noise on the plane
    /// of the surface. The bake does not see the variation. 0: none; 0.1 is subtle.
    pub variation: f32,
    /// The emissive texture is an equirectangular panorama (x: the azimuth from +x toward
    /// +z, from the left edge; y: from straight up at the top), looked up by the direction
    /// from the camera, turned by `turn` radians about +y and raised by `lift` radians: the
    /// far view out of a window. Haze: the view moves toward a pale blue, the air between
    /// the window and the far view.
    pub view_panorama: Option<ViewPanorama>,
    /// The largest luminance of a window view at the exposure of the frame (the window
    /// pull): 1.2 by day; lower at dusk, so that the view
    /// is a deep blue, not a burnt-out pale one.
    pub view_pull: f32,
    /// The largest luminance of the glow (`emissive`, without its texture) at the exposure of
    /// the frame: the shade of a lamp keeps the falloff of its texture, however far the
    /// metering lifts a dark room. None: the glow as it is.
    pub glow_pull: Option<f32>,
    /// The texture coordinates are metres on a floor, and the floor is laid in planks
    /// (docs/engine/render3d.md, "Planks").
    pub planks: Option<Planks>,
    /// A decal (docs/engine/render3d.md, "Decals"): drawn after the opaque surfaces, it multiplies
    /// the colour under it by mix(1, `base_color`, the red channel of the base-colour
    /// texture). For contact shadows. The bake does not see it. A decal draws after the
    /// opaque meshes and the cut-out meshes, with the depth test on and no depth write. The
    /// shadow pass does not draw it.
    pub decal: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewPanorama {
    pub turn: f32,
    /// The view shows the panorama this many radians higher than the direction from the
    /// camera: a window that looks out over the trees to the sky above them.
    pub lift: f32,
}

/// A floor of planks: rows of `width` along the texture coordinate v, planks of a random
/// length from `min_length` to `max_length` along u. Each plank takes its own part of the
/// base-colour, normal, and ORM textures (which cover `texture_size` metres), its own tone, and
/// its own roughness, and a fine groove separates the planks. The groove is wider far away,
/// so that it does not alias.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planks {
    pub width: f32,
    pub min_length: f32,
    pub max_length: f32,
    pub texture_size: f32,
    /// The spread of the tone of the planks, for example 0.15 for ±15 %.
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

/// An RGBA8 image, rows from the top. The renderer makes its mipmaps.
#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub color_space: ColorSpace,
    /// The image compressed for the GPU, with all its mipmaps: `rgba` is then empty.
    pub compressed: Option<Compressed>,
}

/// A texture in ASTC with blocks of 4 × 4 texels (LDR, sRGB or linear by
/// [`Texture::color_space`]), as Apple GPUs sample it directly:
/// a quarter of the memory of RGBA8.
#[derive(Clone, Debug, PartialEq)]
pub struct Compressed {
    /// Level 0 first: the blocks of each mip level, rows from the top, 16 bytes a block.
    pub levels: Vec<Vec<u8>>,
    /// The mean linear colour of the image, for the albedo of the bake.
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
    /// Colour images: base colour and emissive maps.
    Srgb,
    /// Data: normal maps and light maps.
    Linear,
}

/// One book: a box of `size` around `position`, turned by `rotation`. The layout matches
/// the GPU buffer, so the renderer uploads the slice as it is.
///
/// The axes of the box: x is the thickness, y the height, z the depth. The spine faces +z,
/// the front cover +x.
///
/// [`SpineStyle::bits`] packs the look of the spine into `style`, and [`Marker::bits`] packs
/// the marker into `flags`; the shaders read the same bits. The renderer owns the bits of
/// [`SpineImageKind::MASK`] in `style` and [`FLAG_NO_PRINT`] in `flags`: the caller leaves
/// them 0.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct BookInstance {
    pub position: [f32; 3],
    /// Baked occlusion of the indirect light, from 0 (dark) to 1 (none). With the baked light
    /// it is not used: the bake has it. The fine occlusion of the book shader (the contact
    /// shadow, the recess of the pages, the joint) stays.
    pub occlusion: f32,
    /// A unit quaternion (x, y, z, w).
    pub rotation: [f32; 4],
    pub size: [f32; 3],
    pub roughness: f32,
    pub color: [f32; 3],
    /// The look of the spine: [`SpineStyle::bits`]. 0: a plain paperback.
    pub style: u32,
    /// The colour of the bands, and of the title if the ink is [`Ink::Band`].
    pub band_color: [f32; 3],
    /// The marker of the book: [`Marker::bits`]. 0: none.
    pub flags: u32,
    /// The rectangle of the spine title in the atlas: (u0, v0, u1, v1). u0 < 0: none. The
    /// renderer owns it: [`crate::Renderer::new`] clears it, and the atlas sets it on the GPU.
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
    /// The direction from the scene toward the sun.
    pub direction: [f32; 3],
    pub color: [f32; 3],
    /// Irradiance on a surface that faces the sun: a white diffuse surface reflects
    /// `intensity / π`.
    pub intensity: f32,
    /// The shadow map. `None`: the sun casts no shadows.
    pub shadow: Option<SunShadow>,
}

/// The region and the resolution of the shadow map of the sun: an orthographic projection
/// that covers the sphere of `center` and `radius`. The renderer draws the shadow map only in
/// the first frame, after `Renderer::relight`, at the end of a bake in an offscreen render,
/// and after `Renderer::update_books` gives a book a new position, rotation, or size. The
/// shadow pass draws all meshes and all books, with both faces. Walls and floors must have a
/// thickness: light leaks at the edge between two flat quads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunShadow {
    pub center: [f32; 3],
    /// The radius of the region (a sphere around `center`).
    pub radius: f32,
    /// The size of the square shadow map in texels.
    pub map_size: u32,
}

/// A lamp for dusk: a point light or a spot light, without shadows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub position: [f32; 3],
    pub color: [f32; 3],
    /// Luminous intensity: the irradiance at 1 m.
    pub intensity: f32,
    pub range: f32,
    pub kind: LampKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LampKind {
    Point,
    /// A cone along `direction`. Full light inside `inner_angle`, none outside
    /// `outer_angle` (half angles, radians).
    Spot {
        direction: [f32; 3],
        inner_angle: f32,
        outer_angle: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Environment {
    /// The point from which the renderer draws the environment cube map, once. `None`: no
    /// cube map; the indirect light is `ambient`. In the first frame the renderer draws the
    /// scene into the six faces of a cube map, lit by the sun, its shadows, the lamps, and
    /// the flat `ambient` light. It filters the cube map into a prefiltered cube map (one mip
    /// for each roughness, with GGX samples) and an irradiance cube map (the cosine-weighted
    /// mean over the hemisphere). With the baked light, the renderer draws it again after the
    /// bake, one cube face a frame, into new cube maps, which replace the old ones when they
    /// are done.
    pub probe: Option<[f32; 3]>,
    pub intensity: f32,
    /// Flat indirect light: without a probe, and while the renderer draws the cube map.
    pub ambient: [f32; 3],
    /// The size of a face of the cube map in texels.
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
    /// A flat quad with one corner at `corner` and the edges `u` and `v`. Its front faces
    /// along u × v. The texture coordinates run from (0, 0) at `corner + v` (the top left,
    /// seen from the front, with v up) to (1, 1) at `corner + u`.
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
            Mesh::quad([x0, y0, z1], [sx, 0.0, 0.0], [0.0, sy, 0.0], material), // +z
            Mesh::quad([x1, y0, z0], [-sx, 0.0, 0.0], [0.0, sy, 0.0], material), // -z
            Mesh::quad([x1, y0, z1], [0.0, 0.0, -sz], [0.0, sy, 0.0], material), // +x
            Mesh::quad([x0, y0, z0], [0.0, 0.0, sz], [0.0, sy, 0.0], material), // -x
            Mesh::quad([x0, y1, z1], [sx, 0.0, 0.0], [0.0, 0.0, -sz], material), // +y
            Mesh::quad([x0, y0, z0], [sx, 0.0, 0.0], [0.0, 0.0, sz], material), // -y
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

    /// Adds the triangles of `other` to this mesh. The material stays this mesh's.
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

/// The bands of a spine: strips in [`BookInstance::band_color`] (docs/engine/render3d.md, "The
/// spine").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bands {
    #[default]
    None = 0,
    /// Two thin lines near the head and two near the tail.
    Lines = 1,
    /// One block at the head.
    Head = 2,
    /// One block at the head and one at the tail.
    HeadTail = 3,
    /// Five raised bands with foil lines, as on a leather binding.
    Raised = 4,
    /// One block at the tail.
    Tail = 5,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CoverMaterial {
    /// Printed card or paper: a paperback, or a dust jacket.
    #[default]
    Paper = 0,
    Cloth = 1,
    Leather = 2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ink {
    /// [`BookInstance::band_color`].
    #[default]
    Band = 0,
    /// A warm off-white.
    Light = 1,
    /// A near black.
    Dark = 2,
    Gold = 3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Typeface {
    /// A serif, semibold (Literata).
    #[default]
    Serif = 0,
    SerifBold = 1,
    /// A sans serif, semibold (Geist).
    Sans = 2,
    /// A serif, regular.
    SerifLight = 3,
}

/// The look of a spine. [`SpineStyle::bits`] packs it into [`BookInstance::style`]; the
/// layout of the bits is in `SpineStyle::bits` and in the macros `STYLE_*` of
/// `shaders/scene.metal`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpineStyle {
    pub bands: Bands,
    pub material: CoverMaterial,
    /// Hard boards that overhang the page block, and a rounded spine.
    pub hardcover: bool,
    /// A glossy paper jacket over the boards.
    pub jacket: bool,
    /// The bands are metallic foil.
    pub foil: bool,
    pub ink: Ink,
    pub typeface: Typeface,
    pub caps: bool,
    /// A hardcover with a flat back: a square spine with rounded corners instead of a
    /// round one.
    pub flat_back: bool,
    /// Wear from 0 (new) to 15: rubbed edges, frayed head and tail, reading creases.
    pub wear: u8,
    /// Sun fading toward the head from 0 (none) to 15.
    pub fade: u8,
    /// A random value that varies the grain, the page tone, the slip, and the layout of the
    /// title.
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

/// The marker of a book (docs/library/3d.md, "Markers"). [`Marker::bits`] packs it into
/// [`BookInstance::flags`]. The caller places the book: a book being read stands 4 cm
/// forward, so that its ribbon hangs in front of the shelf edge. The renderer draws the
/// marker in the frame of the book (`marker_box` in `shaders/scene.metal`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Marker {
    #[default]
    None,
    /// A ribbon that comes out under the spine and hangs down. Below the book it is
    /// 1.2 cm + 4.5 cm × `progress` long. `lead` is the length that lies on the shelf in
    /// front of the spine before the ribbon hangs: 0 for a book that stands forward, a little
    /// more than the inset for a book in line. At most 0.255 m.
    Ribbon { progress: f32, lead: f32 },
    /// A paper slip in the accent colour ([`crate::Renderer::set_accent`]) that sticks out of
    /// the head: Next up.
    AccentSlip,
    /// A plain paper slip that sticks out of the head: To read.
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

    /// The bits of a slip with the room above the head of its book (metres): the slip sticks
    /// out at most that far less 4 mm, so that it never passes through the shelf above. A
    /// ribbon or no marker ignores the room.
    pub fn bits_with_room(&self, room: f32) -> u32 {
        match self {
            Marker::AccentSlip | Marker::PaperSlip => {
                let mm = (room * 1000.0).round().clamp(1.0, 255.0) as u32;
                self.bits() | mm << 24
            }
            _ => self.bits(),
        }
    }

    /// The room above the head of the book of a slip (see [`Marker::bits_with_room`]), or
    /// `None` if the bits give none.
    pub fn slip_room(bits: u32) -> Option<f32> {
        let mm = bits >> 24;
        (bits & 2 != 0 && mm > 0).then(|| mm as f32 / 1000.0)
    }

    /// The length of the ribbon below the book, in metres.
    pub fn ribbon_length(progress: f32) -> f32 {
        0.012 + 0.045 * progress.clamp(0.0, 1.0)
    }
}

/// The text on the spine of one book. The renderer draws it into the spine-title atlas
/// when the book is near the camera.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpineText {
    pub title: String,
    /// The surname of the first author: the spine shows it.
    pub surname: String,
    /// The full name of the author: the plain cover shows it. Empty: the surname.
    pub author: String,
    pub series_number: Option<String>,
    /// How the text runs on the spine. [`SpineDirection::Blank`]: the spine shows no
    /// text; the plain cover and the made-up title page still show the title.
    pub direction: SpineDirection,
}

/// How the text of a spine runs (`docs/library/3d.md`, "Real covers and spines").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpineDirection {
    /// From the head to the tail, with the tops of the letters toward the front cover
    /// (English and most languages).
    #[default]
    TopToBottom,
    /// From the tail to the head, with the tops of the letters toward the back cover (a
    /// part of the books in German, French, and other languages of mainland Europe): the
    /// half turn of the drawing of `TopToBottom`. The number in the series, a title across
    /// the spine (the stacked arrangement), and the mark of the imprint keep their places
    /// and stand upright.
    BottomToTop,
    /// Vertical, from the head to the tail, with upright letters (Japanese and Chinese),
    /// each in a square cell. The title shrinks before it loses letters at its end. Spaces
    /// are left out.
    Upright,
    /// No text on the spine (a thin book): no title, no surname, no number in the series,
    /// and no mark. The plain cover and the made-up title page keep the title. The far
    /// spine gets no print blocks ([`FLAG_NO_PRINT`]).
    Blank,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpineImageKind {
    /// The ground of the spine: the renderer draws the title over it in [`SpineImage::ink`].
    Ground,
    /// A picture of a printed spine: the whole look of the spine, with no title, no bands,
    /// and no print over it.
    Printed,
}

impl SpineImageKind {
    /// The bits of the kind in [`BookInstance::style`]: bit 3 (a ground) and bit 15 (a
    /// printed image) (docs/engine/render3d.md, "The instance bits"). The renderer sets them when
    /// the image of a book arrives; [`SpineStyle::bits`] leaves them 0.
    pub const MASK: u32 = 1 << 3 | 1 << 15;

    /// The bits of `kind` in [`BookInstance::style`]. `None`: no image (0).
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

/// A bit of [`BookInstance::flags`] that the renderer sets for a book whose spine shows no
/// text ([`SpineDirection::Blank`]): a far spine gets no print blocks (docs/engine/render3d.md,
/// "The instance bits"). The renderer sets it on the GPU from the spine texts.
pub const FLAG_NO_PRINT: u32 = 1 << 2;

/// The spine image of one book (the atlas: the module doc of `src/atlas.rs`): a scan
/// or a photograph of its real spine, or a ground made from its cover (`docs/library/3d.md`,
/// "Real covers and spines").
#[derive(Clone, Debug, PartialEq)]
pub struct SpineImage {
    pub kind: SpineImageKind,
    /// The image: RGBA8 sRGB, rows from the head of the spine. The renderer scales it to
    /// the slot of the atlas.
    pub image: Texture,
    /// The colour of the title over a ground, linear RGB.
    pub ink: [f32; 3],
    /// The colour of the panel behind the title over a busy ground, linear RGB. `None`:
    /// no panel.
    pub panel: Option<[f32; 3]>,
}

/// A source of spine images ([`crate::Renderer::set_spine_images`]). The worker thread of
/// the spines calls it, never the thread of the frames.
pub trait SpineImages: Send + Sync {
    /// The spine image of each book index of `books`, in the same order. `None`: the book
    /// has no image and keeps the spine of its style.
    fn images(&self, books: &[u32]) -> Vec<Option<SpineImage>>;
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;

/// A book drawn somewhere else than its place in [`Scene::books`] in this frame, for
/// example the book that the user takes out. Its place stays empty: the instanced draws
/// hide each moved book, and one draw for each moved book shows it. The book buffer does not
/// change, so a frame in flight never reads a half-written buffer.
///
/// The shadow map does not change: the shadow of a moved book stays at its place on the
/// shelf. A moved book stands on nothing: the book shader gives it no contact shadow at its
/// tail, in the hand or lying on a table. A moved book that lies on a surface
/// ([`MovedBook::lying`] above 0) draws a contact shadow of its own around its outline, and
/// beyond the spine under an open board. A moved book is always the book mesh, and it uses
/// the spine image of its slot and the look of its book, as it uses the title.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovedBook {
    pub index: u32,
    pub instance: BookInstance,
    /// How far the book is in the hand: 0 on the shelf and while it slides out, 1 in the
    /// hand. A book in the hand draws in front of the room, as in a photograph of a hand
    /// that holds a book near a shelf: its depth goes toward the near plane
    /// (docs/engine/render3d.md, "Moved books"). So a book in the hand of a user who stands
    /// against a bay or a cupboard still shows. `Library3d::moved_book` of `ryn-scene3d`
    /// gives `hand` and `light_shift`.
    pub hand: f32,
    /// The shift from the book to the point where its light is sampled (the probes and the
    /// shadow of the sun): to the part of the way from the eye to the book that is in the
    /// open, in front of the first solid. Reason: inside a bay, the irradiance probes are
    /// invalid and the bay shades the sun, and the book in the hand took the dark of the bay.
    pub light_shift: [f32; 3],
    /// The angle of the front board, opened about the joint beside the spine (radians; 0 is
    /// closed): docs/engine/render3d.md, "The open book". The shape (`open_shape` in
    /// `shaders/scene.metal`):
    /// - Nothing read: the front board turns about the joint. A little more than π lets its
    ///   fore-edge rest on the table, a book thickness below the spine
    ///   (`ryn_scene3d::read::open_on_table`).
    /// - A share read ([`MovedBook::share`]): the board and the leaves read turn about a hinge
    ///   on the joint line, lower by the thickness of the leaves read and never lower than the
    ///   middle of the book. The left page then lies two boards higher than the right page at
    ///   the gutter. At rest, the fore-edge of the board lies on the table. From about the
    ///   middle of the book on, the board lies flat on the table.
    ///
    /// The position in the box stays where the open book has it before the turn, so that
    /// the cover image and the shading of each part do not change. The leaves read have the
    /// shading of the page block.
    pub open: f32,
    /// The strength (0 to 1) of the contact shadow of a book that lies on a surface on its
    /// back cover; 0 for a book in the air.
    pub lying: f32,
    /// The book opens: the renderer draws its first printed page (a half-title or a title
    /// page with its title and its author) once, on its worker thread, so that the page is
    /// ready when the cover opens (docs/engine/render3d.md, "The open book"). The pages of
    /// `Renderer::set_open_pages` take its place.
    ///
    /// The made-up page comes from the title and the author of the spine text of the book,
    /// in the title face of its spine. A book opens on a title page or a half-title, by its
    /// seed. A book without a title shows blank paper. The renderer sends the drawing to the
    /// worker thread once, at the first frame of the read. The walk to the table takes a
    /// second or more, so the page is ready long before the cover opens. Until then the leaf
    /// is blank paper. No frame waits for it.
    pub pages: bool,
    /// The share of the page block that the user has read (0 to 1): the open book shows
    /// the pages of `Renderer::set_open_pages` there. The share splits the page block. The
    /// leaves read lie on the front board and turn with it. The rest of the block stays on
    /// the back board. The renderer uses the share only when the texture of the pages of the
    /// reader is ready, so that the shape and the pages change together. Without those
    /// pages, the book opens at its start.
    pub share: f32,
}

impl MovedBook {
    /// The book `index` at `instance`, on its way out of the shelf.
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

    /// The book open by `open` (radians), lying on a surface with a contact shadow of the
    /// strength `lying` (docs/engine/render3d.md, "The open book"). A book that opens shows its
    /// first printed page under the front board ([`MovedBook::pages`]): give it from the
    /// first frame of the read, also while the cover is still closed.
    pub fn opened(self, open: f32, lying: f32) -> MovedBook {
        MovedBook {
            open,
            lying: lying.clamp(0.0, 1.0),
            pages: true,
            ..self
        }
    }

    /// The book opens at the share `share` (0 to 1) of its page block, where the pages of
    /// `Renderer::set_open_pages` are (docs/engine/render3d.md, "The open book").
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
