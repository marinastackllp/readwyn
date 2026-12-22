//! The renderer of the 3D library (docs/engine/render3d.md): it uploads a [`Scene`] once and encodes
//! one frame at a time.
//!
//! This module tree holds the CPU work of both backends: the state of the renderer, the
//! upload of the scene, the flow of a frame, the culling of the chunks, the level of detail,
//! the metering, the lamps, and the plans of the draws. A backend (`src/metal_backend`,
//! `src/wgpu_backend`) adds the GPU work: its resources, its encoders, its pipelines, and its
//! shaders ("Parts").

mod api;
mod draws;
mod frame;
mod light;
mod reflections;
mod ring;
mod setup;

use std::{
    sync::{Arc, atomic::AtomicU32, mpsc},
    time::{Duration, Instant},
};

use parking_lot::Mutex;

use crate::{
    BookInstance, Camera, Error, MAX_LAMPS, MovedBook, Settings,
    atlas::{Atlas, ChunkRef, Covers, Worker},
    backend::{Buffer, Device, GpuState, Texture},
    gpu::{GpuLamp, MaterialUniforms, ProbeGridGpu},
    light::{BakeInput, LightBake, LightStatus, baker::BakeResult},
    math::{Aabb, Mat4, Vec3},
};

pub(crate) use draws::{BookGroup, BookPlan, DecalMesh, DepthMesh, box_distance, eye_of};
pub(crate) use frame::{BloomStep, CubeFilter, FramePlan};
pub use ring::PixelBufferRing;
pub(crate) use setup::{SolidKind, astc_levels, check_astc, check_rgba, mip_count, upload_meshes};

/// The distance of the pixels where the occlusion depth pass draws nothing.
pub(crate) const AO_FAR: f64 = 1.0e4;
/// The reach of the screen-space occlusion in metres: the contact of objects, the backs of
/// the shelves, the gaps between books. The bake gives the larger shapes of the light: with
/// 0.45, dark outlines stood around the furniture and in the corners of the walls.
pub(crate) const AO_RADIUS: f32 = 0.3;
/// The largest reach in pixels, as a part of the height of the occlusion area.
pub(crate) const AO_MAX_RADIUS: f32 = 0.06;
/// The part of the reach over which a sample fades out.
pub(crate) const AO_FALLOFF: f32 = 0.6;
/// The distance from the camera beyond which the screen-space occlusion fades out (from
/// 0.7 of it) and the occlusion depth pass leaves meshes and books out: far away the light
/// map holds the occlusion, and the pass saves the vertices.
pub(crate) const AO_DISTANCE: f32 = 14.0;

/// The indices of a mesh lit by the probes above which the occlusion depth leaves it out.
pub(crate) const AO_DENSE_INDICES: u64 = 3 * 20_000;

/// The far detail of the models (docs/engine/render3d.md, "The far detail of the models"): the
/// cells of the vertex clustering in metres, the finest first. A mesh lit by the probes with
/// at least [`FAR_MIN_TRIANGLES`] gets them; a level is kept if it has at most
/// [`FAR_KEEP`] of the triangles of the level before it.
pub(crate) const FAR_CELLS: [f32; 5] = [0.02, 0.04, 0.08, 0.16, 0.32];
pub(crate) const FAR_MIN_TRIANGLES: usize = 2_000;
pub(crate) const FAR_KEEP: f32 = 0.7;
/// The pixels that a cell of the far detail may cover where the mesh draws it.
pub(crate) const FAR_PIXELS: f32 = 2.0;
/// The occlusion culling (docs/engine/render3d.md, "Occlusion culling"): the occluder depth has an
/// eighth of the output in each direction.
pub(crate) const CULL_SCALE: u64 = 8;
/// The frames whose culling buffers can be in flight at once.
pub(crate) const CULL_SLOTS: usize = 4;
/// The bytes of the indirect draw of one mesh (`MeshArgs`).
pub(crate) const CULL_ARGS: u64 = 32;

