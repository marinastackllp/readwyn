//! The GPU light bake (docs/engine/render3d.md, "Baked light"): it runs on a background thread, in
//! chunks of a few milliseconds of GPU time, so that the frames of the window go on while it
//! bakes. The passes:
//!
//! 1. The direct light: the visibility of the sun, the light of every lamp with soft
//!    shadows, and the light of the emissive surfaces.
//! 2. The bounces: cosine-distributed rays from each point. A ray that hits a surface brings
//!    its albedo times the light at the hit from the pass before, plus the direct sun at the
//!    hit. A texel whose rays see the back of a surface more than a quarter of the time lies
//!    inside a solid, and a texel whose rays nearly all end within a few centimetres lies in
//!    a gap that no eye sees: both are empty, and the dilation fills them.
//! 3. After the last pass, an edge-aware filter runs over the atlas inside each chart and
//!    stops at large changes of the light ([`crate::LightBake::denoise_steps`]).
//!
//! The CPU work (the unwrap, the hash, the hierarchy, the cache) runs on the bake thread
//! too: `Renderer::new` only copies the scene.
//!
//! Both renderers use this code: the scene of the rays, the points, the values of the
//! kernels, the sizes of the chunks, and the reading of the results. `BakeGpu` of each
//! backend gives the buffers, the kernels, and the dispatches.

use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::Instant,
};

use super::{
    BOOK_SAMPLES, BakeInput, BakedData, LIGHT_MAP, PROBE_DIRECTIONS, ProbeLayout, book_point, bvh,
    cache_path, f16_to_f32, f32_to_f16,
    unwrap::{self, Unwrapped},
};
use crate::{
    Error, Mesh,
    backend::{
        Buffer, Device, Texture,
        baker::{BakeGpu, Kernels, upload_half_buffer, upload_half_texture},
    },
    gpu::{GpuLamp, ProbeGridGpu, gpu_lamp},
    math::{Aabb, Vec3},
    renderer::{MeshDraw, upload_meshes},
};
/// The GPU time of one chunk of the bake: short, so that a frame never waits long.
const CHUNK_MS: f64 = 1.0;
pub(crate) const GROUP: u32 = 64;
/// The rays of each point in one dispatch of a bounce: short threads, so that a dispatch of
/// a few milliseconds has enough threads to fill the GPU.
const BATCH: u32 = 32;
const MIN_CHUNK: usize = 4096;
const PAGE_ALBEDO: f32 = 0.62;
/// How far the rays start from their surface.
const RAY_OFFSET: f32 = 0.0005;

pub(crate) struct BakeResult {
    /// One half float for each book: the reach of its contact shadow in metres.
    pub contacts: Buffer,
    pub level: f32,
    pub room_levels: Vec<f32>,
    pub atlas: Texture,
    pub books: Buffer,
    pub probes: Buffer,
    pub grid: ProbeGridGpu,
    pub vertex_buffer: Option<Buffer>,
    pub index_buffer: Option<Buffer>,
    pub draws: Vec<MeshDraw>,
    pub from_cache: bool,
    pub millis: f64,
    pub tops: Vec<unwrap::TopChart>,
}

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub(crate) struct GpuPoint {
    position: [f32; 4],
    normal: [f32; 4],
}

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub(crate) struct GpuTri {
    uv: [[f32; 2]; 3],
    material: u32,
    flags: u32,
}

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub(crate) struct GpuMaterial {
    albedo: [f32; 4],
    emissive: [f32; 4],
}

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub(crate) struct BakeParams {
    pub(crate) sun_direction: [f32; 4],
    pub(crate) sun_color: [f32; 4],
    pub(crate) sky: [f32; 4],
    pub(crate) misc: [f32; 4],
    pub(crate) counts: [u32; 4],
    pub(crate) sizes: [u32; 4],
    pub(crate) bases: [u32; 4],
    /// x: the emissive triangles; y: their samples for each point.
    pub(crate) emitters: [u32; 4],
    pub(crate) probes: ProbeGridGpu,
    /// rgb: the sky straight up; w: 1 if the sky has a gradient (`sky` is its horizon).
    pub(crate) sky_zenith: [f32; 4],
    /// rgb: the light from below the horizon.
    pub(crate) sky_ground: [f32; 4],
}

