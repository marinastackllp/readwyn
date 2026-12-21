//! The GPU work of the light bake on wgpu (docs/engine/render3d.md, "Baked light" and "Linux"): the
//! software tracer and the kernels of shaders/wgsl/bake.wgsl. The CPU work is
//! `src/light/baker.rs`.

use std::time::Instant;

use wgpu::{Buffer, Texture};

use super::gpu::{Device, Gpu, bytes_of, bytes_of_slice};
use crate::{
    Error,
    light::{
        baker::{BakeParams, BakeTables, ChunkBuffers, GROUP},
        unwrap::Unwrapped,
    },
};

/// [`BakeParams`] with the bases (in vec4) of the tables in the scene buffer: the triangles,
/// the materials, the emitters, the books; the lamps, the geometry of the triangles.
#[derive(Clone, Copy)]
#[repr(C)]
struct WgpuBakeParams {
    params: BakeParams,
    scene_a: [u32; 4],
    scene_b: [u32; 4],
}

/// The buffers of the kernels of the bake. The hierarchy and the tables of the scene are
/// textures (`table_texture`): they grow with the triangles of the scene, and a storage
/// binding of lavapipe holds 128 MiB (the primitives of the grand hall of 60,000 books take
/// about 280 MB).
struct BakeBuffers {
    points: Buffer,
    nodes: wgpu::TextureView,
    prims: wgpu::TextureView,
    scene: wgpu::TextureView,
}

/// The width of a table texture of bake.wgsl (`table_xy`): value `i` is at
/// (i mod 8192, i / 8192).
const TABLE_WIDTH: u32 = 8192;

/// A texture of RGBA32Float that holds `data` (whole vec4 values) as a table of
/// `TABLE_WIDTH` columns.
fn table_texture(gpu: &Gpu, what: &str, data: &[u8]) -> Result<wgpu::TextureView, Error> {
    let items = data.len().div_ceil(16).max(1) as u32;
    let rows = items.div_ceil(TABLE_WIDTH);
    let max = gpu.device.limits().max_texture_dimension_2d;
    if rows > max {
        return Err(Error(format!(
            "{what} need {rows} rows of {TABLE_WIDTH} values; {} has at most {max}",
            gpu.name
        )));
    }
    let size = wgpu::Extent3d {
        width: TABLE_WIDTH,
        height: rows,
        depth_or_array_layers: 1,
    };
    let texture = gpu.bake_made(what, || {
        gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("render3d bake table"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        })
    });
    let mut bytes = data.to_vec();
    bytes.resize((rows * TABLE_WIDTH) as usize * 16, 0);
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(TABLE_WIDTH * 16),
            rows_per_image: Some(rows),
        },
        size,
    );
    Ok(texture.create_view(&Default::default()))
}

/// A storage buffer of `data`, at least 256 bytes.
fn storage(gpu: &Gpu, data: &[u8]) -> Buffer {
    let mut bytes = data.to_vec();
    bytes.resize(bytes.len().max(256).div_ceil(16) * 16, 0);
    gpu.bake_made("a table of the bake", || {
        super::gpu::buffer_with(
            gpu,
            &bytes,
            wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
        )
    })
}

fn work_buffer(gpu: &Gpu, bytes: usize) -> Buffer {
    gpu.bake_made("the results of the bake", || {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("render3d bake results"),
            size: bytes.max(256).div_ceil(16) as u64 * 16,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    })
}

/// A bind group of a kernel of bake.wgsl: the bindings that the kernel uses.
fn kernel_group(
    gpu: &Gpu,
    kernel: &wgpu::ComputePipeline,
    entries: Vec<(u32, wgpu::BindingResource)>,
) -> wgpu::BindGroup {
    let entries: Vec<wgpu::BindGroupEntry> = entries
        .into_iter()
        .map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource })
        .collect();
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("render3d bake"),
        layout: &kernel.get_bind_group_layout(0),
        entries: &entries,
    })
}

fn uniform(gpu: &Gpu, data: &[u8]) -> Buffer {
    gpu.bake_made("the values of the bake", || {
        super::gpu::buffer_with(gpu, data, wgpu::BufferUsages::UNIFORM)
    })
}

/// Runs one dispatch and waits for it: its time in milliseconds.
fn dispatch(
    gpu: &Gpu,
    kernel: &wgpu::ComputePipeline,
    group: &wgpu::BindGroup,
    groups: (u32, u32),
) -> Result<f64, Error> {
    gpu.bake_check()?;
    let start = Instant::now();
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("render3d bake"),
        });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("render3d bake"),
            timestamp_writes: None,
        });
        pass.set_pipeline(kernel);
        pass.set_bind_group(0, group, &[]);
        pass.dispatch_workgroups(groups.0.max(1), groups.1.max(1), 1);
    }
    gpu.submit_wait(encoder.finish())?;
    Ok(start.elapsed().as_secs_f64() * 1000.0)
}

