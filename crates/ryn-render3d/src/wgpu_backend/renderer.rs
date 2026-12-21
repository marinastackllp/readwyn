//! The GPU work of the wgpu renderer (Linux), with the shaders of `shaders/wgsl`
//! (docs/engine/render3d.md, "Linux"): the pipelines, the passes, and the resources. The CPU work of
//! a frame is `src/renderer/` ("Parts").

use std::{collections::HashMap, mem::size_of, time::Duration};

use wgpu::{Buffer, Texture};

use super::{
    Commands,
    gpu::{
        AO_DEPTH_FORMAT, AO_FORMAT, Arena, BLOOM_FORMAT, CommandBufferRef, DEPTH_FORMAT, Device,
        Gpu, HDR_FORMAT, OUTPUT_FORMAT, PixelBuffer, PostKind, SceneKey, SceneKind, bytes_of,
        bytes_of_slice, new_pixel_buffer_on, read_pixel_buffer, time_submission,
    },
    mips,
};
use crate::{
    BookInstance, Camera, ColorSpace, Error, Image, MAX_LAMPS, Settings,
    gpu::{
        BookDraw, BookUniforms, FilterUniforms, FrameUniforms, GpuLamp, MaterialUniforms,
        PostUniforms,
    },
    math::{Frustum, Vec3},
    renderer::{
        AO_FAR, AoTargets, BOOK_VERTICES, BloomStep, BookGroup, BookPlan, Capabilities, CubeFilter,
        CullObject, CullParams, CullSlot, DecalMesh, DepthMesh, Frame, FramePlan, FrameStats,
        IRRADIANCE_SIZE, MaterialGpu, MeshArgs, MovedDraw, PREFILTERED_MIPS, REFL_SIZE, Renderer,
        SolidKind, Targets, astc_levels, check_astc, check_rgba, eye_of, keep_gpu_time,
        keep_view_log, mip_count,
    },
};

fn view(t: &Texture) -> wgpu::TextureView {
    t.create_view(&Default::default())
}

fn view_of(t: &Texture, dimension: wgpu::TextureViewDimension) -> wgpu::TextureView {
    t.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(dimension),
        ..Default::default()
    })
}

fn layer_view(t: &Texture, layer: u32, level: u32) -> wgpu::TextureView {
    t.create_view(&wgpu::TextureViewDescriptor {
        label: Some("render3d layer"),
        dimension: Some(wgpu::TextureViewDimension::D2),
        base_mip_level: level,
        mip_level_count: Some(1),
        base_array_layer: layer,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

fn texture(
    gpu: &Gpu,
    label: &str,
    format: wgpu::TextureFormat,
    (width, height, layers): (u64, u64, u32),
    mips: u32,
    samples: u32,
    usage: wgpu::TextureUsages,
) -> Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: width.max(1) as u32,
            height: height.max(1) as u32,
            depth_or_array_layers: layers.max(1),
        },
        mip_level_count: mips.max(1),
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

const RT: wgpu::TextureUsages = wgpu::TextureUsages::RENDER_ATTACHMENT;

const TB: wgpu::TextureUsages = wgpu::TextureUsages::TEXTURE_BINDING;

fn attachment<'a>(
    view: &'a wgpu::TextureView,
    resolve: Option<&'a wgpu::TextureView>,
    clear: Option<[f64; 4]>,
) -> Option<wgpu::RenderPassColorAttachment<'a>> {
    Some(wgpu::RenderPassColorAttachment {
        view,
        resolve_target: resolve,
        ops: wgpu::Operations {
            load: match clear {
                Some(c) => wgpu::LoadOp::Clear(wgpu::Color {
                    r: c[0],
                    g: c[1],
                    b: c[2],
                    a: c[3],
                }),
                None => wgpu::LoadOp::Load,
            },
            store: wgpu::StoreOp::Store,
        },
    })
}

fn depth_attachment(
    view: &wgpu::TextureView,
    clear: f32,
    store: bool,
) -> Option<wgpu::RenderPassDepthStencilAttachment<'_>> {
    Some(wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations {
            load: wgpu::LoadOp::Clear(clear),
            store: if store {
                wgpu::StoreOp::Store
            } else {
                wgpu::StoreOp::Discard
            },
        }),
        stencil_ops: None,
    })
}

fn part(buffer: &Buffer, offset: u64, size: u64) -> wgpu::BindingResource<'_> {
    wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer,
        offset,
        size: std::num::NonZeroU64::new(size),
    })
}

/// The places in the frame values of one scene pass: the bytes of a few draws and of the
/// moved books.
const PASS_VALUES: usize = 64 * 256;

/// The values of one scene pass: its frame values and the bind groups of the pass and of
/// the geometry of the books in their places.
struct ScenePass {
    arena: Arena,
    pass_group: wgpu::BindGroup,
    geometry: wgpu::BindGroup,
    /// The bind group of the geometry of a moved book: its values come from the arena.
    moved_geometry: wgpu::BindGroup,
    /// The offset of a plain `BookDraw` in the arena.
    plain_draw: u32,
}

pub(crate) struct GpuState {
    /// The metering of the view: the result of the kernel, and a ring of buffers to read it.
    meter_out: Buffer,
    meter_reads: Vec<Buffer>,
    /// The uniforms of each material, three times (the baked light: none, the light map,
    /// the probes), each at its own dynamic offset.
    material_buffer: Buffer,
    material_stride: u32,
    /// The bind group of the textures of a material, with the baked light map or not.
    material_groups: HashMap<(usize, bool), wgpu::BindGroup>,
}

impl GpuState {
    /// Compiles the pipelines of the frames, so that a later frame never meets one for the
    /// first time (a software GPU compiles a large shader for seconds).
    pub(crate) fn new(
        device: &Device,
        settings: &Settings,
        materials: &[MaterialGpu],
    ) -> Result<(Self, Capabilities), Error> {
        let gpu = device.0.clone();
        let caps = Capabilities {
            device_name: gpu.name.clone(),
            msaa4: gpu.msaa4,
            memoryless: false,
        };
        let samples = if settings.msaa_samples >= 4 && caps.msaa4 {
            4
        } else {
            1
        };
        for kind in [
            SceneKind::Mesh,
            SceneKind::Book,
            SceneKind::Spine,
            SceneKind::Marker,
            SceneKind::Contact,
            SceneKind::Decal,
        ] {
            for cull in [false, true] {
                gpu.scene_pipeline(SceneKey {
                    kind,
                    samples,
                    clockwise: false,
                    cull,
                })?;
            }
        }
        let meter_out = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("render3d metering"),
            size: 16,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let meter_reads = (0..4)
            .map(|_| {
                gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("render3d metering read"),
                    size: 16,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            })
            .collect();
        let limits = gpu.device.limits();
        let material_stride = (size_of::<MaterialUniforms>() as u32)
            .div_ceil(limits.min_uniform_buffer_offset_alignment)
            * limits.min_uniform_buffer_offset_alignment;
        let material_buffer = {
            let mut data = vec![0u8; (materials.len().max(1) * 3) * material_stride as usize];
            for (i, m) in materials.iter().enumerate() {
                for lighting in 0..3u32 {
                    let mut u = m.uniforms;
                    u.maps[3] = lighting;
                    let at = (i * 3 + lighting as usize) * material_stride as usize;
                    data[at..at + size_of::<MaterialUniforms>()].copy_from_slice(bytes_of(&u));
                }
            }
            super::gpu::buffer_with(&gpu, &data, wgpu::BufferUsages::UNIFORM)
        };
        let state = GpuState {
            meter_out,
            meter_reads,
            material_buffer,
            material_stride,
            material_groups: HashMap::new(),
        };
        Ok((state, caps))
    }

