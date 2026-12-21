//! The GPU work of the light bake on Metal (docs/engine/render3d.md, "Baked light"): its own command
//! queue, the kernels of `shaders/`, and Metal ray tracing if the GPU has it. The CPU work
//! is `src/light/baker.rs`.

use std::{ffi::c_void, mem::size_of};

use metal::{
    AccelerationStructure, Buffer, CommandBuffer, CommandQueue, ComputeCommandEncoder,
    ComputePipelineState, Device, MTLBlitOption, MTLOrigin, MTLPixelFormat, MTLRegion,
    MTLResourceOptions, MTLSize, MTLStorageMode, MTLTextureUsage, Texture, TextureDescriptor,
};

use super::{gpu_time_ms, kernel, shader_library};
use crate::{
    Error,
    light::{
        baker::{BakeParams, BakeTables, ChunkBuffers, GROUP, GpuTri, RayScene},
        bvh,
        unwrap::Unwrapped,
    },
    math::Vec3,
};

/// The scene for Metal ray tracing: the triangles in one primitive acceleration structure,
/// a unit box in another, and an instance of the box for each book.
struct HardScene {
    instances: AccelerationStructure,
    parts: Vec<AccelerationStructure>,
}

/// The unit box of a book: 12 triangles in the order of the book faces (+z, -z, +x, -x,
/// +y, -y), counter-clockwise seen from outside (as `book_local` in `shaders/scene.metal`).
fn unit_box() -> Vec<[f32; 3]> {
    let corner = [
        [-0.5, -0.5, 0.5],
        [0.5, -0.5, -0.5],
        [0.5, -0.5, 0.5],
        [-0.5, -0.5, -0.5],
        [-0.5, 0.5, 0.5],
        [-0.5, -0.5, -0.5],
    ];
    let u = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    ];
    let v = [
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, 1.0],
    ];
    let quad = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
    ];
    let mut out = Vec::new();
    for f in 0..6 {
        for (a, b) in quad {
            out.push(std::array::from_fn(|i| {
                corner[f][i] + u[f][i] * a + v[f][i] * b
            }));
        }
    }
    out
}

fn build_structure(
    device: &Device,
    queue: &CommandQueue,
    descriptor: &metal::AccelerationStructureDescriptorRef,
) -> AccelerationStructure {
    let sizes = device.acceleration_structure_sizes_with_descriptor(descriptor);
    let structure = device.new_acceleration_structure_with_size(sizes.acceleration_structure_size);
    let scratch = device.new_buffer(
        sizes.build_scratch_buffer_size.max(16),
        MTLResourceOptions::StorageModePrivate,
    );
    let cb = queue.new_command_buffer();
    let enc = cb.new_acceleration_structure_command_encoder();
    enc.build_acceleration_structure(&structure, descriptor, &scratch, 0);
    enc.end_encoding();
    cb.commit();
    cb.wait_until_completed();
    structure
}

fn triangles_structure(
    device: &Device,
    queue: &CommandQueue,
    vertices: &[[f32; 3]],
) -> AccelerationStructure {
    let buffer = device.new_buffer_with_data(
        vertices.as_ptr() as *const c_void,
        (vertices.len() * 12) as u64,
        MTLResourceOptions::StorageModeShared,
    );
    let geometry = metal::AccelerationStructureTriangleGeometryDescriptor::descriptor();
    geometry.set_vertex_buffer(Some(&buffer));
    geometry.set_vertex_stride(12);
    geometry.set_triangle_count((vertices.len() / 3) as u64);
    geometry.set_opaque(true);
    let geometry: metal::AccelerationStructureGeometryDescriptor = From::from(geometry);
    let descriptor = metal::PrimitiveAccelerationStructureDescriptor::descriptor();
    descriptor.set_geometry_descriptors(metal::Array::from_owned_slice(&[geometry]));
    let descriptor: metal::AccelerationStructureDescriptor = From::from(descriptor);
    build_structure(device, queue, &descriptor)
}