pub(crate) struct BakeTables<'a> {
    pub(crate) scene: &'a RayScene,
    /// The texels, the samples of the books, and the directions of the probes.
    pub(crate) points: &'a [GpuPoint],
    pub(crate) lamps: &'a [GpuLamp],
    pub(crate) materials: &'a [GpuMaterial],
    pub(crate) books: &'a [crate::BookInstance],
}

pub(crate) struct ChunkBuffers<'a> {
    pub(crate) out: &'a Buffer,
    /// The results of the pass before.
    pub(crate) prev: &'a Buffer,
    pub(crate) direct: &'a Buffer,
    /// The sum of the batches of rays of a bounce.
    pub(crate) acc: &'a Buffer,
}

const TRI_LIGHT_MAP: u32 = 1;
const TRI_DOUBLE_SIDED: u32 = 2;
const TRI_PROBES: u32 = 4;
const BOX_BIT: u32 = 0x8000_0000;

/// Bakes the light of `input` (or loads it from the cache) and makes the GPU objects.
pub(crate) fn run(
    device: &Device,
    input: &BakeInput,
    progress: &AtomicU32,
) -> Result<BakeResult, Error> {
    let start = Instant::now();
    let lighting = input.lighting();
    let unwrapped = unwrap_meshes(input, &lighting);
    let probes = input.probe_grid();
    let hash = input.hash();
    let path = input.config.cache_dir.as_ref().map(|d| cache_path(d, hash));
    let cached = path.as_ref().and_then(|p| BakedData::load(p)).filter(|d| {
        d.width == unwrapped.width
            && d.height == unwrapped.height
            && d.books.len() == input.books.len() * BOOK_SAMPLES * 4
            && d.probes == probes
            && d.probe_data.len() == probes.count() * 24
            && d.contacts.len() == input.books.len()
    });
    let from_cache = cached.is_some();
    let data = match cached {
        Some(d) => d,
        None => {
            let d = bake(device, input, &lighting, &unwrapped, probes, progress)?;
            if let Some(p) = &path {
                // A cache that cannot be written only costs the next open a bake.
                let _ = d.save(p);
            }
            d
        }
    };
    progress.store(1000, Ordering::Relaxed);

    let meshes: Vec<Mesh> = input
        .meshes
        .iter()
        .zip(&unwrapped.meshes)
        .zip(&lighting)
        .map(|((m, u), &l)| {
            if l != LIGHT_MAP || m.indices.is_empty() {
                return m.clone();
            }
            let pick = |v: &[[f32; 3]]| u.remap.iter().map(|&o| v[o as usize]).collect();
            Mesh {
                positions: pick(&m.positions),
                normals: pick(&m.normals),
                uvs: if m.uvs.is_empty() {
                    Vec::new()
                } else {
                    u.remap.iter().map(|&o| m.uvs[o as usize]).collect()
                },
                light_map_uvs: Some(u.uvs.clone()),
                colors: m.colors.as_ref().map(|c| pick(c)),
                tints: m.tints.as_ref().map(|c| pick(c)),
                edges: m
                    .edges
                    .as_ref()
                    .map(|e| u.remap.iter().map(|&o| e[o as usize]).collect()),
                indices: u.indices.clone(),
                ..m.clone()
            }
        })
        .collect();
    let (vertex_buffer, index_buffer, draws) =
        upload_meshes(device, &meshes, input.materials.len(), &lighting, true)?;

    let atlas = half_texture(device, data.width.max(1), data.height.max(1), &data.atlas);
    let books = half_buffer(device, &data.books);
    let probe_buffer = half_buffer(device, &data.probe_data);
    let grid = ProbeGridGpu {
        origin: [
            probes.origin[0],
            probes.origin[1],
            probes.origin[2],
            probes.spacing,
        ],
        dims: [probes.dims[0], probes.dims[1], probes.dims[2], 0],
    };
    Ok(BakeResult {
        contacts: half_buffer(device, &data.contacts),
        level: data.level,
        room_levels: data.room_levels.clone(),
        atlas,
        books,
        probes: probe_buffer,
        grid,
        vertex_buffer,
        index_buffer,
        draws,
        from_cache,
        millis: start.elapsed().as_secs_f64() * 1000.0,
        tops: unwrapped.tops.clone(),
    })
}