/// A box for the culling kernel (`CullObject` in `shaders/cull.metal`). kind 0: a mesh, `a`
/// its indirect draw; kind 1: a chunk of books, `a` its first book and `b` its books.
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub(crate) struct CullObject {
    pub(crate) lo: [f32; 4],
    pub(crate) hi: [f32; 4],
    pub(crate) kind: u32,
    pub(crate) a: u32,
    pub(crate) b: u32,
    pub(crate) pad: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct CullParams {
    pub(crate) view_proj: Mat4,
    pub(crate) size: [u32; 2],
    pub(crate) count: u32,
    pub(crate) pad: u32,
}

/// The arguments of an indexed indirect draw, padded to [`CULL_ARGS`] bytes.
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub(crate) struct MeshArgs {
    pub(crate) index_count: u32,
    pub(crate) instance_count: u32,
    pub(crate) index_start: u32,
    pub(crate) base_vertex: i32,
    pub(crate) base_instance: u32,
    pub(crate) pad: [u32; 3],
}

pub(crate) struct CullSlot {
    pub(crate) objects: Buffer,
    pub(crate) mesh_args: Buffer,
    /// The indirect draws of the spines and the bodies of the visible boxes of books
    /// (two `MTLDrawPrimitivesIndirectArguments`).
    pub(crate) book_args: Buffer,
    /// The visible books of the boxes.
    pub(crate) list: Buffer,
    /// The sizes of `objects`, `mesh_args`, and `list` in bytes.
    pub(crate) capacity: (usize, usize, usize),
    pub(crate) tested_books: u32,
    pub(crate) tested_meshes: u32,
}

/// Each call site runs `Renderer::ensure_worker` just before it reads the worker.
pub(crate) const WORKER_MADE: &str = "ensure_worker made the worker on the line before";

pub(crate) fn keep_gpu_time(times: &Mutex<Vec<f32>>, ms: f64) {
    if ms > 0.0 {
        times.lock().push(ms as f32);
    }
}

pub(crate) fn keep_view_log(log: &Mutex<Option<f32>>, value: f32) {
    if value.is_finite() {
        *log.lock() = Some(value);
    }
}

pub(crate) fn check_pixel_buffer(width: u32, height: u32) -> Result<(), Error> {
    if width == 0 || height == 0 {
        return Err(Error(format!("a pixel buffer of {width} × {height}")));
    }
    Ok(())
}

/// The GPU time of one render pass of a frame. The renderer of Linux measures none
/// (`Renderer::set_pass_timing` gives false).
#[derive(Clone, Debug, PartialEq)]
pub struct PassTime {
    pub label: String,
    /// The vertex stage (the geometry and the tiling), in milliseconds.
    pub vertex_ms: f64,
    pub fragment_ms: f64,
    /// From the start of the vertex stage to the end of the fragment stage, in
    /// milliseconds.
    pub total_ms: f64,
}

/// The books and the models that the occlusion culling of a frame tested and drew
/// (docs/engine/render3d.md, "Occlusion culling").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Occlusion {
    /// The books of the far chunks in the view (the boxes), and of those that the culling
    /// draws.
    pub tested_books: u32,
    pub drawn_books: u32,
    /// The meshes of the models in the view, and those that the culling draws.
    pub tested_meshes: u32,
    pub drawn_meshes: u32,
}

/// The occlusion culling ([`crate::Settings::occlusion_culling`]). The frustum test draws
/// everything in the view, also what the walls hide: from the entrance of the grand hall of
/// 60,000 books, most of the view stands in the rooms behind the walls. Each frame tests the
/// models and the far books against the walls on the GPU, in the same frame, so that
/// nothing appears late:
///
/// 1. The occluder pass draws the opaque meshes of `MeshLighting::LightMap` in the view (no
///    decals, no cut-outs) into a small depth target ([`CULL_SCALE`]), whatever the render
///    scale.
/// 2. The culling kernel (`shaders/cull.metal`) tests each box that passed the frustum test
///    of the CPU: each mesh of `MeshLighting::Probes` (and each part of a dense model) and
///    each chunk of books that draws the box. A box that reaches behind the camera, or that
///    covers a large rectangle, draws. The wider rectangle of the test covers the texels
///    that an occluder covers only in part.
///
/// The culling kernel does not test the near books (the book mesh), the markers, the
/// contact shadows, the moved books, and the light-map meshes. The shadow pass, the
/// environment probe, the reflection probes, and the depth pass of the screen-space
/// occlusion do not cull. The buffers of the culling are in a ring of [`CULL_SLOTS`]: the CPU
/// never writes the buffers of a frame in flight.
pub(crate) struct Culling {
    /// The occluder depth and its size in texels.
    pub(crate) depth: Option<(Texture, u64, u64)>,
    pub(crate) slots: Vec<CullSlot>,
    pub(crate) next: usize,
    /// The slot of the scene pass being encoded, and the indirect draw of each mesh in it
    /// (`u32::MAX`: not drawn).
    pub(crate) current: Option<usize>,
    pub(crate) args_of: Vec<u32>,
    pub(crate) last: Option<usize>,
}