fn read_f32(gpu: &Gpu, buffer: &Buffer, n: usize) -> Result<Vec<f32>, Error> {
    let bytes = (n * 4).max(4) as u64;
    let read = gpu.bake_made("a read of the bake", || {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("render3d bake read"),
            size: bytes.div_ceil(4) * 4,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    });
    gpu.bake_check()?;
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.copy_buffer_to_buffer(buffer, 0, &read, 0, bytes.div_ceil(4) * 4);
    gpu.submit_wait(encoder.finish())?;
    let data = gpu.read_buffer(&read)?;
    Ok(data
        .chunks_exact(4)
        .take(n)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect())
}

fn read_texture(gpu: &Gpu, t: &Texture, w: u32, h: u32) -> Result<Vec<u16>, Error> {
    let row =
        (w * 8).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let read = gpu.bake_made("a read of the atlas", || {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("render3d bake atlas read"),
            size: row as u64 * h as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    });
    gpu.bake_check()?;
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: t,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &read,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    gpu.submit_wait(encoder.finish())?;
    let data = gpu.read_buffer(&read)?;
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as usize {
        let r = &data[y * row as usize..y * row as usize + w as usize * 8];
        out.extend(r.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])));
    }
    Ok(out)
}

pub(crate) struct Kernels {
    direct: wgpu::ComputePipeline,
    gather: wgpu::ComputePipeline,
    contact: wgpu::ComputePipeline,
    clear: wgpu::ComputePipeline,
    scatter: wgpu::ComputePipeline,
    dilate: wgpu::ComputePipeline,
    denoise: wgpu::ComputePipeline,
}

impl Kernels {
    pub(crate) fn new(device: &Device, _hardware: bool) -> Result<Kernels, Error> {
        let gpu = &device.0;
        let k = |entry: &'static str| gpu.compute_pipeline("bake", entry, None);
        Ok(Kernels {
            direct: k("bake_direct")?,
            gather: k("bake_gather")?,
            contact: k("bake_contact")?,
            clear: k("atlas_clear")?,
            scatter: k("atlas_scatter")?,
            dilate: k("atlas_dilate")?,
            denoise: k("atlas_denoise")?,
        })
    }

    /// The bake uses the software tracer: wgpu has no ray queries on every GPU of Linux.
    pub(crate) fn software(&self) -> bool {
        true
    }
}

pub(crate) struct BakeGpu {
    gpu: std::sync::Arc<Gpu>,
    kernels: Kernels,
    count: usize,
    texel_count: usize,
    size: (u32, u32),
    buffers: BakeBuffers,
    /// The bases of the tables in `buffers.scene`.
    scene_a: [u32; 4],
    scene_b: [u32; 4],
    atlas_a: Texture,
    atlas_b: Texture,
    charts: wgpu::TextureView,
}

impl BakeGpu {
    pub(crate) fn new(
        device: &Device,
        kernels: Kernels,
        tables: &BakeTables,
        unwrapped: &Unwrapped,
    ) -> Result<BakeGpu, Error> {
        let gpu = &device.0;
        let scene = tables.scene;
        // The small tables in one buffer of vec4: the triangles (2 each), the materials (2),
        // the emitters (1), the books (6), the lamps (4), the geometry of the triangles (3).
        let mut table: Vec<u8> = Vec::new();
        let mut place = |bytes: &[u8]| -> u32 {
            let at = (table.len() / 16) as u32;
            table.extend_from_slice(bytes);
            table.resize(table.len().div_ceil(16) * 16, 0);
            at
        };
        let scene_a = [
            place(bytes_of_slice(&scene.tris)),
            place(bytes_of_slice(tables.materials)),
            place(bytes_of_slice(&scene.emitters)),
            place(bytes_of_slice(tables.books)),
        ];
        let scene_b = [
            place(bytes_of_slice(tables.lamps)),
            place(bytes_of_slice(&scene.tri_geometry)),
            0,
            0,
        ];
        let count = tables.points.len();
        // The points and the results are storage buffers of the kernels: a GPU that binds
        // less (lavapipe binds 128 MiB) cannot bake the scene, and the bake fails before its
        // first dispatch.
        for (what, bytes) in [
            (
                "the points of the bake",
                bytes_of_slice(tables.points).len(),
            ),
            ("the results of the bake", 16 * count.max(1)),
        ] {
            gpu.check_binding(what, bytes)?;
        }
        let buffers = BakeBuffers {
            points: storage(gpu, bytes_of_slice(tables.points)),
            nodes: table_texture(
                gpu,
                "the nodes of the hierarchy",
                bytes_of_slice(&scene.nodes),
            )?,
            prims: table_texture(
                gpu,
                "the primitives of the hierarchy",
                bytes_of_slice(&scene.prims),
            )?,
            scene: table_texture(gpu, "the tables of the bake", &table)?,
        };
        let (w, h) = (unwrapped.width.max(1), unwrapped.height.max(1));
        let atlas_texture = || {
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("render3d bake atlas"),
                size: wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::STORAGE_BINDING
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        };
        let atlas_a = gpu.bake_made("the atlas of the bake", atlas_texture);
        let atlas_b = gpu.bake_made("the atlas of the bake", atlas_texture);
        let charts = gpu.bake_made("the charts of the bake", || {
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("render3d bake charts"),
                size: wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R32Uint,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        });
        let chart_ids: Vec<u32> = if unwrapped.chart_ids.len() == (w * h) as usize {
            unwrapped.chart_ids.clone()
        } else {
            vec![0; (w * h) as usize]
        };
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &charts,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytes_of_slice(&chart_ids),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        // A table or a texture that the GPU could not make fails the bake before its first
        // dispatch.
        gpu.bake_check()?;
        Ok(BakeGpu {
            gpu: gpu.clone(),
            kernels,
            count,
            texel_count: unwrapped.texels.len(),
            size: (w, h),
            buffers,
            scene_a,
            scene_b,
            atlas_a,
            atlas_b,
            charts: charts.create_view(&Default::default()),
        })
    }