fn unwrap_meshes(input: &BakeInput, lighting: &[u32]) -> Unwrapped {
    let list: Vec<unwrap::UnwrapMesh> = input
        .meshes
        .iter()
        .zip(lighting)
        .map(|(m, &l)| {
            let on = l == LIGHT_MAP;
            unwrap::UnwrapMesh {
                positions: if on { &m.positions } else { &[] },
                indices: if on { &m.indices } else { &[] },
                density: if m.light_map_density > 0.0 {
                    m.light_map_density
                } else {
                    input.config.texels_per_metre
                },
            }
        })
        .collect();
    unwrap::unwrap(&list, input.config.max_texels as u64)
}

/// The scene for the rays: the primitives in the order of the hierarchy, and the light-map
/// coordinates and materials of the triangles.
pub(crate) struct RayScene {
    pub(crate) nodes: Vec<bvh::SkipNode>,
    pub(crate) prims: Vec<[f32; 12]>,
    pub(crate) tris: Vec<GpuTri>,
    /// The emissive triangles: the triangle, the cumulative weight, the area.
    pub(crate) emitters: Vec<[f32; 4]>,
    /// The triangles in the order of `tris`: v0, e1, e2.
    pub(crate) tri_geometry: Vec<[f32; 12]>,
}

fn ray_scene(
    input: &BakeInput,
    lighting: &[u32],
    unwrapped: &Unwrapped,
    hierarchy: bool,
) -> RayScene {
    let mut prims: Vec<[f32; 12]> = Vec::new();
    let mut boxes: Vec<Aabb> = Vec::new();
    let mut tris: Vec<GpuTri> = Vec::new();
    for ((m, u), &l) in input.meshes.iter().zip(&unwrapped.meshes).zip(lighting) {
        let Some(material) = input.materials.get(m.material) else {
            continue;
        };
        if input.hidden(m) {
            continue;
        }
        let mapped = l == LIGHT_MAP;
        let mut flags = if mapped { TRI_LIGHT_MAP } else { TRI_PROBES };
        if material.double_sided {
            flags |= TRI_DOUBLE_SIDED;
        }
        // A light-mapped mesh: its unwrapped triangles, with the coordinates of each corner.
        let indices: &[u32] = if mapped { &u.indices } else { &m.indices };
        let position_of = |i: u32| -> Vec3 {
            if mapped {
                m.positions[u.remap[i as usize] as usize].into()
            } else {
                m.positions[i as usize].into()
            }
        };
        let uv_of = |i: u32| -> [f32; 2] { if mapped { u.uvs[i as usize] } else { [0.0; 2] } };
        for t in indices.chunks_exact(3) {
            let corners = [
                (position_of(t[0]), uv_of(t[0])),
                (position_of(t[1]), uv_of(t[1])),
                (position_of(t[2]), uv_of(t[2])),
            ];
            // Large triangles (a floor, a wall) make boxes that overlap everything: split
            // them, so that the hierarchy can separate the space.
            let mut pieces = Vec::new();
            split_triangle(corners, MAX_EDGE, &mut pieces);
            for [(p0, u0), (p1, u1), (p2, u2)] in pieces {
                let p = [p0, p1, p2];
                let e1 = p[1] - p[0];
                let e2 = p[2] - p[0];
                if e1.cross(e2).length() < 1e-12 {
                    continue;
                }
                let id = tris.len() as u32;
                tris.push(GpuTri {
                    uv: [u0, u1, u2],
                    material: m.material as u32,
                    flags,
                });
                let mut b = Aabb::EMPTY;
                for q in p {
                    b.add_point(q);
                }
                boxes.push(b);
                prims.push([
                    p[0].x,
                    p[0].y,
                    p[0].z,
                    f32::from_bits(id),
                    e1.x,
                    e1.y,
                    e1.z,
                    0.0,
                    e2.x,
                    e2.y,
                    e2.z,
                    0.0,
                ]);
            }
        }
    }
    for (i, b) in input.books.iter().enumerate() {
        let q = b.rotation;
        boxes.push(Aabb::of_rotated_box(b.position.into(), q, b.size.into()));
        prims.push([
            b.position[0],
            b.position[1],
            b.position[2],
            f32::from_bits(BOX_BIT | i as u32),
            b.size[0] * 0.5,
            b.size[1] * 0.5,
            b.size[2] * 0.5,
            0.0,
            q[0],
            q[1],
            q[2],
            q[3],
        ]);
    }
    if tris.is_empty() {
        // No triangle: one tiny triangle far away keeps the kernels and the acceleration
        // structure simple.
        let far = 1e7;
        let id = tris.len() as u32;
        tris.push(GpuTri::default());
        boxes.push(Aabb {
            min: Vec3::new(far, far, far),
            max: Vec3::new(far + 1e-3, far + 1e-3, far),
        });
        prims.push([
            far,
            far,
            far,
            f32::from_bits(id),
            1e-3,
            0.0,
            0.0,
            0.0,
            0.0,
            1e-3,
            0.0,
            0.0,
        ]);
    }
    let mut tri_geometry = vec![[0f32; 12]; tris.len()];
    for p in prims.iter().filter(|p| p[3].to_bits() & BOX_BIT == 0) {
        tri_geometry[p[3].to_bits() as usize] = *p;
    }
    // The emissive triangles, chosen by area times luminance.
    let mut emitters = Vec::new();
    let mut cdf = 0.0f64;
    for (i, (t, g)) in tris.iter().zip(&tri_geometry).enumerate() {
        let Some(m) = input.materials.get(t.material as usize) else {
            continue;
        };
        let lum = 0.2126 * m.emissive[0] + 0.7152 * m.emissive[1] + 0.0722 * m.emissive[2];
        let area = 0.5
            * Vec3::new(g[4], g[5], g[6])
                .cross(Vec3::new(g[8], g[9], g[10]))
                .length();
        if lum <= 0.0 || area <= 1e-10 {
            continue;
        }
        cdf += (area * lum) as f64;
        emitters.push([f32::from_bits(i as u32), cdf as f32, area, 0.0]);
    }
    if !hierarchy {
        // Metal ray tracing builds its own hierarchy.
        return RayScene {
            nodes: vec![bvh::SkipNode::default()],
            prims: Vec::new(),
            tris,
            emitters,
            tri_geometry,
        };
    }
    let (nodes, order) = bvh::build(&boxes);
    let nodes = bvh::skip_layout(&nodes);
    let prims = order.iter().map(|&i| prims[i as usize]).collect();
    RayScene {
        nodes,
        prims,
        tris,
        emitters,
        tri_geometry,
    }
}

