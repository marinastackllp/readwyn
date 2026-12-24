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

pub(crate) const AO_FAR: f64 = 1.0e4;
/// In metres. The bake gives the larger shapes: with 0.45, dark outlines stand around the
/// furniture.
pub(crate) const AO_RADIUS: f32 = 0.3;
pub(crate) const AO_MAX_RADIUS: f32 = 0.06;
pub(crate) const AO_FALLOFF: f32 = 0.6;
/// In metres. Farther away, the light map holds the occlusion.
pub(crate) const AO_DISTANCE: f32 = 14.0;

pub(crate) const AO_DENSE_INDICES: u64 = 3 * 20_000;

/// The cells of the vertex clustering in metres, the finest first.
pub(crate) const FAR_CELLS: [f32; 5] = [0.02, 0.04, 0.08, 0.16, 0.32];
pub(crate) const FAR_MIN_TRIANGLES: usize = 2_000;
pub(crate) const FAR_KEEP: f32 = 0.7;
pub(crate) const FAR_PIXELS: f32 = 2.0;
pub(crate) const CULL_SCALE: u64 = 8;
/// The frames whose culling buffers can be in flight at once.
pub(crate) const CULL_SLOTS: usize = 4;
pub(crate) const CULL_ARGS: u64 = 32;

/// `CullObject` of `shaders/cull.metal`. `kind` 0: a mesh, `a` its indirect draw. `kind` 1: a chunk
/// of books, `a` the first book, `b` the count.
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
    pub(crate) book_args: Buffer,
    pub(crate) list: Buffer,
    pub(crate) capacity: (usize, usize, usize),
    pub(crate) tested_books: u32,
    pub(crate) tested_meshes: u32,
}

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