fn hard_scene(
    device: &Device,
    queue: &CommandQueue,
    scene: &RayScene,
    books: &[crate::BookInstance],
) -> HardScene {
    let mut vertices = Vec::with_capacity(scene.tri_geometry.len() * 3);
    for p in &scene.tri_geometry {
        let v0 = [p[0], p[1], p[2]];
        vertices.push(v0);
        vertices.push([v0[0] + p[4], v0[1] + p[5], v0[2] + p[6]]);
        vertices.push([v0[0] + p[8], v0[1] + p[9], v0[2] + p[10]]);
    }
    let parts = vec![
        triangles_structure(device, queue, &vertices),
        triangles_structure(device, queue, &unit_box()),
    ];
    let instance =
        |m: [[f32; 3]; 4], index: u32| metal::MTLAccelerationStructureInstanceDescriptor {
            transformation_matrix: m,
            options: metal::MTLAccelerationStructureInstanceOptions::Opaque,
            mask: 0xff,
            intersection_function_table_offset: 0,
            acceleration_structure_index: index,
        };
    let mut instances = vec![instance(
        [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 0.0],
        ],
        0,
    )];
    for b in books {
        let axis =
            |a: [f32; 3], s: f32| crate::math::rotate(b.rotation, Vec3::from(a) * s).to_array();
        instances.push(instance(
            [
                axis([1.0, 0.0, 0.0], b.size[0]),
                axis([0.0, 1.0, 0.0], b.size[1]),
                axis([0.0, 0.0, 1.0], b.size[2]),
                b.position,
            ],
            1,
        ));
    }
    let buffer = device.new_buffer_with_data(
        instances.as_ptr() as *const c_void,
        (instances.len() * size_of::<metal::MTLAccelerationStructureInstanceDescriptor>()) as u64,
        MTLResourceOptions::StorageModeShared,
    );
    let descriptor = metal::InstanceAccelerationStructureDescriptor::descriptor();
    descriptor.set_instanced_acceleration_structures(metal::Array::from_owned_slice(&parts));
    descriptor.set_instance_count(instances.len() as u64);
    descriptor.set_instance_descriptor_buffer(&buffer);
    let descriptor: metal::AccelerationStructureDescriptor = From::from(descriptor);
    HardScene {
        instances: build_structure(device, queue, &descriptor),
        parts,
    }
}

pub(crate) struct Kernels {
    direct: ComputePipelineState,
    gather: ComputePipelineState,
    contact: ComputePipelineState,
    /// The kernels of Metal ray tracing, if the GPU has it: direct, gather, contact.
    hard: Option<(
        ComputePipelineState,
        ComputePipelineState,
        ComputePipelineState,
    )>,
    clear: ComputePipelineState,
    scatter: ComputePipelineState,
    dilate: ComputePipelineState,
    denoise: ComputePipelineState,
}

impl Kernels {
    pub(crate) fn new(device: &Device, hardware: bool) -> Result<Kernels, Error> {
        let library = shader_library(device)?;
        let k = |name: &str| kernel(device, &library, name);
        let hard = (hardware && device.supports_raytracing())
            .then(|| {
                Some((
                    k("bake_direct_rt").ok()?,
                    k("bake_gather_rt").ok()?,
                    k("bake_contact_rt").ok()?,
                ))
            })
            .flatten();
        Ok(Kernels {
            direct: k("bake_direct")?,
            gather: k("bake_gather")?,
            contact: k("bake_contact")?,
            hard,
            clear: k("atlas_clear")?,
            scatter: k("atlas_scatter")?,
            dilate: k("atlas_dilate")?,
            denoise: k("atlas_denoise")?,
        })
    }
}
fn work_texture(device: &Device, w: u64, h: u64, format: MTLPixelFormat) -> Texture {
    let d = TextureDescriptor::new();
    d.set_pixel_format(format);
    d.set_width(w);
    d.set_height(h);
    d.set_usage(MTLTextureUsage::ShaderRead | MTLTextureUsage::ShaderWrite);
    d.set_storage_mode(MTLStorageMode::Private);
    device.new_texture(&d)
}

fn read_texture(device: &Device, queue: &CommandQueue, t: &Texture, w: u64, h: u64) -> Vec<u16> {
    let buf = device.new_buffer(w * h * 8, MTLResourceOptions::StorageModeShared);
    let cb = queue.new_command_buffer();
    let blit = cb.new_blit_command_encoder();
    blit.copy_from_texture_to_buffer(
        t,
        0,
        0,
        MTLOrigin { x: 0, y: 0, z: 0 },
        MTLSize::new(w, h, 1),
        &buf,
        0,
        w * 8,
        w * h * 8,
        MTLBlitOption::empty(),
    );
    blit.end_encoding();
    cb.commit();
    cb.wait_until_completed();
    unsafe { std::slice::from_raw_parts(buf.contents() as *const u16, (w * h * 4) as usize) }
        .to_vec()
}

impl Kernels {
    /// The bake uses the software tracer: the GPU has no Metal ray tracing, or the bake does
    /// not want it.
    pub(crate) fn software(&self) -> bool {
        self.hard.is_none()
    }
}