/// Bakes on the GPU: the direct light, then the bounces, then the filters of the atlas.
fn bake(
    device: &Device,
    input: &BakeInput,
    lighting: &[u32],
    unwrapped: &Unwrapped,
    probes: ProbeLayout,
    progress: &AtomicU32,
) -> Result<BakedData, Error> {
    let kernels = Kernels::new(device, input.config.hardware_ray_tracing)?;
    let scene = ray_scene(input, lighting, unwrapped, kernels.software());

    // The points: the texels, the samples of the books, the directions of the probes.
    let mut points: Vec<GpuPoint> = Vec::new();
    let kind = |k: u32| f32::from_bits(k);
    for t in &unwrapped.texels {
        points.push(GpuPoint {
            position: [t.position[0], t.position[1], t.position[2], kind(0)],
            normal: [t.normal[0], t.normal[1], t.normal[2], kind(t.x | t.y << 16)],
        });
    }
    let book_base = points.len();
    for b in &input.books {
        for k in 0..BOOK_SAMPLES {
            let (p, n) = book_point(b, k);
            points.push(GpuPoint {
                position: [p[0], p[1], p[2], kind(1)],
                normal: [n[0], n[1], n[2], 0.0],
            });
        }
    }
    let probe_base = points.len();
    for i in 0..probes.count() {
        let p = probes.position(i);
        for d in PROBE_DIRECTIONS {
            points.push(GpuPoint {
                position: [p[0], p[1], p[2], kind(2)],
                normal: [d[0], d[1], d[2], 0.0],
            });
        }
    }
    let texel_count = unwrapped.texels.len();
    let count = points.len();

    let config = &input.config;
    let (sun_direction, sun_color) = match &input.sun {
        Some(s) => {
            let d = Vec3::from(s.direction).normalize();
            (
                [d.x, d.y, d.z, 1.0],
                [
                    s.color[0] * s.intensity,
                    s.color[1] * s.intensity,
                    s.color[2] * s.intensity,
                    config.sun_radius.clamp(0.0, 0.3).cos(),
                ],
            )
        }
        None => ([0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]),
    };
    let lamps: Vec<GpuLamp> = input.lamps.iter().map(gpu_lamp).collect();
    let lamp_count = lamps.len() as u32;
    let mut params = BakeParams {
        sun_direction,
        sun_color,
        sky: [input.sky[0], input.sky[1], input.sky[2], 0.0],
        misc: [
            config.lamp_radius.max(0.0),
            RAY_OFFSET,
            PAGE_ALBEDO,
            config.indirect.max(0.0),
        ],
        counts: [lamp_count, config.samples.max(1), 0, 0],
        sizes: [
            0,
            config.shadow_samples.max(1),
            unwrapped.width,
            unwrapped.height,
        ],
        bases: [book_base as u32, probe_base as u32, 0, 0],
        emitters: [
            scene.emitters.len() as u32,
            config.shadow_samples.max(1),
            0,
            0,
        ],
        probes: ProbeGridGpu {
            origin: [
                probes.origin[0],
                probes.origin[1],
                probes.origin[2],
                probes.spacing,
            ],
            dims: [probes.dims[0], probes.dims[1], probes.dims[2], 0],
        },
        sky_zenith: input
            .sky_gradient
            .map_or([0.0; 4], |g| [g.zenith[0], g.zenith[1], g.zenith[2], 1.0]),
        sky_ground: input
            .sky_gradient
            .map_or([0.0; 4], |g| [g.ground[0], g.ground[1], g.ground[2], 0.0]),
    };
    if let Some(g) = input.sky_gradient {
        params.sky = [g.horizon[0], g.horizon[1], g.horizon[2], 0.0];
    }

    let materials: Vec<GpuMaterial> = input
        .materials
        .iter()
        .map(|m| GpuMaterial {
            albedo: [m.albedo[0], m.albedo[1], m.albedo[2], 1.0],
            emissive: [m.emissive[0], m.emissive[1], m.emissive[2], 0.0],
        })
        .collect();
    let gpu = BakeGpu::new(
        device,
        kernels,
        &BakeTables {
            scene: &scene,
            points: &points,
            lamps: &lamps,
            materials: &materials,
            books: &input.books,
        },
        unwrapped,
    )?;
    let direct = gpu.results();
    let ping_pong = [gpu.results(), gpu.results()];

    let passes = 1 + config.bounces as usize;
    let log = std::env::var("RYN_BAKE_LOG").is_ok();
    if log {
        eprintln!("bake: {}", gpu.tracer());
        eprintln!(
            "bake: {} texels ({} × {}), {} book points, {} probe points, {} triangles, {} nodes",
            texel_count,
            unwrapped.width,
            unwrapped.height,
            probe_base - book_base,
            count - probe_base,
            scene.tris.len(),
            scene.nodes.len()
        );
    }
    let mut gpu_total = vec![0.0f64; passes];
    let mut chunks = vec![0usize; passes];
    // The rays of each pass, and its batches of at most BATCH rays.
    let samples_of = |pass: usize| -> u32 {
        (config.samples >> pass.saturating_sub(1))
            .max(32.min(config.samples))
            .max(1)
    };
    let batches_of = |pass: usize| -> u32 {
        if pass == 0 {
            1
        } else {
            samples_of(pass).div_ceil(BATCH)
        }
    };
    let acc = gpu.results();
    let mut done_points = 0usize;
    let total_points = (count * (0..passes).map(|p| batches_of(p) as usize).sum::<usize>()).max(1);
    let mut run_pass = |pass: usize,
                        params: &mut BakeParams,
                        out: &Buffer,
                        prev: &Buffer,
                        atlas_in: &Texture|
     -> Result<(), Error> {
        // Each pass costs differently per point: its chunks start small again.
        let mut chunk = MIN_CHUNK;
        for batch in 0..batches_of(pass) {
            let mut first = 0usize;
            while first < count {
                let n = chunk.min(count - first);
                params.counts[2] = pass as u32;
                // Later bounces are smoother: fewer rays.
                params.counts[1] = samples_of(pass);
                params.bases[2] = batch * BATCH;
                params.bases[3] = BATCH;
                params.counts[3] = first as u32;
                params.sizes[0] = n as u32;
                let ms = gpu.dispatch_chunk(
                    params,
                    pass,
                    n,
                    &ChunkBuffers {
                        out,
                        prev,
                        direct: &direct,
                        acc: &acc,
                    },
                    atlas_in,
                )?;
                gpu_total[pass] += ms;
                chunks[pass] += 1;
                if ms > 0.0 {
                    chunk = ((chunk as f64 * (CHUNK_MS / ms).clamp(0.25, 2.0)) as usize)
                        .clamp(MIN_CHUNK, 1 << 20);
                }
                first += n;
                done_points += n;
                progress.store(
                    (done_points as u64 * 990 / total_points as u64) as u32,
                    Ordering::Relaxed,
                );
            }
        }
        Ok(())
    };

    // The atlas of a result buffer: the texels, then the dilation into the empty texels.
    let atlas_of = |results: &Buffer, denoise: bool| -> Result<Texture, Error> {
        let mut steps = gpu.atlas_steps(results)?;
        for _ in 0..4 {
            steps.dilate()?;
        }
        if denoise {
            // Two small steps: at 16 texels a metre, wider steps blur the light of the lamps
            // over a wall and band it where the kernel meets the edge of the chart.
            for k in 0..config.denoise_steps.max(1) {
                steps.denoise(1u32 << k)?;
            }
            for _ in 0..2 {
                steps.dilate()?;
            }
        }
        steps.finish()
    };

    run_pass(0, &mut params, &direct, &direct, gpu.first_atlas())?;
    let mut atlas = atlas_of(&direct, passes == 1)?;
    let mut last = direct.clone();
    for pass in 1..passes {
        let out = ping_pong[(pass - 1) % 2].clone();
        run_pass(pass, &mut params, &out, &last, &atlas)?;
        atlas = atlas_of(&out, pass + 1 == passes)?;
        last = out;
    }

    if log {
        eprintln!("bake: GPU ms per pass {gpu_total:.1?} in {chunks:?} chunks");
    }
    let contacts: Vec<u16> = gpu
        .contacts(&params, input.books.len())?
        .iter()
        .map(|&r| f32_to_f16(r))
        .collect();

    let atlas_data = gpu.read_atlas(&atlas)?;
    let all = gpu.read_results(&last, count)?;
    let mut book_samples = all[book_base..probe_base].to_vec();
    super::smooth_book_samples(&input.books, &mut book_samples);
    let mut books = Vec::with_capacity(input.books.len() * BOOK_SAMPLES * 4);
    for v in &book_samples {
        books.extend(v.iter().map(|&x| f32_to_f16(x.max(0.0))));
    }
    let mut probe_data = Vec::with_capacity(probes.count() * 24);
    for p in all[probe_base..].chunks_exact(6) {
        let valid = p.iter().map(|v| v[3]).sum::<f32>() / 6.0;
        let valid = ((valid - 0.5) / 0.4).clamp(0.0, 1.0);
        for v in p {
            probe_data.extend([v[0], v[1], v[2]].iter().map(|&x| f32_to_f16(x.max(0.0))));
            probe_data.push(f32_to_f16(valid));
        }
    }
    // The median light of the texels, the sun included.
    let sun = |n: [f32; 4]| -> f32 {
        let d = &params.sun_direction;
        let c = &params.sun_color;
        let cos = (n[0] * d[0] + n[1] * d[1] + n[2] * d[2]).max(0.0) * d[3];
        lum3([c[0], c[1], c[2]]) * cos / std::f32::consts::PI
    };
    // The median by area: a mesh with a finer light map does not count more. Only the
    // surfaces inside the rooms count, if the scene gives them.
    fn inside(rooms: &[([f32; 3], [f32; 3])], p: [f32; 4]) -> bool {
        rooms.is_empty()
            || rooms
                .iter()
                .any(|(a, b)| (0..3).all(|i| p[i] >= a[i] - 0.01 && p[i] <= b[i] + 0.01))
    }
    // The texels that count: (light, area, position).
    let counted: Vec<(f32, f32, [f32; 4])> = all[..texel_count]
        .iter()
        .zip(&points[..texel_count])
        .zip(&unwrapped.texels)
        .filter(|((v, p), t)| {
            v[3] >= 0.0
                && inside(&input.interior, p.position)
                && (input.level_materials.is_empty()
                    || input
                        .meshes
                        .get(t.mesh as usize)
                        .is_some_and(|m| input.level_materials.contains(&m.material)))
        })
        .map(|((v, p), t)| {
            (
                lum3([v[0], v[1], v[2]]) + sun(p.normal) * v[3],
                t.area,
                p.position,
            )
        })
        .collect();
    fn median(mut levels: Vec<(f32, f32)>) -> f32 {
        levels.sort_by(|a, b| a.0.total_cmp(&b.0));
        let half = levels.iter().map(|l| l.1 as f64).sum::<f64>() / 2.0;
        let mut acc = 0.0;
        levels
            .iter()
            .find(|l| {
                acc += l.1 as f64;
                acc >= half
            })
            .map_or(0.0, |l| l.0)
    }
    let level = median(counted.iter().map(|c| (c.0, c.1)).collect());
    // The level of each room, for the metering of the room of the camera.
    let room_levels = input
        .interior
        .iter()
        .map(|room| {
            median(
                counted
                    .iter()
                    .filter(|c| inside(std::slice::from_ref(room), c.2))
                    .map(|c| (c.0, c.1))
                    .collect(),
            )
        })
        .collect();
    let _ = f16_to_f32;
    Ok(BakedData {
        contacts,
        level,
        room_levels,
        width: unwrapped.width,
        height: unwrapped.height,
        atlas: if unwrapped.width == 0 {
            Vec::new()
        } else {
            atlas_data
        },
        books,
        probes,
        probe_data,
    })
}

