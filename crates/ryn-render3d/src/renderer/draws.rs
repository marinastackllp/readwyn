//! The plans of the draws of both backends (docs/engine/render3d.md, "Passes"): which meshes, books,
//! and markers a pass draws, in which order, and with which values. A backend only turns a
//! plan into the commands of its GPU. The functions that make a plan also count the draws in
//! [`FrameStats`](super::FrameStats).

use crate::{
    Camera,
    atlas::ChunkRef,
    backend::{Buffer, Texture},
    gpu::{AoUniforms, BookDraw, BookUniforms, FrameUniforms},
    light::LIGHT_MAP,
    math::{Aabb, Frustum, Vec3},
};

use super::{
    AO_DISTANCE, AO_FALLOFF, AO_MAX_RADIUS, AO_RADIUS, BOOK_CHUNK, BOOK_VERTICES, BookRange,
    CULL_ARGS, LOD_CHUNK, MESH_DISTANCE, MovedDraw, Renderer, SMALL_DETAIL, SPINE_VERTICES,
    ao_scale,
};

pub(crate) struct DepthMesh {
    pub(crate) offset: u64,
    pub(crate) count: u64,
    pub(crate) double_sided: bool,
}

pub(crate) struct SceneMesh {
    pub(crate) material: usize,
    pub(crate) cutout: bool,
    pub(crate) double_sided: bool,
    /// The byte offset and the indices of its level of detail.
    pub(crate) offset: u64,
    pub(crate) count: u64,
    /// The baked light of the mesh, if the pass uses the bake.
    pub(crate) lighting: Option<u32>,
    /// The mesh reads the light map of the bake, not the light map of its material.
    pub(crate) baked_map: bool,
    /// The indirect draw of the occlusion culling: the slot and the offset in its
    /// `mesh_args`. The culling kernel sets the instance count of the draw: 0 if hidden.
    pub(crate) indirect: Option<(usize, u64)>,
}

pub(crate) struct DecalMesh {
    pub(crate) material: usize,
    pub(crate) offset: u64,
    pub(crate) count: u64,
}

/// The books in their places of one level of detail. A far book is a box: the vertex shader
/// makes its vertices from the vertex index, so the box needs no vertex buffer. A near book
/// is the book mesh (`crate::book_mesh`). All books are one buffer and, for each level of
/// detail, two instanced draws with one vertex function: the spines with the spine
/// pipeline, and the other parts with the body pipeline. Each fragment function has only the
/// code of its faces.
pub(crate) enum BookGroup {
    /// The boxes with the occlusion culling: the list of the visible books, and the indirect
    /// draws that the culling kernel counts in the slot.
    Culled { draw: BookDraw, slot: usize },
    /// The spines, then the other faces: two pipelines with one vertex function. `spine` and
    /// `faces` give the first vertex and the number of vertices.
    Ranges {
        draw: BookDraw,
        spine: (u64, u64),
        faces: (u64, u64),
        ranges: Vec<BookRange>,
    },
}

/// A moved book: one draw of its spine and one of its other faces, with its cover.
pub(crate) struct MovedPlan {
    pub(crate) draw: BookDraw,
    /// The vertices of the spine, then the first vertex after the other faces. The faces
    /// come with the first leaf, which shows when the front board opens.
    pub(crate) spine: u64,
    pub(crate) end: u64,
    /// The contact shadow on the surface where it lies: its strength as a half float.
    pub(crate) contact: Option<u16>,
    pub(crate) marker: bool,
}

/// The books of a scene pass, in the order of their draws.
pub(crate) struct BookPlan {
    /// The values of the books in their places: the moved books are hidden.
    pub(crate) draw: BookDraw,
    pub(crate) groups: Vec<BookGroup>,
    /// The markers (slips and ribbons) of the books in their places, within the reach where
    /// they cover half a pixel.
    pub(crate) markers: Vec<BookRange>,
    /// The contact shadows of the same books, after all opaque surfaces, if the pass uses the
    /// bake: the strip of a shelf in front of a book (0.5 to 2 cm) is narrower than a texel
    /// of the light map. One instanced quad under the foot of each book in its place
    /// (`contact_vertex` in `shaders/scene.metal`), in the visible chunks within the reach of
    /// [`SMALL_DETAIL`]. The quad tests the depth without writing it. A
    /// moved book hides its quad.
    pub(crate) contacts: Option<Vec<BookRange>>,
    /// The moved books, in the order of the frame.
    pub(crate) moved: Vec<MovedPlan>,
}