    pub(crate) fn tracer(&self) -> String {
        "wgpu, the software tracer".to_string()
    }

    pub(crate) fn results(&self) -> Buffer {
        work_buffer(&self.gpu, 16 * self.count.max(1))
    }

    /// The atlas that the first pass names: it reads no atlas.
    pub(crate) fn first_atlas(&self) -> &Texture {
        &self.atlas_b
    }

    /// `params` with the bases of the tables, for the kernels.
    fn values(&self, params: &BakeParams) -> Buffer {
        let values = WgpuBakeParams {
            params: *params,
            scene_a: self.scene_a,
            scene_b: self.scene_b,
        };
        uniform(&self.gpu, bytes_of(&values))
    }

    /// Runs `n` points of `pass` with `params` and waits for them. Gives the time in
    /// milliseconds.
    pub(crate) fn dispatch_chunk(
        &self,
        params: &BakeParams,
        pass: usize,
        n: usize,
        chunk: &ChunkBuffers,
        atlas_in: &Texture,
    ) -> Result<f64, Error> {
        let gpu = &self.gpu;
        let buffers = &self.buffers;
        let atlas_in = atlas_in.create_view(&Default::default());
        let values = self.values(params);
        let (kernel, entries) = if pass == 0 {
            (
                &self.kernels.direct,
                vec![
                    (0, buffers.points.as_entire_binding()),
                    (1, values.as_entire_binding()),
                    (2, wgpu::BindingResource::TextureView(&buffers.nodes)),
                    (3, wgpu::BindingResource::TextureView(&buffers.prims)),
                    (4, wgpu::BindingResource::TextureView(&buffers.scene)),
                    (7, chunk.out.as_entire_binding()),
                ],
            )
        } else {
            (
                &self.kernels.gather,
                vec![
                    (0, buffers.points.as_entire_binding()),
                    (1, values.as_entire_binding()),
                    (2, wgpu::BindingResource::TextureView(&buffers.nodes)),
                    (3, wgpu::BindingResource::TextureView(&buffers.prims)),
                    (4, wgpu::BindingResource::TextureView(&buffers.scene)),
                    (5, chunk.prev.as_entire_binding()),
                    (6, chunk.direct.as_entire_binding()),
                    (7, chunk.out.as_entire_binding()),
                    (8, chunk.acc.as_entire_binding()),
                    (9, wgpu::BindingResource::TextureView(&atlas_in)),
                    (10, wgpu::BindingResource::Sampler(&gpu.samplers.clamp)),
                ],
            )
        };
        let group = kernel_group(gpu, kernel, entries);
        dispatch(gpu, kernel, &group, ((n as u32).div_ceil(GROUP), 1))
    }