    /// A new bake gives a new light map: the bind groups of the materials name the old one.
    pub(crate) fn light_map_changed(&mut self) {
        self.material_groups.clear();
    }
}

/// The largest wait of `Renderer::render_image_settled` for the spine atlas. Lavapipe draws a
/// frame on the CPU, and the spine worker shares the CPUs with it: the wait is longer than
/// the 20 s of Metal.
pub(crate) const SETTLE_TIME: Duration = Duration::from_secs(180);

pub(crate) fn default_device() -> Result<Device, Error> {
    Ok(Device(super::gpu::shared()?))
}

pub(crate) fn mip_levels(t: &Texture) -> u32 {
    t.mip_level_count()
}

/// The depth texture that a pass binds in the place of the shadow map.
pub(crate) fn dummy_depth(device: &Device) -> Texture {
    texture(
        &device.0,
        "render3d dummy depth",
        DEPTH_FORMAT,
        (1, 1, 1),
        1,
        1,
        TB | RT,
    )
}

pub(crate) fn shadow_texture(device: &Device, size: u64) -> Texture {
    texture(
        &device.0,
        "render3d shadow map",
        DEPTH_FORMAT,
        (size, size, 1),
        1,
        1,
        RT | TB,
    )
}

pub(crate) fn occluder_depth(device: &Device, w: u64, h: u64) -> Texture {
    texture(
        &device.0,
        "render3d occluders",
        DEPTH_FORMAT,
        (w, h, 1),
        1,
        1,
        RT | TB,
    )
}

pub(crate) fn bloom_level(device: &Device, w: u64, h: u64) -> Texture {
    texture(
        &device.0,
        "render3d bloom",
        BLOOM_FORMAT,
        (w, h, 1),
        1,
        1,
        RT | TB,
    )
}

pub(crate) fn picture_texture(
    device: &Device,
    format: wgpu::TextureFormat,
    w: u64,
    h: u64,
) -> Texture {
    texture(
        &device.0,
        "render3d picture",
        format,
        (w, h, 1),
        1,
        1,
        RT | TB,
    )
}

/// The cube maps of `count` reflection probes, and the scratch cube map and its depth that
/// each probe draws into.
pub(crate) fn reflection_textures(device: &Device, count: usize) -> (Texture, Texture, Texture) {
    let gpu = &device.0;
    let cubes = texture(
        gpu,
        "render3d reflection probes",
        HDR_FORMAT,
        (REFL_SIZE, REFL_SIZE, count as u32 * 6),
        mip_count(REFL_SIZE).min(PREFILTERED_MIPS) as u32,
        1,
        RT | TB,
    );
    let scratch = texture(
        gpu,
        "render3d reflection probe",
        HDR_FORMAT,
        (REFL_SIZE, REFL_SIZE, 6),
        mip_count(REFL_SIZE) as u32,
        1,
        RT | TB,
    );
    let scratch_depth = texture(
        gpu,
        "render3d reflection depth",
        DEPTH_FORMAT,
        (REFL_SIZE, REFL_SIZE, 1),
        1,
        1,
        RT,
    );
    (cubes, scratch, scratch_depth)
}

pub(crate) fn new_ao_targets(device: &Device, _caps: &Capabilities, w: u64, h: u64) -> AoTargets {
    let gpu = &device.0;
    AoTargets {
        depth: texture(
            gpu,
            "render3d occlusion depth",
            DEPTH_FORMAT,
            (w, h, 1),
            1,
            1,
            RT,
        ),
        linear: texture(
            gpu,
            "render3d occlusion distance",
            AO_DEPTH_FORMAT,
            (w, h, 1),
            1,
            1,
            RT | TB,
        ),
        raw: texture(
            gpu,
            "render3d occlusion",
            AO_FORMAT,
            (w, h, 1),
            1,
            1,
            RT | TB | wgpu::TextureUsages::COPY_SRC,
        ),
        blurred: texture(
            gpu,
            "render3d occlusion blurred",
            AO_FORMAT,
            (w, h, 1),
            1,
            1,
            RT | TB,
        ),
    }
}

pub(crate) fn new_cull_slot(device: &Device, capacity: (usize, usize, usize)) -> CullSlot {
    let device = &device.0.device;
    let make = |size: usize, usage: wgpu::BufferUsages, label: &str| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: size as u64,
            usage,
            mapped_at_creation: false,
        })
    };
    use wgpu::BufferUsages as U;
    CullSlot {
        objects: make(
            capacity.0,
            U::STORAGE | U::COPY_DST,
            "render3d cull objects",
        ),
        mesh_args: make(
            capacity.1,
            U::STORAGE | U::INDIRECT | U::COPY_DST | U::COPY_SRC,
            "render3d cull mesh draws",
        ),
        book_args: make(
            32,
            U::STORAGE | U::INDIRECT | U::COPY_DST | U::COPY_SRC,
            "render3d cull book draws",
        ),
        list: make(capacity.2, U::STORAGE | U::COPY_DST, "render3d cull list"),
        capacity,
        tested_books: 0,
        tested_meshes: 0,
    }
}

pub(crate) fn write_cull_slot(
    device: &Device,
    s: &CullSlot,
    objects: &[CullObject],
    args: &[MeshArgs],
    book_args: &[u32; 8],
) {
    let queue = &device.0.queue;
    if !objects.is_empty() {
        queue.write_buffer(&s.objects, 0, bytes_of_slice(objects));
    }
    if !args.is_empty() {
        queue.write_buffer(&s.mesh_args, 0, bytes_of_slice(args));
    }
    queue.write_buffer(&s.book_args, 0, bytes_of(book_args));
}

/// The books and the meshes that the culling kernel of a completed frame let through. It
/// waits for the GPU.
pub(crate) fn read_culling(device: &Device, s: &CullSlot) -> Option<(u32, u32)> {
    let gpu = &device.0;
    let bytes = s.tested_meshes as u64 * crate::renderer::CULL_ARGS;
    let read = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("render3d culling read"),
        size: bytes.max(4) + 32,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.copy_buffer_to_buffer(&s.book_args, 0, &read, 0, 32);
    if s.tested_meshes > 0 {
        encoder.copy_buffer_to_buffer(&s.mesh_args, 0, &read, 32, bytes);
    }
    gpu.submit_wait(encoder.finish()).ok()?;
    let data = gpu.read_buffer(&read).ok()?;
    let word = |i: usize| {
        u32::from_le_bytes(
            data[i * 4..i * 4 + 4]
                .try_into()
                .expect("a range of four bytes is an array of four bytes"),
        )
    };
    let drawn_meshes = (0..s.tested_meshes as usize)
        .filter(|&i| word(8 + i * 8 + 1) != 0)
        .count() as u32;
    Some((word(1), drawn_meshes))
}

/// Writes `changes` into the book buffer: all fields but the atlas rectangle.
pub(crate) fn copy_books(
    device: &Device,
    _commands: &mut Commands<'_>,
    books: &Buffer,
    changes: &[(u32, BookInstance)],
) {
    let stride = size_of::<BookInstance>() as u64;
    let bytes = std::mem::offset_of!(BookInstance, atlas_rect);
    for (i, b) in changes {
        device
            .0
            .queue
            .write_buffer(books, *i as u64 * stride, &bytes_of(b)[..bytes]);
    }
}

