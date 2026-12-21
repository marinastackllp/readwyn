//! The GPU of the wgpu renderer (docs/engine/render3d.md, "Linux"): one device for the process,
//! its shader modules, layouts, samplers, and pipelines, and the small types that give
//! the Metal shape of the API to the tests and the tools (`Device`, `CommandQueue`,
//! `CommandBufferRef`, `PixelBuffer`, `PixelBufferRing`).
//!
//! All renderers of a process share the device: a pipeline compiles once for all of them.
//! A software GPU (lavapipe in the VM) compiles a large shader for seconds.

use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
    time::Instant,
};

use parking_lot::Mutex;

use crate::{Error, Image};

pub(crate) const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// The output: BGRA8, as the IOSurface pixel buffers of macOS. The tone map writes sRGB
/// values into it.
pub(crate) const OUTPUT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
/// The distance along the view axis of each pixel of the occlusion depth pass.
pub(crate) const AO_DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R16Float;
/// The screen-space occlusion and the distance of each pixel of the occlusion passes.
pub(crate) const AO_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The levels of the bloom. Metal uses RG11B10Float; WebGPU renders into it only with a
/// feature, so the levels are RGBA16Float.
pub(crate) const BLOOM_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

const COMMON: &str = include_str!("../../shaders/wgsl/common.wgsl");

fn shader_source(name: &str) -> Option<&'static str> {
    Some(match name {
        "scene" => include_str!("../../shaders/wgsl/scene.wgsl"),
        "post" => include_str!("../../shaders/wgsl/post.wgsl"),
        "meter" => include_str!("../../shaders/wgsl/meter.wgsl"),
        "ao" => include_str!("../../shaders/wgsl/ao.wgsl"),
        "environment" => include_str!("../../shaders/wgsl/environment.wgsl"),
        "cull" => include_str!("../../shaders/wgsl/cull.wgsl"),
        "mips" => include_str!("../../shaders/wgsl/mips.wgsl"),
        "bake" => include_str!("../../shaders/wgsl/bake.wgsl"),
        _ => return None,
    })
}

/// The full WGSL source of a shader file: `common.wgsl`, then the file.
pub(crate) fn wgsl(name: &str) -> Option<String> {
    shader_source(name).map(|s| format!("{COMMON}\n{s}"))
}

/// The samplers of the shaders: each `constexpr sampler` of the Metal shaders.
pub(crate) struct Samplers {
    pub aniso8: wgpu::Sampler,
    pub aniso2: wgpu::Sampler,
    pub repeat: wgpu::Sampler,
    /// Linear, clamp to edge, level 0 (a Metal sampler without a mip filter).
    pub clamp: wgpu::Sampler,
    pub nearest: wgpu::Sampler,
    pub shadow: wgpu::Sampler,
    pub cube: wgpu::Sampler,
    pub clamp_aniso4: wgpu::Sampler,
    pub clamp_mip: wgpu::Sampler,
}

impl Samplers {
    fn new(device: &wgpu::Device) -> Samplers {
        use wgpu::{AddressMode as A, FilterMode as F};
        let make = |address: A, filter: F, mip: Option<F>, aniso: u16, compare| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("render3d sampler"),
                address_mode_u: address,
                address_mode_v: address,
                address_mode_w: address,
                mag_filter: filter,
                min_filter: filter,
                mipmap_filter: mip.unwrap_or(F::Nearest),
                lod_min_clamp: 0.0,
                // A Metal sampler without a mip filter reads level 0.
                lod_max_clamp: if mip.is_some() { 32.0 } else { 0.0 },
                compare,
                anisotropy_clamp: aniso,
                border_color: None,
            })
        };
        Samplers {
            aniso8: make(A::Repeat, F::Linear, Some(F::Linear), 8, None),
            aniso2: make(A::Repeat, F::Linear, Some(F::Linear), 2, None),
            repeat: make(A::Repeat, F::Linear, Some(F::Linear), 1, None),
            clamp: make(A::ClampToEdge, F::Linear, None, 1, None),
            nearest: make(A::ClampToEdge, F::Nearest, None, 1, None),
            shadow: make(
                A::ClampToEdge,
                F::Linear,
                None,
                1,
                Some(wgpu::CompareFunction::LessEqual),
            ),
            cube: make(A::ClampToEdge, F::Linear, Some(F::Linear), 1, None),
            clamp_aniso4: make(A::ClampToEdge, F::Linear, Some(F::Linear), 4, None),
            clamp_mip: make(A::ClampToEdge, F::Linear, Some(F::Linear), 1, None),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Slot {
    Uniform,
    UniformDynamic,
    Storage,
    StorageDynamic,
    StorageRw,
    /// A filterable float texture of this dimension.
    Texture(wgpu::TextureViewDimension),
    /// A float texture that the shader only loads (`textureLoad`).
    TextureLoad,
    Depth,
    UintTexture(wgpu::TextureViewDimension),
    Sampler,
    Comparison,
}

pub(crate) fn layout(
    device: &wgpu::Device,
    label: &str,
    visibility: wgpu::ShaderStages,
    slots: &[Slot],
) -> wgpu::BindGroupLayout {
    use wgpu::{BindingType as B, BufferBindingType as Bt, TextureSampleType as Ts};
    let entries: Vec<wgpu::BindGroupLayoutEntry> = slots
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let buffer = |ty, dynamic| B::Buffer {
                ty,
                has_dynamic_offset: dynamic,
                min_binding_size: None,
            };
            let texture = |sample_type, dim| B::Texture {
                sample_type,
                view_dimension: dim,
                multisampled: false,
            };
            let ty = match *s {
                Slot::Uniform => buffer(Bt::Uniform, false),
                Slot::UniformDynamic => buffer(Bt::Uniform, true),
                Slot::Storage => buffer(Bt::Storage { read_only: true }, false),
                Slot::StorageDynamic => buffer(Bt::Storage { read_only: true }, true),
                Slot::StorageRw => buffer(Bt::Storage { read_only: false }, false),
                Slot::Texture(d) => texture(Ts::Float { filterable: true }, d),
                Slot::TextureLoad => texture(
                    Ts::Float { filterable: false },
                    wgpu::TextureViewDimension::D2,
                ),
                Slot::Depth => texture(Ts::Depth, wgpu::TextureViewDimension::D2),
                Slot::UintTexture(d) => texture(Ts::Uint, d),
                Slot::Sampler => B::Sampler(wgpu::SamplerBindingType::Filtering),
                Slot::Comparison => B::Sampler(wgpu::SamplerBindingType::Comparison),
            };
            wgpu::BindGroupLayoutEntry {
                binding: i as u32,
                visibility,
                ty,
                count: None,
            }
        })
        .collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &entries,
    })
}

