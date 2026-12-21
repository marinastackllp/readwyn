//! The GPU work of the Metal renderer: the pipelines, the encoders, and the resources. The
//! CPU work of a frame is `src/renderer/` (docs/engine/render3d.md).

use std::{collections::VecDeque, ffi::c_void, mem::size_of, sync::Arc, time::Duration};

use core_foundation::base::TCFType;
use core_video::{
    pixel_buffer::{CVPixelBuffer, kCVPixelBufferLock_ReadOnly, kCVPixelFormatType_32BGRA},
    pixel_buffer_io_surface::CVPixelBufferGetIOSurface,
};
use foreign_types::ForeignType;
use metal::{
    Buffer, CommandBufferRef, CommandQueue, ComputePipelineState, DepthStencilDescriptor,
    DepthStencilState, Device, Library, MTLClearColor, MTLCompareFunction, MTLCullMode,
    MTLGPUFamily, MTLIndexType, MTLLoadAction, MTLOrigin, MTLPixelFormat, MTLPrimitiveType,
    MTLRegion, MTLResourceOptions, MTLSize, MTLStorageMode, MTLStoreAction, MTLTextureType,
    MTLTextureUsage, MTLWinding, RenderCommandEncoderRef, RenderPassDescriptor,
    RenderPipelineDescriptor, RenderPipelineState, Texture, TextureDescriptor,
};
use objc::{msg_send, runtime::Object, sel, sel_impl};

use super::{
    commands::{FrameCommands, FrameSpan},
    gpu_time_ms, index, kernel, shader_library,
    surface::new_pixel_buffer,
};
use crate::{
    BookInstance, Camera, ColorSpace, Error, Image, Settings,
    gpu::{BookDraw, FilterUniforms, FrameUniforms},
    math::{Frustum, Vec3},
    renderer::{
        AO_FAR, AoTargets, BOOK_VERTICES, BloomStep, BookGroup, BookPlan, Capabilities, CubeFilter,
        CullObject, CullParams, CullSlot, DecalMesh, DepthMesh, Frame, FramePlan, FrameStats,
        IRRADIANCE_SIZE, MaterialGpu, MeshArgs, MovedDraw, PREFILTERED_MIPS, REFL_SIZE, Renderer,
        SolidKind, Targets, astc_levels, check_astc, check_rgba, eye_of, keep_gpu_time,
        keep_view_log, mip_count,
    },
};

pub(crate) const HDR_FORMAT: MTLPixelFormat = MTLPixelFormat::RGBA16Float;
/// The screen-space occlusion and the distance of each pixel of the occlusion passes.
const AO_FORMAT: MTLPixelFormat = MTLPixelFormat::RGBA16Float;
/// The distance along the view axis of each pixel of the occlusion depth pass.
const AO_DEPTH_FORMAT: MTLPixelFormat = MTLPixelFormat::R16Float;
const DEPTH_FORMAT: MTLPixelFormat = MTLPixelFormat::Depth32Float;
pub(crate) const OUTPUT_FORMAT: MTLPixelFormat = MTLPixelFormat::BGRA8Unorm;
const BLOOM_FORMAT: MTLPixelFormat = MTLPixelFormat::RG11B10Float;

/// A descriptor of Metal makes the attachment of a slot when the slot is first read.
const ATTACHMENT: &str = "Metal makes the attachment of a slot on the first read";
/// `Renderer::encode_culling` returns before the occluder pass without meshes.
const CULLING_HAS_MESHES: &str = "the culling returned early without vertex and index buffers";

struct Pipelines {
    /// Index 0: one sample; index 1: 4× MSAA (if the GPU has it); index 2: 4× MSAA with a
    /// second colour attachment, for the tone map in tile memory (an Apple GPU).
    mesh: [Option<RenderPipelineState>; 3],
    /// The meshes of materials with an alpha cutoff: their discard costs the hidden-surface
    /// removal, so they have their own pipeline and draw after the opaque meshes.
    mesh_cutout: [Option<RenderPipelineState>; 3],
    /// The faces of the books other than the spine.
    book: [Option<RenderPipelineState>; 3],
    /// The spine faces: the first 6 vertices of each book.
    spine: [Option<RenderPipelineState>; 3],
    marker: [Option<RenderPipelineState>; 3],
    /// The contact shadows of the books: they multiply the colour of the scene.
    contact: [Option<RenderPipelineState>; 3],
    /// The decal meshes: they multiply the colour of the scene.
    decal: [Option<RenderPipelineState>; 3],
    /// The tone map of the samples in tile memory, at the end of the scene pass.
    tone_map_tile: Option<RenderPipelineState>,
    /// The depth of the screen-space occlusion: meshes, books, and markers, at half the
    /// resolution, with no colour.
    ao_depth_mesh: RenderPipelineState,
    ao_depth_book: RenderPipelineState,
    ao_depth_marker: RenderPipelineState,
    /// The occlusion of each pixel, and its blur.
    ao: RenderPipelineState,
    ao_blur: RenderPipelineState,
    mesh_shadow: RenderPipelineState,
    book_shadow: RenderPipelineState,
    marker_shadow: RenderPipelineState,
    tone_map: RenderPipelineState,
    /// The upscale of the tone-mapped picture at a render scale below 1.
    upscale: RenderPipelineState,
    /// The lens (docs/engine/render3d.md, "Lens"): the bright parts, the steps down and up of the
    /// bloom, and the pass that draws the lens over the picture into the output.
    bloom_bright: RenderPipelineState,
    bloom_down: RenderPipelineState,
    bloom_up: RenderPipelineState,
    lens: RenderPipelineState,
    prefilter: RenderPipelineState,
    irradiance: RenderPipelineState,
}

pub(crate) struct GpuState {
    /// The GPU time of each pass, for the benchmarks ([`Renderer::set_pass_timing`]).
    pass_timer: Option<Arc<super::pass_timer::PassTimer>>,
    /// See [`Renderer::set_split_long_passes`].
    split_long_passes: bool,
    frame_span: Option<FrameSpan>,
    /// The metering of the view: the kernel, and a ring of small shared buffers for its
    /// result.
    meter: ComputePipelineState,
    meter_buffers: Vec<Buffer>,
    cull_kernel: ComputePipelineState,
    pipelines: Pipelines,
    depth_greater: DepthStencilState,
    depth_less: DepthStencilState,
    /// No depth test and no depth write: the tone map in tile memory.
    depth_always: DepthStencilState,
    /// The depth test of the scene without a depth write: the contact shadows.
    depth_test_only: DepthStencilState,
    /// The blur of the occlusion updates it; the scene pass waits for it before its
    /// fragments. The blurred occlusion is untracked, so that the vertices of the scene pass
    /// do not wait for the occlusion passes.
    ao_ready: metal::Fence,
    /// The scene pass updates it after its fragments; the next blur waits for it before it
    /// writes the blurred occlusion again.
    ao_read: metal::Fence,
    output_textures: VecDeque<(CVPixelBuffer, Texture)>,
    offscreen_queue: Option<CommandQueue>,
}

impl GpuState {
    /// Creates every pipeline state, so that no frame stalls later.
    pub(crate) fn new(
        device: &Device,
        _settings: &Settings,
        _materials: &[MaterialGpu],
    ) -> Result<(Self, Capabilities), Error> {
        let split_long_passes = device.name().contains("Paravirtual");
        let library = shader_library(device)?;
        let meter = kernel(device, &library, "meter_kernel")?;
        let cull_kernel = kernel(device, &library, "cull_kernel")?;
        let meter_buffers = (0..4)
            .map(|_| device.new_buffer(4, MTLResourceOptions::StorageModeShared))
            .collect();
        let caps = Capabilities {
            device_name: device.name().to_string(),
            msaa4: device.supports_texture_sample_count(4),
            memoryless: device.supports_family(MTLGPUFamily::Apple7),
        };
        let pipelines =
            Pipelines::new(device, &library, caps.msaa4, caps.memoryless && caps.msaa4)?;
        let depth_state = |compare| {
            let d = DepthStencilDescriptor::new();
            d.set_depth_compare_function(compare);
            d.set_depth_write_enabled(true);
            device.new_depth_stencil_state(&d)
        };
        let depth_greater = depth_state(MTLCompareFunction::Greater);
        let (ao_ready, ao_read) = (device.new_fence(), device.new_fence());
        let depth_less = depth_state(MTLCompareFunction::LessEqual);
        let depth_test_only = {
            let d = DepthStencilDescriptor::new();
            d.set_depth_compare_function(MTLCompareFunction::GreaterEqual);
            d.set_depth_write_enabled(false);
            device.new_depth_stencil_state(&d)
        };
        let depth_always = {
            let d = DepthStencilDescriptor::new();
            d.set_depth_compare_function(MTLCompareFunction::Always);
            d.set_depth_write_enabled(false);
            device.new_depth_stencil_state(&d)
        };
        let state = GpuState {
            pass_timer: None,
            split_long_passes,
            frame_span: None,
            meter,
            meter_buffers,
            cull_kernel,
            pipelines,
            depth_greater,
            depth_less,
            depth_always,
            depth_test_only,
            ao_ready,
            ao_read,
            output_textures: VecDeque::new(),
            offscreen_queue: None,
        };
        Ok((state, caps))
    }

    /// A new bake gives a new light map: the Metal passes bind it at each draw.
    pub(crate) fn light_map_changed(&mut self) {}
}

/// The largest wait of `Renderer::render_image_settled` for the spine atlas.
pub(crate) const SETTLE_TIME: Duration = Duration::from_secs(20);

pub(crate) fn default_device() -> Result<Device, Error> {
    Device::system_default().ok_or_else(|| Error("no Metal device".into()))
}

pub(crate) fn mip_levels(t: &Texture) -> u32 {
    t.mipmap_level_count() as u32
}

/// The four textures of an environment of faces of `size`: the cube, its depth, the
/// prefiltered cube, and the irradiance cube.
pub(crate) fn environment_textures(device: &Device, size: u64) -> [Texture; 4] {
    let cube = |size: u64, mips: u64| {
        let d = TextureDescriptor::new();
        d.set_texture_type(MTLTextureType::Cube);
        d.set_pixel_format(HDR_FORMAT);
        d.set_width(size);
        d.set_height(size);
        d.set_mipmap_level_count(mips);
        d.set_usage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
        d.set_storage_mode(MTLStorageMode::Private);
        device.new_texture(&d)
    };
    [
        cube(size, mip_count(size)),
        new_texture(
            device,
            DEPTH_FORMAT,
            size,
            size,
            MTLTextureUsage::RenderTarget,
            MTLStorageMode::Private,
        ),
        cube(size, mip_count(size).min(PREFILTERED_MIPS)),
        cube(IRRADIANCE_SIZE, 1),
    ]
}