pub(crate) fn clear_rects(
    device: &Device,
    _commands: &mut Commands<'_>,
    books: &Buffer,
    stale: &[u32],
) {
    let none = [-1.0f32; 4];
    let field = std::mem::offset_of!(BookInstance, atlas_rect) as u64;
    for &book in stale {
        device.0.queue.write_buffer(
            books,
            book as u64 * size_of::<BookInstance>() as u64 + field,
            bytes_of(&none),
        );
    }
}

/// Encodes the mipmaps of `textures`. A compressed texture brings its own.
pub(crate) fn texture_mips<'a>(
    device: &Device,
    commands: &mut Commands<'_>,
    textures: impl Iterator<Item = &'a Texture>,
) -> Result<(), Error> {
    for t in textures {
        if t.mip_level_count() > 1 && !t.format().is_compressed() {
            mips::generate(&device.0, commands.encoder, t)?;
        }
    }
    Ok(())
}

pub(crate) fn cube_mips(
    device: &Device,
    commands: &mut Commands<'_>,
    cube: &Texture,
) -> Result<(), Error> {
    mips::generate(&device.0, commands.encoder, cube)
}

impl Renderer {
    /// The GPU time of each render pass: wgpu gives no counter samples at the stage
    /// boundaries on every GPU, so the renderer of Linux has none (false).
    pub fn set_pass_timing(&mut self, _on: bool) -> bool {
        false
    }

    /// The GPU time of each render pass of the last frame: none on Linux.
    pub fn pass_times(&self) -> Vec<crate::PassTime> {
        Vec::new()
    }

    /// Measures this frame: the time from its submission to its completion
    /// (docs/engine/render3d.md, "Linux").
    fn time_frame(&self, command_buffer: &CommandBufferRef) {
        let sink = self.gpu_times.clone();
        command_buffer.after_submit(Box::new(move |gpu| {
            time_submission(gpu, move |ms| keep_gpu_time(&sink, ms));
        }));
    }