/// The layouts of scene.wgsl: group 0 the pass, group 1 the material, group 2 the geometry.
pub(crate) struct SceneLayouts {
    pub pass: wgpu::BindGroupLayout,
    pub material: wgpu::BindGroupLayout,
    pub geometry: wgpu::BindGroupLayout,
    pub pipeline: wgpu::PipelineLayout,
}

pub(crate) struct OneLayout {
    pub group: wgpu::BindGroupLayout,
    pub pipeline: wgpu::PipelineLayout,
}

fn one_layout(
    device: &wgpu::Device,
    label: &str,
    visibility: wgpu::ShaderStages,
    slots: &[Slot],
) -> OneLayout {
    let group = layout(device, label, visibility, slots);
    let pipeline = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[&group],
        push_constant_ranges: &[],
    });
    OneLayout { group, pipeline }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum SceneKind {
    Mesh,
    MeshCutout,
    Book,
    Spine,
    Marker,
    /// The contact shadows of the books: they multiply the colour of the scene.
    Contact,
    /// The decal meshes: they multiply the colour of the scene.
    Decal,
    MeshShadow,
    BookShadow,
    MarkerShadow,
    Occluders,
    AoDepthMesh,
    AoDepthBook,
    AoDepthMarker,
}

/// A render pipeline of the scene layout. Metal sets the cull mode, the winding, and the
/// depth state on the encoder; wgpu has them in the pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct SceneKey {
    pub kind: SceneKind,
    pub samples: u32,
    /// The front faces turn clockwise: the faces of a cube map, which mirror the scene.
    pub clockwise: bool,
    pub cull: bool,
}

/// The fragment passes of their own layouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum PostKind {
    ToneMap,
    /// The tone map of the render area of a render scale below 1, pixel for pixel.
    ToneMapArea,
    /// The tone map of each sample of a multisampled picture, pixel for pixel, then the mean
    /// of the tone-mapped samples (the layout `post_msaa`).
    ToneMapSamples,
    Upscale,
    BloomBright,
    BloomDown,
    BloomUp,
    Lens,
    Ao,
    AoBlur,
    Prefilter,
    Irradiance,
}

/// The vertex buffer of the meshes: `MeshVertex` of src/gpu.rs (64 bytes). The meshes read
/// their vertices as attributes, not from a storage buffer: the vertices of the grand hall of
/// 60,000 books take about 210 MB, more than a storage binding of lavapipe (128 MiB).
const MESH_VERTEX_LAYOUT: [wgpu::VertexBufferLayout<'static>; 1] = [wgpu::VertexBufferLayout {
    array_stride: 64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &wgpu::vertex_attr_array![
        0 => Float32x3,
        1 => Float32x3,
        2 => Float32x2,
        3 => Float32x2,
        4 => Uint32,
        5 => Uint32,
        6 => Float32x4
    ],
}];

pub(crate) struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub name: String,
    /// 4× MSAA on RGBA16Float with Depth32Float.
    pub msaa4: bool,
    /// The GPU samples ASTC 4 × 4 textures.
    pub astc: bool,
    pub samplers: Samplers,
    pub scene: SceneLayouts,
    pub post: OneLayout,
    /// The tone map of the samples of a multisampled picture: the values (binding 0) and the
    /// picture (binding 4) of post.wgsl.
    pub post_msaa: OneLayout,
    pub ao: OneLayout,
    pub filter: OneLayout,
    pub mips: OneLayout,
    pub meter: OneLayout,
    pub cull: OneLayout,
    modules: Mutex<HashMap<&'static str, wgpu::ShaderModule>>,
    scene_pipelines: Mutex<HashMap<SceneKey, wgpu::RenderPipeline>>,
    post_pipelines: Mutex<HashMap<(PostKind, wgpu::TextureFormat), wgpu::RenderPipeline>>,
    mip_pipelines: Mutex<HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>>,
    compute_pipelines: Mutex<HashMap<(&'static str, &'static str), wgpu::ComputePipeline>>,
    /// The validation errors that no error scope caught.
    pub errors: Arc<Mutex<Vec<String>>>,
    /// The first buffer or texture of the bake that the GPU could not make, since the last
    /// [`Gpu::bake_check`].
    bake_failure: Mutex<Option<String>>,
}