/// The cube maps of `count` reflection probes, and the scratch cube map and its depth that
/// each probe draws into.
pub(crate) fn reflection_textures(device: &Device, count: usize) -> (Texture, Texture, Texture) {
    let d = TextureDescriptor::new();
    d.set_texture_type(MTLTextureType::CubeArray);
    d.set_pixel_format(HDR_FORMAT);
    d.set_width(REFL_SIZE);
    d.set_height(REFL_SIZE);
    d.set_array_length(count as u64);
    d.set_mipmap_level_count(mip_count(REFL_SIZE).min(PREFILTERED_MIPS));
    d.set_usage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
    d.set_storage_mode(MTLStorageMode::Private);
    let cubes = device.new_texture(&d);
    let s = TextureDescriptor::new();
    s.set_texture_type(MTLTextureType::Cube);
    s.set_pixel_format(HDR_FORMAT);
    s.set_width(REFL_SIZE);
    s.set_height(REFL_SIZE);
    s.set_mipmap_level_count(mip_count(REFL_SIZE));
    s.set_usage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
    s.set_storage_mode(MTLStorageMode::Private);
    let scratch = device.new_texture(&s);
    let scratch_depth = new_texture(
        device,
        DEPTH_FORMAT,
        REFL_SIZE,
        REFL_SIZE,
        MTLTextureUsage::RenderTarget,
        MTLStorageMode::Private,
    );
    (cubes, scratch, scratch_depth)
}

/// The depth texture that a pass binds in the place of the shadow map.
pub(crate) fn dummy_depth(device: &Device) -> Texture {
    new_texture(
        device,
        DEPTH_FORMAT,
        1,
        1,
        MTLTextureUsage::ShaderRead,
        MTLStorageMode::Private,
    )
}

pub(crate) fn shadow_texture(device: &Device, size: u64) -> Texture {
    new_texture(
        device,
        DEPTH_FORMAT,
        size,
        size,
        MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead,
        MTLStorageMode::Private,
    )
}

pub(crate) fn occluder_depth(device: &Device, w: u64, h: u64) -> Texture {
    new_texture(
        device,
        DEPTH_FORMAT,
        w,
        h,
        MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead,
        MTLStorageMode::Private,
    )
}

pub(crate) fn bloom_level(device: &Device, w: u64, h: u64) -> Texture {
    new_texture(
        device,
        BLOOM_FORMAT,
        w,
        h,
        MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead,
        MTLStorageMode::Private,
    )
}

pub(crate) fn picture_texture(device: &Device, format: MTLPixelFormat, w: u64, h: u64) -> Texture {
    new_texture(
        device,
        format,
        w,
        h,
        MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead,
        MTLStorageMode::Private,
    )
}

pub(crate) fn new_ao_targets(device: &Device, caps: &Capabilities, w: u64, h: u64) -> AoTargets {
    let transient = if caps.memoryless {
        MTLStorageMode::Memoryless
    } else {
        MTLStorageMode::Private
    };
    let target = |format| {
        new_texture(
            device,
            format,
            w,
            h,
            MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead,
            MTLStorageMode::Private,
        )
    };
    AoTargets {
        depth: new_texture(
            device,
            DEPTH_FORMAT,
            w,
            h,
            MTLTextureUsage::RenderTarget,
            transient,
        ),
        linear: target(AO_DEPTH_FORMAT),
        raw: target(AO_FORMAT),
        blurred: {
            // Untracked: the fences of the renderer order its writes and reads.
            let d = TextureDescriptor::new();
            d.set_pixel_format(AO_FORMAT);
            d.set_width(w);
            d.set_height(h);
            d.set_usage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
            d.set_resource_options(
                MTLResourceOptions::StorageModePrivate
                    | MTLResourceOptions::HazardTrackingModeUntracked,
            );
            device.new_texture(&d)
        },
    }
}

pub(crate) fn new_cull_slot(device: &Device, capacity: (usize, usize, usize)) -> CullSlot {
    let shared = MTLResourceOptions::StorageModeShared;
    CullSlot {
        objects: device.new_buffer(capacity.0 as u64, shared),
        mesh_args: device.new_buffer(capacity.1 as u64, shared),
        book_args: device.new_buffer(32, shared),
        list: device.new_buffer(capacity.2 as u64, shared),
        capacity,
        tested_books: 0,
        tested_meshes: 0,
    }
}

pub(crate) fn write_cull_slot(
    _device: &Device,
    s: &CullSlot,
    objects: &[CullObject],
    args: &[MeshArgs],
    book_args: &[u32; 8],
) {
    // SAFETY: the buffers are shared, large enough, and no frame in flight uses this slot.
    unsafe {
        std::ptr::copy_nonoverlapping(
            objects.as_ptr(),
            s.objects.contents() as *mut CullObject,
            objects.len(),
        );
        std::ptr::copy_nonoverlapping(
            args.as_ptr(),
            s.mesh_args.contents() as *mut MeshArgs,
            args.len(),
        );
        std::ptr::copy_nonoverlapping(book_args.as_ptr(), s.book_args.contents() as *mut u32, 8);
    }
}

/// The books and the meshes that the culling kernel of a completed frame let through.
pub(crate) fn read_culling(_device: &Device, s: &CullSlot) -> Option<(u32, u32)> {
    // SAFETY: shared buffers that the completed frame wrote.
    unsafe {
        let args = s.mesh_args.contents() as *const MeshArgs;
        Some((
            *(s.book_args.contents() as *const u32).add(1),
            (0..s.tested_meshes as usize)
                .filter(|&i| (*args.add(i)).instance_count != 0)
                .count() as u32,
        ))
    }
}

/// Encodes the copy of `changes` into the book buffer: all fields but the atlas rectangle.
pub(crate) fn copy_books(
    device: &Device,
    commands: &mut FrameCommands<'_>,
    books: &Buffer,
    changes: &[(u32, BookInstance)],
) {
    let data: Vec<BookInstance> = changes.iter().map(|p| p.1).collect();
    let staging = buffer_with(device, &data);
    let stride = size_of::<BookInstance>() as u64;
    let bytes = std::mem::offset_of!(BookInstance, atlas_rect) as u64;
    let blit = commands.new_blit_command_encoder();
    blit.set_label("render3d book updates");
    for (k, &(i, _)) in changes.iter().enumerate() {
        blit.copy_from_buffer(&staging, k as u64 * stride, books, i as u64 * stride, bytes);
    }
    blit.end_encoding();
    commands.cut();
}

pub(crate) fn clear_rects(
    device: &Device,
    commands: &mut FrameCommands<'_>,
    books: &Buffer,
    stale: &[u32],
) {
    let none = vec![[-1.0f32; 4]; stale.len()];
    let staging = buffer_with(device, &none);
    let blit = commands.new_blit_command_encoder();
    let field = std::mem::offset_of!(BookInstance, atlas_rect) as u64;
    for (k, &book) in stale.iter().enumerate() {
        blit.copy_from_buffer(
            &staging,
            k as u64 * 16,
            books,
            book as u64 * size_of::<BookInstance>() as u64 + field,
            16,
        );
    }
    blit.end_encoding();
    commands.cut();
}

/// Encodes the mipmaps of `textures`. A compressed texture brings its own.
pub(crate) fn texture_mips<'a>(
    _device: &Device,
    commands: &mut FrameCommands<'_>,
    textures: impl Iterator<Item = &'a Texture>,
) -> Result<(), Error> {
    let blit = commands.new_blit_command_encoder();
    for t in textures {
        if t.mipmap_level_count() > 1
            && !matches!(
                t.pixel_format(),
                MTLPixelFormat::ASTC_4x4_sRGB | MTLPixelFormat::ASTC_4x4_LDR
            )
        {
            blit.generate_mipmaps(t);
        }
    }
    blit.end_encoding();
    commands.cut();
    Ok(())
}

pub(crate) fn cube_mips(
    _device: &Device,
    commands: &mut FrameCommands<'_>,
    cube: &Texture,
) -> Result<(), Error> {
    let blit = commands.new_blit_command_encoder();
    blit.generate_mipmaps(cube);
    blit.end_encoding();
    Ok(())
}

impl Renderer {
    /// Writes the passes of a frame whose commands grow with the scene to command buffers of
    /// their own (docs/engine/render3d.md, "The command buffers of a frame"). On by default on the
    /// paravirtual driver of a VM, and off elsewhere: these are the passes up to the scene
    /// pass. The reason is a defect of that driver (docs/engine/render3d.md, "Known traps of
    /// Metal", "The paravirtual driver after a full chunk"). No public call shows how full a
    /// chunk is, but a new command buffer starts with a clean state.
    pub fn set_split_long_passes(&mut self, on: bool) {
        self.gpu.split_long_passes = on;
    }

    /// The command buffers of their own of the last frame, for its whole GPU time. `None` if
    /// the frame has only the command buffer of the caller. The GPU time of a split frame runs
    /// from its first command buffer to its last: the adaptive quality and the recorded runs
    /// read this span. A reader of the command buffer of the caller alone sees only the passes
    /// after the scene.
    pub fn frame_span(&self) -> Option<FrameSpan> {
        self.gpu.frame_span.clone()
    }

    /// Measures the GPU time of each render pass of the next frames (Metal counter samples at
    /// the stage boundaries), for the benchmarks. Off by default. Gives false if the GPU
    /// cannot sample them. [`Renderer::pass_times`] gives the time of the vertex stage, of
    /// the fragment stage, and of the whole pass of each render pass. On an Apple GPU the
    /// vertex stage of a pass starts while the passes before it still run: the whole pass
    /// overlaps them, and the stages are the measure. `runbench ... passes` prints them over
    /// the frames of a run (`docs/library/3d.md`, "Recorded runs").
    pub fn set_pass_timing(&mut self, on: bool) -> bool {
        self.gpu.pass_timer = if on {
            super::pass_timer::PassTimer::new(&self.device).map(Arc::new)
        } else {
            None
        };
        self.gpu.pass_timer.is_some()
    }

    /// The GPU time of each render pass of the last frame, with [`Renderer::set_pass_timing`].
    /// Call it after the GPU completed the frame.
    pub fn pass_times(&self) -> Vec<crate::PassTime> {
        self.gpu
            .pass_timer
            .as_ref()
            .map_or(Vec::new(), |t| t.resolve(&self.device))
    }

    fn time_pass(&self, pass: &metal::RenderPassDescriptorRef, label: &str) {
        if let Some(t) = &self.gpu.pass_timer {
            t.attach(pass, label);
        }
    }