    /// Encodes the render of `frame` into `command_buffer`, with the BGRA8 target `target`
    /// as the output (see [`crate::PixelBufferRing`]). The first frame also encodes
    /// the mipmaps of the textures, the shadow map, and the environment.
    pub fn encode_frame(
        &mut self,
        command_buffer: &CommandBufferRef,
        target: &PixelBuffer,
        frame: &Frame,
    ) -> Result<FrameStats, Error> {
        self.check_frame(frame)?;
        let mut encoder =
            self.device
                .0
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("render3d frame"),
                });
        let mut commands = Commands {
            encoder: &mut encoder,
        };
        let result = self.encode_into(&mut commands, command_buffer, target, frame);
        command_buffer.push(encoder.finish());
        result
    }

    fn encode_into(
        &mut self,
        commands: &mut Commands<'_>,
        command_buffer: &CommandBufferRef,
        target: &PixelBuffer,
        frame: &Frame,
    ) -> Result<FrameStats, Error> {
        let output = target.0.view.clone();
        let (out_w, out_h) = (target.0.width as u64, target.0.height as u64);
        let FramePlan {
            width,
            height,
            samples,
            lens,
            measured,
            uniforms,
            frustum,
            moved,
            focal,
            exposure,
            post,
            cull_slot,
        } = self.prepare_frame(commands, (out_w, out_h), frame)?;
        if measured {
            self.time_frame(command_buffer);
        }
        // The scene pass draws the HDR picture; the tone-map pass maps it into the output.
        // The tone map in tile memory of an Apple GPU has no counterpart in wgpu.
        let picture = self.target_texture(HDR_FORMAT);
        let targets = self.targets();
        let (msaa_color, depth_target) = (targets.msaa_color.clone(), targets.depth.clone());

        {
            let picture_view = view(&picture);
            let msaa_view = msaa_color.as_ref().map(view);
            let depth_view = view(&depth_target);
            let bg = self.background;
            let clear = Some([bg[0] as f64, bg[1] as f64, bg[2] as f64, 1.0]);
            // The multisampled picture stays unresolved: the tone map reads its samples.
            let color = match &msaa_view {
                Some(m) => attachment(m, None, clear),
                None => attachment(&picture_view, None, clear),
            };
            let mut pass = commands
                .encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("render3d scene"),
                    color_attachments: &[color],
                    depth_stencil_attachment: depth_attachment(&depth_view, 0.0, false),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
            pass.set_viewport(0.0, 0.0, width as f32, height as f32, 0.0, 1.0);
            self.culling.current = cull_slot;
            let drawn = self.draw_scene(
                &mut pass,
                &uniforms,
                &frustum,
                samples as u32,
                false,
                &moved,
                focal,
            );
            self.culling.last = self.culling.current.take();
            drawn?;
        }

        // The tone map. Below the full render scale it maps the render area pixel for pixel
        // into a picture, and the upscale (or the lens) scales the tone-mapped values into
        // the output, as the tone map in tile memory and the upscale of Metal do. A
        // multisampled picture is tone-mapped sample by sample.
        let scaled = width < out_w || height < out_h;
        let picture_view = view(&picture);
        let samples_view = msaa_color.as_ref().map(view);
        if !lens && !scaled {
            self.tone_map(
                commands,
                &output,
                None,
                &picture_view,
                samples_view.as_ref(),
                &post,
            )?;
            self.encode_meter(commands, command_buffer, &output, exposure)?;
            return Ok(self.stats);
        }
        let ldr = self.target_texture(OUTPUT_FORMAT);
        let size = scaled.then_some((width, height));
        self.tone_map(
            commands,
            &view(&ldr),
            size,
            &picture_view,
            samples_view.as_ref(),
            &post,
        )?;
        let area = if scaled {
            [post.params[2], post.params[3]]
        } else {
            [1.0, 1.0]
        };
        if lens {
            self.encode_lens(commands, &ldr, area, &output, post)?;
        } else {
            self.post_pass(
                commands,
                &output,
                None,
                false,
                PostKind::Upscale,
                OUTPUT_FORMAT,
                &view(&ldr),
                None,
                &post,
            )?;
        }
        self.encode_meter(commands, command_buffer, &output, exposure)?;
        Ok(self.stats)
    }

    /// The tone map of the HDR picture (`picture`, or the samples of `samples`) into
    /// `target`: the render area `size` pixel for pixel, or all of `target`.
    fn tone_map(
        &mut self,
        commands: &mut Commands<'_>,
        target: &wgpu::TextureView,
        size: Option<(u64, u64)>,
        picture: &wgpu::TextureView,
        samples: Option<&wgpu::TextureView>,
        uniforms: &PostUniforms,
    ) -> Result<(), Error> {
        let Some(samples) = samples else {
            let kind = if size.is_some() {
                PostKind::ToneMapArea
            } else {
                PostKind::ToneMap
            };
            return self.post_pass(
                commands,
                target,
                size,
                false,
                kind,
                OUTPUT_FORMAT,
                picture,
                None,
                uniforms,
            );
        };
        let gpu = self.device.0.clone();
        let pipeline = gpu.post_pipeline(PostKind::ToneMapSamples, OUTPUT_FORMAT)?;
        let values = super::gpu::buffer_with(&gpu, bytes_of(uniforms), wgpu::BufferUsages::UNIFORM);
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("render3d tone map of the samples"),
            layout: &gpu.post_msaa.group,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: values.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(samples),
                },
            ],
        });
        let mut pass = commands
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("render3d tone map"),
                color_attachments: &[attachment(target, None, Some([0.0, 0.0, 0.0, 1.0]))],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        if let Some((w, h)) = size {
            pass.set_viewport(0.0, 0.0, w as f32, h as f32, 0.0, 1.0);
        }
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        self.stats.draw_calls += 1;
        Ok(())
    }

    /// One full-screen pass of post.wgsl into `target` (its viewport `size`, or all of it).
    #[allow(clippy::too_many_arguments)]
    fn post_pass(
        &mut self,
        commands: &mut Commands<'_>,
        target: &wgpu::TextureView,
        size: Option<(u64, u64)>,
        load: bool,
        kind: PostKind,
        format: wgpu::TextureFormat,
        source: &wgpu::TextureView,
        source2: Option<&wgpu::TextureView>,
        uniforms: &PostUniforms,
    ) -> Result<(), Error> {
        let gpu = self.device.0.clone();
        let pipeline = gpu.post_pipeline(kind, format)?;
        let values = super::gpu::buffer_with(&gpu, bytes_of(uniforms), wgpu::BufferUsages::UNIFORM);
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("render3d post"),
            layout: &gpu.post.group,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: values.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(source),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(source2.unwrap_or(source)),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&gpu.samplers.clamp),
                },
            ],
        });
        let mut pass = commands
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("render3d post"),
                color_attachments: &[attachment(
                    target,
                    None,
                    (!load).then_some([0.0, 0.0, 0.0, 1.0]),
                )],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        if let Some((w, h)) = size {
            pass.set_viewport(0.0, 0.0, w as f32, h as f32, 0.0, 1.0);
        }
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        self.stats.draw_calls += 1;
        Ok(())
    }

    /// The metering of the view (docs/engine/render3d.md, "Exposure"): one workgroup reads a grid
    /// of the output and writes the centre-weighted log luminance of the scene; the read
    /// after the submission keeps it for the next frames.
    fn encode_meter(
        &mut self,
        commands: &mut Commands<'_>,
        command_buffer: &CommandBufferRef,
        output: &wgpu::TextureView,
        exposure: f32,
    ) -> Result<(), Error> {
        let Some(at) = self.next_meter(self.gpu.meter_reads.len()) else {
            return Ok(());
        };
        let read = self.gpu.meter_reads[at].clone();
        let gpu = self.device.0.clone();
        let kernel = gpu.compute_pipeline("meter", "meter_kernel", Some(&gpu.meter.pipeline))?;
        let p = [exposure, 1.0f32, 1.0, 0.0];
        let values = super::gpu::buffer_with(&gpu, bytes_of(&p), wgpu::BufferUsages::UNIFORM);
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("render3d metering"),
            layout: &gpu.meter.group,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(output),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.gpu.meter_out.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: values.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&gpu.samplers.clamp),
                },
            ],
        });
        {
            let mut pass = commands
                .encoder
                .begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("render3d metering"),
                    timestamp_writes: None,
                });
            pass.set_pipeline(&kernel);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        commands
            .encoder
            .copy_buffer_to_buffer(&self.gpu.meter_out, 0, &read, 0, 16);
        let sink = self.view_log.clone();
        command_buffer.after_submit(Box::new(move |_| {
            let mapped = read.clone();
            read.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                if r.is_err() {
                    return;
                }
                let v = {
                    let data = mapped.slice(..).get_mapped_range();
                    f32::from_le_bytes([data[0], data[1], data[2], data[3]])
                };
                mapped.unmap();
                keep_view_log(&sink, v);
            });
        }));
        Ok(())
    }

    /// One pass of the bloom into `target`, whose area `size` it draws.
    pub(crate) fn bloom_pass(
        &mut self,
        commands: &mut Commands<'_>,
        step: BloomStep,
        target: &Texture,
        size: (u64, u64),
        source: &Texture,
        uniforms: &PostUniforms,
    ) -> Result<(), Error> {
        let (kind, load) = match step {
            BloomStep::Bright => (PostKind::BloomBright, false),
            BloomStep::Down => (PostKind::BloomDown, false),
            BloomStep::Up => (PostKind::BloomUp, true),
        };
        self.post_pass(
            commands,
            &view(target),
            Some(size),
            load,
            kind,
            BLOOM_FORMAT,
            &view(source),
            None,
            uniforms,
        )
    }

    /// The pass that draws the lens over `ldr`, with the last level of the bloom, into
    /// `output`.
    pub(crate) fn lens_pass(
        &mut self,
        commands: &mut Commands<'_>,
        output: &wgpu::TextureView,
        ldr: &Texture,
        bloom: &Texture,
        post: &PostUniforms,
    ) -> Result<(), Error> {
        self.post_pass(
            commands,
            output,
            None,
            false,
            PostKind::Lens,
            OUTPUT_FORMAT,
            &view(ldr),
            Some(&view(bloom)),
            post,
        )
    }

    /// Renders `frame` offscreen and reads the result back: an sRGB image of `width` ×
    /// `height`. It waits for the GPU; the app uses [`Renderer::encode_frame`] instead.
    pub fn render_image(&mut self, frame: &Frame, width: u32, height: u32) -> Result<Image, Error> {
        let gpu = self.device.0.clone();
        let buffer = new_pixel_buffer_on(&gpu, width, height)?;
        let command_buffer = CommandBufferRef::new(gpu.clone());
        let result = self.encode_offscreen(&command_buffer, &buffer, frame);
        command_buffer.commit();
        command_buffer.wait_until_completed();
        // The read of the metering of this frame runs in the poll.
        let _ = gpu.device.poll(wgpu::PollType::Wait);
        result?;
        if let Some(e) = gpu.errors.lock().pop() {
            return Err(Error(format!("the GPU reported an error: {e}")));
        }
        read_pixel_buffer(&buffer)
    }

    /// Lets the device run the callbacks of the completed work (the reads of the metering
    /// and of the GPU times). The app calls it once a frame.
    pub fn poll(&self) {
        let _ = self.device.0.device.poll(wgpu::PollType::Poll);
    }

    /// The values and the bind groups of a scene pass with `uniforms`. `shadow_pass`: the
    /// pass draws the shadow map, so the group binds a dummy in its place.
    fn scene_pass(&self, uniforms: &FrameUniforms, shadow_pass: bool) -> ScenePass {
        let gpu = &self.device.0;
        let mut arena = Arena::new(gpu, PASS_VALUES);
        let frame_at = arena.push(uniforms);
        let lamps_at = arena.push_bytes(bytes_of_slice(&self.lamps));
        let book_at = arena.push(&self.book_uniforms());
        let plain_draw = arena.push(&BookDraw::PLAIN);
        let t = self.pass_textures(uniforms, shadow_pass);
        use wgpu::TextureViewDimension as D;
        let s = &gpu.samplers;
        let views = [
            view(t.shadow),
            view_of(t.prefiltered, D::Cube),
            view_of(t.irradiance, D::Cube),
            view_of(t.refl_cubes, D::CubeArray),
            view_of(t.refl_grid, D::D3),
            view(t.atlas),
            view(&self.noise),
            view(t.ao),
            view(t.images),
        ];
        let tex = |i: usize| wgpu::BindingResource::TextureView(&views[i]);
        let sampler = |s| wgpu::BindingResource::Sampler(s);
        let resources = [
            part(
                &arena.buffer,
                frame_at as u64,
                size_of::<FrameUniforms>() as u64,
            ),
            part(
                &arena.buffer,
                lamps_at as u64,
                size_of::<[GpuLamp; MAX_LAMPS]>() as u64,
            ),
            tex(0),
            tex(1),
            tex(2),
            tex(3),
            tex(4),
            t.refl_buffer.as_entire_binding(),
            tex(5),
            tex(6),
            tex(7),
            t.book_light.as_entire_binding(),
            t.probes.as_entire_binding(),
            part(
                &arena.buffer,
                book_at as u64,
                size_of::<BookUniforms>() as u64,
            ),
            sampler(&s.aniso8),
            sampler(&s.aniso2),
            sampler(&s.repeat),
            sampler(&s.clamp),
            sampler(&s.nearest),
            sampler(&s.shadow),
            sampler(&s.cube),
            sampler(&s.clamp_aniso4),
            sampler(&s.clamp_mip),
            tex(8),
        ];
        let entries: Vec<wgpu::BindGroupEntry> = resources
            .into_iter()
            .enumerate()
            .map(|(i, resource)| wgpu::BindGroupEntry {
                binding: i as u32,
                resource,
            })
            .collect();
        let pass_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("render3d pass"),
            layout: &gpu.scene.pass,
            entries: &entries,
        });
        // The meshes read their vertices as vertex attributes (`set_vertex_buffer`): a
        // storage binding of all vertices can be larger than a GPU binds.
        let vertices = &self.dummy_buffer;
        let books = self.book_buffer.as_ref().unwrap_or(&self.dummy_buffer);
        let markers = self.marker_buffer.as_ref().unwrap_or(&self.dummy_buffer);
        let contacts = self
            .light
            .baked
            .as_ref()
            .map_or(&self.dummy_buffer, |b| &b.contacts);
        let list = self
            .culling
            .current
            .map_or(&self.dummy_buffer, |s| &self.culling.slots[s].list);
        let geometry_group = |books: wgpu::BindingResource,
                              markers: wgpu::BindingResource,
                              contacts: wgpu::BindingResource,
                              list: &Buffer| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("render3d geometry"),
                layout: &gpu.scene.geometry,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: vertices.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: books,
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: part(&arena.buffer, 0, size_of::<BookDraw>() as u64),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: markers,
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: contacts,
                    },
                    wgpu::BindGroupEntry {
                        binding: 5,
                        resource: self.book_mesh.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 6,
                        resource: list.as_entire_binding(),
                    },
                ],
            })
        };
        let geometry = geometry_group(
            books.as_entire_binding(),
            markers.as_entire_binding(),
            contacts.as_entire_binding(),
            list,
        );
        let moved_geometry = geometry_group(
            part(&arena.buffer, 0, size_of::<BookInstance>() as u64),
            part(&arena.buffer, 0, 16),
            part(&arena.buffer, 0, 16),
            &self.dummy_buffer,
        );
        ScenePass {
            arena,
            pass_group,
            geometry,
            moved_geometry,
            plain_draw,
        }
    }

    /// The bind group of the textures of material `m`; `atlas`: with the baked light map.
    fn material_group(&mut self, m: usize, atlas: bool) -> wgpu::BindGroup {
        if let Some(g) = self.gpu.material_groups.get(&(m, atlas)) {
            return g.clone();
        }
        let gm = &self.materials[m];
        let tex = |id: Option<usize>| id.map_or(&self.white, |i| &self.textures[i]);
        let light_map = match (&self.light.baked, atlas) {
            (Some(b), true) => &b.atlas,
            _ => tex(gm.light_map),
        };
        let group = self.textures_group([
            tex(gm.base),
            tex(gm.normal),
            tex(gm.emissive),
            light_map,
            tex(gm.orm),
            &self.white,
            &self.white,
        ]);
        self.gpu.material_groups.insert((m, atlas), group.clone());
        group
    }

    /// A bind group of group 1: the material values and the textures base, normal,
    /// emissive, light map, ORM, cover, and page.
    fn textures_group(&self, textures: [&Texture; 7]) -> wgpu::BindGroup {
        let views: Vec<wgpu::TextureView> = textures.iter().map(|t| view(t)).collect();
        let mut entries = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: part(
                &self.gpu.material_buffer,
                0,
                size_of::<MaterialUniforms>() as u64,
            ),
        }];
        for (i, v) in views.iter().enumerate() {
            entries.push(wgpu::BindGroupEntry {
                binding: i as u32 + 1,
                resource: wgpu::BindingResource::TextureView(v),
            });
        }
        let gpu = &self.device.0;
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("render3d material"),
            layout: &gpu.scene.material,
            entries: &entries,
        })
    }

    fn material_offset(&self, m: usize, lighting: u32) -> u32 {
        (m as u32 * 3 + lighting.min(2)) * self.gpu.material_stride
    }

    fn pipeline(
        &self,
        kind: SceneKind,
        samples: u32,
        clockwise: bool,
        cull: bool,
    ) -> Result<wgpu::RenderPipeline, Error> {
        self.device.0.scene_pipeline(SceneKey {
            kind,
            samples,
            clockwise,
            cull,
        })
    }

    /// The meshes, the books, and the decals. `focal`: the pixels of the render that one
    /// radian of the view covers (the far detail of the models; infinite: the full detail).
    #[allow(clippy::too_many_arguments)]
    fn draw_scene(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        uniforms: &FrameUniforms,
        frustum: &Frustum,
        samples: u32,
        clockwise: bool,
        moved: &[MovedDraw],
        focal: f32,
    ) -> Result<(), Error> {
        let eye = eye_of(uniforms);
        let baked = self.light.baked.is_some() && uniforms.gi[0] > 0.5;
        let meshes = self.scene_meshes(frustum, eye, focal, baked);
        let books = self
            .book_buffer
            .is_some()
            .then(|| self.book_plan(frustum, eye, moved, baked, focal));
        let decals = self.decal_meshes(frustum);
        let mut sp = self.scene_pass(uniforms, false);
        pass.set_bind_group(0, &sp.pass_group, &[]);
        pass.set_bind_group(2, &sp.geometry, &[0, sp.plain_draw, 0, 0]);

        if let Some(indices) = self.index_buffer.clone()
            && self.vertex_buffer.is_some()
        {
            pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
            if let Some(v) = self.vertex_buffer.clone() {
                pass.set_vertex_buffer(0, v.slice(..));
            }
            for draw in &meshes {
                let kind = if draw.cutout {
                    SceneKind::MeshCutout
                } else {
                    SceneKind::Mesh
                };
                let pipeline = self.pipeline(kind, samples, clockwise, !draw.double_sided)?;
                pass.set_pipeline(&pipeline);
                let group = self.material_group(draw.material, draw.baked_map);
                let offset = self.material_offset(draw.material, draw.lighting.unwrap_or(0));
                pass.set_bind_group(1, &group, &[offset]);
                match draw.indirect {
                    Some((slot, offset)) => {
                        pass.draw_indexed_indirect(&self.culling.slots[slot].mesh_args, offset)
                    }
                    None => {
                        let first = (draw.offset / 4) as u32;
                        pass.draw_indexed(first..first + draw.count as u32, 0, 0..1);
                    }
                }
            }
        }

        if let Some(plan) = &books {
            self.draw_books(pass, &mut sp, plan, samples, clockwise, moved)?;
        }
        self.draw_decals(pass, &sp, &decals, samples, clockwise)?;
        sp.arena.finish(&self.device.0);
        Ok(())
    }

    fn draw_decals(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        sp: &ScenePass,
        decals: &[DecalMesh],
        samples: u32,
        clockwise: bool,
    ) -> Result<(), Error> {
        let Some(indices) = self.index_buffer.clone() else {
            return Ok(());
        };
        if self.vertex_buffer.is_none() || decals.is_empty() {
            return Ok(());
        }
        let pipeline = self.pipeline(SceneKind::Decal, samples, clockwise, false)?;
        pass.set_pipeline(&pipeline);
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        if let Some(v) = self.vertex_buffer.clone() {
            pass.set_vertex_buffer(0, v.slice(..));
        }
        pass.set_bind_group(2, &sp.geometry, &[0, sp.plain_draw, 0, 0]);
        for d in decals {
            let group = self.material_group(d.material, false);
            pass.set_bind_group(1, &group, &[self.material_offset(d.material, 0)]);
            let first = (d.offset / 4) as u32;
            pass.draw_indexed(first..first + d.count as u32, 0, 0..1);
        }
        Ok(())
    }

    pub(crate) fn encode_occluders(
        &mut self,
        commands: &mut Commands<'_>,
        uniforms: &FrameUniforms,
        depth_texture: &Texture,
        meshes: &[DepthMesh],
    ) -> Result<(), Error> {
        let indices = self
            .index_buffer
            .clone()
            .expect("the culling returned early without vertex and index buffers");
        let depth_view = view(depth_texture);
        let mut pass = commands
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("render3d occluders"),
                color_attachments: &[],
                depth_stencil_attachment: depth_attachment(&depth_view, 0.0, true),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        let sp = self.scene_pass(uniforms, false);
        pass.set_bind_group(0, &sp.pass_group, &[]);
        pass.set_bind_group(2, &sp.geometry, &[0, sp.plain_draw, 0, 0]);
        let plain = self.plain_group();
        pass.set_bind_group(1, &plain, &[0]);
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        if let Some(v) = self.vertex_buffer.clone() {
            pass.set_vertex_buffer(0, v.slice(..));
        }
        let pipelines = [
            self.pipeline(SceneKind::Occluders, 1, false, false)?,
            self.pipeline(SceneKind::Occluders, 1, false, true)?,
        ];
        for mesh in meshes {
            pass.set_pipeline(&pipelines[!mesh.double_sided as usize]);
            let first = (mesh.offset / 4) as u32;
            pass.draw_indexed(first..first + mesh.count as u32, 0, 0..1);
        }
        sp.arena.finish(&self.device.0);
        Ok(())
    }

    pub(crate) fn dispatch_culling(
        &mut self,
        commands: &mut Commands<'_>,
        slot: usize,
        params: &CullParams,
        depth_texture: &Texture,
    ) -> Result<(), Error> {
        let gpu = self.device.0.clone();
        let s = &self.culling.slots[slot];
        let values = super::gpu::buffer_with(&gpu, bytes_of(params), wgpu::BufferUsages::UNIFORM);
        let kernel = gpu.compute_pipeline("cull", "cull_kernel", Some(&gpu.cull.pipeline))?;
        let depth_view = view(depth_texture);
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("render3d culling"),
            layout: &gpu.cull.group,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: s.objects.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: values.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: s.mesh_args.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: s.book_args.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: s.list.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(&depth_view),
                },
            ],
        });
        let mut pass = commands
            .encoder
            .begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("render3d culling"),
                timestamp_writes: None,
            });
        pass.set_pipeline(&kernel);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(params.count.div_ceil(64), 1, 1);
        Ok(())
    }

    /// The bind group of group 1 for the passes without a material: white textures.
    fn plain_group(&mut self) -> wgpu::BindGroup {
        if let Some(g) = self.gpu.material_groups.get(&(usize::MAX, false)) {
            return g.clone();
        }
        let w = &self.white;
        let g = self.textures_group([w, w, w, w, w, w, w]);
        self.gpu
            .material_groups
            .insert((usize::MAX, false), g.clone());
        g
    }

    /// The screen-space occlusion of the frame (docs/engine/render3d.md, "Screen-space
    /// occlusion"). Gives the blurred occlusion and the size of its area.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn encode_ao(
        &mut self,
        commands: &mut Commands<'_>,
        uniforms: &FrameUniforms,
        frustum: &Frustum,
        camera: &Camera,
        aspect: f32,
        (width, height): (u64, u64),
        moved: &[MovedDraw],
    ) -> Result<(Texture, [u64; 2]), Error> {
        let AoTargets {
            depth: depth_tex,
            linear,
            raw,
            blurred,
        } = self.ao_targets();
        let plan = self.ao_plan(frustum, camera, aspect, (width, height), moved);
        let area = plan.area;
        {
            let linear_view = view(&linear);
            let depth_view = view(&depth_tex);
            let mut pass = commands
                .encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("render3d occlusion depth"),
                    color_attachments: &[attachment(
                        &linear_view,
                        None,
                        Some([AO_FAR, 0.0, 0.0, 0.0]),
                    )],
                    depth_stencil_attachment: depth_attachment(&depth_view, 0.0, false),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
            pass.set_viewport(0.0, 0.0, area[0] as f32, area[1] as f32, 0.0, 1.0);
            let mut sp = self.scene_pass(uniforms, false);
            pass.set_bind_group(0, &sp.pass_group, &[]);
            let plain = self.plain_group();
            pass.set_bind_group(1, &plain, &[0]);
            pass.set_bind_group(2, &sp.geometry, &[0, sp.plain_draw, 0, 0]);
            if let (Some(_), Some(indices)) = (&self.vertex_buffer, self.index_buffer.clone()) {
                pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
                if let Some(v) = self.vertex_buffer.clone() {
                    pass.set_vertex_buffer(0, v.slice(..));
                }
                let pipelines = [
                    self.pipeline(SceneKind::AoDepthMesh, 1, false, false)?,
                    self.pipeline(SceneKind::AoDepthMesh, 1, false, true)?,
                ];
                for mesh in &plan.meshes {
                    pass.set_pipeline(&pipelines[!mesh.double_sided as usize]);
                    let first = (mesh.offset / 4) as u32;
                    pass.draw_indexed(first..first + mesh.count as u32, 0, 0..1);
                }
            }
            if let Some(b) = &plan.books {
                let draw_at = sp.arena.push(&b.draw);
                pass.set_bind_group(2, &sp.geometry, &[0, draw_at, 0, 0]);
                pass.set_pipeline(&self.pipeline(SceneKind::AoDepthBook, 1, false, true)?);
                for &(start, count) in &b.ranges {
                    pass.draw(0..BOOK_VERTICES as u32, start..start + count);
                }
                if let Some(ranges) = &b.markers {
                    pass.set_pipeline(&self.pipeline(SceneKind::AoDepthMarker, 1, false, false)?);
                    for &(first, count) in ranges {
                        pass.draw(0..2 * BOOK_VERTICES as u32, first..first + count);
                    }
                }
            }
            sp.arena.finish(&self.device.0);
        }

        let gpu = self.device.0.clone();
        let values =
            super::gpu::buffer_with(&gpu, bytes_of(&plan.uniforms), wgpu::BufferUsages::UNIFORM);
        for (target, source, kind) in [
            (&raw, &linear, PostKind::Ao),
            (&blurred, &raw, PostKind::AoBlur),
        ] {
            let pipeline = gpu.post_pipeline(kind, AO_FORMAT)?;
            let source_view = view(source);
            let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("render3d occlusion"),
                layout: &gpu.ao.group,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: values.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&source_view),
                    },
                ],
            });
            let target_view = view(target);
            let mut pass = commands
                .encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("render3d occlusion"),
                    color_attachments: &[attachment(&target_view, None, Some([0.0; 4]))],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
            pass.set_viewport(0.0, 0.0, area[0] as f32, area[1] as f32, 0.0, 1.0);
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
            self.stats.draw_calls += 1;
        }
        Ok((blurred, area))
    }

    /// The books in their places, their markers, their contact shadows, and the moved books.
    fn draw_books(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        sp: &mut ScenePass,
        plan: &BookPlan,
        samples: u32,
        clockwise: bool,
        moved: &[MovedDraw],
    ) -> Result<(), Error> {
        // The books in their places read no light map and no page: the moved books set
        // their own.
        let plain = self.plain_group();
        pass.set_bind_group(1, &plain, &[0]);
        let spine_pipeline = self.pipeline(SceneKind::Spine, samples, clockwise, true)?;
        let book_pipeline = self.pipeline(SceneKind::Book, samples, clockwise, true)?;
        for group in &plan.groups {
            match group {
                BookGroup::Culled { draw, slot } => {
                    let at = sp.arena.push(draw);
                    pass.set_bind_group(2, &sp.geometry, &[0, at, 0, 0]);
                    for (pipeline, offset) in [(&spine_pipeline, 0), (&book_pipeline, 16)] {
                        pass.set_pipeline(pipeline);
                        pass.draw_indirect(&self.culling.slots[*slot].book_args, offset);
                    }
                }
                BookGroup::Ranges {
                    draw,
                    spine,
                    faces,
                    ranges,
                } => {
                    let at = sp.arena.push(draw);
                    pass.set_bind_group(2, &sp.geometry, &[0, at, 0, 0]);
                    for (pipeline, (first, vertices)) in
                        [(&spine_pipeline, *spine), (&book_pipeline, *faces)]
                    {
                        pass.set_pipeline(pipeline);
                        for &(start, count) in ranges {
                            pass.draw(
                                first as u32..(first + vertices) as u32,
                                start..start + count,
                            );
                        }
                    }
                }
            }
        }
        let draw_at = sp.arena.push(&plan.draw);
        pass.set_bind_group(2, &sp.geometry, &[0, draw_at, 0, 0]);
        if !plan.markers.is_empty() {
            pass.set_pipeline(&self.pipeline(SceneKind::Marker, samples, clockwise, false)?);
        }
        for &(first, count) in &plan.markers {
            pass.draw(0..2 * BOOK_VERTICES as u32, first..first + count);
        }
        if let Some(ranges) = &plan.contacts {
            pass.set_pipeline(&self.pipeline(SceneKind::Contact, samples, clockwise, false)?);
            for &(start, count) in ranges {
                pass.draw(0..6, start..start + count);
            }
        }
        for (m, p) in moved.iter().zip(&plan.moved) {
            let instance_at = sp.arena.push(&m.instance);
            let draw_at = sp.arena.push(&p.draw);
            let lying = p.contact.unwrap_or(0) as u32;
            let contact_at = sp.arena.push(&[lying, 0u32, 0, 0]);
            let marker_at = sp.arena.push(&[0u32; 4]);
            let w = &self.white;
            let group = self.textures_group([
                w,
                w,
                w,
                self.moved_light_map(m),
                w,
                m.cover.as_ref().unwrap_or(w),
                m.page.as_ref().unwrap_or(w),
            ]);
            pass.set_bind_group(1, &group, &[0]);
            pass.set_bind_group(
                2,
                &sp.moved_geometry,
                &[instance_at, draw_at, marker_at, contact_at],
            );
            pass.set_pipeline(&spine_pipeline);
            pass.draw(0..p.spine as u32, 0..1);
            pass.set_pipeline(&book_pipeline);
            pass.draw(p.spine as u32..p.end as u32, 0..1);
            if p.contact.is_some() {
                pass.set_pipeline(&self.pipeline(SceneKind::Contact, samples, clockwise, false)?);
                pass.draw(0..6, 0..1);
            }
            if p.marker {
                pass.set_pipeline(&self.pipeline(SceneKind::Marker, samples, clockwise, false)?);
                pass.draw(0..2 * BOOK_VERTICES as u32, 0..1);
            }
        }
        Ok(())
    }

    /// The filter of the cube map `source` into `level` of the six faces of `target` from
    /// `first_layer`.
    pub(crate) fn filter_cube(
        &mut self,
        commands: &mut Commands<'_>,
        filter: CubeFilter,
        source: &Texture,
        (target, first_layer, level): (&Texture, u32, u32),
        roughness: f32,
        source_size: f32,
    ) -> Result<(), Error> {
        let kind = match filter {
            CubeFilter::Prefilter => PostKind::Prefilter,
            CubeFilter::Irradiance => PostKind::Irradiance,
        };
        let gpu = self.device.0.clone();
        let pipeline = gpu.post_pipeline(kind, HDR_FORMAT)?;
        let source_view = view_of(source, wgpu::TextureViewDimension::Cube);
        let source_mips = source.mip_level_count() as f32;
        for face in 0..6u32 {
            let u = FilterUniforms {
                params: [face as f32, roughness, source_size, source_mips],
            };
            let values = super::gpu::buffer_with(&gpu, bytes_of(&u), wgpu::BufferUsages::UNIFORM);
            let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("render3d filter"),
                layout: &gpu.filter.group,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: values.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&source_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&gpu.samplers.cube),
                    },
                ],
            });
            let target_view = layer_view(target, first_layer + face, level);
            let mut pass = commands
                .encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("render3d filter"),
                    color_attachments: &[attachment(&target_view, None, Some([0.0; 4]))],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        Ok(())
    }

    /// Draws one face of the cube map `cube` with the depth `depth`: the scene with the
    /// values of `uniforms`.
    pub(crate) fn draw_cube_face(
        &mut self,
        commands: &mut Commands<'_>,
        label: &str,
        (cube, depth): (&Texture, &Texture),
        face: u32,
        uniforms: &FrameUniforms,
        frustum: &Frustum,
    ) -> Result<(), Error> {
        let color_view = layer_view(cube, face, 0);
        let depth_view = view(depth);
        let bg = self.background;
        let mut pass = commands
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[attachment(
                    &color_view,
                    None,
                    Some([bg[0] as f64, bg[1] as f64, bg[2] as f64, 1.0]),
                )],
                depth_stencil_attachment: depth_attachment(&depth_view, 0.0, false),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        self.draw_scene(&mut pass, uniforms, frustum, 1, true, &[], f32::INFINITY)
    }

    pub(crate) fn encode_shadow_map(&mut self, commands: &mut Commands<'_>) -> Result<(), Error> {
        let Some(shadow) = &self.shadow else {
            return Ok(());
        };
        let (map, view_proj) = (shadow.map.clone(), shadow.view_proj);
        let map_view = view(&map);
        let mut pass = commands
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("render3d shadow map"),
                color_attachments: &[],
                depth_stencil_attachment: depth_attachment(&map_view, 1.0, true),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        let mut uniforms = self.frame_uniforms(view_proj, Vec3::ZERO, false);
        uniforms.view_proj = view_proj;
        let sp = self.scene_pass(&uniforms, true);
        pass.set_bind_group(0, &sp.pass_group, &[]);
        let plain = self.plain_group();
        pass.set_bind_group(1, &plain, &[0]);
        pass.set_bind_group(2, &sp.geometry, &[0, sp.plain_draw, 0, 0]);
        if let (Some(_), Some(indices)) = (&self.vertex_buffer, self.index_buffer.clone()) {
            pass.set_pipeline(&self.pipeline(SceneKind::MeshShadow, 1, false, false)?);
            pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
            if let Some(v) = self.vertex_buffer.clone() {
                pass.set_vertex_buffer(0, v.slice(..));
            }
            for (offset, count) in self.shadow_meshes() {
                let first = (offset / 4) as u32;
                pass.draw_indexed(first..first + count as u32, 0, 0..1);
            }
        }
        if self.book_buffer.is_some() {
            pass.set_pipeline(&self.pipeline(SceneKind::BookShadow, 1, false, false)?);
            pass.draw(0..BOOK_VERTICES as u32, 0..self.book_count);
            if self.marker_buffer.is_some() {
                pass.set_pipeline(&self.pipeline(SceneKind::MarkerShadow, 1, false, false)?);
                pass.draw(0..2 * BOOK_VERTICES as u32, 0..self.marker_count);
            }
        }
        sp.arena.finish(&self.device.0);
        Ok(())
    }

    pub(crate) fn new_targets(&self, width: u64, height: u64, samples: u64) -> Targets {
        let gpu = &self.device.0;
        let (msaa_color, depth) = if samples > 1 {
            (
                Some(texture(
                    gpu,
                    "render3d msaa colour",
                    HDR_FORMAT,
                    (width, height, 1),
                    1,
                    samples as u32,
                    RT | TB,
                )),
                texture(
                    gpu,
                    "render3d msaa depth",
                    DEPTH_FORMAT,
                    (width, height, 1),
                    1,
                    samples as u32,
                    RT,
                ),
            )
        } else {
            (
                None,
                texture(
                    gpu,
                    "render3d depth",
                    DEPTH_FORMAT,
                    (width, height, 1),
                    1,
                    1,
                    RT,
                ),
            )
        };
        Targets {
            width,
            height,
            samples,
            msaa_color,
            depth,
            scaled: None,
            resolve: None,
            ao: None,
            bloom: Vec::new(),
        }
    }
}