static SHARED: OnceLock<Result<Arc<Gpu>, String>> = OnceLock::new();

/// The GPU of the process, made at the first call: the best adapter (a discrete GPU before an
/// integrated one, before a software one) of the first backend that has one: Vulkan on
/// Linux; DirectX 12, then Vulkan on Windows (`docs/engine/render3d.md`, "Windows"). Snapdragon
/// PCs have no Vulkan driver, and WARP, the software adapter of DirectX 12, takes the place
/// of a GPU in a VM.
pub(crate) fn shared() -> Result<Arc<Gpu>, Error> {
    SHARED
        .get_or_init(|| Gpu::new().map(Arc::new).map_err(|e| e.0))
        .clone()
        .map_err(Error)
}

impl Gpu {
    fn new() -> Result<Gpu, Error> {
        let order: &[wgpu::Backends] = if cfg!(windows) {
            &[wgpu::Backends::DX12, wgpu::Backends::VULKAN]
        } else {
            &[wgpu::Backends::VULKAN]
        };
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: order
                .iter()
                .fold(wgpu::Backends::empty(), |all, b| all | *b),
            ..Default::default()
        });
        let mut adapters = order
            .iter()
            .map(|backend| instance.enumerate_adapters(*backend))
            .find(|found| !found.is_empty())
            .unwrap_or_default();
        let rank = |a: &wgpu::Adapter| match a.get_info().device_type {
            wgpu::DeviceType::DiscreteGpu => 0,
            wgpu::DeviceType::IntegratedGpu => 1,
            wgpu::DeviceType::VirtualGpu => 2,
            wgpu::DeviceType::Cpu => 3,
            wgpu::DeviceType::Other => 4,
        };
        adapters.sort_by_key(rank);
        let adapter = adapters.into_iter().next().ok_or_else(|| {
            Error(if cfg!(windows) {
                "no DirectX 12 or Vulkan device".into()
            } else {
                "no Vulkan device (install the Mesa Vulkan drivers)".into()
            })
        })?;
        let info = adapter.get_info();
        let wanted = wgpu::Features::TEXTURE_COMPRESSION_ASTC;
        let features = adapter.features() & wanted;
        // The limits of the adapter: the bake binds more than the defaults of WebGPU allow
        // on some GPUs, and the large scenes need large storage buffers.
        let limits = adapter.limits();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("render3d"),
            required_features: features,
            required_limits: limits,
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        }))
        .map_err(|e| Error(format!("the {:?} device does not open: {e}", info.backend)))?;
        let errors: Arc<Mutex<Vec<String>>> = Arc::default();
        let sink = errors.clone();
        device.on_uncaptured_error(Box::new(move |e| {
            eprintln!("render3d: GPU error: {e}");
            sink.lock().push(e.to_string());
        }));
        let msaa4 = [HDR_FORMAT, DEPTH_FORMAT, AO_FORMAT].iter().all(|&f| {
            adapter
                .get_texture_format_features(f)
                .flags
                .sample_count_supported(4)
        });
        use wgpu::ShaderStages as S;
        use wgpu::TextureViewDimension as D;
        let vf = S::VERTEX | S::FRAGMENT;
        let pass = layout(
            &device,
            "render3d pass",
            vf,
            &[
                Slot::Uniform,
                Slot::Uniform,
                Slot::Depth,
                Slot::Texture(D::Cube),
                Slot::Texture(D::Cube),
                Slot::Texture(D::CubeArray),
                Slot::UintTexture(D::D3),
                Slot::Storage,
                Slot::Texture(D::D2),
                Slot::Texture(D::D2),
                Slot::Texture(D::D2),
                Slot::Storage,
                Slot::Storage,
                Slot::Uniform,
                Slot::Sampler,
                Slot::Sampler,
                Slot::Sampler,
                Slot::Sampler,
                Slot::Sampler,
                Slot::Comparison,
                Slot::Sampler,
                Slot::Sampler,
                Slot::Sampler,
                Slot::Texture(D::D2),
            ],
        );
        let material = layout(
            &device,
            "render3d material",
            vf,
            &[
                Slot::UniformDynamic,
                Slot::Texture(D::D2),
                Slot::Texture(D::D2),
                Slot::Texture(D::D2),
                Slot::Texture(D::D2),
                Slot::Texture(D::D2),
                Slot::Texture(D::D2),
                Slot::Texture(D::D2),
            ],
        );
        let geometry = layout(
            &device,
            "render3d geometry",
            vf,
            &[
                Slot::Storage,
                Slot::StorageDynamic,
                Slot::UniformDynamic,
                Slot::StorageDynamic,
                Slot::StorageDynamic,
                Slot::Storage,
                Slot::Storage,
            ],
        );
        let scene_pipeline = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("render3d scene"),
            bind_group_layouts: &[&pass, &material, &geometry],
            push_constant_ranges: &[],
        });
        let post = one_layout(
            &device,
            "render3d post",
            S::FRAGMENT,
            &[
                Slot::Uniform,
                Slot::Texture(D::D2),
                Slot::Texture(D::D2),
                Slot::Sampler,
            ],
        );
        let post_msaa = {
            let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: S::FRAGMENT,
                ty,
                count: None,
            };
            let group = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("render3d tone map of the samples"),
                entries: &[
                    entry(
                        0,
                        wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                    ),
                    entry(
                        4,
                        wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: D::D2,
                            multisampled: true,
                        },
                    ),
                ],
            });
            let pipeline = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("render3d tone map of the samples"),
                bind_group_layouts: &[&group],
                push_constant_ranges: &[],
            });
            OneLayout { group, pipeline }
        };
        let ao = one_layout(
            &device,
            "render3d occlusion",
            S::FRAGMENT,
            &[Slot::Uniform, Slot::TextureLoad],
        );
        let filter = one_layout(
            &device,
            "render3d filter",
            S::FRAGMENT,
            &[Slot::Uniform, Slot::Texture(D::Cube), Slot::Sampler],
        );
        let mips = one_layout(
            &device,
            "render3d mipmaps",
            S::FRAGMENT,
            &[Slot::Texture(D::D2), Slot::Sampler],
        );
        let meter = one_layout(
            &device,
            "render3d metering",
            S::COMPUTE,
            &[
                Slot::Texture(D::D2),
                Slot::StorageRw,
                Slot::Uniform,
                Slot::Sampler,
            ],
        );
        let cull = one_layout(
            &device,
            "render3d culling",
            S::COMPUTE,
            &[
                Slot::Storage,
                Slot::Uniform,
                Slot::StorageRw,
                Slot::StorageRw,
                Slot::StorageRw,
                Slot::Depth,
            ],
        );
        Ok(Gpu {
            samplers: Samplers::new(&device),
            scene: SceneLayouts {
                pass,
                material,
                geometry,
                pipeline: scene_pipeline,
            },
            post,
            post_msaa,
            ao,
            filter,
            mips,
            meter,
            cull,
            name: format!("{} ({:?})", info.name, info.device_type),
            msaa4,
            astc: features.contains(wgpu::Features::TEXTURE_COMPRESSION_ASTC),
            device,
            queue,
            modules: Mutex::default(),
            scene_pipelines: Mutex::default(),
            post_pipelines: Mutex::default(),
            mip_pipelines: Mutex::default(),
            compute_pipelines: Mutex::default(),
            errors,
            bake_failure: Mutex::default(),
        })
    }

    /// An error if a storage buffer of `bytes` is larger than one binding of this device can
    /// hold: wgpu would fail every pass that binds it.
    pub fn check_binding(&self, what: &str, bytes: usize) -> Result<(), Error> {
        let max = self.device.limits().max_storage_buffer_binding_size as usize;
        if bytes > max {
            return Err(Error(format!(
                "{what} need {} MiB in one storage buffer; {} binds at most {} MiB",
                bytes >> 20,
                self.name,
                max >> 20
            )));
        }
        Ok(())
    }

    /// Makes a buffer or a texture of the bake in a scope of the errors of memory and of
    /// validation. A failure is kept for [`Gpu::bake_check`]: the next step of the bake ends
    /// with it, so the bake fails and reads no buffer that does not exist.
    pub fn bake_made<T>(&self, what: &str, make: impl FnOnce() -> T) -> T {
        self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let value = make();
        let memory = pollster::block_on(self.device.pop_error_scope());
        let validation = pollster::block_on(self.device.pop_error_scope());
        if let Some(e) = memory.or(validation) {
            self.bake_failure
                .lock()
                .get_or_insert_with(|| format!("{what}: {e}"));
        }
        value
    }

    /// The first failure of [`Gpu::bake_made`] since the last check, as an error.
    pub fn bake_check(&self) -> Result<(), Error> {
        match self.bake_failure.lock().take() {
            Some(e) => Err(Error(e)),
            None => Ok(()),
        }
    }

    /// Runs `make` in a validation scope: the error of the GPU, if any.
    pub fn checked<T>(&self, what: &str, make: impl FnOnce() -> T) -> Result<T, Error> {
        self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let value = make();
        match pollster::block_on(self.device.pop_error_scope()) {
            Some(e) => Err(Error(format!("{what}: {e}"))),
            None => Ok(value),
        }
    }

    /// The shader module of a file of shaders/wgsl, compiled once.
    pub fn module(&self, name: &'static str) -> Result<wgpu::ShaderModule, Error> {
        if let Some(m) = self.modules.lock().get(name) {
            return Ok(m.clone());
        }
        let source = wgsl(name).ok_or_else(|| Error(format!("no shader file {name}")))?;
        let module = self.checked(&format!("the shaders of {name}.wgsl"), || {
            self.device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some(name),
                    source: wgpu::ShaderSource::Wgsl(source.into()),
                })
        })?;
        self.modules.lock().insert(name, module.clone());
        Ok(module)
    }

    pub fn scene_pipeline(&self, key: SceneKey) -> Result<wgpu::RenderPipeline, Error> {
        if let Some(p) = self.scene_pipelines.lock().get(&key) {
            return Ok(p.clone());
        }
        let module = self.module("scene")?;
        use SceneKind as K;
        let (vertex, fragment) = match key.kind {
            K::Mesh => ("mesh_vertex", Some("mesh_fragment")),
            K::MeshCutout => ("mesh_vertex", Some("mesh_cutout_fragment")),
            K::Book => ("book_vertex", Some("book_fragment")),
            K::Spine => ("book_vertex", Some("book_spine_fragment")),
            K::Marker => ("marker_vertex", Some("marker_fragment")),
            K::Contact => ("contact_vertex", Some("contact_fragment")),
            K::Decal => ("mesh_vertex", Some("decal_fragment")),
            K::MeshShadow | K::Occluders => ("mesh_shadow_vertex", None),
            K::BookShadow => ("book_shadow_vertex", None),
            K::MarkerShadow => ("marker_shadow_vertex", None),
            K::AoDepthMesh => ("mesh_shadow_vertex", Some("ao_depth_fragment")),
            K::AoDepthBook => ("book_vertex", Some("ao_depth_fragment")),
            K::AoDepthMarker => ("marker_vertex", Some("ao_depth_fragment")),
        };
        let shadow = matches!(key.kind, K::MeshShadow | K::BookShadow | K::MarkerShadow);
        let multiply = matches!(key.kind, K::Contact | K::Decal);
        let color = match key.kind {
            K::MeshShadow | K::BookShadow | K::MarkerShadow | K::Occluders => None,
            K::AoDepthMesh | K::AoDepthBook | K::AoDepthMarker => Some(AO_DEPTH_FORMAT),
            _ => Some(HDR_FORMAT),
        };
        let blend = multiply.then_some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Dst,
                dst_factor: wgpu::BlendFactor::Zero,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let targets = [color.map(|format| wgpu::ColorTargetState {
            format,
            blend,
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let depth = if shadow {
            // The shadow map: the nearest depth (no reverse Z), with a slope bias.
            wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: wgpu::DepthBiasState {
                    constant: 0,
                    slope_scale: 1.5,
                    clamp: 0.0,
                },
            }
        } else if multiply {
            // The depth test of the scene without a depth write.
            wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::GreaterEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }
        } else {
            wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Greater,
                stencil: Default::default(),
                bias: Default::default(),
            }
        };
        let label = format!("render3d {:?}", key);
        let pipeline = self.checked(&format!("pipeline {label}"), || {
            self.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(&label),
                    layout: Some(&self.scene.pipeline),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some(vertex),
                        compilation_options: Default::default(),
                        buffers: if vertex.starts_with("mesh_") {
                            &MESH_VERTEX_LAYOUT
                        } else {
                            &[]
                        },
                    },
                    primitive: wgpu::PrimitiveState {
                        topology: wgpu::PrimitiveTopology::TriangleList,
                        strip_index_format: None,
                        front_face: if key.clockwise {
                            wgpu::FrontFace::Cw
                        } else {
                            wgpu::FrontFace::Ccw
                        },
                        cull_mode: key.cull.then_some(wgpu::Face::Back),
                        unclipped_depth: false,
                        polygon_mode: wgpu::PolygonMode::Fill,
                        conservative: false,
                    },
                    depth_stencil: Some(depth),
                    multisample: wgpu::MultisampleState {
                        count: key.samples,
                        mask: !0,
                        alpha_to_coverage_enabled: false,
                    },
                    fragment: fragment.map(|f| wgpu::FragmentState {
                        module: &module,
                        entry_point: Some(f),
                        compilation_options: Default::default(),
                        targets: &targets,
                    }),
                    multiview: None,
                    cache: None,
                })
        })?;
        self.scene_pipelines.lock().insert(key, pipeline.clone());
        Ok(pipeline)
    }

    pub fn post_pipeline(
        &self,
        kind: PostKind,
        format: wgpu::TextureFormat,
    ) -> Result<wgpu::RenderPipeline, Error> {
        if let Some(p) = self.post_pipelines.lock().get(&(kind, format)) {
            return Ok(p.clone());
        }
        use PostKind as K;
        let (file, entry, layout) = match kind {
            K::ToneMap => ("post", "tone_map_fragment", &self.post),
            K::ToneMapArea => ("post", "tone_map_area_fragment", &self.post),
            K::ToneMapSamples => ("post", "tone_map_samples_fragment", &self.post_msaa),
            K::Upscale => ("post", "upscale_fragment", &self.post),
            K::BloomBright => ("post", "bloom_bright_fragment", &self.post),
            K::BloomDown => ("post", "bloom_down_fragment", &self.post),
            K::BloomUp => ("post", "bloom_up_fragment", &self.post),
            K::Lens => ("post", "lens_fragment", &self.post),
            K::Ao => ("ao", "ao_fragment", &self.ao),
            K::AoBlur => ("ao", "ao_blur_fragment", &self.ao),
            K::Prefilter => ("environment", "prefilter_fragment", &self.filter),
            K::Irradiance => ("environment", "irradiance_fragment", &self.filter),
        };
        let module = self.module(file)?;
        // The step up of the bloom adds to the larger level.
        let blend = (kind == K::BloomUp).then_some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let label = format!("render3d {kind:?}");
        let pipeline = self.checked(&format!("pipeline {label}"), || {
            self.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(&label),
                    layout: Some(&layout.pipeline),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("fullscreen_vertex"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some(entry),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend,
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                    }),
                    multiview: None,
                    cache: None,
                })
        })?;
        self.post_pipelines
            .lock()
            .insert((kind, format), pipeline.clone());
        Ok(pipeline)
    }

    pub fn mip_pipeline(&self, format: wgpu::TextureFormat) -> Result<wgpu::RenderPipeline, Error> {
        if let Some(p) = self.mip_pipelines.lock().get(&format) {
            return Ok(p.clone());
        }
        let module = self.module("mips")?;
        let pipeline = self.checked("pipeline mipmaps", || {
            self.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("render3d mipmaps"),
                    layout: Some(&self.mips.pipeline),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("mip_vertex"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some("mip_fragment"),
                        compilation_options: Default::default(),
                        targets: &[Some(format.into())],
                    }),
                    multiview: None,
                    cache: None,
                })
        })?;
        self.mip_pipelines.lock().insert(format, pipeline.clone());
        Ok(pipeline)
    }

    /// A compute pipeline. `layout` None: the layout that wgpu derives from the shader
    /// (the kernels of the bake); the bind group then has the bindings that the kernel uses.
    pub fn compute_pipeline(
        &self,
        file: &'static str,
        entry: &'static str,
        layout: Option<&wgpu::PipelineLayout>,
    ) -> Result<wgpu::ComputePipeline, Error> {
        if let Some(p) = self.compute_pipelines.lock().get(&(file, entry)) {
            return Ok(p.clone());
        }
        let module = self.module(file)?;
        let pipeline = self.checked(&format!("kernel {entry}"), || {
            self.device
                .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some(entry),
                    layout,
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    cache: None,
                })
        })?;
        self.compute_pipelines
            .lock()
            .insert((file, entry), pipeline.clone());
        Ok(pipeline)
    }

    pub fn submit_wait(&self, commands: wgpu::CommandBuffer) -> Result<(), Error> {
        let index = self.queue.submit([commands]);
        self.device
            .poll(wgpu::PollType::WaitForSubmissionIndex(index))
            .map(|_| ())
            .map_err(|e| Error(format!("the GPU did not complete the work: {e}")))
    }

    /// Reads a buffer that can be mapped: waits for the GPU.
    pub fn read_buffer(&self, buffer: &wgpu::Buffer) -> Result<Vec<u8>, Error> {
        let slice = buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device
            .poll(wgpu::PollType::Wait)
            .map_err(|e| Error(format!("the GPU did not complete the work: {e}")))?;
        rx.recv()
            .map_err(|_| Error("the buffer was not mapped".into()))?
            .map_err(|e| Error(format!("the buffer does not map: {e}")))?;
        let data = slice.get_mapped_range().to_vec();
        buffer.unmap();
        Ok(data)
    }
}