#[derive(Clone, Debug, PartialEq)]
pub struct PassTime {
    pub label: String,
    pub vertex_ms: f64,
    pub fragment_ms: f64,
    pub total_ms: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Occlusion {
    pub tested_books: u32,
    pub drawn_books: u32,
    pub tested_meshes: u32,
    pub drawn_meshes: u32,
}

/// The GPU tests against the walls of the same frame, so that nothing appears late.
#[derive(Default)]
pub(crate) struct Culling {
    pub(crate) depth: Option<(Texture, u64, u64)>,
    pub(crate) slots: Vec<CullSlot>,
    pub(crate) next: usize,
    pub(crate) current: Option<usize>,
    pub(crate) args_of: Vec<u32>,
    pub(crate) last: Option<usize>,
}

/// The cells in metres that split a dense model, so that each part takes its far detail by its own
/// distance and is culled on its own.
pub(crate) const FAR_PART: f32 = 3.0;
/// A part of the focal length in pixels. Beyond it, the 2 cm of a slip or of a contact shadow cover
/// less than half a pixel.
pub(crate) const SMALL_DETAIL: f32 = 0.04;
pub(crate) const METER_EVERY: u64 = 4;

/// So that a 5K frame does not pay for 5K occlusion.
pub(crate) const AO_ROWS: f32 = 540.0;

pub(crate) fn ao_scale(height: u64) -> f32 {
    (AO_ROWS / height as f32).clamp(0.18, 0.5)
}

/// The power of the measured visibility. Above 1, it stands for the light that the half-resolution
/// pass misses in narrow gaps.
pub(crate) const AO_STRENGTH: f32 = 1.8;

pub(crate) const BLOOM_LEVELS: usize = 4;

pub(crate) const BOOK_CHUNK: usize = 256;
pub(crate) const BOOK_VERTICES: u64 = 36;
pub(crate) const SPINE_VERTICES: u64 = 6;
pub(crate) const LOD_CHUNK: usize = 32;

pub(crate) type BookRange = (u32, u32);
/// In metres. The same as `MESH_FAR` in `shaders/scene.metal`.
pub(crate) const MESH_DISTANCE: f32 = 4.5;
pub(crate) const IRRADIANCE_SIZE: u64 = 32;
pub(crate) const PREFILTERED_MIPS: u64 = 6;
pub(crate) const PROBE_FAR: f32 = 200.0;
pub(crate) const REFL_SIZE: u64 = 128;
pub(crate) const REFL_MAX_CELLS: usize = 2_000_000;
pub(crate) const REFL_PER_FRAME: usize = 1;

/// The most books that one frame draws away from their place in the scene.
pub const MAX_MOVED_BOOKS: usize = 8;

/// The left and the right page side by side, each in the shape of [`crate::book_mesh::leaf_size`]:
/// ink on white paper.
/// The shader multiplies the paper of the book by the image.
#[derive(Clone, Debug)]
pub struct OpenPages {
    pub image: crate::Texture,
    pub left: bool,
}

pub(crate) const PAGE_TITLE: u32 = 1;
pub(crate) const PAGE_SPREAD: u32 = 2;
pub(crate) const PAGE_LEFT: u32 = 4;

#[derive(Clone, Copy, Debug)]
pub struct Frame<'a> {
    pub camera: Camera,
    pub moved_books: &'a [MovedBook],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameStats {
    pub drawn_books: u32,
    pub draw_calls: u32,
    pub mesh_books: u32,
    pub mesh_triangles: u32,
    pub drawn_markers: u32,
    pub drawn_contacts: u32,
    pub metered: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capabilities {
    pub device_name: String,
    pub msaa4: bool,
    pub memoryless: bool,
}

pub(crate) struct MeshDraw {
    pub(crate) index_offset: u64,
    pub(crate) index_count: u64,
    pub(crate) material: usize,
    pub(crate) bounds: Aabb,
    /// One of `light::LIGHT_*`.
    pub(crate) lighting: u32,
    /// The mesh casts no shadow ([`crate::Mesh::bake_hidden`]).
    pub(crate) hidden: bool,
    pub(crate) dense: bool,
    pub(crate) occluder: bool,
    pub(crate) cullable: bool,
    /// The finest first.
    pub(crate) far: Vec<FarDetail>,
}

pub(crate) struct FarDetail {
    pub(crate) index_offset: u64,
    pub(crate) index_count: u64,
    pub(crate) cell: f32,
}

impl MeshDraw {
    pub(crate) fn detail_at(&self, eye: Vec3, focal: f32) -> (u64, u64) {
        if self.far.is_empty() || !focal.is_finite() {
            (self.index_offset, self.index_count)
        } else {
            self.detail(focal / box_distance(&self.bounds, eye).max(1e-3))
        }
    }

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
    pub(crate) page: Option<Texture>,
    pub(crate) pages: u32,
    pub(crate) share: f32,
    pub(crate) hand: f32,
    pub(crate) light_shift: [f32; 3],
    pub(crate) under: ([f32; 4], [f32; 4]),
}

pub(crate) struct Reflections {
    pub(crate) probes: Vec<crate::ReflectionProbe>,
    pub(crate) cubes: Texture,
    pub(crate) grid: Texture,
    pub(crate) origin: Vec3,
    pub(crate) cell: f32,
    pub(crate) dims: [u32; 3],
    pub(crate) ready: Vec<bool>,
    pub(crate) buffer: Buffer,
    pub(crate) scratch: Texture,
    pub(crate) scratch_depth: Texture,
    pub(crate) all_pending: bool,
}

/// The render scale draws into the top-left part of the targets, so that a new scale makes no new
/// texture.
pub(crate) struct Targets {
    pub(crate) width: u64,
    pub(crate) height: u64,
    pub(crate) samples: u64,
    pub(crate) msaa_color: Option<Texture>,
    pub(crate) depth: Texture,
    #[cfg(target_os = "macos")]
    pub(crate) msaa_output: Option<Texture>,
    pub(crate) scaled: Option<Texture>,
    pub(crate) resolve: Option<Texture>,
    pub(crate) ao: Option<AoTargets>,
    pub(crate) bloom: Vec<Texture>,
}

#[derive(Clone)]
pub(crate) struct AoTargets {
    pub(crate) depth: Texture,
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

pub struct Renderer {
    pub(crate) device: Device,
    pub(crate) gpu: GpuState,
    pub(crate) culling: Culling,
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
    pub(crate) lod_chunks: Vec<ChunkRef>,
    pub(crate) book_mesh: Buffer,
    pub(crate) book_mesh_vertices: u64,
    pub(crate) marker_buffer: Option<Buffer>,
    pub(crate) marker_count: u32,
    pub(crate) marker_books: Vec<u32>,
    pub(crate) accent: [f32; 3],
    pub(crate) atlas: Option<Atlas>,
    pub(crate) worker: Option<Worker>,
    pub(crate) covers: Covers,
    pub(crate) spine_source: Option<std::sync::Arc<dyn crate::SpineImages>>,
    pub(crate) frame_number: u64,
    pub(crate) stale_rects: Vec<u32>,
    pub(crate) books_cpu: Vec<BookInstance>,
    pub(crate) pending_books: Vec<(u32, BookInstance)>,
    pub(crate) shadow_pending: bool,