/// The four textures of an environment of faces of `size`: the cube, its depth, the
/// prefiltered cube, and the irradiance cube.
pub(crate) fn environment_textures(device: &Device, size: u64) -> [Texture; 4] {
    let gpu = &device.0;
    let cube = |size: u64, mips: u64| {
        texture(
            gpu,
            "render3d environment",
            HDR_FORMAT,
            (size, size, 6),
            mips as u32,
            1,
            RT | TB,
        )
    };
    [
        cube(size, mip_count(size)),
        texture(
            gpu,
            "render3d environment depth",
            DEPTH_FORMAT,
            (size, size, 1),
            1,
            1,
            RT,
        ),
        cube(size, mip_count(size).min(PREFILTERED_MIPS)),
        cube(IRRADIANCE_SIZE, 1),
    ]
}

/// A 1 × 1 texture of one RGBA8 colour, for the slots of absent maps.
pub(crate) fn solid_texture(device: &Device, rgba: [u8; 4], kind: SolidKind) -> Texture {
    let gpu = &device.0;
    let layers = if kind == SolidKind::Plain { 1 } else { 6 };
    let t = texture(
        gpu,
        "render3d solid",
        wgpu::TextureFormat::Rgba8Unorm,
        (1, 1, layers),
        1,
        1,
        TB | wgpu::TextureUsages::COPY_DST,
    );
    for layer in 0..layers {
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &t,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
    }
    t
}