/// The bytes of a plain value of `#[repr(C)]` without padding.
pub(crate) fn bytes_of<T: Copy>(value: &T) -> &[u8] {
    // SAFETY: the GPU structs are `#[repr(C)]` of 4-byte fields without padding.
    unsafe { std::slice::from_raw_parts(value as *const T as *const u8, std::mem::size_of::<T>()) }
}

pub(crate) fn bytes_of_slice<T: Copy>(values: &[T]) -> &[u8] {
    // SAFETY: as `bytes_of`.
    unsafe {
        std::slice::from_raw_parts(values.as_ptr() as *const u8, std::mem::size_of_val(values))
    }
}

/// A buffer with `data` (at least 16 bytes, so that an empty table still binds).
pub(crate) fn buffer_with(gpu: &Gpu, data: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
    let mut padded;
    let contents = if data.len() < 16 || !data.len().is_multiple_of(4) {
        padded = data.to_vec();
        padded.resize(data.len().max(16).div_ceil(4) * 4, 0);
        &padded[..]
    } else {
        data
    };
    // Not `create_buffer_init`: it maps the new buffer, and the map of a buffer that the GPU
    // could not make (no memory left) panics in wgpu. A write of the queue reports the error.
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("render3d"),
        size: contents.len() as u64,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    gpu.queue.write_buffer(&buffer, 0, contents);
    buffer
}