/// The parts of a dense model: its triangles by the cell of this size (metres) that holds
/// their centre, so that each part takes its far detail by its own distance and is culled
/// on its own. The scene merges the models of a material in cells of 10 m.
pub(crate) const FAR_PART: f32 = 3.0;
/// The reach of the markers and of the contact shadows of the books, as a part of the focal
/// length in pixels (one radian of the view): a slip sticks out 2 cm from the head of its
/// book, and the shadow in front of a spine is 0.5 to 2 cm deep. Beyond 0.04 × the focal
/// length, 2 cm cover less than half a pixel, and the scene pass leaves them out.
pub(crate) const SMALL_DETAIL: f32 = 0.04;
/// A window meters the view in one frame of this many (docs/engine/render3d.md, "Exposure").
pub(crate) const METER_EVERY: u64 = 4;

/// The rows of the screen-space occlusion: its scale keeps it at this height, from 0.18 to
/// 1/2 of the render, so that a 5K frame does not pay for 5K occlusion. The occlusion is
/// soft: a coarser pass loses nothing that the upsampling by the distance does not keep.
pub(crate) const AO_ROWS: f32 = 540.0;

pub(crate) fn ao_scale(height: u64) -> f32 {
    (AO_ROWS / height as f32).clamp(0.18, 0.5)
}

/// The strength of the screen-space occlusion: the power of the measured visibility (1: as
/// measured). Above 1, it stands for the light that the half-resolution pass misses in
/// the narrow gaps.
pub(crate) const AO_STRENGTH: f32 = 1.8;

pub(crate) const BLOOM_LEVELS: usize = 4;

/// The books of one culling chunk: consecutive books are near each other on the shelves.
pub(crate) const BOOK_CHUNK: usize = 256;
/// The vertices of one book box: 6 faces of 2 triangles.
pub(crate) const BOOK_VERTICES: u64 = 36;
/// The first 6 vertices of a book box are its spine.
pub(crate) const SPINE_VERTICES: u64 = 6;
/// The books of one chunk of the level of detail: the chunks within [`MESH_DISTANCE`] of the
/// camera draw the book mesh (docs/engine/render3d.md, "The book mesh").
pub(crate) const LOD_CHUNK: usize = 32;

/// A range of books: the first and the count.
pub(crate) type BookRange = (u32, u32);
/// Beyond this distance a book is its box: the mesh has become the box (`MESH_FAR` in
/// `shaders/scene.metal`).
pub(crate) const MESH_DISTANCE: f32 = 4.5;
pub(crate) const IRRADIANCE_SIZE: u64 = 32;
/// The most mip levels of the prefiltered cube map: roughness 0 to 1.
pub(crate) const PREFILTERED_MIPS: u64 = 6;
pub(crate) const PROBE_FAR: f32 = 200.0;
pub(crate) const REFL_SIZE: u64 = 128;
pub(crate) const REFL_MAX_CELLS: usize = 2_000_000;
/// The reflection probes that a frame in a window draws at most.
pub(crate) const REFL_PER_FRAME: usize = 1;

/// The most books that one frame draws at another place than their place in the scene
/// (`Frame::moved_books`), for example the book that the user takes out. The renderer
/// refuses a frame with more, with an error (`check_frame`, `docs/engine/render3d.md`, "Moved
/// books").
pub const MAX_MOVED_BOOKS: usize = 8;