/// A texture of RGBA half floats for the shaders, of `w` × `h` texels if `data` has that size;
/// else one black texel.
fn half_texture(device: &Device, w: u32, h: u32, data: &[u16]) -> Texture {
    let zero = [0u16; 4];
    let (src, w, h) = if data.len() == (w * h * 4) as usize {
        (data, w, h)
    } else {
        (&zero[..], 1, 1)
    };
    upload_half_texture(device, w, h, src)
}

/// A buffer of half floats for the shaders. A buffer of no values has eight zeros.
fn half_buffer(device: &Device, data: &[u16]) -> Buffer {
    let zero = [0u16; 8];
    let src: &[u16] = if data.is_empty() { &zero } else { data };
    upload_half_buffer(device, src)
}

fn lum3(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// The longest edge of a triangle in the ray hierarchy, in metres.
const MAX_EDGE: f32 = 0.75;

type Corner = (Vec3, [f32; 2]);

fn split_triangle(t: [Corner; 3], max: f32, out: &mut Vec<[Corner; 3]>) {
    let len = |a: usize, b: usize| (t[a].0 - t[b].0).length();
    let edges = [len(0, 1), len(1, 2), len(2, 0)];
    let (k, &longest) = edges
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .expect("a triangle has three edges");
    if longest <= max || out.len() > 4096 {
        out.push(t);
        return;
    }
    let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
    let m = (
        (a.0 + b.0) * 0.5,
        [(a.1[0] + b.1[0]) * 0.5, (a.1[1] + b.1[1]) * 0.5],
    );
    split_triangle([a, m, c], max, out);
    split_triangle([m, b, c], max, out);
}