pub(crate) struct BakeGpu {
    device: Device,
    queue: CommandQueue,
    kernels: Kernels,
    hard: Option<HardScene>,
    count: usize,
    texel_count: usize,
    size: (u64, u64),
    points: Buffer,
    nodes: Buffer,
    prims: Buffer,
    tris: Buffer,
    lamps: Buffer,
    emitters: Buffer,
    tri_geometry: Buffer,
    materials: Buffer,
    books: Buffer,
    atlas_a: Texture,
    atlas_b: Texture,
    charts: Texture,
}

impl BakeGpu {
    pub(crate) fn new(
        device: &Device,
        kernels: Kernels,
        tables: &BakeTables,
        unwrapped: &Unwrapped,
    ) -> Result<BakeGpu, Error> {
        let queue = device.new_command_queue();
        let scene = tables.scene;
        let hard = kernels
            .hard
            .is_some()
            .then(|| hard_scene(device, &queue, scene, tables.books));
        let shared = MTLResourceOptions::StorageModeShared;
        let buffer = |data: *const c_void, len: usize| {
            if len == 0 {
                device.new_buffer(256, shared)
            } else {
                device.new_buffer_with_data(data, len as u64, shared)
            }
        };
        let points = buffer(
            tables.points.as_ptr() as *const c_void,
            std::mem::size_of_val(tables.points),
        );
        let nodes = buffer(
            scene.nodes.as_ptr() as *const c_void,
            size_of::<bvh::SkipNode>() * scene.nodes.len(),
        );
        let prims = buffer(
            scene.prims.as_ptr() as *const c_void,
            48 * scene.prims.len(),
        );
        let tris = buffer(
            scene.tris.as_ptr() as *const c_void,
            size_of::<GpuTri>() * scene.tris.len(),
        );
        let lamps = buffer(
            tables.lamps.as_ptr() as *const c_void,
            std::mem::size_of_val(tables.lamps),
        );
        let emitters = buffer(
            scene.emitters.as_ptr() as *const c_void,
            16 * scene.emitters.len(),
        );
        let tri_geometry = buffer(
            scene.tri_geometry.as_ptr() as *const c_void,
            48 * scene.tri_geometry.len(),
        );
        let materials = buffer(
            tables.materials.as_ptr() as *const c_void,
            std::mem::size_of_val(tables.materials),
        );
        let books = buffer(
            tables.books.as_ptr() as *const c_void,
            std::mem::size_of_val(tables.books),
        );
        let (w, h) = (
            unwrapped.width.max(1) as u64,
            unwrapped.height.max(1) as u64,
        );
        let atlas_a = work_texture(device, w, h, MTLPixelFormat::RGBA16Float);
        let atlas_b = work_texture(device, w, h, MTLPixelFormat::RGBA16Float);
        let charts = work_texture(device, w, h, MTLPixelFormat::R32Uint);
        if !unwrapped.chart_ids.is_empty() {
            let staging = buffer(
                unwrapped.chart_ids.as_ptr() as *const c_void,
                4 * unwrapped.chart_ids.len(),
            );
            let cb = queue.new_command_buffer();
            let blit = cb.new_blit_command_encoder();
            blit.copy_from_buffer_to_texture(
                &staging,
                0,
                w * 4,
                w * h * 4,
                MTLSize::new(w, h, 1),
                &charts,
                0,
                0,
                MTLOrigin { x: 0, y: 0, z: 0 },
                MTLBlitOption::empty(),
            );
            blit.end_encoding();
            cb.commit();
            cb.wait_until_completed();
        }
        Ok(BakeGpu {
            device: device.clone(),
            queue,
            kernels,
            hard,
            count: tables.points.len(),
            texel_count: unwrapped.texels.len(),
            size: (w, h),
            points,
            nodes,
            prims,
            tris,
            lamps,
            emitters,
            tri_geometry,
            materials,
            books,
            atlas_a,
            atlas_b,
            charts,
        })
    }

    pub(crate) fn tracer(&self) -> String {
        format!("Metal ray tracing: {}", self.hard.is_some())
    }

    pub(crate) fn results(&self) -> Buffer {
        self.device.new_buffer(
            (16 * self.count.max(1)) as u64,
            MTLResourceOptions::StorageModeShared,
        )
    }

    /// The atlas that the first pass names: it reads no atlas.
    pub(crate) fn first_atlas(&self) -> &Texture {
        &self.atlas_b
    }