/// The pages of an open book as the reader shows them (docs/engine/render3d.md, "The open
/// book"): the ink of the left page and of the right page on white paper, side by side.
/// Each half has the shape of a leaf of the book ([`crate::book_mesh::leaf_size`]). The
/// shader prints the ink on the paper of the book: it multiplies the tone of the paper by
/// the image. The caller makes the image (`docs/library/3d.md`, "Reading at a table"). A page
/// in a patch of sun burns out to white with its thin strokes: the highlight roll-off of a
/// book (`book_shoulder` in `shaders/scene.metal`) keeps only bold print there.
#[derive(Clone, Debug)]
pub struct OpenPages {
    /// RGBA8, rows from the top.
    pub image: crate::Texture,
    /// The left half has a page. Else the left side of the open book is blank paper, or
    /// the endpaper of a book open at its start. With nothing read, the left page goes on a
    /// leaf over the inside of the board.
    pub left: bool,
}

/// `BookDraw::page`: the leaf shows the first printed page of the renderer.
pub(crate) const PAGE_TITLE: u32 = 1;
/// `BookDraw::page`: the texture holds the pages of the reader, the right page in its
/// right half.
pub(crate) const PAGE_SPREAD: u32 = 2;
/// `BookDraw::page`: the left half of the pages of the reader has a page.
pub(crate) const PAGE_LEFT: u32 = 4;

/// What changes from frame to frame.
#[derive(Clone, Copy, Debug)]
pub struct Frame<'a> {
    pub camera: Camera,
    /// At most [`MAX_MOVED_BOOKS`].
    pub moved_books: &'a [MovedBook],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameStats {
    /// The books in the chunks that passed the frustum test, and the moved books.
    pub drawn_books: u32,
    pub draw_calls: u32,
    /// The books of `drawn_books` that the book mesh draws: the near chunks and the moved
    /// books (docs/engine/render3d.md, "The book mesh").
    pub mesh_books: u32,
    /// The triangles of the static meshes of the scene pass (docs/engine/render3d.md, "The far
    /// detail of the models").
    pub mesh_triangles: u32,
    /// The markers and the contact shadows of the books in their places that the scene pass
    /// draws: those of the visible chunks within the reach of `SMALL_DETAIL`.
    pub drawn_markers: u32,
    pub drawn_contacts: u32,
    /// The frame metered the view (docs/engine/render3d.md, "Exposure"): every fourth frame of a
    /// window (`METER_EVERY`), and each offscreen render.
    pub metered: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capabilities {
    pub device_name: String,
    /// 4× MSAA on RGBA16Float with Depth32Float.
    pub msaa4: bool,
    /// Memoryless render targets (Apple GPUs): the MSAA samples never leave the tile memory.
    pub memoryless: bool,
}

pub(crate) struct MeshDraw {
    pub(crate) index_offset: u64,
    pub(crate) index_count: u64,
    pub(crate) material: usize,
    pub(crate) bounds: Aabb,
    /// The baked light of the mesh (`light::LIGHT_*`).
    pub(crate) lighting: u32,
    /// The mesh casts no shadow ([`crate::Mesh::bake_hidden`]).
    pub(crate) hidden: bool,
    /// A dense model lit by the probes: more than [`AO_DENSE_INDICES`] in the mesh of the
    /// scene (its parts may have fewer). The occlusion depth leaves it out.
    pub(crate) dense: bool,
    /// The occlusion culling (docs/engine/render3d.md, "Occlusion culling"): a mesh of the light
    /// map hides what is behind it; a mesh of the probes (a model) is hidden.
    pub(crate) occluder: bool,
    pub(crate) cullable: bool,
    /// The far detail of a dense model, the finest first (docs/engine/render3d.md, "The far
    /// detail of the models").
    pub(crate) far: Vec<FarDetail>,
}

/// A far level of detail of a mesh: its triangles in the index buffer, and the size of the
/// cells of its vertex clustering in metres.
pub(crate) struct FarDetail {
    pub(crate) index_offset: u64,
    pub(crate) index_count: u64,
    pub(crate) cell: f32,
}

impl MeshDraw {
    /// The indices (offset, count) that the scene pass draws, for `focal` (pixels of the render
    /// in one radian; infinite: the full detail) seen from `eye`.
    pub(crate) fn detail_at(&self, eye: Vec3, focal: f32) -> (u64, u64) {
        if self.far.is_empty() || !focal.is_finite() {
            (self.index_offset, self.index_count)
        } else {
            self.detail(focal / box_distance(&self.bounds, eye).max(1e-3))
        }
    }