/// The values that a frame gives the shaders, as Metal's `setVertexBytes`: one buffer for
/// each frame, written before the frame is submitted. Each value has its own place, aligned
/// for a dynamic offset.
pub(crate) struct Arena {
    pub buffer: wgpu::Buffer,
    data: Vec<u8>,
    capacity: usize,
    align: usize,
}

impl Arena {
    pub fn new(gpu: &Gpu, capacity: usize) -> Arena {
        let limits = gpu.device.limits();
        let align = (limits.min_uniform_buffer_offset_alignment)
            .max(limits.min_storage_buffer_offset_alignment) as usize;
        let capacity = capacity.div_ceil(align) * align;
        Arena {
            buffer: gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("render3d frame values"),
                size: capacity as u64,
                usage: wgpu::BufferUsages::UNIFORM
                    | wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            data: Vec::with_capacity(capacity),
            capacity,
            align,
        }
    }

    /// Places `bytes` (at most 256) and gives their offset.
    pub fn push_bytes(&mut self, bytes: &[u8]) -> u32 {
        let offset = self.data.len();
        let size = bytes.len().max(16).div_ceil(self.align) * self.align;
        assert!(offset + size <= self.capacity, "the frame values overflow");
        self.data.extend_from_slice(bytes);
        self.data.resize(offset + size, 0);
        offset as u32
    }