pub(crate) struct AoBooks {
    pub(crate) draw: BookDraw,
    pub(crate) ranges: Vec<BookRange>,
    pub(crate) markers: Option<Vec<BookRange>>,
}

pub(crate) struct AoPlan {
    /// The size of the occlusion area in pixels.
    pub(crate) area: [u64; 2],
    pub(crate) meshes: Vec<DepthMesh>,
    pub(crate) books: Option<AoBooks>,
    pub(crate) uniforms: AoUniforms,
}

/// The textures and the buffers that a scene pass binds, for its uniforms.
pub(crate) struct PassTextures<'a> {
    pub(crate) shadow: &'a Texture,
    pub(crate) prefiltered: &'a Texture,
    pub(crate) irradiance: &'a Texture,
    pub(crate) refl_cubes: &'a Texture,
    pub(crate) refl_grid: &'a Texture,
    pub(crate) refl_buffer: &'a Buffer,
    pub(crate) atlas: &'a Texture,
    /// The spine image atlas, or a dummy.
    pub(crate) images: &'a Texture,
    pub(crate) ao: &'a Texture,
    pub(crate) book_light: &'a Buffer,
    pub(crate) probes: &'a Buffer,
}

fn hidden_books(moved: &[MovedDraw]) -> BookDraw {
    let mut draw = BookDraw {
        hidden_count: moved.len() as u32,
        ..BookDraw::PLAIN
    };
    for (slot, m) in draw.hidden.iter_mut().zip(moved) {
        *slot = m.index;
    }
    draw
}

fn moved_book(m: &MovedDraw) -> BookDraw {
    BookDraw {
        cover: m.cover.is_some() as u32,
        moved: 1,
        mesh: 1,
        hand: m.hand,
        light_shift: m.light_shift,
        open: m.open,
        under_u: m.under.0,
        under_v: m.under.1,
        page: m.pages,
        share: m.share,
        ..BookDraw::PLAIN
    }
}

pub(crate) fn eye_of(uniforms: &FrameUniforms) -> Vec3 {
    Vec3::new(
        uniforms.camera_position[0],
        uniforms.camera_position[1],
        uniforms.camera_position[2],
    )
}