    /// Runs `n` points of `pass` with `params` and waits for them. Gives the GPU time in
    /// milliseconds.
    pub(crate) fn dispatch_chunk(
        &self,
        params: &BakeParams,
        pass: usize,
        n: usize,
        buffers: &ChunkBuffers,
        atlas_in: &Texture,
    ) -> Result<f64, Error> {
        let cb = self.queue.new_command_buffer();
        let enc = cb.new_compute_command_encoder();
        enc.set_bytes(
            1,
            size_of::<BakeParams>() as u64,
            params as *const BakeParams as *const c_void,
        );
        enc.set_buffer(0, Some(&self.points), 0);
        enc.set_buffer(2, Some(&self.nodes), 0);
        enc.set_buffer(3, Some(&self.prims), 0);
        enc.set_buffer(10, Some(&self.tri_geometry), 0);
        if let Some(h) = &self.hard {
            enc.set_acceleration_structure(11, Some(&h.instances));
            for part in &h.parts {
                enc.use_resource(part, metal::MTLResourceUsage::Read);
            }
        }
        let (direct_kernel, gather_kernel) = match (&self.kernels.hard, &self.hard) {
            (Some((d, g, _)), Some(_)) => (d, g),
            _ => (&self.kernels.direct, &self.kernels.gather),
        };
        if pass == 0 {
            enc.set_compute_pipeline_state(direct_kernel);
            enc.set_buffer(4, Some(&self.lamps), 0);
            enc.set_buffer(5, Some(buffers.out), 0);
            enc.set_buffer(6, Some(&self.tris), 0);
            enc.set_buffer(7, Some(&self.materials), 0);
            enc.set_buffer(14, Some(&self.emitters), 0);
        } else {
            enc.set_compute_pipeline_state(gather_kernel);
            enc.set_buffer(4, Some(&self.tris), 0);
            enc.set_buffer(5, Some(&self.materials), 0);
            enc.set_buffer(6, Some(&self.books), 0);
            enc.set_buffer(7, Some(buffers.prev), 0);
            enc.set_buffer(8, Some(buffers.direct), 0);
            enc.set_buffer(9, Some(buffers.out), 0);
            enc.set_buffer(12, Some(buffers.acc), 0);
            enc.set_texture(0, Some(atlas_in));
        }
        enc.dispatch_thread_groups(
            MTLSize::new((n as u64).div_ceil(GROUP as u64), 1, 1),
            MTLSize::new(GROUP as u64, 1, 1),
        );
        enc.end_encoding();
        cb.commit();
        cb.wait_until_completed();
        if cb.status() != metal::MTLCommandBufferStatus::Completed {
            return Err(Error(format!(
                "the bake failed on the GPU: {:?}",
                cb.status()
            )));
        }
        Ok(gpu_time_ms(cb))
    }

    /// Starts the atlas of a result buffer: the texels. The caller adds the dilation into the
    /// empty texels and the filters.
    pub(crate) fn atlas_steps(&self, results: &Buffer) -> Result<AtlasSteps<'_>, Error> {
        let (w, h) = self.size;
        let cb = self.queue.new_command_buffer().to_owned();
        let groups = MTLSize::new(w.div_ceil(8), h.div_ceil(8), 1);
        let tg = MTLSize::new(8, 8, 1);
        let enc = cb.new_compute_command_encoder().to_owned();
        enc.set_compute_pipeline_state(&self.kernels.clear);
        enc.set_texture(0, Some(&self.atlas_a));
        enc.dispatch_thread_groups(groups, tg);
        if self.texel_count > 0 {
            enc.set_compute_pipeline_state(&self.kernels.scatter);
            enc.set_buffer(0, Some(&self.points), 0);
            enc.set_buffer(1, Some(results), 0);
            let n = self.texel_count as u32;
            enc.set_bytes(2, 4, &n as *const u32 as *const c_void);
            enc.set_texture(0, Some(&self.atlas_a));
            enc.dispatch_thread_groups(
                MTLSize::new((self.texel_count as u64).div_ceil(GROUP as u64), 1, 1),
                MTLSize::new(GROUP as u64, 1, 1),
            );
        }
        Ok(AtlasSteps {
            gpu: self,
            cb,
            enc,
            groups,
            tg,
            src: &self.atlas_a,
            dst: &self.atlas_b,
        })
    }

    pub(crate) fn contacts(&self, _params: &BakeParams, books: usize) -> Result<Vec<f32>, Error> {
        let contacts = self.device.new_buffer(
            (4 * books.max(1)) as u64,
            MTLResourceOptions::StorageModeShared,
        );
        if books > 0 {
            let cb = self.queue.new_command_buffer();
            let enc = cb.new_compute_command_encoder();
            match (&self.kernels.hard, &self.hard) {
                (Some((_, _, c)), Some(h)) => {
                    enc.set_compute_pipeline_state(c);
                    enc.set_acceleration_structure(11, Some(&h.instances));
                    for part in &h.parts {
                        enc.use_resource(part, metal::MTLResourceUsage::Read);
                    }
                }
                _ => {
                    enc.set_compute_pipeline_state(&self.kernels.contact);
                    enc.set_buffer(2, Some(&self.nodes), 0);
                    enc.set_buffer(3, Some(&self.prims), 0);
                }
            }
            let n = books as u32;
            enc.set_bytes(1, 4, &n as *const u32 as *const c_void);
            enc.set_buffer(6, Some(&self.books), 0);
            enc.set_buffer(13, Some(&contacts), 0);
            enc.dispatch_thread_groups(
                MTLSize::new((n as u64).div_ceil(GROUP as u64), 1, 1),
                MTLSize::new(GROUP as u64, 1, 1),
            );
            enc.end_encoding();
            cb.commit();
            cb.wait_until_completed();
        }
        // SAFETY: a shared buffer that the completed command buffer wrote.
        let values =
            unsafe { std::slice::from_raw_parts(contacts.contents() as *const f32, books) };
        Ok(values.to_vec())
    }

    pub(crate) fn read_atlas(&self, atlas: &Texture) -> Result<Vec<u16>, Error> {
        let (w, h) = self.size;
        Ok(read_texture(&self.device, &self.queue, atlas, w, h))
    }

    pub(crate) fn read_results(
        &self,
        results: &Buffer,
        count: usize,
    ) -> Result<Vec<[f32; 4]>, Error> {
        // SAFETY: a shared buffer of the completed passes, with `count` results.
        let values =
            unsafe { std::slice::from_raw_parts(results.contents() as *const [f32; 4], count) };
        Ok(values.to_vec())
    }
}