    pub fn push<T: Copy>(&mut self, value: &T) -> u32 {
        self.push_bytes(bytes_of(value))
    }

    /// Writes the values into the buffer, before the submission of the frame.
    pub fn finish(&self, gpu: &Gpu) {
        if !self.data.is_empty() {
            gpu.queue.write_buffer(&self.buffer, 0, &self.data);
        }
    }
}

#[derive(Clone)]
pub struct Device(pub(crate) Arc<Gpu>);

impl Device {
    /// The device of the process, if a Vulkan GPU exists.
    pub fn system_default() -> Option<Device> {
        shared().ok().map(Device)
    }

    pub fn name(&self) -> String {
        self.0.name.clone()
    }

    pub fn new_command_queue(&self) -> CommandQueue {
        CommandQueue {
            gpu: self.0.clone(),
            buffers: Mutex::default(),
        }
    }

    /// The memory that the device allocated, in bytes, if the backend tells it (else 0).
    pub fn current_allocated_size(&self) -> u64 {
        self.0
            .device
            .generate_allocator_report()
            .map_or(0, |r| r.total_allocated_bytes)
    }
}

/// A queue of command buffers, as Metal's: `new_command_buffer`, then `commit`.
pub struct CommandQueue {
    gpu: Arc<Gpu>,
    // Boxed: `new_command_buffer` gives out references that must stay where they are when
    // the vector grows.
    #[allow(clippy::vec_box)]
    buffers: Mutex<Vec<Box<CommandBufferRef>>>,
}