impl Renderer {
    /// What a scene pass with `uniforms` binds. `shadow_pass`: the pass draws the shadow map,
    /// so it cannot read it, and a dummy takes its place.
    pub(crate) fn pass_textures(
        &self,
        uniforms: &FrameUniforms,
        shadow_pass: bool,
    ) -> PassTextures<'_> {
        let shadow = match (&self.shadow, shadow_pass) {
            (Some(s), false) => &s.map,
            _ => &self.dummy_depth,
        };
        let (prefiltered, irradiance) = match &self.environment {
            Some(e) if uniforms.ambient[3] > 0.5 => (&e.prefiltered, &e.irradiance),
            _ => (&self.black_cube, &self.black_cube),
        };
        let (refl_cubes, refl_grid, refl_buffer) = match &self.reflections {
            Some(r) if uniforms.refl[3] > 0.0 => (&r.cubes, &r.grid, &r.buffer),
            _ => (&self.black_cube_array, &self.dummy_grid, &self.dummy_buffer),
        };
        let atlas = self
            .atlas
            .as_ref()
            .map_or(&self.transparent, |a| &a.texture);
        let images = self
            .atlas
            .as_ref()
            .and_then(|a| a.images.as_ref())
            .unwrap_or(&self.transparent);
        let ao = match &self.ao_texture {
            Some(t) if uniforms.ao[0] > 0.0 => t,
            _ => &self.white,
        };
        let baked = self.light.baked.as_ref().filter(|_| uniforms.gi[0] > 0.5);
        let (book_light, probes) = match baked {
            Some(b) => (&b.books, &b.probes),
            None => (&self.dummy_buffer, &self.dummy_buffer),
        };
        PassTextures {
            shadow,
            prefiltered,
            irradiance,
            refl_cubes,
            refl_grid,
            refl_buffer,
            atlas,
            images,
            ao,
            book_light,
            probes,
        }
    }

    pub(crate) fn book_uniforms(&self) -> BookUniforms {
        BookUniforms {
            accent: [self.accent[0], self.accent[1], self.accent[2], 1.0],
            spine: crate::gpu::spine_fade(self.atlas.as_ref().map_or(6.0, |a| a.max_distance())),
        }
    }

    pub(crate) fn moved_light_map(&self, m: &MovedDraw) -> &Texture {
        match &self.light.baked {
            Some(b) if m.under.1[3] > 0.0 => &b.atlas,
            _ => &self.white,
        }
    }

    /// The meshes of a scene pass: the opaque meshes, then the cut-out meshes, each only if
    /// its bounding box is in the view frustum. `baked`: the pass uses the bake.
    pub(crate) fn scene_meshes(
        &mut self,
        frustum: &Frustum,
        eye: Vec3,
        focal: f32,
        baked: bool,
    ) -> Vec<SceneMesh> {
        let mut draws = Vec::new();
        if self.vertex_buffer.is_none() || self.index_buffer.is_none() {
            return draws;
        }
        let culled = self.culling.current;
        for (cutout, mi, mesh) in [false, true]
            .into_iter()
            .flat_map(|c| self.meshes.iter().enumerate().map(move |(i, m)| (c, i, m)))
        {
            let gpu = &self.materials[mesh.material];
            if gpu.cutout != cutout || gpu.decal || !frustum.intersects(&mesh.bounds) {
                continue;
            }
            // A reflection probe leaves out the lit shades and bulbs: they hang in the
            // middle of a room, where the parallax correction would put their glow on
            // a wall as a large bright ellipse; the lamps add their own highlights.
            let u = &gpu.uniforms;
            if self.drawing_probe
                && u.kinds[1] == 0
                && u.emissive[0].max(u.emissive[1]).max(u.emissive[2]) > 0.0
            {
                continue;
            }
            let (offset, count) = mesh.detail_at(eye, focal);
            // A part of a dense model can have no triangles at one level.
            if count == 0 {
                continue;
            }
            draws.push(SceneMesh {
                material: mesh.material,
                cutout,
                double_sided: gpu.double_sided,
                offset,
                count,
                lighting: baked.then_some(mesh.lighting),
                baked_map: baked && mesh.lighting == LIGHT_MAP,
                indirect: culled
                    .filter(|_| mesh.cullable)
                    .map(|slot| (slot, self.culling.args_of[mi] as u64 * CULL_ARGS)),
            });
            self.stats.draw_calls += 1;
            if focal.is_finite() {
                self.stats.mesh_triangles += (count / 3) as u32;
            }
        }
        draws
    }

    /// The decal meshes, after all opaque surfaces: they multiply the colour under them.
    pub(crate) fn decal_meshes(&mut self, frustum: &Frustum) -> Vec<DecalMesh> {
        let mut draws = Vec::new();
        if self.vertex_buffer.is_none() || self.index_buffer.is_none() {
            return draws;
        }
        for mesh in &self.meshes {
            if !self.materials[mesh.material].decal || !frustum.intersects(&mesh.bounds) {
                continue;
            }
            draws.push(DecalMesh {
                material: mesh.material,
                offset: mesh.index_offset,
                count: mesh.index_count,
            });
            self.stats.draw_calls += 1;
        }
        draws
    }

    /// The meshes of the occluder pass: the opaque meshes of the light map in the view. The
    /// faces that the scene pass culls must not hide anything, so each mesh keeps its side.
    pub(crate) fn occluder_meshes(&mut self, frustum: &Frustum) -> Vec<DepthMesh> {
        let mut draws = Vec::new();
        for mesh in &self.meshes {
            let m = &self.materials[mesh.material];
            if !mesh.occluder || m.decal || m.cutout || !frustum.intersects(&mesh.bounds) {
                continue;
            }
            draws.push(DepthMesh {
                offset: mesh.index_offset,
                count: mesh.index_count,
                double_sided: m.double_sided,
            });
            self.stats.draw_calls += 1;
        }
        draws
    }

    /// The meshes of the shadow map (the byte offset and the indices of each). The shadow
    /// pass draws everything, with the full detail: it does not cull.
    pub(crate) fn shadow_meshes(&self) -> Vec<(u64, u64)> {
        self.meshes
            .iter()
            .filter(|m| !m.hidden && !self.materials[m.material].decal && m.index_count != 0)
            .map(|m| (m.index_offset, m.index_count))
            .collect()
    }

    /// The books of a scene pass. `baked`: the pass uses the bake.
    pub(crate) fn book_plan(
        &mut self,
        frustum: &Frustum,
        eye: Vec3,
        moved: &[MovedDraw],
        baked: bool,
        focal: f32,
    ) -> BookPlan {
        let baked = baked && self.light.baked.is_some();
        let draw = hidden_books(moved);
        // Consecutive visible chunks make one draw. The near books are the book mesh, the
        // others the box (docs/engine/render3d.md, "The book mesh").
        let ranges = self.book_ranges(frustum);
        let (mesh_ranges, box_ranges) = self.book_lod_ranges(frustum, eye);
        let spine_mesh = crate::book_mesh::SPINE_VERTICES as u64;
        let culled = self.culling.current;
        let mut groups = Vec::with_capacity(2);
        for (mesh, lod_ranges, spine, all) in [
            (0, &box_ranges, SPINE_VERTICES, BOOK_VERTICES),
            (1, &mesh_ranges, spine_mesh, self.book_mesh_vertices),
        ] {
            if let (0, Some(slot)) = (mesh, culled) {
                groups.push(BookGroup::Culled {
                    draw: BookDraw {
                        mesh: 0,
                        list: 1,
                        ..draw
                    },
                    slot,
                });
                self.stats.draw_calls += 2;
                continue;
            }
            if lod_ranges.is_empty() {
                continue;
            }
            groups.push(BookGroup::Ranges {
                draw: BookDraw { mesh, ..draw },
                spine: (0, spine),
                faces: (spine, all - spine),
                ranges: lod_ranges.clone(),
            });
            self.stats.draw_calls += 2 * lod_ranges.len() as u32;
        }
        self.stats.drawn_books += ranges.iter().map(|r| r.1).sum::<u32>();
        self.stats.mesh_books += mesh_ranges.iter().map(|r| r.1).sum::<u32>();
        let small = self.book_ranges_near(frustum, eye, SMALL_DETAIL * focal);
        let counted = focal.is_finite();
        let markers = if self.marker_buffer.is_some() {
            self.marker_ranges(&small)
        } else {
            Vec::new()
        };
        self.stats.draw_calls += markers.len() as u32;
        if counted {
            self.stats.drawn_markers += markers.iter().map(|r| r.1).sum::<u32>();
        }
        let contacts = baked.then_some(small);
        if let Some(contacts) = &contacts {
            self.stats.draw_calls += contacts.len() as u32;
            if counted {
                self.stats.drawn_contacts += contacts.iter().map(|r| r.1).sum::<u32>();
            }
        }
        let end = self.book_mesh_vertices + crate::book_mesh::OPEN_VERTICES as u64;
        let moved = moved
            .iter()
            .map(|m| {
                let contact = (m.lying > 0.0).then(|| crate::light::f32_to_f16(m.lying.min(1.0)));
                let marker = m.instance.flags & 3 != 0;
                self.stats.draw_calls += 2 + contact.is_some() as u32 + marker as u32;
                self.stats.drawn_books += 1;
                self.stats.mesh_books += 1;
                MovedPlan {
                    draw: moved_book(m),
                    spine: spine_mesh,
                    end,
                    contact,
                    marker,
                }
            })
            .collect();
        BookPlan {
            draw,
            groups,
            markers,
            contacts,
            moved,
        }
    }

    /// The first of the three passes of the screen-space occlusion before the scene pass:
    /// the depth pass, then the occlusion pass, then the blur. The depth pass draws the
    /// opaque meshes, the books in their places, and their markers, at
    /// [`AO_ROWS`](super::AO_ROWS) rows ([`ao_scale`]: from 0.18 to 1/2 of the render
    /// height), and the values of the occlusion. It leaves out the cut-out leaves (they
    /// would need a discard), the decals, the moved books, a dense model lit by the
    /// irradiance probes (by the triangles of its whole mesh, not of its parts), and
    /// everything farther than [`AO_DISTANCE`]. It does not cull.
    pub(crate) fn ao_plan(
        &mut self,
        frustum: &Frustum,
        camera: &Camera,
        aspect: f32,
        (width, height): (u64, u64),
        moved: &[MovedDraw],
    ) -> AoPlan {
        let eye = Vec3::from(camera.position);
        let scale = ao_scale(height);
        let area = [
            ((width as f32 * scale).ceil() as u64).max(1),
            ((height as f32 * scale).ceil() as u64).max(1),
        ];
        let mut meshes = Vec::new();
        if self.vertex_buffer.is_some() && self.index_buffer.is_some() {
            for mesh in &self.meshes {
                let m = &self.materials[mesh.material];
                // Cut-out leaves would need a discard: they cast no occlusion.
                if m.cutout
                    || m.decal
                    || !frustum.intersects(&mesh.bounds)
                    || box_distance(&mesh.bounds, eye) > AO_DISTANCE
                {
                    continue;
                }
                // A dense model lit by the probes (the trunk of a plant) costs more vertices
                // than its occlusion is worth.
                if mesh.dense {
                    continue;
                }
                meshes.push(DepthMesh {
                    offset: mesh.index_offset,
                    count: mesh.index_count,
                    double_sided: m.double_sided,
                });
                self.stats.draw_calls += 1;
            }
        }
        let books = self.book_buffer.is_some().then(|| {
            let ranges = self.book_ranges_near(frustum, eye, AO_DISTANCE);
            let markers = self
                .marker_buffer
                .is_some()
                .then(|| self.marker_ranges(&ranges));
            AoBooks {
                draw: hidden_books(moved),
                ranges,
                markers,
            }
        });
        if let Some(b) = &books {
            self.stats.draw_calls +=
                (b.ranges.len() + b.markers.as_ref().map_or(0, Vec::len)) as u32;
        }
        let projection = camera.projection(aspect);
        let uniforms = AoUniforms {
            proj: [
                1.0 / projection.cols[0][0],
                1.0 / projection.cols[1][1],
                projection.cols[2][2],
                projection.cols[3][2],
            ],
            area: [
                area[0] as f32,
                area[1] as f32,
                1.0 / area[0] as f32,
                1.0 / area[1] as f32,
            ],
            params: [
                AO_RADIUS,
                (AO_MAX_RADIUS * area[1] as f32).max(4.0),
                projection.cols[1][1] * area[1] as f32 * 0.5,
                AO_FALLOFF,
            ],
            fade: [AO_DISTANCE * 0.7, AO_DISTANCE, projection.cols[2][1], 0.0],
            sun: match self.sun.filter(|_| self.active.fine_detail) {
                Some((d, _)) => {
                    let v = camera.view();
                    let x = v.cols[0][0] * d.x + v.cols[1][0] * d.y + v.cols[2][0] * d.z;
                    let y = v.cols[0][1] * d.x + v.cols[1][1] * d.y + v.cols[2][1] * d.z;
                    let z = v.cols[0][2] * d.x + v.cols[1][2] * d.y + v.cols[2][2] * d.z;
                    [x, y, z, 1.0]
                }
                None => [0.0; 4],
            },
        };
        AoPlan {
            area,
            meshes,
            books,
            uniforms,
        }
    }

    /// The ranges of books (first, count) in the chunks that the frustum sees: consecutive
    /// visible chunks make one range.
    pub(crate) fn book_ranges(&self, frustum: &Frustum) -> Vec<(u32, u32)> {
        self.book_ranges_near(frustum, Vec3::ZERO, f32::INFINITY)
    }

    pub(crate) fn book_ranges_near(
        &self,
        frustum: &Frustum,
        eye: Vec3,
        reach: f32,
    ) -> Vec<(u32, u32)> {
        let mut range: Option<(u32, u32)> = None;
        let mut ranges = Vec::new();
        for chunk in &self.book_chunks {
            if frustum.intersects(&chunk.bounds) && box_distance(&chunk.bounds, eye) <= reach {
                range = match range {
                    Some((start, count)) => Some((start, count + chunk.count)),
                    None => Some((chunk.start, chunk.count)),
                };
            } else if let Some(r) = range.take() {
                ranges.push(r);
            }
        }
        ranges.extend(range);
        ranges
    }

    /// The chunks of [`LOD_CHUNK`] books in the view that draw the box: beyond
    /// [`MESH_DISTANCE`] of `eye`.
    pub(crate) fn box_chunks(&self, frustum: &Frustum, eye: Vec3) -> Vec<&ChunkRef> {
        let per = BOOK_CHUNK / LOD_CHUNK;
        let mut chunks = Vec::new();
        for (c, chunk) in self.book_chunks.iter().enumerate() {
            if !frustum.intersects(&chunk.bounds) {
                continue;
            }
            let far = box_distance(&chunk.bounds, eye) > MESH_DISTANCE;
            let first = c * per;
            let last = (first + per).min(self.lod_chunks.len());
            for lod in &self.lod_chunks[first..last] {
                if frustum.intersects(&lod.bounds)
                    && (far || box_distance(&lod.bounds, eye) > MESH_DISTANCE)
                {
                    chunks.push(lod);
                }
            }
        }
        chunks
    }

    /// The markers (first, count) in `marker_books` of the books of `ranges`: the marker list
    /// is in the order of the books, so the markers of a range of books are a range too.
    pub(crate) fn marker_ranges(&self, ranges: &[(u32, u32)]) -> Vec<(u32, u32)> {
        ranges
            .iter()
            .filter_map(|&(start, count)| {
                let lo = self.marker_books.partition_point(|&b| b < start);
                let hi = self.marker_books.partition_point(|&b| b < start + count);
                (hi > lo).then_some((lo as u32, (hi - lo) as u32))
            })
            .collect()
    }

    /// The visible books split by their level of detail: the ranges of the book mesh (the
    /// chunks of [`LOD_CHUNK`] books within [`MESH_DISTANCE`] of `eye`) and of the box.
    pub(crate) fn book_lod_ranges(
        &self,
        frustum: &Frustum,
        eye: Vec3,
    ) -> (Vec<BookRange>, Vec<BookRange>) {
        let mut mesh = Vec::new();
        let mut boxes = Vec::new();
        let per = (BOOK_CHUNK / LOD_CHUNK) as u32;
        for (c, chunk) in self.book_chunks.iter().enumerate() {
            if !frustum.intersects(&chunk.bounds) {
                continue;
            }
            if box_distance(&chunk.bounds, eye) > MESH_DISTANCE {
                push_range(&mut boxes, chunk.start, chunk.count);
                continue;
            }
            let first = c as u32 * per;
            let last = (first + per).min(self.lod_chunks.len() as u32);
            for lod in &self.lod_chunks[first as usize..last as usize] {
                if !frustum.intersects(&lod.bounds) {
                    continue;
                }
                if box_distance(&lod.bounds, eye) > MESH_DISTANCE {
                    push_range(&mut boxes, lod.start, lod.count);
                } else {
                    push_range(&mut mesh, lod.start, lod.count);
                }
            }
        }
        (mesh, boxes)
    }
}

/// Adds the books `start..start + count` to the ranges, joined to the last range if they
/// follow it.
pub(crate) fn push_range(ranges: &mut Vec<(u32, u32)>, start: u32, count: u32) {
    match ranges.last_mut() {
        Some((s, c)) if *s + *c == start => *c += count,
        _ => ranges.push((start, count)),
    }
}

pub(crate) fn box_distance(b: &Aabb, p: Vec3) -> f32 {
    let d = (b.min - p).max(p - b.max).max(Vec3::ZERO);
    d.length()
}

#[cfg(test)]
#[path = "draws_tests.rs"]
mod tests;