    /// Gives the GPU time of this frame to the adaptive quality when `command_buffer`, the
    /// last of the frame, is complete.
    fn time_frame(&self, command_buffer: &CommandBufferRef) {
        let sink = self.gpu_times.clone();
        let span = self.gpu.frame_span.clone();
        let handler = block::ConcreteBlock::new(move |cb: &CommandBufferRef| {
            let ms = span
                .as_ref()
                .map_or_else(|| gpu_time_ms(cb), |s| s.gpu_ms(cb));
            keep_gpu_time(&sink, ms);
        })
        .copy();
        command_buffer.add_completed_handler(&handler);
    }

    /// Encodes the render of `frame` into `command_buffer`, with the BGRA8 IOSurface pixel
    /// buffer `target` as the output (see [`crate::PixelBufferRing`]). The first frame also
    /// encodes the mipmaps of the textures, the shadow map, and the environment.
    pub fn encode_frame(
        &mut self,
        command_buffer: &CommandBufferRef,
        target: &CVPixelBuffer,
        frame: &Frame,
    ) -> Result<FrameStats, Error> {
        if target.get_pixel_format() != kCVPixelFormatType_32BGRA {
            return Err(Error("the target is not a BGRA8 pixel buffer".into()));
        }
        self.check_frame(frame)?;
        let output = self.output_texture(target)?;
        let (out_w, out_h) = (target.get_width() as u64, target.get_height() as u64);
        if let Some(t) = &self.gpu.pass_timer {
            t.begin_frame();
        }
        let mut commands = FrameCommands::new(command_buffer, self.gpu.split_long_passes);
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
        } = self.prepare_frame(&mut commands, (out_w, out_h), frame)?;
        let full = width == out_w && height == out_h;
        let tile = self.targets().msaa_output.is_some();
        // Where the picture of the scene pass goes: the output itself, the scaled picture
        // for the upscale, or the HDR picture for the tone-map pass.
        let picture = match (tile, full && !lens) {
            (true, true) => output.clone(),
            (true, false) => self.target_texture(OUTPUT_FORMAT),
            (false, _) => self.target_texture(HDR_FORMAT),
        };
        let targets = self.targets();
        let (msaa_color, depth_target, msaa_output) = (
            targets.msaa_color.clone(),
            targets.depth.clone(),
            targets.msaa_output.clone(),
        );

        let pass = RenderPassDescriptor::new();
        pass.set_render_target_width(width);
        pass.set_render_target_height(height);
        let color = pass.color_attachments().object_at(0).expect(ATTACHMENT);
        let bg = self.background;
        color.set_clear_color(MTLClearColor::new(
            bg[0] as f64,
            bg[1] as f64,
            bg[2] as f64,
            1.0,
        ));
        color.set_load_action(MTLLoadAction::Clear);
        match (&msaa_color, &msaa_output) {
            (Some(msaa), Some(out_samples)) => {
                // The tone map in tile memory: the HDR samples are never stored.
                color.set_texture(Some(msaa));
                color.set_store_action(MTLStoreAction::DontCare);
                let out = pass.color_attachments().object_at(1).expect(ATTACHMENT);
                out.set_texture(Some(out_samples));
                out.set_load_action(MTLLoadAction::DontCare);
                out.set_resolve_texture(Some(&picture));
                out.set_store_action(MTLStoreAction::MultisampleResolve);
            }
            (Some(msaa), None) => {
                color.set_texture(Some(msaa));
                color.set_resolve_texture(Some(&picture));
                color.set_store_action(MTLStoreAction::MultisampleResolve);
            }
            _ => {
                color.set_texture(Some(&picture));
                color.set_store_action(MTLStoreAction::Store);
            }
        }
        let depth = pass.depth_attachment().expect(ATTACHMENT);
        depth.set_texture(Some(&depth_target));
        depth.set_load_action(MTLLoadAction::Clear);
        depth.set_clear_depth(0.0);
        depth.set_store_action(MTLStoreAction::DontCare);
        self.time_pass(pass, "scene");
        let encoder = commands.new_render_command_encoder(pass);
        encoder.set_label("render3d scene");
        if self.ao_texture.is_some() {
            encoder.wait_for_fence(&self.gpu.ao_ready, metal::MTLRenderStages::Fragment);
        }
        encoder.set_viewport(metal::MTLViewport {
            originX: 0.0,
            originY: 0.0,
            width: width as f64,
            height: height as f64,
            znear: 0.0,
            zfar: 1.0,
        });
        encoder.set_depth_stencil_state(&self.gpu.depth_greater);
        encoder.set_front_facing_winding(MTLWinding::CounterClockwise);
        let sample_index = match (samples > 1, tile) {
            (false, _) => 0,
            (true, false) => 1,
            (true, true) => 2,
        };
        self.culling.current = cull_slot;
        self.draw_scene(encoder, &uniforms, &frustum, sample_index, &moved, focal);
        self.culling.last = self.culling.current.take();
        if tile {
            encoder.set_render_pipeline_state(
                self.gpu
                    .pipelines
                    .tone_map_tile
                    .as_ref()
                    .expect("tile is true only if this pipeline exists"),
            );
            encoder.set_depth_stencil_state(&self.gpu.depth_always);
            encoder.set_cull_mode(MTLCullMode::None);
            set_fragment_value(encoder, index::FRAG_POST, &post);
            encoder.draw_primitives(MTLPrimitiveType::Triangle, 0, 3);
            self.stats.draw_calls += 1;
        }
        if self.ao_texture.is_some() {
            encoder.update_fence(&self.gpu.ao_read, metal::MTLRenderStages::Fragment);
        }
        encoder.end_encoding();
        self.gpu.frame_span = commands.finish();
        if measured {
            self.time_frame(command_buffer);
        }

        if tile && full && !lens {
            self.encode_meter(command_buffer, &output, exposure);
            return Ok(self.stats);
        }
        if lens {
            // The tone-mapped picture: from the scene pass in tile mode, else from the
            // tone-map pass into a picture of the size of the output.
            let (ldr, area) = if tile {
                (picture.clone(), [post.params[2], post.params[3]])
            } else {
                let ldr = self.target_texture(OUTPUT_FORMAT);
                let pass = RenderPassDescriptor::new();
                let color = pass.color_attachments().object_at(0).expect(ATTACHMENT);
                color.set_texture(Some(&ldr));
                color.set_load_action(MTLLoadAction::DontCare);
                color.set_store_action(MTLStoreAction::Store);
                self.time_pass(pass, "tone map");
                let encoder = command_buffer.new_render_command_encoder(pass);
                encoder.set_label("render3d tone map");
                encoder.set_render_pipeline_state(&self.gpu.pipelines.tone_map);
                encoder.set_fragment_texture(index::TEX_SOURCE, Some(&picture));
                set_fragment_value(encoder, index::FRAG_POST, &post);
                encoder.draw_primitives(MTLPrimitiveType::Triangle, 0, 3);
                encoder.end_encoding();
                self.stats.draw_calls += 1;
                (ldr, [1.0, 1.0])
            };
            self.encode_lens(&mut commands, &ldr, area, &output, post)?;
            self.encode_meter(command_buffer, &output, exposure);
            return Ok(self.stats);
        }
        // The tone map of the HDR picture, or the upscale of the tone-mapped picture, into
        // the output.
        let pass = RenderPassDescriptor::new();
        let color = pass.color_attachments().object_at(0).expect(ATTACHMENT);
        color.set_texture(Some(&output));
        color.set_load_action(MTLLoadAction::DontCare);
        color.set_store_action(MTLStoreAction::Store);
        self.time_pass(pass, if tile { "upscale" } else { "tone map" });
        let encoder = command_buffer.new_render_command_encoder(pass);
        encoder.set_label(if tile {
            "render3d upscale"
        } else {
            "render3d tone map"
        });
        encoder.set_render_pipeline_state(if tile {
            &self.gpu.pipelines.upscale
        } else {
            &self.gpu.pipelines.tone_map
        });
        encoder.set_fragment_texture(index::TEX_SOURCE, Some(&picture));
        set_fragment_value(encoder, index::FRAG_POST, &post);
        encoder.draw_primitives(MTLPrimitiveType::Triangle, 0, 3);
        encoder.end_encoding();
        self.stats.draw_calls += 1;
        self.encode_meter(command_buffer, &output, exposure);