    /// The indices (offset, count) to draw where a metre at the mesh covers `pixels` pixels:
    /// the coarsest far detail whose cells cover at most [`FAR_PIXELS`].
    pub(crate) fn detail(&self, pixels: f32) -> (u64, u64) {
        self.far
            .iter()
            .rev()
            .find(|f| f.cell * pixels <= FAR_PIXELS)
            .map_or((self.index_offset, self.index_count), |f| {
                (f.index_offset, f.index_count)
            })
    }
}

pub(crate) struct MaterialGpu {
    pub(crate) uniforms: MaterialUniforms,
    pub(crate) base: Option<usize>,
    pub(crate) normal: Option<usize>,
    pub(crate) emissive: Option<usize>,
    pub(crate) light_map: Option<usize>,
    pub(crate) orm: Option<usize>,
    pub(crate) double_sided: bool,
    pub(crate) decal: bool,
    pub(crate) cutout: bool,
}

pub(crate) struct MovedDraw {
    pub(crate) index: u32,
    pub(crate) instance: BookInstance,
    pub(crate) open: f32,
    pub(crate) lying: f32,
    pub(crate) cover: Option<Texture>,
    /// The pages of a book that opens: its first printed page, or the pages of the reader.
    pub(crate) page: Option<Texture>,
    /// What `page` holds (`BookDraw::page`): `PAGE_TITLE`, or `PAGE_SPREAD` with
    /// `PAGE_LEFT`.
    pub(crate) pages: u32,
    /// The share of the page block read, with the pages of the reader.
    pub(crate) share: f32,
    pub(crate) hand: f32,
    pub(crate) light_shift: [f32; 3],
    /// The light map of the surface where the book lies (`BookDraw::under_u`, `under_v`).
    pub(crate) under: ([f32; 4], [f32; 4]),
}

/// The reflection probes of the rooms (docs/engine/render3d.md, "Reflection probes").
pub(crate) struct Reflections {
    pub(crate) probes: Vec<crate::ReflectionProbe>,
    /// Each probe's prefiltered cube map: one slice of 6 faces each, one mip per roughness.
    pub(crate) cubes: Texture,
    /// The probe of each cell (R16Uint: the index + 1; 0: none).
    pub(crate) grid: Texture,
    pub(crate) origin: Vec3,
    pub(crate) cell: f32,
    pub(crate) dims: [u32; 3],
    /// The probes whose cube maps are drawn, and their buffer for the shaders.
    pub(crate) ready: Vec<bool>,
    pub(crate) buffer: Buffer,
    /// The cube map and the depth of one probe while it is drawn.
    pub(crate) scratch: Texture,
    pub(crate) scratch_depth: Texture,
    /// The next frame draws every probe (an offscreen render).
    pub(crate) all_pending: bool,
}

/// The render targets of one output size. The render scale draws into the top-left part
/// of them (the render area), so that a new scale makes no new texture.
pub(crate) struct Targets {
    pub(crate) width: u64,
    pub(crate) height: u64,
    pub(crate) samples: u64,
    pub(crate) msaa_color: Option<Texture>,
    pub(crate) depth: Texture,
    /// The output samples of the tone map in tile memory (an Apple GPU with 4× MSAA).
    #[cfg(target_os = "macos")]
    pub(crate) msaa_output: Option<Texture>,
    /// The tone-mapped picture at a render scale below 1, for the upscale (tile mode).
    pub(crate) scaled: Option<Texture>,
    /// The HDR picture for the tone-map pass (without the tile mode).
    pub(crate) resolve: Option<Texture>,
    /// The targets of the screen-space occlusion, made when a frame first needs them.
    pub(crate) ao: Option<AoTargets>,
    /// The levels of the bloom (a quarter of the output, then halves), made when a frame
    /// first needs them.
    pub(crate) bloom: Vec<Texture>,
}

/// The targets of the screen-space occlusion: half the size of the output in each direction.
#[derive(Clone)]
pub(crate) struct AoTargets {
    /// The depth test of the depth pass: it never leaves the tile memory.
    pub(crate) depth: Texture,
    /// The distance along the view axis of each pixel.
    pub(crate) linear: Texture,
    pub(crate) raw: Texture,
    pub(crate) blurred: Texture,
}