    pub(crate) white: Texture,
    pub(crate) ao_texture: Option<Texture>,
    pub(crate) transparent: Texture,
    pub(crate) noise: Texture,
    pub(crate) black_cube: Texture,
    pub(crate) black_cube_array: Texture,
    pub(crate) dummy_grid: Texture,
    pub(crate) dummy_depth: Texture,
    pub(crate) reflections: Option<Reflections>,
    pub(crate) drawing_probe: bool,

    pub(crate) sun: Option<(Vec3, [f32; 3])>,
    pub(crate) shadow: Option<Shadow>,
    pub(crate) all_lamps: Vec<(GpuLamp, Aabb)>,
    pub(crate) lamps: [GpuLamp; MAX_LAMPS],
    pub(crate) lamp_count: u32,
    pub(crate) ambient: [f32; 3],
    pub(crate) environment: Option<Environment>,
    pub(crate) background: [f32; 3],
    pub(crate) lighting_pending: bool,
    pub(crate) env_update: Option<([Texture; 4], u32)>,

    pub(crate) targets: Option<Targets>,
    pub(crate) stats: FrameStats,
    pub(crate) light: LightState,
    pub(crate) dummy_buffer: Buffer,
    pub(crate) metering: Option<(f32, Instant)>,
    pub(crate) last_camera: Option<Camera>,
}

pub(crate) struct LightState {
    pub(crate) config: LightBake,
    pub(crate) input: Arc<BakeInput>,
    pub(crate) job: Option<BakeJob>,
    pub(crate) baked: Option<BakedGpu>,
    pub(crate) status: LightStatus,
    pub(crate) fade_from: Option<Instant>,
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
    pub(crate) tops: Vec<crate::light::unwrap::TopChart>,
}

pub(crate) fn is_cut(a: &Camera, b: &Camera) -> bool {
    let d = Vec3::from(a.position) - Vec3::from(b.position);
    d.dot(d) > CUT_MOVE * CUT_MOVE || a.forward().dot(b.forward()) < CUT_TURN.cos()
}

pub(crate) const CUT_TURN: f32 = 0.5;
pub(crate) const CUT_MOVE: f32 = 1.0;

pub(crate) const METERING_TIME: f32 = 0.6;
/// Down needs more than up: at 1/2.5, a table in the pool of its lamp at dusk is near white.
pub(crate) const VIEW_METERING_RANGE: f32 = 2.5;
pub(crate) const VIEW_METERING_DOWN: f32 = 4.0;
pub(crate) const METERING_RANGE: f32 = 2.0;

pub(crate) const LIGHT_FADE: Duration = Duration::from_millis(500);

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