        Ok(self.stats)
    }

    /// The metering of the view (docs/engine/render3d.md, "Exposure"): one thread reads a grid of
    /// the output and writes the centre-weighted log luminance of the scene into a shared
    /// buffer; the completion handler keeps it for the next frames.
    fn encode_meter(&mut self, command_buffer: &CommandBufferRef, output: &Texture, exposure: f32) {
        let Some(at) = self.next_meter(self.gpu.meter_buffers.len()) else {
            return;
        };
        let buffer = self.gpu.meter_buffers[at].clone();
        let encoder = command_buffer.new_compute_command_encoder();
        encoder.set_label("render3d metering");
        encoder.set_compute_pipeline_state(&self.gpu.meter);
        encoder.set_texture(0, Some(output));
        encoder.set_buffer(0, Some(&buffer), 0);
        let p = [exposure, 1.0f32, 1.0, 0.0];
        encoder.set_bytes(1, 16, p.as_ptr() as *const c_void);
        encoder.dispatch_thread_groups(MTLSize::new(1, 1, 1), MTLSize::new(32, 18, 1));
        encoder.end_encoding();
        let sink = self.view_log.clone();
        let handler = block::ConcreteBlock::new(move |_: &CommandBufferRef| {
            keep_view_log(&sink, unsafe { *(buffer.contents() as *const f32) });
        })
        .copy();
        command_buffer.add_completed_handler(&handler);
    }

    /// One pass of the bloom into `target`, whose area `size` it draws.
    pub(crate) fn bloom_pass(
        &mut self,
        commands: &mut FrameCommands<'_>,
        step: BloomStep,
        target: &Texture,
        (w, h): (u64, u64),
        source: &Texture,
        uniforms: &crate::gpu::PostUniforms,
    ) -> Result<(), Error> {
        let (pipeline, load, label) = match step {
            BloomStep::Bright => (
                &self.gpu.pipelines.bloom_bright,
                false,
                "render3d bloom bright",
            ),
            BloomStep::Down => (&self.gpu.pipelines.bloom_down, false, "render3d bloom down"),
            BloomStep::Up => (&self.gpu.pipelines.bloom_up, true, "render3d bloom up"),
        };
        let pass = RenderPassDescriptor::new();
        let color = pass.color_attachments().object_at(0).expect(ATTACHMENT);
        color.set_texture(Some(target));
        color.set_load_action(if load {
            MTLLoadAction::Load
        } else {
            MTLLoadAction::DontCare
        });
        color.set_store_action(MTLStoreAction::Store);
        self.time_pass(pass, label.trim_start_matches("render3d "));
        let encoder = commands.new_render_command_encoder(pass);
        encoder.set_label(label);
        encoder.set_viewport(metal::MTLViewport {
            originX: 0.0,
            originY: 0.0,
            width: w as f64,
            height: h as f64,
            znear: 0.0,
            zfar: 1.0,
        });
        encoder.set_render_pipeline_state(pipeline);
        encoder.set_fragment_texture(index::TEX_SOURCE, Some(source));
        set_fragment_value(encoder, index::FRAG_POST, uniforms);
        encoder.draw_primitives(MTLPrimitiveType::Triangle, 0, 3);
        encoder.end_encoding();
        self.stats.draw_calls += 1;
        Ok(())
    }

    /// The pass that draws the lens over `ldr`, with the last level of the bloom, into
    /// `output`.
    pub(crate) fn lens_pass(
        &mut self,
        commands: &mut FrameCommands<'_>,
        output: &Texture,
        ldr: &Texture,
        bloom: &Texture,
        post: &crate::gpu::PostUniforms,
    ) -> Result<(), Error> {
        let pass = RenderPassDescriptor::new();
        let color = pass.color_attachments().object_at(0).expect(ATTACHMENT);
        color.set_texture(Some(output));
        color.set_load_action(MTLLoadAction::DontCare);
        color.set_store_action(MTLStoreAction::Store);
        self.time_pass(pass, "lens");
        let encoder = commands.new_render_command_encoder(pass);
        encoder.set_label("render3d lens");
        encoder.set_render_pipeline_state(&self.gpu.pipelines.lens);
        encoder.set_fragment_texture(index::TEX_SOURCE, Some(ldr));
        encoder.set_fragment_texture(index::TEX_SOURCE + 1, Some(bloom));
        set_fragment_value(encoder, index::FRAG_POST, post);
        encoder.draw_primitives(MTLPrimitiveType::Triangle, 0, 3);
        encoder.end_encoding();
        self.stats.draw_calls += 1;
        Ok(())
    }

    /// Renders `frame` offscreen and reads the result back: an sRGB image of `width` ×
    /// `height`. It waits for the GPU; the app uses [`Renderer::encode_frame`] instead.
    pub fn render_image(&mut self, frame: &Frame, width: u32, height: u32) -> Result<Image, Error> {
        let buffer = new_pixel_buffer(width, height)?;
        let queue = self
            .gpu
            .offscreen_queue
            .get_or_insert_with(|| self.device.new_command_queue())
            .clone();
        let command_buffer = queue.new_command_buffer();
        let result = self.encode_offscreen(command_buffer, &buffer, frame);
        command_buffer.commit();
        command_buffer.wait_until_completed();
        // The metering of this frame, at once: the completion handler may come later.
        if self.active.view_metering > 0.0 {
            let n = self.gpu.meter_buffers.len();
            let last = &self.gpu.meter_buffers[(self.meter_next + n - 1) % n];
            keep_view_log(&self.view_log, unsafe { *(last.contents() as *const f32) });
        }
        let key = buffer.as_concrete_TypeRef() as usize;
        self.gpu
            .output_textures
            .retain(|(b, _)| b.as_concrete_TypeRef() as usize != key);
        result?;
        if command_buffer.status() != metal::MTLCommandBufferStatus::Completed {
            return Err(Error(format!(
                "the GPU did not complete the frame: {:?}",
                command_buffer.status()
            )));
        }
        read_pixel_buffer(&buffer)
    }

    /// The meshes, the books, and the decals. `focal`: the pixels of the render that one
    /// radian of the view covers (the far detail of the models; infinite: the full detail).
    fn draw_scene(
        &mut self,
        encoder: &RenderCommandEncoderRef,
        uniforms: &FrameUniforms,
        frustum: &Frustum,
        sample_index: usize,
        moved: &[MovedDraw],
        focal: f32,
    ) {
        let eye = eye_of(uniforms);
        let baked = self.light.baked.is_some() && uniforms.gi[0] > 0.5;
        let meshes = self.scene_meshes(frustum, eye, focal, baked);
        let books = self
            .book_buffer
            .is_some()
            .then(|| self.book_plan(frustum, eye, moved, baked, focal));
        let decals = self.decal_meshes(frustum);

        set_vertex_value(encoder, index::FRAME, uniforms);
        set_fragment_value(encoder, index::FRAG_FRAME, uniforms);
        set_fragment_value(encoder, index::FRAG_LAMPS, &self.lamps);
        let t = self.pass_textures(uniforms, false);
        encoder.set_fragment_texture(index::TEX_SHADOW, Some(t.shadow));
        encoder.set_fragment_texture(index::TEX_PREFILTERED, Some(t.prefiltered));
        encoder.set_fragment_texture(index::TEX_IRRADIANCE, Some(t.irradiance));
        encoder.set_fragment_texture(index::TEX_REFL, Some(t.refl_cubes));
        encoder.set_fragment_texture(index::TEX_REFL_GRID, Some(t.refl_grid));
        encoder.set_fragment_buffer(index::FRAG_REFL, Some(t.refl_buffer), 0);
        encoder.set_fragment_texture(index::TEX_SPINE_ATLAS, Some(t.atlas));
        encoder.set_fragment_texture(index::TEX_SPINE_IMAGES, Some(t.images));
        encoder.set_fragment_texture(index::TEX_COVER, Some(&self.white));
        encoder.set_fragment_texture(index::TEX_PAGE, Some(&self.white));
        encoder.set_fragment_texture(index::TEX_NOISE, Some(&self.noise));
        encoder.set_fragment_texture(index::TEX_AO, Some(t.ao));
        encoder.set_fragment_buffer(index::FRAG_BOOK_LIGHT, Some(t.book_light), 0);
        encoder.set_fragment_buffer(index::FRAG_PROBES, Some(t.probes), 0);

        if let (Some(vertices), Some(indices)) = (&self.vertex_buffer, &self.index_buffer) {
            encoder.set_vertex_buffer(index::VERTICES, Some(vertices), 0);
            for draw in &meshes {
                let pipelines = if draw.cutout {
                    &self.gpu.pipelines.mesh_cutout
                } else {
                    &self.gpu.pipelines.mesh
                };
                encoder.set_render_pipeline_state(chosen(pipelines, sample_index));
                encoder.set_cull_mode(cull_mode(draw.double_sided));
                let m = &self.materials[draw.material];
                let mut material = m.uniforms;
                let tex = |id: Option<usize>| id.map_or(&self.white, |i| &self.textures[i]);
                let mut light_map = tex(m.light_map);
                if let Some(lighting) = draw.lighting {
                    material.maps[3] = lighting;
                }
                if draw.baked_map
                    && let Some(b) = &self.light.baked
                {
                    light_map = &b.atlas;
                }
                set_fragment_value(encoder, index::FRAG_MATERIAL, &material);
                encoder.set_fragment_texture(index::TEX_BASE, Some(tex(m.base)));
                encoder.set_fragment_texture(index::TEX_NORMAL, Some(tex(m.normal)));
                encoder.set_fragment_texture(index::TEX_EMISSIVE, Some(tex(m.emissive)));
                encoder.set_fragment_texture(index::TEX_LIGHT_MAP, Some(light_map));
                encoder.set_fragment_texture(index::TEX_ORM, Some(tex(m.orm)));
                match draw.indirect {
                    Some((slot, offset)) => encoder.draw_indexed_primitives_indirect(
                        MTLPrimitiveType::Triangle,
                        MTLIndexType::UInt32,
                        indices,
                        0,
                        &self.culling.slots[slot].mesh_args,
                        offset,
                    ),
                    None => encoder.draw_indexed_primitives(
                        MTLPrimitiveType::Triangle,
                        draw.count,
                        MTLIndexType::UInt32,
                        indices,
                        draw.offset,
                    ),
                }
            }
        }

        if let Some(plan) = &books {
            self.draw_books(encoder, plan, sample_index, moved);
        }
        self.draw_decals(encoder, &decals, sample_index);
    }

    fn draw_decals(
        &self,
        encoder: &RenderCommandEncoderRef,
        decals: &[DecalMesh],
        sample_index: usize,
    ) {
        let (Some(vertices), Some(indices)) = (&self.vertex_buffer, &self.index_buffer) else {
            return;
        };
        let Some(pipeline) = self.gpu.pipelines.decal[sample_index].as_ref() else {
            return;
        };
        if decals.is_empty() {
            return;
        }
        encoder.set_render_pipeline_state(pipeline);
        encoder.set_depth_stencil_state(&self.gpu.depth_test_only);
        encoder.set_cull_mode(MTLCullMode::None);
        encoder.set_vertex_buffer(index::VERTICES, Some(vertices), 0);
        for d in decals {
            let m = &self.materials[d.material];
            set_fragment_value(encoder, index::FRAG_MATERIAL, &m.uniforms);
            let tex = m.base.map_or(&self.white, |i| &self.textures[i]);
            encoder.set_fragment_texture(index::TEX_BASE, Some(tex));
            encoder.draw_indexed_primitives(
                MTLPrimitiveType::Triangle,
                d.count,
                MTLIndexType::UInt32,
                indices,
                d.offset,
            );
        }
        encoder.set_depth_stencil_state(&self.gpu.depth_greater);
    }

    pub(crate) fn encode_occluders(
        &mut self,
        commands: &mut FrameCommands<'_>,
        uniforms: &FrameUniforms,
        depth_texture: &Texture,
        meshes: &[DepthMesh],
    ) -> Result<(), Error> {
        let pass = RenderPassDescriptor::new();
        let depth = pass.depth_attachment().expect(ATTACHMENT);
        depth.set_texture(Some(depth_texture));
        depth.set_load_action(MTLLoadAction::Clear);
        depth.set_clear_depth(0.0);
        depth.set_store_action(MTLStoreAction::Store);
        self.time_pass(pass, "occluders");
        let encoder = commands.new_render_command_encoder(pass);
        encoder.set_label("render3d occluders");
        encoder.set_depth_stencil_state(&self.gpu.depth_greater);
        encoder.set_front_facing_winding(MTLWinding::CounterClockwise);
        encoder.set_render_pipeline_state(&self.gpu.pipelines.mesh_shadow);
        let (vertices, indices) = (
            self.vertex_buffer.as_ref().expect(CULLING_HAS_MESHES),
            self.index_buffer.as_ref().expect(CULLING_HAS_MESHES),
        );
        encoder.set_vertex_buffer(index::VERTICES, Some(vertices), 0);
        set_vertex_value(encoder, index::FRAME, uniforms);
        for mesh in meshes {
            encoder.set_cull_mode(cull_mode(mesh.double_sided));
            encoder.draw_indexed_primitives(
                MTLPrimitiveType::Triangle,
                mesh.count,
                MTLIndexType::UInt32,
                indices,
                mesh.offset,
            );
        }
        encoder.end_encoding();
        commands.cut();
        Ok(())
    }

    pub(crate) fn dispatch_culling(
        &mut self,
        commands: &mut FrameCommands<'_>,
        slot: usize,
        params: &CullParams,
        depth_texture: &Texture,
    ) -> Result<(), Error> {
        let s = &self.culling.slots[slot];
        let encoder = commands.new_compute_command_encoder();
        encoder.set_label("render3d culling");
        encoder.set_compute_pipeline_state(&self.gpu.cull_kernel);
        encoder.set_buffer(0, Some(&s.objects), 0);
        encoder.set_bytes(
            1,
            size_of::<CullParams>() as u64,
            params as *const CullParams as *const c_void,
        );
        encoder.set_buffer(2, Some(&s.mesh_args), 0);
        encoder.set_buffer(3, Some(&s.book_args), 0);
        encoder.set_buffer(4, Some(&s.list), 0);
        encoder.set_texture(0, Some(depth_texture));
        encoder.dispatch_thread_groups(
            MTLSize::new((params.count as u64).div_ceil(64), 1, 1),
            MTLSize::new(64, 1, 1),
        );
        encoder.end_encoding();
        Ok(())
    }

    /// The screen-space occlusion of the frame (docs/engine/render3d.md, "Screen-space
    /// occlusion"): the depth pass of [`Renderer::ao_plan`], the occlusion of each pixel, and
    /// the blur over its 4 × 4 pattern. Gives the blurred occlusion and the size of its area.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn encode_ao(
        &mut self,
        commands: &mut FrameCommands<'_>,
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
        let viewport = metal::MTLViewport {
            originX: 0.0,
            originY: 0.0,
            width: area[0] as f64,
            height: area[1] as f64,
            znear: 0.0,
            zfar: 1.0,
        };

        let pass = RenderPassDescriptor::new();
        pass.set_render_target_width(area[0]);
        pass.set_render_target_height(area[1]);
        let color = pass.color_attachments().object_at(0).expect(ATTACHMENT);
        color.set_texture(Some(&linear));
        color.set_load_action(MTLLoadAction::Clear);
        color.set_clear_color(MTLClearColor::new(AO_FAR, 0.0, 0.0, 0.0));
        color.set_store_action(MTLStoreAction::Store);
        let depth = pass.depth_attachment().expect(ATTACHMENT);
        depth.set_texture(Some(&depth_tex));
        depth.set_load_action(MTLLoadAction::Clear);
        depth.set_clear_depth(0.0);
        depth.set_store_action(MTLStoreAction::DontCare);
        self.time_pass(pass, "occlusion depth");
        let encoder = commands.new_render_command_encoder(pass);
        encoder.set_label("render3d occlusion depth");
        encoder.set_viewport(viewport);
        encoder.set_depth_stencil_state(&self.gpu.depth_greater);
        encoder.set_front_facing_winding(MTLWinding::CounterClockwise);
        set_vertex_value(encoder, index::FRAME, uniforms);
        set_fragment_value(encoder, index::FRAG_FRAME, uniforms);
        if let (Some(vertices), Some(indices)) = (&self.vertex_buffer, &self.index_buffer) {
            encoder.set_render_pipeline_state(&self.gpu.pipelines.ao_depth_mesh);
            encoder.set_vertex_buffer(index::VERTICES, Some(vertices), 0);
            for mesh in &plan.meshes {
                encoder.set_cull_mode(cull_mode(mesh.double_sided));
                encoder.draw_indexed_primitives(
                    MTLPrimitiveType::Triangle,
                    mesh.count,
                    MTLIndexType::UInt32,
                    indices,
                    mesh.offset,
                );
            }
        }
        if let (Some(books), Some(b)) = (&self.book_buffer, &plan.books) {
            set_vertex_value(encoder, index::BOOK_DRAW, &b.draw);
            encoder.set_vertex_buffer(index::INSTANCES, Some(books), 0);
            encoder.set_vertex_buffer(index::BOOK_MESH, Some(&self.book_mesh), 0);
            encoder.set_vertex_buffer(index::BOOK_LIST, Some(&self.dummy_buffer), 0);
            encoder.set_render_pipeline_state(&self.gpu.pipelines.ao_depth_book);
            encoder.set_cull_mode(MTLCullMode::Back);
            for &(start, count) in &b.ranges {
                encoder.draw_primitives_instanced_base_instance(
                    MTLPrimitiveType::Triangle,
                    0,
                    BOOK_VERTICES,
                    count as u64,
                    start as u64,
                );
            }
            if let (Some(markers), Some(ranges)) = (&self.marker_buffer, &b.markers) {
                encoder.set_render_pipeline_state(&self.gpu.pipelines.ao_depth_marker);
                encoder.set_cull_mode(MTLCullMode::None);
                encoder.set_vertex_buffer(index::MARKERS, Some(markers), 0);
                for &(first, count) in ranges {
                    encoder.draw_primitives_instanced_base_instance(
                        MTLPrimitiveType::Triangle,
                        0,
                        2 * BOOK_VERTICES,
                        count as u64,
                        first as u64,
                    );
                }
            }
        }
        encoder.end_encoding();
        commands.cut();
        for (target, source, pipeline, label) in [
            (&raw, &linear, &self.gpu.pipelines.ao, "render3d occlusion"),
            (
                &blurred,
                &raw,
                &self.gpu.pipelines.ao_blur,
                "render3d occlusion blur",
            ),
        ] {
            let pass = RenderPassDescriptor::new();
            pass.set_render_target_width(area[0]);
            pass.set_render_target_height(area[1]);
            let color = pass.color_attachments().object_at(0).expect(ATTACHMENT);
            color.set_texture(Some(target));
            color.set_load_action(MTLLoadAction::DontCare);
            color.set_store_action(MTLStoreAction::Store);
            self.time_pass(pass, label.trim_start_matches("render3d "));
            let encoder = commands.new_render_command_encoder(pass);
            encoder.set_label(label);
            let blur = std::ptr::eq(target, &blurred);
            if blur {
                encoder.wait_for_fence(&self.gpu.ao_read, metal::MTLRenderStages::Fragment);
            }
            encoder.set_viewport(viewport);
            encoder.set_render_pipeline_state(pipeline);
            encoder.set_fragment_texture(index::TEX_SOURCE, Some(source));
            set_fragment_value(encoder, index::FRAG_POST, &plan.uniforms);
            encoder.draw_primitives(MTLPrimitiveType::Triangle, 0, 3);
            if blur {
                encoder.update_fence(&self.gpu.ao_ready, metal::MTLRenderStages::Fragment);
            }
            encoder.end_encoding();
            self.stats.draw_calls += 1;
        }
        Ok((blurred, area))
    }

    /// The books in their places, their markers, their contact shadows, and the moved books.
    fn draw_books(
        &self,
        encoder: &RenderCommandEncoderRef,
        plan: &BookPlan,
        sample_index: usize,
        moved: &[MovedDraw],
    ) {
        let pipelines = &self.gpu.pipelines;
        let (book, spine) = (
            chosen(&pipelines.book, sample_index),
            chosen(&pipelines.spine, sample_index),
        );
        // The books in their places read no light map and no page: the moved books set
        // their own.
        encoder.set_fragment_texture(index::TEX_LIGHT_MAP, Some(&self.white));
        encoder.set_fragment_texture(index::TEX_PAGE, Some(&self.white));
        encoder.set_render_pipeline_state(book);
        encoder.set_cull_mode(MTLCullMode::Back);
        encoder.set_vertex_buffer(index::INSTANCES, self.book_buffer.as_deref(), 0);
        encoder.set_vertex_buffer(index::BOOK_MESH, Some(&self.book_mesh), 0);
        encoder.set_fragment_buffer(index::FRAG_BOOKS, self.book_buffer.as_deref(), 0);
        set_fragment_value(encoder, index::FRAG_BOOK_DRAW, &BookDraw::PLAIN);
        set_fragment_value(encoder, index::FRAG_MATERIAL, &self.book_uniforms());
        let list = self
            .culling
            .current
            .map_or(&self.dummy_buffer, |s| &self.culling.slots[s].list);
        encoder.set_vertex_buffer(index::BOOK_LIST, Some(list), 0);
        for group in &plan.groups {
            match group {
                BookGroup::Culled { draw, slot } => {
                    set_vertex_value(encoder, index::BOOK_DRAW, draw);
                    for (pipeline, offset) in [(spine, 0), (book, 16)] {
                        encoder.set_render_pipeline_state(pipeline);
                        encoder.draw_primitives_indirect(
                            MTLPrimitiveType::Triangle,
                            &self.culling.slots[*slot].book_args,
                            offset,
                        );
                    }
                }
                BookGroup::Ranges {
                    draw,
                    spine: spine_vertices,
                    faces,
                    ranges,
                } => {
                    set_vertex_value(encoder, index::BOOK_DRAW, draw);
                    for (pipeline, (first, vertices)) in [(spine, *spine_vertices), (book, *faces)]
                    {
                        encoder.set_render_pipeline_state(pipeline);
                        for &(start, count) in ranges {
                            encoder.draw_primitives_instanced_base_instance(
                                MTLPrimitiveType::Triangle,
                                first,
                                vertices,
                                count as u64,
                                start as u64,
                            );
                        }
                    }
                }
            }
        }
        set_vertex_value(encoder, index::BOOK_DRAW, &plan.draw);
        let marker = chosen(&pipelines.marker, sample_index);
        if let (false, Some(markers)) = (plan.markers.is_empty(), &self.marker_buffer) {
            encoder.set_render_pipeline_state(marker);
            encoder.set_cull_mode(MTLCullMode::None);
            encoder.set_vertex_buffer(index::MARKERS, Some(markers), 0);
            for &(first, count) in &plan.markers {
                encoder.draw_primitives_instanced_base_instance(
                    MTLPrimitiveType::Triangle,
                    0,
                    2 * BOOK_VERTICES,
                    count as u64,
                    first as u64,
                );
            }
        }
        let contact = chosen(&pipelines.contact, sample_index);
        if let (Some(ranges), Some(b)) = (&plan.contacts, &self.light.baked) {
            encoder.set_render_pipeline_state(contact);
            encoder.set_depth_stencil_state(&self.gpu.depth_test_only);
            encoder.set_cull_mode(MTLCullMode::None);
            encoder.set_vertex_buffer(index::CONTACTS, Some(&b.contacts), 0);
            for &(start, count) in ranges {
                encoder.draw_primitives_instanced_base_instance(
                    MTLPrimitiveType::Triangle,
                    0,
                    6,
                    count as u64,
                    start as u64,
                );
            }
            encoder.set_depth_stencil_state(&self.gpu.depth_greater);
        }
        for (m, p) in moved.iter().zip(&plan.moved) {
            encoder.set_cull_mode(MTLCullMode::Back);
            set_vertex_value(encoder, index::INSTANCES, &m.instance);
            set_fragment_value(encoder, index::FRAG_BOOKS, &m.instance);
            encoder.set_fragment_texture(
                index::TEX_PAGE,
                Some(m.page.as_ref().unwrap_or(&self.white)),
            );
            encoder.set_fragment_texture(index::TEX_LIGHT_MAP, Some(self.moved_light_map(m)));
            set_vertex_value(encoder, index::BOOK_DRAW, &p.draw);
            set_fragment_value(encoder, index::FRAG_BOOK_DRAW, &p.draw);
            encoder.set_fragment_texture(
                index::TEX_COVER,
                Some(m.cover.as_ref().unwrap_or(&self.white)),
            );
            encoder.set_render_pipeline_state(spine);
            encoder.draw_primitives(MTLPrimitiveType::Triangle, 0, p.spine);
            encoder.set_render_pipeline_state(book);
            encoder.draw_primitives(MTLPrimitiveType::Triangle, p.spine, p.end - p.spine);
            if let Some(lying) = p.contact {
                encoder.set_render_pipeline_state(contact);
                encoder.set_depth_stencil_state(&self.gpu.depth_test_only);
                encoder.set_cull_mode(MTLCullMode::None);
                set_vertex_value(encoder, index::CONTACTS, &lying);
                encoder.draw_primitives(MTLPrimitiveType::Triangle, 0, 6);
                encoder.set_depth_stencil_state(&self.gpu.depth_greater);
            }
            if p.marker {
                encoder.set_render_pipeline_state(marker);
                encoder.set_cull_mode(MTLCullMode::None);
                set_vertex_value(encoder, index::MARKERS, &0u32);
                encoder.draw_primitives(MTLPrimitiveType::Triangle, 0, 2 * BOOK_VERTICES);
            }
        }
    }

    /// Draws one face of the cube map `cube` with the depth `depth_tex`: the scene with the
    /// values of `uniforms`.
    pub(crate) fn draw_cube_face(
        &mut self,
        commands: &mut FrameCommands<'_>,
        label: &str,
        (cube, depth_tex): (&Texture, &Texture),
        face: u32,
        uniforms: &FrameUniforms,
        frustum: &Frustum,
    ) -> Result<(), Error> {
        let bg = self.background;
        let pass = RenderPassDescriptor::new();
        let color = pass.color_attachments().object_at(0).expect(ATTACHMENT);
        color.set_texture(Some(cube));
        color.set_slice(face as u64);
        color.set_load_action(MTLLoadAction::Clear);
        color.set_clear_color(MTLClearColor::new(
            bg[0] as f64,
            bg[1] as f64,
            bg[2] as f64,
            1.0,
        ));
        color.set_store_action(MTLStoreAction::Store);
        let depth = pass.depth_attachment().expect(ATTACHMENT);
        depth.set_texture(Some(depth_tex));
        depth.set_load_action(MTLLoadAction::Clear);
        depth.set_clear_depth(0.0);
        depth.set_store_action(MTLStoreAction::DontCare);
        let encoder = commands.new_render_command_encoder(pass);
        encoder.set_label(label);
        encoder.set_depth_stencil_state(&self.gpu.depth_greater);
        encoder.set_front_facing_winding(MTLWinding::Clockwise);
        self.draw_scene(encoder, uniforms, frustum, 0, &[], f32::INFINITY);
        encoder.end_encoding();
        commands.cut();
        Ok(())
    }

    /// The filter of the cube map `source` into `level` of the six faces of `target` from
    /// `first_layer`.
    pub(crate) fn filter_cube(
        &mut self,
        commands: &mut FrameCommands<'_>,
        filter: CubeFilter,
        source: &Texture,
        (target, first_layer, level): (&Texture, u32, u32),
        roughness: f32,
        source_size: f32,
    ) -> Result<(), Error> {
        let pipeline = match filter {
            CubeFilter::Prefilter => &self.gpu.pipelines.prefilter,
            CubeFilter::Irradiance => &self.gpu.pipelines.irradiance,
        };
        let source_mips = source.mipmap_level_count() as f32;
        for face in 0..6u32 {
            let pass = RenderPassDescriptor::new();
            let color = pass.color_attachments().object_at(0).expect(ATTACHMENT);
            color.set_texture(Some(target));
            color.set_slice((first_layer + face) as u64);
            color.set_level(level as u64);
            color.set_load_action(MTLLoadAction::DontCare);
            color.set_store_action(MTLStoreAction::Store);
            let encoder = commands.new_render_command_encoder(pass);
            encoder.set_render_pipeline_state(pipeline);
            encoder.set_fragment_texture(index::TEX_SOURCE, Some(source));
            let u = FilterUniforms {
                params: [face as f32, roughness, source_size, source_mips],
            };
            set_fragment_value(encoder, index::FRAG_POST, &u);
            encoder.draw_primitives(MTLPrimitiveType::Triangle, 0, 3);
            encoder.end_encoding();
        }
        Ok(())
    }

    pub(crate) fn encode_shadow_map(
        &mut self,
        commands: &mut FrameCommands<'_>,
    ) -> Result<(), Error> {
        let Some(shadow) = &self.shadow else {
            return Ok(());
        };
        let pass = RenderPassDescriptor::new();
        let depth = pass.depth_attachment().expect(ATTACHMENT);
        depth.set_texture(Some(&shadow.map));
        depth.set_load_action(MTLLoadAction::Clear);
        depth.set_clear_depth(1.0);
        depth.set_store_action(MTLStoreAction::Store);
        let encoder = commands.new_render_command_encoder(pass);
        encoder.set_label("render3d shadow map");
        encoder.set_depth_stencil_state(&self.gpu.depth_less);
        encoder.set_cull_mode(MTLCullMode::None);
        encoder.set_depth_bias(0.0, 1.5, 0.0);
        let mut uniforms = self.frame_uniforms(shadow.view_proj, Vec3::ZERO, false);
        uniforms.view_proj = shadow.view_proj;
        set_vertex_value(encoder, index::FRAME, &uniforms);
        if let (Some(vertices), Some(indices)) = (&self.vertex_buffer, &self.index_buffer) {
            encoder.set_render_pipeline_state(&self.gpu.pipelines.mesh_shadow);
            encoder.set_vertex_buffer(index::VERTICES, Some(vertices), 0);
            for (offset, count) in self.shadow_meshes() {
                encoder.draw_indexed_primitives(
                    MTLPrimitiveType::Triangle,
                    count,
                    MTLIndexType::UInt32,
                    indices,
                    offset,
                );
            }
        }
        if let Some(books) = &self.book_buffer {
            encoder.set_render_pipeline_state(&self.gpu.pipelines.book_shadow);
            encoder.set_vertex_buffer(index::INSTANCES, Some(books), 0);
            encoder.draw_primitives_instanced(
                MTLPrimitiveType::Triangle,
                0,
                BOOK_VERTICES,
                self.book_count as u64,
            );
            if let Some(markers) = &self.marker_buffer {
                encoder.set_render_pipeline_state(&self.gpu.pipelines.marker_shadow);
                encoder.set_vertex_buffer(index::MARKERS, Some(markers), 0);
                encoder.draw_primitives_instanced(
                    MTLPrimitiveType::Triangle,
                    0,
                    2 * BOOK_VERTICES,
                    self.marker_count as u64,
                );
            }
        }
        encoder.end_encoding();
        commands.cut();
        Ok(())
    }

    pub(crate) fn new_targets(&self, width: u64, height: u64, samples: u64) -> Targets {
        let transient = if self.caps.memoryless {
            MTLStorageMode::Memoryless
        } else {
            MTLStorageMode::Private
        };
        let multisample = |format| {
            let d = TextureDescriptor::new();
            d.set_texture_type(MTLTextureType::D2Multisample);
            d.set_pixel_format(format);
            d.set_width(width);
            d.set_height(height);
            d.set_sample_count(samples);
            d.set_usage(MTLTextureUsage::RenderTarget);
            d.set_storage_mode(transient);
            self.device.new_texture(&d)
        };
        let tile = samples > 1 && self.gpu.pipelines.tone_map_tile.is_some();
        let (msaa_color, depth) = if samples > 1 {
            (Some(multisample(HDR_FORMAT)), multisample(DEPTH_FORMAT))
        } else {
            (
                None,
                new_texture(
                    &self.device,
                    DEPTH_FORMAT,
                    width,
                    height,
                    MTLTextureUsage::RenderTarget,
                    transient,
                ),
            )
        };
        Targets {
            width,
            height,
            samples,
            msaa_color,
            depth,
            msaa_output: tile.then(|| multisample(OUTPUT_FORMAT)),
            scaled: None,
            resolve: None,
            ao: None,
            bloom: Vec::new(),
        }
    }

    /// The Metal texture of the IOSurface of a pixel buffer. The renderer keeps the last
    /// few, so that a ring of pixel buffers costs no new texture per frame.
    fn output_texture(&mut self, buffer: &CVPixelBuffer) -> Result<Texture, Error> {
        let key = buffer.as_concrete_TypeRef() as usize;
        if let Some((_, t)) = self
            .gpu
            .output_textures
            .iter()
            .find(|(b, _)| b.as_concrete_TypeRef() as usize == key)
        {
            return Ok(t.clone());
        }
        let surface = unsafe { CVPixelBufferGetIOSurface(buffer.as_concrete_TypeRef()) };
        if surface.is_null() {
            return Err(Error("the pixel buffer has no IOSurface".into()));
        }
        let d = TextureDescriptor::new();
        d.set_pixel_format(OUTPUT_FORMAT);
        d.set_width(buffer.get_width() as u64);
        d.set_height(buffer.get_height() as u64);
        d.set_usage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
        d.set_storage_mode(if self.device.has_unified_memory() {
            MTLStorageMode::Shared
        } else {
            MTLStorageMode::Managed
        });
        let texture: *mut Object = unsafe {
            msg_send![self.device.as_ref(), newTextureWithDescriptor: d.as_ptr() as *mut Object
                                                               iosurface: surface as *mut c_void
                                                                   plane: 0u64]
        };
        if texture.is_null() {
            return Err(Error("Metal makes no texture of the pixel buffer".into()));
        }
        let texture = unsafe { Texture::from_ptr(texture as *mut _) };
        self.gpu
            .output_textures
            .push_back((buffer.clone(), texture.clone()));
        while self.gpu.output_textures.len() > 6 {
            self.gpu.output_textures.pop_front();
        }
        Ok(texture)
    }
}