pub(crate) struct Environment {
    pub(crate) probe: Vec3,
    pub(crate) size: u64,
    pub(crate) cube: Texture,
    pub(crate) depth: Texture,
    pub(crate) prefiltered: Texture,
    pub(crate) irradiance: Texture,
    pub(crate) intensity: f32,
}

pub(crate) struct Shadow {
    pub(crate) map: Texture,
    pub(crate) view_proj: Mat4,
    pub(crate) texel: f32,
    pub(crate) normal_offset: f32,
}

/// The renderer of one scene. It lives on one GPU device; it is not `Send`.
pub struct Renderer {
    pub(crate) device: Device,
    /// What only one backend has: its pipelines and its ways to reach the GPU.
    pub(crate) gpu: GpuState,
    pub(crate) culling: Culling,
    /// The frame being encoded is an offscreen render ([`Renderer::render_image`]).
    pub(crate) offscreen: bool,
    pub(crate) settings: Settings,
    /// The settings of the frame being encoded: `settings`, lowered by the adaptive quality.
    pub(crate) active: Settings,
    pub(crate) adaptive: Option<crate::quality::Controller>,
    pub(crate) gpu_times: Arc<Mutex<Vec<f32>>>,
    pub(crate) meter_next: usize,
    pub(crate) view_log: Arc<Mutex<Option<f32>>>,
    pub(crate) view_factor: Option<(f32, Instant)>,
    pub(crate) caps: Capabilities,
    pub(crate) vertex_buffer: Option<Buffer>,
    pub(crate) index_buffer: Option<Buffer>,
    pub(crate) meshes: Vec<MeshDraw>,
    pub(crate) materials: Vec<MaterialGpu>,
    pub(crate) textures: Vec<Texture>,
    pub(crate) textures_need_mips: bool,

    pub(crate) book_buffer: Option<Buffer>,
    pub(crate) book_count: u32,
    pub(crate) book_chunks: Vec<ChunkRef>,
    /// The chunks of [`LOD_CHUNK`] books for the level of detail.
    pub(crate) lod_chunks: Vec<ChunkRef>,
    pub(crate) book_mesh: Buffer,
    pub(crate) book_mesh_vertices: u64,
    /// The indices of the books with a marker (a slip or a ribbon).
    pub(crate) marker_buffer: Option<Buffer>,
    pub(crate) marker_count: u32,
    /// The books with a marker, in the order of the books: the content of `marker_buffer`.
    pub(crate) marker_books: Vec<u32>,
    pub(crate) accent: [f32; 3],
    pub(crate) atlas: Option<Atlas>,
    pub(crate) worker: Option<Worker>,
    pub(crate) covers: Covers,
    pub(crate) spine_source: Option<std::sync::Arc<dyn crate::SpineImages>>,
    pub(crate) frame_number: u64,
    /// Books whose atlas rectangle the next frame clears (after a new atlas).
    pub(crate) stale_rects: Vec<u32>,
    /// The books as the caller gave them, with the changes of `update_books`.
    pub(crate) books_cpu: Vec<BookInstance>,
    /// The changes of `update_books` that the next frame copies into the book buffer.
    pub(crate) pending_books: Vec<(u32, BookInstance)>,
    /// The next frame draws the shadow map again: a book moved.
    pub(crate) shadow_pending: bool,

    pub(crate) white: Texture,
    /// The blurred screen-space occlusion of the frame being encoded.
    pub(crate) ao_texture: Option<Texture>,
    pub(crate) transparent: Texture,
    /// 256 × 256 random values with mipmaps: the grain of the book shader.
    pub(crate) noise: Texture,
    pub(crate) black_cube: Texture,
    pub(crate) black_cube_array: Texture,
    pub(crate) dummy_grid: Texture,
    pub(crate) dummy_depth: Texture,
    pub(crate) reflections: Option<Reflections>,
    /// The scene pass being encoded draws a reflection probe.
    pub(crate) drawing_probe: bool,