/// The steps of the atlas of one result buffer: one compute encoder, between textures that
/// change places.
pub(crate) struct AtlasSteps<'a> {
    gpu: &'a BakeGpu,
    cb: CommandBuffer,
    enc: ComputeCommandEncoder,
    groups: MTLSize,
    tg: MTLSize,
    src: &'a Texture,
    dst: &'a Texture,
}

impl AtlasSteps<'_> {
    fn step(&mut self, kernel: &ComputePipelineState, s: Option<u32>) {
        self.enc.set_compute_pipeline_state(kernel);
        self.enc.set_texture(0, Some(self.src));
        self.enc.set_texture(1, Some(self.dst));
        self.enc.set_texture(2, Some(&self.gpu.charts));
        if let Some(s) = s {
            self.enc.set_bytes(0, 4, &s as *const u32 as *const c_void);
        }
        self.enc.dispatch_thread_groups(self.groups, self.tg);
        std::mem::swap(&mut self.src, &mut self.dst);
    }

    pub(crate) fn dilate(&mut self) -> Result<(), Error> {
        self.step(&self.gpu.kernels.dilate, None);
        Ok(())
    }

    /// One step of the filter, over a distance of `step` texels.
    pub(crate) fn denoise(&mut self, step: u32) -> Result<(), Error> {
        self.step(&self.gpu.kernels.denoise, Some(step));
        Ok(())
    }

    pub(crate) fn finish(self) -> Result<Texture, Error> {
        let out = self.src.clone();
        self.enc.end_encoding();
        self.cb.commit();
        self.cb.wait_until_completed();
        Ok(out)
    }
}

pub(crate) fn upload_half_texture(device: &Device, w: u32, h: u32, src: &[u16]) -> Texture {
    let d = TextureDescriptor::new();
    d.set_pixel_format(MTLPixelFormat::RGBA16Float);
    d.set_width(w as u64);
    d.set_height(h as u64);
    d.set_usage(MTLTextureUsage::ShaderRead);
    d.set_storage_mode(if device.has_unified_memory() {
        MTLStorageMode::Shared
    } else {
        MTLStorageMode::Managed
    });
    let t = device.new_texture(&d);
    t.replace_region(
        MTLRegion {
            origin: MTLOrigin { x: 0, y: 0, z: 0 },
            size: MTLSize::new(w as u64, h as u64, 1),
        },
        0,
        src.as_ptr() as *const c_void,
        w as u64 * 8,
    );
    t
}

pub(crate) fn upload_half_buffer(device: &Device, src: &[u16]) -> Buffer {
    device.new_buffer_with_data(
        src.as_ptr() as *const c_void,
        (src.len() * 2) as u64,
        MTLResourceOptions::StorageModeShared,
    )
}