/// The pipeline of the sample mode of the pass.
fn chosen(
    pipelines: &[Option<RenderPipelineState>; 3],
    sample_index: usize,
) -> &RenderPipelineState {
    pipelines[sample_index]
        .as_ref()
        .expect("Pipelines::new fills each sample mode that the GPU can use")
}

impl Pipelines {
    fn new(device: &Device, library: &Library, msaa4: bool, tile: bool) -> Result<Self, Error> {
        let mut mesh = [None, None, None];
        let mut mesh_cutout = [None, None, None];
        let mut book = [None, None, None];
        let mut spine = [None, None, None];
        let mut marker = [None, None, None];
        let mut contact = [None, None, None];
        let mut decal = [None, None, None];
        for (i, samples) in [1u64, 4, 4].into_iter().enumerate() {
            if samples == 4 && !msaa4 || i == 2 && !tile {
                continue;
            }
            let tile_output = i == 2;
            contact[i] = Some(multiply_pipeline(
                device,
                library,
                ("contact shadows", "contact_vertex", "contact_fragment"),
                samples,
                tile_output,
            )?);
            decal[i] = Some(multiply_pipeline(
                device,
                library,
                ("decals", "mesh_vertex", "decal_fragment"),
                samples,
                tile_output,
            )?);
            mesh[i] = Some(pipeline(
                device,
                library,
                "mesh",
                "mesh_vertex",
                Some("mesh_fragment"),
                Some(HDR_FORMAT),
                true,
                samples,
                tile_output,
            )?);
            mesh_cutout[i] = Some(pipeline(
                device,
                library,
                "mesh cut-out",
                "mesh_vertex",
                Some("mesh_cutout_fragment"),
                Some(HDR_FORMAT),
                true,
                samples,
                tile_output,
            )?);
            book[i] = Some(pipeline(
                device,
                library,
                "book",
                "book_vertex",
                Some("book_fragment"),
                Some(HDR_FORMAT),
                true,
                samples,
                tile_output,
            )?);
            spine[i] = Some(pipeline(
                device,
                library,
                "book spine",
                "book_vertex",
                Some("book_spine_fragment"),
                Some(HDR_FORMAT),
                true,
                samples,
                tile_output,
            )?);
            marker[i] = Some(pipeline(
                device,
                library,
                "marker",
                "marker_vertex",
                Some("marker_fragment"),
                Some(HDR_FORMAT),
                true,
                samples,
                tile_output,
            )?);
        }
        Ok(Pipelines {
            mesh,
            mesh_cutout,
            book,
            spine,
            marker,
            contact,
            decal,
            tone_map_tile: if tile {
                Some(tone_map_tile_pipeline(device, library)?)
            } else {
                None
            },
            ao_depth_mesh: pipeline(
                device,
                library,
                "occlusion depth meshes",
                "mesh_shadow_vertex",
                Some("ao_depth_fragment"),
                Some(AO_DEPTH_FORMAT),
                true,
                1,
                false,
            )?,
            ao_depth_book: pipeline(
                device,
                library,
                "occlusion depth books",
                "book_vertex",
                Some("ao_depth_fragment"),
                Some(AO_DEPTH_FORMAT),
                true,
                1,
                false,
            )?,
            ao_depth_marker: pipeline(
                device,
                library,
                "occlusion depth markers",
                "marker_vertex",
                Some("ao_depth_fragment"),
                Some(AO_DEPTH_FORMAT),
                true,
                1,
                false,
            )?,
            ao: pipeline(
                device,
                library,
                "occlusion",
                "fullscreen_vertex",
                Some("ao_fragment"),
                Some(AO_FORMAT),
                false,
                1,
                false,
            )?,
            ao_blur: pipeline(
                device,
                library,
                "occlusion blur",
                "fullscreen_vertex",
                Some("ao_blur_fragment"),
                Some(AO_FORMAT),
                false,
                1,
                false,
            )?,
            marker_shadow: pipeline(
                device,
                library,
                "marker shadow",
                "marker_shadow_vertex",
                None,
                None,
                true,
                1,
                false,
            )?,
            mesh_shadow: pipeline(
                device,
                library,
                "mesh shadow",
                "mesh_shadow_vertex",
                None,
                None,
                true,
                1,
                false,
            )?,
            book_shadow: pipeline(
                device,
                library,
                "book shadow",
                "book_shadow_vertex",
                None,
                None,
                true,
                1,
                false,
            )?,
            tone_map: pipeline(
                device,
                library,
                "tone map",
                "fullscreen_vertex",
                Some("tone_map_fragment"),
                Some(OUTPUT_FORMAT),
                false,
                1,
                false,
            )?,
            upscale: pipeline(
                device,
                library,
                "upscale",
                "fullscreen_vertex",
                Some("upscale_fragment"),
                Some(OUTPUT_FORMAT),
                false,
                1,
                false,
            )?,
            bloom_bright: pipeline(
                device,
                library,
                "bloom bright",
                "fullscreen_vertex",
                Some("bloom_bright_fragment"),
                Some(BLOOM_FORMAT),
                false,
                1,
                false,
            )?,
            bloom_down: pipeline(
                device,
                library,
                "bloom down",
                "fullscreen_vertex",
                Some("bloom_down_fragment"),
                Some(BLOOM_FORMAT),
                false,
                1,
                false,
            )?,
            bloom_up: add_pipeline(device, library)?,
            lens: pipeline(
                device,
                library,
                "lens",
                "fullscreen_vertex",
                Some("lens_fragment"),
                Some(OUTPUT_FORMAT),
                false,
                1,
                false,
            )?,
            prefilter: pipeline(
                device,
                library,
                "prefilter",
                "fullscreen_vertex",
                Some("prefilter_fragment"),
                Some(HDR_FORMAT),
                false,
                1,
                false,
            )?,
            irradiance: pipeline(
                device,
                library,
                "irradiance",
                "fullscreen_vertex",
                Some("irradiance_fragment"),
                Some(HDR_FORMAT),
                false,
                1,
                false,
            )?,
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn pipeline(
    device: &Device,
    library: &Library,
    label: &str,
    vertex: &str,
    fragment: Option<&str>,
    color: Option<MTLPixelFormat>,
    depth: bool,
    samples: u64,
    tile_output: bool,
) -> Result<RenderPipelineState, Error> {
    let function = |name: &str| {
        library
            .get_function(name, None)
            .map_err(|e| Error(format!("no shader function {name}: {e}")))
    };
    let d = RenderPipelineDescriptor::new();
    d.set_label(label);
    let vertex_function = function(vertex)?;
    d.set_vertex_function(Some(&vertex_function));
    if let Some(fragment) = fragment {
        let fragment_function = function(fragment)?;
        d.set_fragment_function(Some(&fragment_function));
    }
    if let Some(format) = color {
        d.color_attachments()
            .object_at(0)
            .expect(ATTACHMENT)
            .set_pixel_format(format);
    }
    if tile_output {
        // The scene pass with the tone map in tile memory has the output as a second
        // attachment; only the tone map writes it.
        let out = d.color_attachments().object_at(1).expect(ATTACHMENT);
        out.set_pixel_format(OUTPUT_FORMAT);
        out.set_write_mask(metal::MTLColorWriteMask::empty());
    }
    if depth {
        d.set_depth_attachment_pixel_format(DEPTH_FORMAT);
    }
    d.set_sample_count(samples);
    device
        .new_render_pipeline_state(&d)
        .map_err(|e| Error(format!("pipeline {label}: {e}")))
}

/// The step up of the bloom: the colour of the fragment added to the target.
fn add_pipeline(device: &Device, library: &Library) -> Result<RenderPipelineState, Error> {
    let function = |name: &str| {
        library
            .get_function(name, None)
            .map_err(|e| Error(format!("no shader function {name}: {e}")))
    };
    let d = RenderPipelineDescriptor::new();
    d.set_label("bloom up");
    let (vertex, fragment) = (
        function("fullscreen_vertex")?,
        function("bloom_up_fragment")?,
    );
    d.set_vertex_function(Some(&vertex));
    d.set_fragment_function(Some(&fragment));
    let color = d.color_attachments().object_at(0).expect(ATTACHMENT);
    color.set_pixel_format(BLOOM_FORMAT);
    color.set_blending_enabled(true);
    color.set_source_rgb_blend_factor(metal::MTLBlendFactor::One);
    color.set_destination_rgb_blend_factor(metal::MTLBlendFactor::One);
    color.set_source_alpha_blend_factor(metal::MTLBlendFactor::Zero);
    color.set_destination_alpha_blend_factor(metal::MTLBlendFactor::One);
    device
        .new_render_pipeline_state(&d)
        .map_err(|e| Error(format!("pipeline bloom up: {e}")))
}

/// The contact shadows of the books and the decals: the colour of the scene times the colour
/// of the fragment.
fn multiply_pipeline(
    device: &Device,
    library: &Library,
    (label, vertex, fragment): (&str, &str, &str),
    samples: u64,
    tile_output: bool,
) -> Result<RenderPipelineState, Error> {
    let function = |name: &str| {
        library
            .get_function(name, None)
            .map_err(|e| Error(format!("no shader function {name}: {e}")))
    };
    let d = RenderPipelineDescriptor::new();
    d.set_label(label);
    let (vertex, fragment) = (function(vertex)?, function(fragment)?);
    d.set_vertex_function(Some(&vertex));
    d.set_fragment_function(Some(&fragment));
    let color = d.color_attachments().object_at(0).expect(ATTACHMENT);
    color.set_pixel_format(HDR_FORMAT);
    color.set_blending_enabled(true);
    color.set_source_rgb_blend_factor(metal::MTLBlendFactor::DestinationColor);
    color.set_destination_rgb_blend_factor(metal::MTLBlendFactor::Zero);
    color.set_source_alpha_blend_factor(metal::MTLBlendFactor::Zero);
    color.set_destination_alpha_blend_factor(metal::MTLBlendFactor::One);
    if tile_output {
        let out = d.color_attachments().object_at(1).expect(ATTACHMENT);
        out.set_pixel_format(OUTPUT_FORMAT);
        out.set_write_mask(metal::MTLColorWriteMask::empty());
    }
    d.set_depth_attachment_pixel_format(DEPTH_FORMAT);
    d.set_sample_count(samples);
    device
        .new_render_pipeline_state(&d)
        .map_err(|e| Error(format!("pipeline {label}: {e}")))
}

/// The tone map at the end of the scene pass: it reads the HDR samples in tile memory and
/// writes the output samples, which the pass resolves into the output texture.
fn tone_map_tile_pipeline(
    device: &Device,
    library: &Library,
) -> Result<RenderPipelineState, Error> {
    let function = |name: &str| {
        library
            .get_function(name, None)
            .map_err(|e| Error(format!("no shader function {name}: {e}")))
    };
    let d = RenderPipelineDescriptor::new();
    d.set_label("tone map in tile memory");
    let (vertex, fragment) = (
        function("fullscreen_vertex")?,
        function("tone_map_tile_fragment")?,
    );
    d.set_vertex_function(Some(&vertex));
    d.set_fragment_function(Some(&fragment));
    let hdr = d.color_attachments().object_at(0).expect(ATTACHMENT);
    hdr.set_pixel_format(HDR_FORMAT);
    hdr.set_write_mask(metal::MTLColorWriteMask::empty());
    d.color_attachments()
        .object_at(1)
        .expect(ATTACHMENT)
        .set_pixel_format(OUTPUT_FORMAT);
    d.set_depth_attachment_pixel_format(DEPTH_FORMAT);
    d.set_sample_count(4);
    device
        .new_render_pipeline_state(&d)
        .map_err(|e| Error(format!("pipeline tone map in tile memory: {e}")))
}

fn new_texture(
    device: &Device,
    format: MTLPixelFormat,
    width: u64,
    height: u64,
    usage: MTLTextureUsage,
    storage: MTLStorageMode,
) -> Texture {
    let d = TextureDescriptor::new();
    d.set_pixel_format(format);
    d.set_width(width);
    d.set_height(height);
    d.set_usage(usage);
    d.set_storage_mode(storage);
    device.new_texture(&d)
}

/// A 1 × 1 texture (or cube) of one RGBA8 colour, for the slots of absent maps.
pub(crate) fn solid_texture(device: &Device, rgba: [u8; 4], kind: SolidKind) -> Texture {
    let d = TextureDescriptor::new();
    d.set_texture_type(match kind {
        SolidKind::Plain => MTLTextureType::D2,
        SolidKind::Cube => MTLTextureType::Cube,
        SolidKind::CubeArray => MTLTextureType::CubeArray,
    });
    d.set_pixel_format(MTLPixelFormat::RGBA8Unorm);
    d.set_width(1);
    d.set_height(1);
    d.set_usage(MTLTextureUsage::ShaderRead);
    d.set_storage_mode(MTLStorageMode::Managed);
    d.set_array_length(1);
    let texture = device.new_texture(&d);
    let region = MTLRegion {
        origin: MTLOrigin { x: 0, y: 0, z: 0 },
        size: MTLSize {
            width: 1,
            height: 1,
            depth: 1,
        },
    };
    let slices = if kind == SolidKind::Plain { 1 } else { 6 };
    for slice in 0..slices {
        texture.replace_region_in_slice(region, 0, slice, rgba.as_ptr() as *const c_void, 4, 4);
    }
    texture
}

fn is_grey(t: &crate::Texture) -> bool {
    t.rgba
        .chunks_exact(4)
        .all(|p| p[0] == p[1] && p[1] == p[2] && p[3] == 255)
}

/// The channels of a texture: (red, green, blue, alpha) from `MTLTextureSwizzle`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Swizzle([u8; 4]);

unsafe impl objc::Encode for Swizzle {
    fn encode() -> objc::Encoding {
        // SAFETY: the type encoding of MTLTextureSwizzleChannels, four unsigned chars.
        unsafe { objc::Encoding::from_str("{?=CCCC}") }
    }
}

/// A texture of the scene. On an Apple GPU, a grey image keeps one channel.
pub(crate) fn scene_texture(device: &Device, t: &crate::Texture) -> Result<Texture, Error> {
    upload_texture(device, t, device.supports_family(MTLGPUFamily::Apple7))
}

pub(crate) fn noise_texture(device: &Device, t: &crate::Texture) -> Result<Texture, Error> {
    upload_texture(device, t, false)
}

/// Uploads an image with its mipmaps (made in the first frame). On an Apple GPU (`grey`), a
/// grey image keeps one channel, which the texture repeats in red, green, and blue: a
/// quarter of the memory (the brass plates of the 3D library are an atlas of 4096 × 4096
/// greys).
fn upload_texture(device: &Device, t: &crate::Texture, grey: bool) -> Result<Texture, Error> {
    if let Some(c) = &t.compressed {
        return upload_astc(device, t, c);
    }
    check_rgba(t)?;
    let d = TextureDescriptor::new();
    if grey && is_grey(t) {
        d.set_pixel_format(match t.color_space {
            ColorSpace::Srgb => MTLPixelFormat::R8Unorm_sRGB,
            ColorSpace::Linear => MTLPixelFormat::R8Unorm,
        });
        // MTLTextureSwizzleRed (2) for red, green, and blue; MTLTextureSwizzleOne (1).
        let swizzle = Swizzle([2, 2, 2, 1]);
        let _: () = unsafe { msg_send![&*d, setSwizzle: swizzle] };
        d.set_width(t.width as u64);
        d.set_height(t.height as u64);
        d.set_mipmap_level_count(mip_count(t.width.max(t.height) as u64));
        // A swizzled texture cannot be a render target; the blit of the mipmaps needs none.
        d.set_usage(MTLTextureUsage::ShaderRead);
        d.set_storage_mode(MTLStorageMode::Managed);
        let texture = device.new_texture(&d);
        let red: Vec<u8> = t.rgba.chunks_exact(4).map(|p| p[0]).collect();
        texture.replace_region(
            MTLRegion {
                origin: MTLOrigin { x: 0, y: 0, z: 0 },
                size: MTLSize {
                    width: t.width as u64,
                    height: t.height as u64,
                    depth: 1,
                },
            },
            0,
            red.as_ptr() as *const c_void,
            t.width as u64,
        );
        return Ok(texture);
    }
    d.set_pixel_format(match t.color_space {
        ColorSpace::Srgb => MTLPixelFormat::RGBA8Unorm_sRGB,
        ColorSpace::Linear => MTLPixelFormat::RGBA8Unorm,
    });
    d.set_width(t.width as u64);
    d.set_height(t.height as u64);
    d.set_mipmap_level_count(mip_count(t.width.max(t.height) as u64));
    d.set_usage(MTLTextureUsage::ShaderRead | MTLTextureUsage::RenderTarget);
    d.set_storage_mode(MTLStorageMode::Managed);
    let texture = device.new_texture(&d);
    let region = MTLRegion {
        origin: MTLOrigin { x: 0, y: 0, z: 0 },
        size: MTLSize {
            width: t.width as u64,
            height: t.height as u64,
            depth: 1,
        },
    };
    texture.replace_region(
        region,
        0,
        t.rgba.as_ptr() as *const c_void,
        t.width as u64 * 4,
    );
    Ok(texture)
}

fn upload_astc(
    device: &Device,
    t: &crate::Texture,
    c: &crate::Compressed,
) -> Result<Texture, Error> {
    check_astc(t, c)?;
    let levels = astc_levels(t, c)?;
    let d = TextureDescriptor::new();
    d.set_pixel_format(match t.color_space {
        ColorSpace::Srgb => MTLPixelFormat::ASTC_4x4_sRGB,
        ColorSpace::Linear => MTLPixelFormat::ASTC_4x4_LDR,
    });
    d.set_width(t.width as u64);
    d.set_height(t.height as u64);
    d.set_mipmap_level_count(levels.len() as u64);
    d.set_usage(MTLTextureUsage::ShaderRead);
    d.set_storage_mode(MTLStorageMode::Shared);
    let texture = device.new_texture(&d);
    for l in levels {
        let region = MTLRegion {
            origin: MTLOrigin { x: 0, y: 0, z: 0 },
            size: MTLSize {
                width: l.width as u64,
                height: l.height as u64,
                depth: 1,
            },
        };
        texture.replace_region(
            region,
            l.level as u64,
            l.blocks.as_ptr() as *const c_void,
            (l.width.div_ceil(4) * 16) as u64,
        );
    }
    Ok(texture)
}

pub(crate) fn buffer_with<T: Copy>(device: &Device, data: &[T]) -> Buffer {
    device.new_buffer_with_data(
        data.as_ptr() as *const c_void,
        std::mem::size_of_val(data) as u64,
        MTLResourceOptions::StorageModeShared | MTLResourceOptions::CPUCacheModeDefaultCache,
    )
}

fn cull_mode(double_sided: bool) -> MTLCullMode {
    if double_sided {
        MTLCullMode::None
    } else {
        MTLCullMode::Back
    }
}

fn set_vertex_value<T>(encoder: &RenderCommandEncoderRef, index: u64, value: &T) {
    encoder.set_vertex_bytes(
        index,
        size_of::<T>() as u64,
        value as *const T as *const c_void,
    );
}

fn set_fragment_value<T>(encoder: &RenderCommandEncoderRef, index: u64, value: &T) {
    encoder.set_fragment_bytes(
        index,
        size_of::<T>() as u64,
        value as *const T as *const c_void,
    );
}

/// The pixels of a BGRA8 pixel buffer, as RGBA: a frame of a window, read back by a tool.
pub fn read_pixel_buffer(buffer: &CVPixelBuffer) -> Result<Image, Error> {
    if buffer.lock_base_address(kCVPixelBufferLock_ReadOnly) != 0 {
        return Err(Error("the pixel buffer does not lock".into()));
    }
    let (width, height) = (buffer.get_width(), buffer.get_height());
    let stride = buffer.get_bytes_per_row();
    let base = unsafe { buffer.get_base_address() } as *const u8;
    let mut bgra = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        bgra.extend_from_slice(unsafe {
            std::slice::from_raw_parts(base.add(y * stride), width * 4)
        });
    }
    buffer.unlock_base_address(kCVPixelBufferLock_ReadOnly);
    Ok(Image::from_bgra(width as u32, height as u32, bgra))
}

/// A 3D texture of R16Uint values, x fastest.
pub(crate) fn grid_texture(device: &Device, dims: [u32; 3], values: &[u16]) -> Texture {
    let d = TextureDescriptor::new();
    d.set_texture_type(MTLTextureType::D3);
    d.set_pixel_format(MTLPixelFormat::R16Uint);
    d.set_width(dims[0] as u64);
    d.set_height(dims[1] as u64);
    d.set_depth(dims[2] as u64);
    d.set_usage(MTLTextureUsage::ShaderRead);
    d.set_storage_mode(MTLStorageMode::Shared);
    let texture = device.new_texture(&d);
    let region = MTLRegion {
        origin: MTLOrigin { x: 0, y: 0, z: 0 },
        size: MTLSize {
            width: dims[0] as u64,
            height: dims[1] as u64,
            depth: dims[2] as u64,
        },
    };
    texture.replace_region_in_slice(
        region,
        0,
        0,
        values.as_ptr() as *const c_void,
        dims[0] as u64 * 2,
        dims[0] as u64 * dims[1] as u64 * 2,
    );
    texture
}

#[cfg(test)]
#[path = "renderer_tests.rs"]
mod tests;