    pub(crate) sun: Option<(Vec3, [f32; 3])>,
    pub(crate) shadow: Option<Shadow>,
    pub(crate) all_lamps: Vec<(GpuLamp, Aabb)>,
    /// The lamps of the pass being encoded: the nearest [`MAX_LAMPS`].
    pub(crate) lamps: [GpuLamp; MAX_LAMPS],
    pub(crate) lamp_count: u32,
    pub(crate) ambient: [f32; 3],
    pub(crate) environment: Option<Environment>,
    pub(crate) background: [f32; 3],
    pub(crate) lighting_pending: bool,
    /// A new environment in work over several frames (after the bake): its textures and
    /// the next step.
    pub(crate) env_update: Option<([Texture; 4], u32)>,

    pub(crate) targets: Option<Targets>,
    pub(crate) stats: FrameStats,
    pub(crate) light: LightState,
    /// A small buffer for the buffer slots of absent data.
    pub(crate) dummy_buffer: Buffer,
    /// The factor of the room metering in the last frame, and the time of that frame.
    pub(crate) metering: Option<(f32, Instant)>,
    /// The camera of the last frame: a cut (docs/engine/render3d.md, "Adaptive quality").
    pub(crate) last_camera: Option<Camera>,
}

/// The baked light: the configuration, the bake thread, and the result in use
/// (docs/engine/render3d.md, "Baked light").
///
/// While the light bakes, the frames use the light without the bake (the cube maps of the
/// environment probe and the shadow map, with the one-tap filter: these frames are
/// temporary). When the bake is done, the next frame takes the result, and the baked light
/// fades in over [`LIGHT_FADE`]: the shader mixes the light with and without the bake. The
/// light without the bake keeps the baked visibility of the sun: with the shadows off, the
/// one-tap filter of the shadow map gave a sun everywhere, and the light of the fade drew
/// the walls and the bookends white.
pub(crate) struct LightState {
    pub(crate) config: LightBake,
    pub(crate) input: Arc<BakeInput>,
    pub(crate) job: Option<BakeJob>,
    pub(crate) baked: Option<BakedGpu>,
    pub(crate) status: LightStatus,
    /// When the baked light began to fade in; `None`: fully in.
    pub(crate) fade_from: Option<Instant>,
    /// The weight of the baked light in this frame.
    pub(crate) weight: f32,
}

pub(crate) struct BakeJob {
    pub(crate) rx: mpsc::Receiver<Result<BakeResult, Error>>,
    pub(crate) progress: Arc<AtomicU32>,
}

pub(crate) struct BakedGpu {
    pub(crate) level: f32,
    pub(crate) room_levels: Vec<f32>,
    pub(crate) contacts: Buffer,
    pub(crate) atlas: Texture,
    pub(crate) books: Buffer,
    pub(crate) probes: Buffer,
    pub(crate) grid: ProbeGridGpu,
    /// The charts of the light map that face up: a book that lies on one takes its light.
    pub(crate) tops: Vec<crate::light::unwrap::TopChart>,
}

/// A cut: the view turned more than [`CUT_TURN`] radians or moved more than [`CUT_MOVE`]
/// metres since the last frame. The next frame shows a view that the adaptive quality has
/// not measured.
pub(crate) fn is_cut(a: &Camera, b: &Camera) -> bool {
    let d = Vec3::from(a.position) - Vec3::from(b.position);
    d.dot(d) > CUT_MOVE * CUT_MOVE || a.forward().dot(b.forward()) < CUT_TURN.cos()
}

pub(crate) const CUT_TURN: f32 = 0.5;
pub(crate) const CUT_MOVE: f32 = 1.0;

/// The time over which the exposure of the room metering follows the camera into another
/// room: about the adaptation of an eye or of the metering of a camera.
pub(crate) const METERING_TIME: f32 = 0.6;
/// The largest change of the exposure by the metering of the view: a factor of 2.5 up, and
/// of 4 down (`VIEW_METERING_DOWN`): a view filled by a table in the pool of its lamp at
/// dusk wanted about 1/6, and at 1/2.5 the table was near white and a purple cover on it
/// lavender.
pub(crate) const VIEW_METERING_RANGE: f32 = 2.5;
pub(crate) const VIEW_METERING_DOWN: f32 = 4.0;
/// The largest change of the exposure by the room metering: a factor of 2 up or down.
pub(crate) const METERING_RANGE: f32 = 2.0;

pub(crate) const LIGHT_FADE: Duration = Duration::from_millis(500);

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