impl CommandQueue {
    /// A new command buffer. The queue keeps it until the queue goes.
    pub fn new_command_buffer(&self) -> &CommandBufferRef {
        let mut buffers = self.buffers.lock();
        // The command buffers that completed go, except the last few that a caller may
        // still hold.
        while buffers.len() > 64 && buffers[0].is_completed() {
            buffers.remove(0);
        }
        buffers.push(Box::new(CommandBufferRef::new(self.gpu.clone())));
        let last: *const CommandBufferRef =
            &**buffers.last().expect("the line above pushed a buffer");
        // SAFETY: the box lives in the queue and does not move; the caller uses the
        // reference while the queue lives. Only completed buffers older than the last 64
        // go, and a caller does not keep a reference to them.
        unsafe { &*last }
    }
}

type AfterSubmit = Box<dyn FnOnce(&Gpu) + Send>;
type Completed = Box<dyn FnOnce(f64) + Send>;

/// The work of a frame for the queue: the commands that a renderer encoded, and what runs
/// after the submission (the reads of the metering and of the GPU time).
pub struct CommandBufferRef {
    gpu: Arc<Gpu>,
    commands: Mutex<Vec<wgpu::CommandBuffer>>,
    after: Mutex<Vec<AfterSubmit>>,
    submitted: Mutex<Option<wgpu::SubmissionIndex>>,
    done: Arc<std::sync::atomic::AtomicBool>,
    /// The time from the submission to the completion, in milliseconds.
    millis: Arc<Mutex<Option<f64>>>,
    /// What runs when the GPU completed the commands, with their time.
    completed: Mutex<Vec<Completed>>,
}

impl CommandBufferRef {
    pub(crate) fn new(gpu: Arc<Gpu>) -> CommandBufferRef {
        CommandBufferRef {
            gpu,
            commands: Mutex::default(),
            after: Mutex::default(),
            submitted: Mutex::default(),
            done: Arc::default(),
            millis: Arc::default(),
            completed: Mutex::default(),
        }
    }

    /// Runs `f` with the time from the submission to the completion (milliseconds, see
    /// [`CommandBufferRef::gpu_ms`]) when the GPU completed the commands: the counterpart
    /// of `addCompletedHandler` of Metal. It runs in a poll of the device. Add it before
    /// [`CommandBufferRef::commit`].
    pub fn add_completed_handler(&self, f: impl FnOnce(f64) + Send + 'static) {
        self.completed.lock().push(Box::new(f));
    }

    pub(crate) fn push(&self, commands: wgpu::CommandBuffer) {
        self.commands.lock().push(commands);
    }

    pub(crate) fn after_submit(&self, f: AfterSubmit) {
        self.after.lock().push(f);
    }

    /// Submits the commands to the GPU. A second call does nothing.
    pub fn commit(&self) {
        let mut submitted = self.submitted.lock();
        if submitted.is_some() {
            return;
        }
        let commands: Vec<wgpu::CommandBuffer> = std::mem::take(&mut *self.commands.lock());
        let index = self.gpu.queue.submit(commands);
        let (done, millis, start) = (self.done.clone(), self.millis.clone(), Instant::now());
        let completed = std::mem::take(&mut *self.completed.lock());
        self.gpu.queue.on_submitted_work_done(move || {
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            *millis.lock() = Some(ms);
            done.store(true, std::sync::atomic::Ordering::Release);
            for f in completed {
                f(ms);
            }
        });
        *submitted = Some(index);
        drop(submitted);
        for f in std::mem::take(&mut *self.after.lock()) {
            f(&self.gpu);
        }
    }

    pub fn wait_until_completed(&self) {
        let index = self.submitted.lock().clone();
        if let Some(index) = index {
            let _ = self
                .gpu
                .device
                .poll(wgpu::PollType::WaitForSubmissionIndex(index));
        }
    }

    /// The time from the submission to the completion of the commands, in milliseconds
    /// (0 before the completion): the GPU time of the frame on Linux, with the waits of the
    /// queue.
    pub fn gpu_ms(&self) -> f64 {
        self.millis.lock().unwrap_or(0.0)
    }

    pub fn is_completed(&self) -> bool {
        self.done.load(std::sync::atomic::Ordering::Acquire)
    }
}