pub(crate) fn scene_texture(device: &Device, t: &crate::Texture) -> Result<Texture, Error> {
    upload_texture(&device.0, t)
}

pub(crate) fn noise_texture(device: &Device, t: &crate::Texture) -> Result<Texture, Error> {
    upload_texture(&device.0, t)
}

/// Uploads an image with room for its mipmaps (made in the first frame). The grey images
/// keep their four channels: wgpu has no swizzle of the channels of a texture.
fn upload_texture(gpu: &Gpu, t: &crate::Texture) -> Result<Texture, Error> {
    if let Some(c) = &t.compressed {
        return upload_astc(gpu, t, c);
    }
    check_rgba(t)?;
    let format = match t.color_space {
        ColorSpace::Srgb => wgpu::TextureFormat::Rgba8UnormSrgb,
        ColorSpace::Linear => wgpu::TextureFormat::Rgba8Unorm,
    };
    let texture = texture(
        gpu,
        "render3d texture",
        format,
        (t.width as u64, t.height as u64, 1),
        mip_count(t.width.max(t.height) as u64) as u32,
        1,
        TB | RT | wgpu::TextureUsages::COPY_DST,
    );
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &t.rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(t.width * 4),
            rows_per_image: Some(t.height),
        },
        wgpu::Extent3d {
            width: t.width,
            height: t.height,
            depth_or_array_layers: 1,
        },
    );
    Ok(texture)
}