    /// Starts the atlas of a result buffer: the texels. The caller adds the dilation into the
    /// empty texels and the filters.
    pub(crate) fn atlas_steps(&self, results: &Buffer) -> Result<AtlasSteps<'_>, Error> {
        let gpu = &self.gpu;
        let (w, h) = self.size;
        let groups = (w.div_ceil(8), h.div_ceil(8));
        let a_view = self.atlas_a.create_view(&Default::default());
        let group = kernel_group(
            gpu,
            &self.kernels.clear,
            vec![(13, wgpu::BindingResource::TextureView(&a_view))],
        );
        dispatch(gpu, &self.kernels.clear, &group, groups)?;
        if self.texel_count > 0 {
            let n = uniform(gpu, bytes_of(&[self.texel_count as u32, 0, 0, 0]));
            let group = kernel_group(
                gpu,
                &self.kernels.scatter,
                vec![
                    (0, self.buffers.points.as_entire_binding()),
                    (5, results.as_entire_binding()),
                    (12, n.as_entire_binding()),
                    (13, wgpu::BindingResource::TextureView(&a_view)),
                ],
            );
            dispatch(
                gpu,
                &self.kernels.scatter,
                &group,
                ((self.texel_count as u32).div_ceil(GROUP), 1),
            )?;
        }
        Ok(AtlasSteps {
            gpu: self,
            groups,
            src: &self.atlas_a,
            dst: &self.atlas_b,
        })
    }

    pub(crate) fn contacts(&self, params: &BakeParams, books: usize) -> Result<Vec<f32>, Error> {
        let gpu = &self.gpu;
        let contacts = work_buffer(gpu, 4 * books.max(1));
        if books > 0 {
            let n = books as u32;
            let values = uniform(gpu, bytes_of(&[n, 0, 0, 0]));
            let scene_params = self.values(params);
            let group = kernel_group(
                gpu,
                &self.kernels.contact,
                vec![
                    (1, scene_params.as_entire_binding()),
                    (2, wgpu::BindingResource::TextureView(&self.buffers.nodes)),
                    (3, wgpu::BindingResource::TextureView(&self.buffers.prims)),
                    (4, wgpu::BindingResource::TextureView(&self.buffers.scene)),
                    (11, contacts.as_entire_binding()),
                    (12, values.as_entire_binding()),
                ],
            );
            dispatch(gpu, &self.kernels.contact, &group, (n.div_ceil(GROUP), 1))?;
        }
        read_f32(gpu, &contacts, books)
    }

    pub(crate) fn read_atlas(&self, atlas: &Texture) -> Result<Vec<u16>, Error> {
        read_texture(&self.gpu, atlas, self.size.0, self.size.1)
    }

    pub(crate) fn read_results(
        &self,
        results: &Buffer,
        count: usize,
    ) -> Result<Vec<[f32; 4]>, Error> {
        Ok(read_f32(&self.gpu, results, count * 4)?
            .chunks_exact(4)
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect())
    }
}

/// The steps of the atlas of one result buffer, between textures that change places.
pub(crate) struct AtlasSteps<'a> {
    gpu: &'a BakeGpu,
    groups: (u32, u32),
    src: &'a Texture,
    dst: &'a Texture,
}

impl AtlasSteps<'_> {
    fn step(&mut self, kernel: &wgpu::ComputePipeline, s: Option<u32>) -> Result<(), Error> {
        let gpu = &self.gpu.gpu;
        let sv = self.src.create_view(&Default::default());
        let dv = self.dst.create_view(&Default::default());
        let step_values;
        let mut entries = vec![
            (13, wgpu::BindingResource::TextureView(&dv)),
            (14, wgpu::BindingResource::TextureView(&sv)),
            (15, wgpu::BindingResource::TextureView(&self.gpu.charts)),
        ];
        if let Some(s) = s {
            step_values = uniform(gpu, bytes_of(&[s, 0, 0, 0]));
            entries.push((12, step_values.as_entire_binding()));
        }
        let group = kernel_group(gpu, kernel, entries);
        dispatch(gpu, kernel, &group, self.groups)?;
        std::mem::swap(&mut self.src, &mut self.dst);
        Ok(())
    }

    pub(crate) fn dilate(&mut self) -> Result<(), Error> {
        self.step(&self.gpu.kernels.dilate, None)
    }

    /// One step of the filter, over a distance of `step` texels.
    pub(crate) fn denoise(&mut self, step: u32) -> Result<(), Error> {
        self.step(&self.gpu.kernels.denoise, Some(step))
    }

    pub(crate) fn finish(self) -> Result<Texture, Error> {
        Ok(self.src.clone())
    }
}

pub(crate) fn upload_half_texture(device: &Device, w: u32, h: u32, src: &[u16]) -> Texture {
    let gpu = &device.0;
    let t = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("render3d light map"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &t,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytes_of_slice(src),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(w * 8),
            rows_per_image: Some(h),
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    t
}

pub(crate) fn upload_half_buffer(device: &Device, src: &[u16]) -> Buffer {
    storage(&device.0, bytes_of_slice(src))
}