/// The target of a frame: a BGRA8 texture of the GPU, as the IOSurface pixel buffer of
/// macOS. `read_pixel_buffer` reads it back; `PixelBuffer::read_async` reads it back
/// without a wait (the app on Linux).
#[derive(Clone)]
pub struct PixelBuffer(pub(crate) Arc<PixelInner>);

pub(crate) struct PixelInner {
    pub gpu: Arc<Gpu>,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub width: u32,
    pub height: u32,
    readback: wgpu::Buffer,
    /// The bytes of the last read that completed (BGRA, rows without padding), and whether
    /// a read waits for the GPU.
    state: Arc<Mutex<ReadState>>,
}

#[derive(Default)]
struct ReadState {
    pending: bool,
    bgra: Option<Vec<u8>>,
}

fn padded_row(width: u32) -> u32 {
    (width * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT
}

pub fn new_pixel_buffer(width: u32, height: u32) -> Result<PixelBuffer, Error> {
    new_pixel_buffer_on(&shared()?, width, height)
}

pub(crate) fn new_pixel_buffer_on(
    gpu: &Arc<Gpu>,
    width: u32,
    height: u32,
) -> Result<PixelBuffer, Error> {
    crate::renderer::check_pixel_buffer(width, height)?;
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("render3d output"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: OUTPUT_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("render3d output readback"),
        size: padded_row(width) as u64 * height as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    Ok(PixelBuffer(Arc::new(PixelInner {
        gpu: gpu.clone(),
        texture,
        view,
        width,
        height,
        readback,
        state: Arc::default(),
    })))
}

impl PixelBuffer {
    pub fn get_width(&self) -> usize {
        self.0.width as usize
    }

    pub fn get_height(&self) -> usize {
        self.0.height as usize
    }

    fn encode_copy(&self, encoder: &mut wgpu::CommandEncoder) {
        let p = &self.0;
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &p.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &p.readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row(p.width)),
                    rows_per_image: Some(p.height),
                },
            },
            wgpu::Extent3d {
                width: p.width,
                height: p.height,
                depth_or_array_layers: 1,
            },
        );
    }

    fn unpad(&self, data: &[u8]) -> Vec<u8> {
        let (w, h) = (self.0.width as usize, self.0.height as usize);
        let row = padded_row(self.0.width) as usize;
        let mut out = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            out.extend_from_slice(&data[y * row..y * row + w * 4]);
        }
        out
    }

    /// Starts a read of the target after the work that the queue has: the bytes come with
    /// [`PixelBuffer::take_bgra`] after a later poll of the device. A read in work makes
    /// this call do nothing.
    pub fn read_async(&self) {
        let p = self.0.clone();
        {
            let mut s = p.state.lock();
            if s.pending {
                return;
            }
            s.pending = true;
        }
        let mut encoder = p
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("render3d output read"),
            });
        self.encode_copy(&mut encoder);
        p.gpu.queue.submit([encoder.finish()]);
        let this = self.clone();
        p.readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let inner = &this.0;
                // After a map that failed (no memory left for the buffer), the unmap ends it
                // too: wgpu refuses the next map of a buffer whose map did not end.
                let bytes = match result {
                    Ok(()) => {
                        let data = inner.readback.slice(..).get_mapped_range().to_vec();
                        inner.readback.unmap();
                        Some(this.unpad(&data))
                    }
                    Err(_) => {
                        inner.readback.unmap();
                        None
                    }
                };
                let mut s = inner.state.lock();
                s.pending = false;
                if bytes.is_some() {
                    s.bgra = bytes;
                }
            });
    }

    /// The BGRA bytes (rows from the top, no padding) of the last read that completed.
    pub fn take_bgra(&self) -> Option<Vec<u8>> {
        let _ = self.0.gpu.device.poll(wgpu::PollType::Poll);
        self.0.state.lock().bgra.take()
    }

    pub fn reading(&self) -> bool {
        self.0.state.lock().pending
    }

    /// Reads the target: waits for the work of the queue.
    pub fn read_bgra(&self) -> Result<Vec<u8>, Error> {
        let p = &self.0;
        while self.reading() {
            let _ = p.gpu.device.poll(wgpu::PollType::Wait);
        }
        let mut encoder = p
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("render3d output read"),
            });
        self.encode_copy(&mut encoder);
        p.gpu.submit_wait(encoder.finish())?;
        let data = p.gpu.read_buffer(&p.readback)?;
        Ok(self.unpad(&data))
    }
}

/// The pixels of a target, as RGBA: a frame of a window, read back by a tool.
pub fn read_pixel_buffer(buffer: &PixelBuffer) -> Result<Image, Error> {
    Ok(Image::from_bgra(
        buffer.0.width,
        buffer.0.height,
        buffer.read_bgra()?,
    ))
}

/// The time that a submission took from its submit to its completion, in milliseconds: the
/// GPU time of a frame on Linux, for the adaptive quality (docs/engine/render3d.md, "Linux").
pub(crate) fn time_submission(gpu: &Gpu, sink: impl FnOnce(f64) + Send + 'static) {
    let start = Instant::now();
    gpu.queue.on_submitted_work_done(move || {
        sink(start.elapsed().as_secs_f64() * 1000.0);
    });
}

#[cfg(test)]
#[path = "gpu_memory_tests.rs"]
mod memory_tests;