/// An ASTC 4 × 4 texture with the mip levels of `c`. A GPU without ASTC (most GPUs of
/// Linux) gets a texture of the mean colour of the image: the scene of Linux reads the
/// source images instead of the packed ones (crates/ryn-scene3d/src/assets.rs).
fn upload_astc(gpu: &Gpu, t: &crate::Texture, c: &crate::Compressed) -> Result<Texture, Error> {
    check_astc(t, c)?;
    let srgb = t.color_space == ColorSpace::Srgb;
    if !gpu.astc {
        let encode = |v: f32| {
            let v = v.clamp(0.0, 1.0);
            let s = if srgb {
                crate::tone_map::srgb_encode(v)
            } else {
                v
            };
            (s * 255.0).round() as u8
        };
        let rgba = vec![encode(c.mean[0]), encode(c.mean[1]), encode(c.mean[2]), 255];
        return upload_texture(gpu, &crate::Texture::rgba(1, 1, rgba, t.color_space));
    }
    let format = wgpu::TextureFormat::Astc {
        block: wgpu::AstcBlock::B4x4,
        channel: if srgb {
            wgpu::AstcChannel::UnormSrgb
        } else {
            wgpu::AstcChannel::Unorm
        },
    };
    let levels = astc_levels(t, c)?;
    let texture = texture(
        gpu,
        "render3d texture",
        format,
        (t.width as u64, t.height as u64, 1),
        levels.len() as u32,
        1,
        TB | wgpu::TextureUsages::COPY_DST,
    );
    for l in levels {
        let (w, h) = (l.width, l.height);
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: l.level as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            l.blocks,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w.div_ceil(4) * 16),
                rows_per_image: Some(h.div_ceil(4)),
            },
            wgpu::Extent3d {
                width: w.div_ceil(4) * 4,
                height: h.div_ceil(4) * 4,
                depth_or_array_layers: 1,
            },
        );
    }
    Ok(texture)
}

pub(crate) fn buffer_with<T: Copy>(device: &Device, data: &[T]) -> Buffer {
    use wgpu::BufferUsages as U;
    super::gpu::buffer_with(
        &device.0,
        bytes_of_slice(data),
        U::STORAGE | U::INDEX | U::VERTEX | U::COPY_DST | U::COPY_SRC,
    )
}

/// A 3D texture of R16Uint values, x fastest.
pub(crate) fn grid_texture(device: &Device, dims: [u32; 3], values: &[u16]) -> Texture {
    let gpu = &device.0;
    let t = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("render3d reflection grid"),
        size: wgpu::Extent3d {
            width: dims[0],
            height: dims[1],
            depth_or_array_layers: dims[2],
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::R16Uint,
        usage: TB | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &t,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytes_of_slice(values),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(dims[0] * 2),
            rows_per_image: Some(dims[1]),
        },
        wgpu::Extent3d {
            width: dims[0],
            height: dims[1],
            depth_or_array_layers: dims[2],
        },
    );
    t
}
