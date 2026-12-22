//! The upload of the scene (docs/engine/render3d.md, "The scene description"): the shared part of
//! [`Renderer::new`], the merge of the meshes, and the chunks of the books.

use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

use crate::{
    BookInstance, ColorSpace, Error, MAX_LAMPS, Scene, Settings,
    atlas::{ChunkRef, Covers},
    backend::{self, Buffer, Device, DeviceRef, GpuState, buffer_with},
    gpu::{GpuLamp, MaterialUniforms, MeshVertex},
    light::{BakeInput, LIGHT_NONE, LightBake, LightStatus},
    math::{Aabb, Mat4, Vec3},
};

use super::{
    AO_DENSE_INDICES, BOOK_CHUNK, Culling, Environment, FAR_CELLS, FAR_KEEP, FAR_MIN_TRIANGLES,
    FAR_PART, FarDetail, FrameStats, LOD_CHUNK, LightState, MaterialGpu, MeshDraw, Renderer,
    Shadow, reflections::new_reflections,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SolidKind {
    Plain,
    Cube,
    CubeArray,
}

impl Renderer {
    /// Uploads the scene and creates every pipeline state, so that no frame stalls later.
    /// The shadow map and the environment are drawn with the first frame.
    pub fn new(device: &DeviceRef, scene: &Scene, settings: Settings) -> Result<Self, Error> {
        let device: Device = device.to_owned();
        let culling = Culling {
            depth: None,
            slots: Vec::new(),
            next: 0,
            current: None,
            args_of: Vec::new(),
            last: None,
        };
        let textures: Vec<_> = scene
            .textures
            .iter()
            .enumerate()
            .map(|(i, t)| {
                backend::scene_texture(&device, t)
                    .map_err(|e| Error(format!("texture {i}: {}", e.0)))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let check_texture = |id: Option<usize>, what: &str, m: usize| match id {
            Some(t) if t >= textures.len() => {
                Err(Error(format!("material {m}: no {what} texture {t}")))
            }
            _ => Ok(id),
        };
        let mut materials = Vec::new();
        for (i, m) in scene.materials.iter().enumerate() {
            materials.push(MaterialGpu {
                uniforms: MaterialUniforms {
                    base_color: [m.base_color[0], m.base_color[1], m.base_color[2], 1.0],
                    emissive: [m.emissive[0], m.emissive[1], m.emissive[2], m.variation],
                    params: [
                        m.roughness,
                        m.metalness,
                        m.normal_scale,
                        m.light_map_intensity,
                    ],
                    maps: [
                        m.normal_texture.is_some() as u32,
                        m.light_map.is_some() as u32,
                        m.double_sided as u32,
                        0,
                    ],
                    kinds: [
                        m.orm_texture.is_some() as u32,
                        m.view_panorama.is_some() as u32,
                        m.planks.is_some() as u32,
                        m.decal as u32,
                    ],
                    extra: [
                        m.bevel.max(0.0),
                        m.alpha_cutoff.unwrap_or(0.0),
                        m.view_panorama.map_or(0.0, |v| v.turn),
                        // A plank floor and a window view never share a material.
                        m.planks
                            .map_or(m.view_panorama.map_or(0.0, |v| v.lift), |p| p.tone),
                    ],
                    // What glows has no planks: x holds the pull of the window view or of the
                    // glow.
                    planks: m.planks.map_or_else(
                        || {
                            let pull = match m.view_panorama {
                                Some(_) => m.view_pull,
                                None => m.glow_pull.unwrap_or(f32::MAX),
                            };
                            [pull, 0.0, 0.0, 0.0]
                        },
                        |p| [p.width, p.min_length, p.max_length, p.texture_size],
                    ),
                },
                base: check_texture(m.base_color_texture, "base colour", i)?,
                normal: check_texture(m.normal_texture, "normal", i)?,
                emissive: check_texture(m.emissive_texture, "emissive", i)?,
                light_map: check_texture(m.light_map, "light map", i)?,
                orm: check_texture(m.orm_texture, "ORM", i)?,
                double_sided: m.double_sided,
                decal: m.decal,
                cutout: m.alpha_cutoff.is_some(),
            });
        }

        let no_bake = vec![LIGHT_NONE; scene.meshes.len()];
        let (vertex_buffer, index_buffer, meshes) = upload_meshes(
            &device,
            &scene.meshes,
            scene.materials.len(),
            &no_bake,
            false,
        )?;

        let book_count = scene.books.len() as u32;
        // The renderer owns the atlas rectangles: no book has a title until the atlas gives
        // it one.
        let books: Vec<BookInstance> = scene
            .books
            .iter()
            .map(|b| BookInstance {
                atlas_rect: [-1.0; 4],
                ..*b
            })
            .collect();
        let book_buffer = (!books.is_empty()).then(|| buffer_with(&device, &books));
        let markers: Vec<u32> = (0..book_count)
            .filter(|&i| scene.books[i as usize].flags & 3 != 0)
            .collect();
        let marker_buffer = (!markers.is_empty()).then(|| buffer_with(&device, &markers));
        let book_chunks = chunks_of(&scene.books, BOOK_CHUNK);
        let lod_chunks = chunks_of(&scene.books, LOD_CHUNK);
        let template = crate::book_mesh::template();
        let book_mesh = buffer_with(&device, &template);

        let white = backend::solid_texture(&device, [255; 4], SolidKind::Plain);
        let noise = backend::noise_texture(&device, &noise_image(256))?;
        let transparent = backend::solid_texture(&device, [0; 4], SolidKind::Plain);
        let black_cube = backend::solid_texture(&device, [0, 0, 0, 255], SolidKind::Cube);
        let black_cube_array =
            backend::solid_texture(&device, [0, 0, 0, 255], SolidKind::CubeArray);
        let dummy_grid = backend::grid_texture(&device, [1, 1, 1], &[0]);
        let reflections = new_reflections(&device, &scene.reflection_probes);
        let dummy_depth = backend::dummy_depth(&device);

        let sun = scene.sun.as_ref().map(|s| {
            let dir = Vec3::from(s.direction).normalize();
            (dir, s.color.map(|c| c * s.intensity))
        });
        let shadow = match (&scene.sun, sun) {
            (Some(s), Some((dir, _))) => s.shadow.map(|sh| {
                let size = sh.map_size.clamp(256, 8192) as u64;
                let radius = sh.radius.max(0.01);
                let center = Vec3::from(sh.center);
                let eye = center + dir * (radius * 2.0);
                let up = if dir.y.abs() > 0.99 {
                    Vec3::new(0.0, 0.0, -1.0)
                } else {
                    Vec3::Y
                };
                let view = Mat4::look_to(eye, -dir, up);
                let proj = Mat4::orthographic(-radius, radius, -radius, radius, 0.0, radius * 4.0);
                let texel = 2.0 * radius / size as f32;
                Shadow {
                    map: backend::shadow_texture(&device, size),
                    view_proj: proj.mul(&view),
                    texel: 1.0 / size as f32,
                    normal_offset: 1.5 * texel,
                }
            }),
            _ => None,
        };

        let all_lamps: Vec<(GpuLamp, Aabb)> = scene
            .lamps
            .iter()
            .map(|l| {
                let r = Vec3::new(l.range, l.range, l.range);
                let p = Vec3::from(l.position);
                (
                    crate::gpu::gpu_lamp(l),
                    Aabb {
                        min: p - r,
                        max: p + r,
                    },
                )
            })
            .collect();

        let environment = scene.environment.probe.map(|probe| {
            let size = scene.environment.size.clamp(16, 1024) as u64;
            let [cube, depth, prefiltered, irradiance] =
                backend::environment_textures(&device, size);
            Environment {
                probe: probe.into(),
                size,
                cube,
                depth,
                prefiltered,
                irradiance,
                intensity: scene.environment.intensity,
            }
        });

        let dummy_buffer = buffer_with(&device, &[0u8; 256]);
        let (gpu, caps) = GpuState::new(&device, &settings, &materials)?;
        Ok(Renderer {
            device,
            gpu,
            settings,
            active: settings,
            adaptive: None,
            gpu_times: Arc::default(),
            meter_next: 0,
            culling,
            offscreen: false,
            view_log: Arc::default(),
            view_factor: None,
            caps,
            vertex_buffer,
            index_buffer,
            meshes,
            materials,
            textures_need_mips: true,
            textures,
            book_buffer,
            book_count,
            book_chunks,
            lod_chunks,
            book_mesh,
            // The books in their places draw the template without the first leaf.
            book_mesh_vertices: (template.len() - crate::book_mesh::OPEN_VERTICES) as u64,
            marker_count: markers.len() as u32,
            marker_buffer,
            marker_books: markers,
            accent: [0.62, 0.22, 0.12],
            atlas: None,
            worker: None,
            covers: Covers::default(),
            spine_source: None,
            frame_number: 0,
            stale_rects: Vec::new(),
            books_cpu: books.clone(),
            pending_books: Vec::new(),
            shadow_pending: false,
            white,
            ao_texture: None,
            metering: None,
            last_camera: None,
            transparent,
            noise,
            black_cube,
            black_cube_array,
            dummy_grid,
            reflections,
            drawing_probe: false,
            dummy_depth,
            sun,
            shadow,
            all_lamps,
            lamps: [GpuLamp::default(); MAX_LAMPS],
            lamp_count: 0,
            ambient: scene.environment.ambient,
            environment,
            background: scene.background,
            lighting_pending: true,
            env_update: None,
            targets: None,
            stats: FrameStats::default(),
            light: LightState {
                input: Arc::new(BakeInput::from_scene(scene, LightBake::default())),
                config: LightBake::default(),
                job: None,
                baked: None,
                status: LightStatus::Baking { progress: 0.0 },
                fade_from: None,
                weight: 0.0,
            },
            dummy_buffer,
        })
    }
}

pub(crate) type MeshUpload = (Option<Buffer>, Option<Buffer>, Vec<MeshDraw>);

/// Merges all meshes into one vertex buffer and one index buffer. `lighting` gives the
/// baked light of each mesh.
pub(crate) fn upload_meshes(
    device: &Device,
    meshes: &[crate::Mesh],
    material_count: usize,
    lighting: &[u32],
    far_detail: bool,
) -> Result<MeshUpload, Error> {
    let mut vertices = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut draws = Vec::new();
    // The dense models (a mesh lit by the probes with at least FAR_MIN_TRIANGLES), and
    // their first vertex.
    let mut dense: Vec<(usize, u32)> = Vec::new();
    for (i, mesh) in meshes.iter().enumerate() {
        let n = mesh.positions.len();
        let wrong = |what: &str| Error(format!("mesh {i}: {what}"));
        if mesh.normals.len() != n {
            return Err(wrong("normals and positions differ in number"));
        }
        if !mesh.uvs.is_empty() && mesh.uvs.len() != n {
            return Err(wrong("uvs and positions differ in number"));
        }
        if mesh.light_map_uvs.as_ref().is_some_and(|u| u.len() != n) {
            return Err(wrong("light-map uvs and positions differ in number"));
        }
        if mesh.colors.as_ref().is_some_and(|c| c.len() != n) {
            return Err(wrong("colours and positions differ in number"));
        }
        if mesh.tints.as_ref().is_some_and(|c| c.len() != n) {
            return Err(wrong("tints and positions differ in number"));
        }
        if mesh.edges.as_ref().is_some_and(|c| c.len() != n) {
            return Err(wrong("edges and positions differ in number"));
        }
        if mesh.material >= material_count {
            return Err(wrong("no such material"));
        }
        if let Some(bad) = mesh.indices.iter().find(|&&ix| ix as usize >= n) {
            return Err(wrong(&format!("index {bad} beyond the vertices")));
        }
        if mesh.indices.is_empty() {
            continue;
        }
        let base = vertices.len() as u32;
        let mut bounds = Aabb::EMPTY;
        for v in 0..n {
            let uv = mesh.uvs.get(v).copied().unwrap_or([0.0; 2]);
            let uv2 = mesh.light_map_uvs.as_ref().map_or(uv, |u| u[v]);
            let color = mesh.colors.as_ref().map_or([255; 4], |c| {
                let [r, g, b] = c[v].map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8);
                [r, g, b, 255]
            });
            bounds.add_point(mesh.positions[v].into());
            let tint = mesh.tints.as_ref().map_or([128, 128, 128, 255], |t| {
                let [r, g, b] = t[v].map(|x| (x.clamp(0.0, 2.0) * 127.5).round() as u8);
                [r, g, b, 255]
            });
            vertices.push(MeshVertex {
                position: mesh.positions[v],
                normal: mesh.normals[v],
                uv,
                uv2,
                color,
                tint,
                edge: mesh.edges.as_ref().map_or([0.0; 4], |e| e[v]),
            });
        }
        if far_detail
            && mesh.lighting == crate::MeshLighting::Probes
            && mesh.indices.len() >= 3 * FAR_MIN_TRIANGLES
        {
            dense.push((i, base));
            continue;
        }
        draws.push(MeshDraw {
            index_offset: (indices.len() * size_of::<u32>()) as u64,
            index_count: mesh.indices.len() as u64,
            material: mesh.material,
            bounds,
            lighting: lighting.get(i).copied().unwrap_or(LIGHT_NONE),
            hidden: mesh.bake_hidden,
            dense: mesh.lighting == crate::MeshLighting::Probes
                && (mesh.indices.len() as u64) > AO_DENSE_INDICES,
            occluder: mesh.lighting == crate::MeshLighting::LightMap,
            cullable: mesh.lighting == crate::MeshLighting::Probes,
            far: Vec::new(),
        });
        indices.extend(mesh.indices.iter().map(|ix| ix + base));
    }
    if !dense.is_empty() {
        // The far detail of the dense models, on all cores: the bake thread waits for it.
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        let next = AtomicU32::new(0);
        let work = || {
            let mut done = Vec::new();
            loop {
                let k = next.fetch_add(1, Ordering::Relaxed) as usize;
                let Some(&(i, _)) = dense.get(k) else {
                    break done;
                };
                done.push((k, dense_parts(&meshes[i])));
            }
        };
        let mut levels: Vec<(usize, DenseParts)> = std::thread::scope(|scope| {
            let jobs: Vec<_> = (0..threads.min(dense.len()))
                .map(|_| std::thread::Builder::new().spawn_scoped(scope, work))
                .collect();
            // Each started thread is joined, also after a failure: the scope would panic
            // for a panic of a thread that nobody joined.
            let mut levels = Vec::new();
            let mut failure = None;
            for job in jobs {
                let done = job
                    .map_err(|e| Error(format!("no thread for the far detail: {e}")))
                    .and_then(|j| {
                        j.join()
                            .map_err(|_| Error("the far detail thread stopped".into()))
                    });
                match done {
                    Ok(done) => levels.extend(done),
                    Err(e) => failure = Some(e),
                }
            }
            failure.map_or(Ok(levels), Err)
        })?;
        levels.sort_by_key(|l| l.0);
        for (&(i, base), (_, (cells, parts))) in dense.iter().zip(levels) {
            let mesh = &meshes[i];
            for lists in &parts {
                let mut bounds = Aabb::EMPTY;
                for list in lists {
                    for &v in list {
                        bounds.add_point(mesh.positions[v as usize].into());
                    }
                }
                let mut draw = MeshDraw {
                    index_offset: (indices.len() * size_of::<u32>()) as u64,
                    index_count: lists[0].len() as u64,
                    material: mesh.material,
                    bounds,
                    lighting: lighting.get(i).copied().unwrap_or(LIGHT_NONE),
                    hidden: mesh.bake_hidden,
                    dense: (mesh.indices.len() as u64) > AO_DENSE_INDICES,
                    occluder: false,
                    cullable: true,
                    far: Vec::new(),
                };
                indices.extend(lists[0].iter().map(|ix| ix + base));
                for (list, cell) in lists[1..].iter().zip(&cells) {
                    draw.far.push(FarDetail {
                        index_offset: (indices.len() * size_of::<u32>()) as u64,
                        index_count: list.len() as u64,
                        cell: *cell,
                    });
                    indices.extend(list.iter().map(|ix| ix + base));
                }
                draws.push(draw);
            }
        }
    }
    if draws.is_empty() {
        return Ok((None, None, draws));
    }
    Ok((
        Some(buffer_with(device, &vertices)),
        Some(buffer_with(device, &indices)),
        draws,
    ))
}

/// The cells of the far levels of a dense mesh, and its parts: for each part, its triangles
/// at the full detail and at each far level.
type DenseParts = (Vec<f32>, Vec<Vec<Vec<u32>>>);

/// The far levels of a dense mesh, split into its parts: its triangles by the cell of
/// [`FAR_PART`] metres that holds their centre, at each level (docs/engine/render3d.md, "The far
/// detail of the models"). A part has its own bounds and its own distance.
fn dense_parts(mesh: &crate::Mesh) -> DenseParts {
    let far = far_levels(mesh);
    let all: Vec<&Vec<u32>> = std::iter::once(&mesh.indices)
        .chain(far.iter().map(|l| &l.1))
        .collect();
    let mut index: std::collections::HashMap<[i32; 3], usize> = Default::default();
    let mut parts: Vec<([i32; 3], Vec<Vec<u32>>)> = Vec::new();
    for (level, list) in all.iter().enumerate() {
        for t in list.chunks_exact(3) {
            let p = [t[0], t[1], t[2]].map(|v| mesh.positions[v as usize]);
            let key = [0, 1, 2]
                .map(|k| ((p[0][k] + p[1][k] + p[2][k]) / (3.0 * FAR_PART)).floor() as i32);
            let at = *index.entry(key).or_insert_with(|| {
                parts.push((key, vec![Vec::new(); all.len()]));
                parts.len() - 1
            });
            parts[at].1[level].extend_from_slice(t);
        }
    }
    parts.sort_by_key(|p| p.0);
    (
        far.iter().map(|l| l.0).collect(),
        parts.into_iter().map(|p| p.1).collect(),
    )
}

/// The far levels of detail of a dense mesh (docs/engine/render3d.md, "The far detail of the
/// models"): for each cell of [`FAR_CELLS`], the clustered triangles, if they are at most
/// [`FAR_KEEP`] of the level before. Each level clusters the level before it. The meshes
/// that the bake uploads get them (also on a cache hit). If `LightBake::enabled` is false,
/// the meshes have no far detail. The shadow pass, the environment probe, and the
/// reflection probes draw the full detail.
fn far_levels(mesh: &crate::Mesh) -> Vec<(f32, Vec<u32>)> {
    let mut levels: Vec<(f32, Vec<u32>)> = Vec::new();
    for cell in FAR_CELLS {
        let before = levels.last().map_or(&mesh.indices, |l| &l.1);
        let far = crate::lod::cluster(&mesh.positions, &mesh.normals, before, cell);
        if (far.len() as f32) <= FAR_KEEP * before.len() as f32 && !far.is_empty() {
            levels.push((cell, far));
        }
    }
    levels
}

fn chunks_of(books: &[BookInstance], size: usize) -> Vec<ChunkRef> {
    books
        .chunks(size)
        .enumerate()
        .map(|(i, chunk)| ChunkRef {
            start: (i * size) as u32,
            count: chunk.len() as u32,
            bounds: chunk_bounds(chunk),
        })
        .collect()
}

pub(super) fn chunk_bounds(books: &[BookInstance]) -> Aabb {
    let mut bounds = Aabb::EMPTY;
    for b in books {
        bounds.union(&Aabb::of_rotated_box(
            b.position.into(),
            b.rotation,
            b.size.into(),
        ));
    }
    bounds
}

/// The noise texture: random values in R, G, and B (the grain of the books), and in A a
/// tileable value noise of three octaves (periods of 64, 16, and 4 texels): the large-scale
/// variation of the materials in one sample (docs/engine/render3d.md, "Variation").
fn noise_image(size: u32) -> crate::Texture {
    let mut x: u32 = 0x1234_5678;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        (x >> 24) as u8
    };
    let mut rgba: Vec<u8> = (0..size * size * 4).map(|_| next()).collect();
    let n = size as usize;
    let octaves: Vec<(usize, Vec<f32>, f32)> = [(64usize, 0.57f32), (16, 0.29), (4, 0.14)]
        .into_iter()
        .map(|(period, weight)| {
            let cells = (n / period).max(1);
            let lattice = (0..cells * cells).map(|_| next() as f32 / 255.0).collect();
            (period, lattice, weight)
        })
        .collect();
    for yy in 0..n {
        for xx in 0..n {
            let mut v = 0.0;
            for (period, lattice, weight) in &octaves {
                let cells = (n / period).max(1);
                let (fx, fy) = (xx as f32 / *period as f32, yy as f32 / *period as f32);
                let (x0, y0) = (fx.floor() as usize % cells, fy.floor() as usize % cells);
                let (x1, y1) = ((x0 + 1) % cells, (y0 + 1) % cells);
                let s = |t: f32| t * t * (3.0 - 2.0 * t);
                let (tx, ty) = (s(fx.fract()), s(fy.fract()));
                let at = |cx: usize, cy: usize| lattice[cy * cells + cx];
                let top = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * tx;
                let bottom = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * tx;
                v += (top + (bottom - top) * ty) * weight;
            }
            rgba[(yy * n + xx) * 4 + 3] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    crate::Texture {
        compressed: None,
        width: size,
        height: size,
        rgba,
        color_space: ColorSpace::Linear,
    }
}

pub(crate) fn mip_count(size: u64) -> u64 {
    64 - size.max(1).leading_zeros() as u64
}

pub(crate) fn check_rgba(t: &crate::Texture) -> Result<(), Error> {
    if t.width == 0 || t.height == 0 || t.rgba.len() != (t.width * t.height * 4) as usize {
        return Err(Error(format!(
            "{} bytes for {} × {} pixels",
            t.rgba.len(),
            t.width,
            t.height
        )));
    }
    Ok(())
}

pub(crate) fn check_astc(t: &crate::Texture, c: &crate::Compressed) -> Result<(), Error> {
    if t.width == 0 || t.height == 0 || c.levels.is_empty() {
        return Err(Error("an empty compressed texture".into()));
    }
    Ok(())
}

pub(crate) struct AstcLevel<'a> {
    pub(crate) level: usize,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) blocks: &'a [u8],
}

fn astc_level_size(width: u32, height: u32) -> usize {
    (width.div_ceil(4) * height.div_ceil(4)) as usize * 16
}

/// The mip levels of a compressed texture that a texture of its size can hold, each checked
/// against its size.
pub(crate) fn astc_levels<'a>(
    t: &crate::Texture,
    c: &'a crate::Compressed,
) -> Result<Vec<AstcLevel<'a>>, Error> {
    let levels = c
        .levels
        .len()
        .min(mip_count(t.width.max(t.height) as u64) as usize);
    c.levels
        .iter()
        .take(levels)
        .enumerate()
        .map(|(level, blocks)| {
            let (width, height) = ((t.width >> level).max(1), (t.height >> level).max(1));
            if blocks.len() != astc_level_size(width, height) {
                return Err(Error(format!(
                    "level {level}: {} bytes for {width} × {height} texels",
                    blocks.len()
                )));
            }
            Ok(AstcLevel {
                level,
                width,
                height,
                blocks,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "setup_tests.rs"]
mod tests;
