//! The flow of a frame of both backends (docs/engine/render3d.md, "The flow of a frame in the app"
//! and "Passes"): the work of the frame up to the scene pass, the passes that the renderer
//! draws once, the culling, the lens, and the render targets.

use std::mem::size_of;

use crate::{
    Camera, Error, MovedBook, ToneMap,
    atlas::CoverSource,
    backend::{self, CommandBufferRef, Commands, HDR_FORMAT, PixelBuffer, PixelFormat, Texture},
    gpu::{FrameUniforms, PostUniforms},
    math::{Aabb, Frustum, Mat4, Vec3},
};

use super::{
    AO_STRENGTH, AoTargets, BLOOM_LEVELS, BOOK_VERTICES, CULL_SCALE, CULL_SLOTS, CullObject,
    CullParams, CullSlot, Frame, FrameStats, MAX_MOVED_BOOKS, MeshArgs, MovedDraw, Occlusion,
    PAGE_LEFT, PAGE_SPREAD, PAGE_TITLE, REFL_PER_FRAME, REFL_SIZE, Renderer, SPINE_VERTICES,
    Targets, WORKER_MADE, ao_scale,
    draws::box_distance,
    reflections::{cube_faces, cube_projection, reflection_buffer},
};

const TARGETS_MADE: &str = "prepare_frame made the targets before the first pass that reads them";
const ONE_CALLER_REFLECTIONS: &str = "only encode_reflections calls this, and it has reflections";
const ENVIRONMENT_KEPT: &str = "a caller tests that the environment exists, and it stays";

/// What a frame needs after [`Renderer::prepare_frame`], for its scene pass and the passes
/// after it.
pub(crate) struct FramePlan {
    /// The render area in pixels: the output at the render scale.
    pub(crate) width: u64,
    pub(crate) height: u64,
    pub(crate) samples: u64,
    pub(crate) lens: bool,
    /// The GPU time of this frame goes to the adaptive quality.
    pub(crate) measured: bool,
    pub(crate) uniforms: FrameUniforms,
    pub(crate) frustum: Frustum,
    pub(crate) moved: Vec<MovedDraw>,
    /// One radian of the view in pixels of the render area.
    pub(crate) focal: f32,
    pub(crate) exposure: f32,
    pub(crate) post: PostUniforms,
    pub(crate) cull_slot: Option<usize>,
}

/// A pass of the bloom (docs/engine/render3d.md, "Lens").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BloomStep {
    /// The bright parts of the picture.
    Bright,
    Down,
    /// One level up: it adds to the level.
    Up,
}

/// A filter of a cube map (docs/engine/render3d.md, "Environment").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CubeFilter {
    Prefilter,
    Irradiance,
}

/// The two draws of the boxes that the culling kernel counts: the spines and the other
/// faces (two `MTLDrawPrimitivesIndirectArguments`).
const BOOK_ARGS: [u32; 8] = [
    SPINE_VERTICES as u32,
    0,
    0,
    0,
    (BOOK_VERTICES - SPINE_VERTICES) as u32,
    0,
    SPINE_VERTICES as u32,
    0,
];

/// The largest radiance of a white surface in the sun, at the exposure of the frame.
const SUN_PULL: f32 = 9.0;

/// The light of the sun (rgb; colour × intensity) at `exposure`, scaled so that a white
/// surface in the sun has at most the radiance [`SUN_PULL`]. The view meters a dark room up;
/// its sun patches then burnt out to flat white, without the grain of the floor.
fn pull_sun(sun: [f32; 4], exposure: f32) -> [f32; 4] {
    let [r, g, b, w] = sun;
    let white = (0.2126 * r + 0.7152 * g + 0.0722 * b) * exposure / std::f32::consts::PI;
    let k = (SUN_PULL / white.max(1e-6)).min(1.0);
    [r * k, g * k, b * k, w]
}

impl Renderer {
    /// Encodes `frame` as the final picture: it waits for the baked light.
    pub(crate) fn encode_offscreen(
        &mut self,
        command_buffer: &CommandBufferRef,
        target: &PixelBuffer,
        frame: &Frame,
    ) -> Result<FrameStats, Error> {
        self.start_bake();
        self.poll_bake(true);
        self.offscreen = true;
        let result = self.encode_frame(command_buffer, target, frame);
        self.offscreen = false;
        result
    }

    pub(crate) fn check_frame(&self, frame: &Frame) -> Result<(), Error> {
        if frame.moved_books.len() > MAX_MOVED_BOOKS {
            return Err(Error(format!(
                "{} moved books; at most {MAX_MOVED_BOOKS}",
                frame.moved_books.len()
            )));
        }
        if let Some(m) = frame
            .moved_books
            .iter()
            .find(|m| m.index >= self.book_count)
        {
            return Err(Error(format!("no book {} to move", m.index)));
        }
        Ok(())
    }

    /// The work of a frame of `out_w` × `out_h` pixels up to its scene pass: the bake, the
    /// adaptive quality, the updates of the books, the work of the first frame, the lamps,
    /// the spines, the moved books, the exposure, the culling, and the screen-space
    /// occlusion.
    pub(crate) fn prepare_frame(
        &mut self,
        commands: &mut Commands<'_>,
        (out_w, out_h): (u64, u64),
        frame: &Frame,
    ) -> Result<FramePlan, Error> {
        self.stats = Default::default();
        self.frame_number += 1;

        self.start_bake();
        self.poll_bake(false);
        self.light.weight = self.light_weight();
        let measured = self.measure_frame(&frame.camera);
        self.encode_book_updates(commands);
        self.encode_pending(commands)?;

        let scale = self.active.render_scale.clamp(0.25, 1.0);
        let width = ((out_w as f32 * scale).round() as u64).clamp(1, out_w);
        let height = ((out_h as f32 * scale).round() as u64).clamp(1, out_h);
        let samples = if self.active.msaa_samples >= 4 && self.caps.msaa4 {
            4
        } else {
            1
        };
        self.ensure_targets(out_w, out_h, samples);
        let lens = self.active.grade.lens();

        let camera = frame.camera;
        let view_proj = camera.view_projection(out_w as f32 / out_h as f32);
        let frustum = Frustum::from_view_projection(&view_proj);
        self.choose_lamps(camera.position.into(), Some(&frustum));
        let mut uniforms = self.frame_uniforms(
            view_proj,
            camera.position.into(),
            self.environment.is_some(),
        );
        self.reflection_uniforms(&mut uniforms);
        self.encode_spines(commands, &camera, &frustum);
        let moved = self.moved_books(commands, frame.moved_books)?;
        let room_exposure = self.active.exposure * self.metering_factor(&camera);
        let exposure = room_exposure * self.view_metering_factor(room_exposure);
        uniforms.env[3] = exposure;
        uniforms.sun_color = pull_sun(uniforms.sun_color, exposure);
        let focal = height as f32 / (2.0 * (camera.fov_y * 0.5).tan());
        self.culling.last = None;
        let cull_slot = if self.active.occlusion_culling {
            self.encode_culling(
                commands,
                &uniforms,
                &frustum,
                camera.position.into(),
                focal,
                (out_w, out_h),
            )?
        } else {
            None
        };
        self.ao_texture = None;
        if self.active.ambient_occlusion {
            let aspect = out_w as f32 / out_h as f32;
            let p = camera.projection(aspect);
            uniforms.ao = [AO_STRENGTH, ao_scale(height), p.cols[2][2], p.cols[3][2]];
            let (texture, area) = self.encode_ao(
                commands,
                &uniforms,
                &frustum,
                &camera,
                aspect,
                (width, height),
                &moved,
            )?;
            uniforms.ao_area = [area[0] as f32, area[1] as f32, 0.0, 0.0];
            self.ao_texture = Some(texture);
        }
        let post = self.post_uniforms(exposure, (width, height), (out_w, out_h));
        Ok(FramePlan {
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
        })
    }

    fn post_uniforms(
        &self,
        exposure: f32,
        (width, height): (u64, u64),
        (out_w, out_h): (u64, u64),
    ) -> PostUniforms {
        PostUniforms {
            params: [
                exposure,
                match self.active.tone_map {
                    ToneMap::Neutral => 0.0,
                    ToneMap::AcesFilmic => 1.0,
                    ToneMap::Agx => 2.0,
                },
                width as f32 / out_w as f32,
                height as f32 / out_h as f32,
            ],
            grade: {
                let g = self.active.grade;
                [g.contrast, g.saturation, g.vignette, g.grain]
            },
            white: {
                let w = self.active.grade.white_balance;
                [w[0], w[1], w[2], out_w as f32 / out_h.max(1) as f32]
            },
            lens: {
                let g = self.active.grade;
                [
                    g.bloom,
                    g.chromatic_aberration,
                    g.distortion,
                    1.0 / (1.0 + g.distortion),
                ]
            },
            bloom: [0.0; 4],
            tone: [
                self.active.grade.shadow_saturation,
                self.active.grade.softness,
                // Below the render scale 0.5 (the lowest levels of the adaptive quality):
                // a bilinear upscale.
                (self.active.render_scale < crate::quality::FEW_LAMPS_SCALE - 1e-3) as u32 as f32,
                0.0,
            ],
        }
    }

    /// The place in a ring of `ring` buffers for the result of the metering of the view
    /// (docs/engine/render3d.md, "Exposure"), or `None` if this frame does not meter. A pass of
    /// compute at the end of a frame gives the work of other processes on a busy GPU a place
    /// to come in: a window meters one frame of [`super::METER_EVERY`].
    pub(crate) fn next_meter(&mut self, ring: usize) -> Option<usize> {
        if self.active.view_metering <= 0.0
            || (!self.offscreen && !self.frame_number.is_multiple_of(super::METER_EVERY))
        {
            return None;
        }
        self.stats.metered = true;
        let at = self.meter_next;
        self.meter_next = (at + 1) % ring;
        Some(at)
    }

    /// Copies the changed books into the book buffer: all fields but the atlas rectangle.
    fn encode_book_updates(&mut self, commands: &mut Commands<'_>) {
        if self.pending_books.is_empty() {
            return;
        }
        if let Some(books) = &self.book_buffer {
            backend::copy_books(&self.device, commands, books, &self.pending_books);
        }
        self.pending_books.clear();
    }

    /// The work of the first frame: the mipmaps of the textures, then (again after
    /// [`Renderer::relight`]) the shadow map and the environment.
    fn encode_pending(&mut self, commands: &mut Commands<'_>) -> Result<(), Error> {
        if self.textures_need_mips {
            backend::texture_mips(
                &self.device,
                commands,
                self.textures.iter().chain([&self.noise]),
            )?;
            self.textures_need_mips = false;
        }
        if let Some((textures, step)) = self.env_update.take()
            && !self.lighting_pending
        {
            // One step a frame, so that no frame stalls; the frames meanwhile use the old
            // environment.
            self.encode_environment_steps(commands, &textures, step..step + 1)?;
            if step < 6 {
                self.env_update = Some((textures, step + 1));
            } else if let Some(env) = self.environment.as_mut() {
                let [cube, depth, prefiltered, irradiance] = textures;
                env.cube = cube;
                env.depth = depth;
                env.prefiltered = prefiltered;
                env.irradiance = irradiance;
            }
        }
        if self.shadow_pending && !self.lighting_pending {
            self.shadow_pending = false;
            self.encode_shadow_map(commands)?;
        }
        if !self.lighting_pending {
            // A window: the probes draw over the frames after the bake and its environment.
            return self.encode_reflections(commands);
        }
        self.lighting_pending = false;
        self.shadow_pending = false;
        self.encode_shadow_map(commands)?;
        if self.environment.is_some() {
            self.encode_environment(commands)?;
        }
        self.encode_reflections(commands)
    }

    /// Draws the cube maps of the reflection probes that are not drawn yet: all of them in
    /// an offscreen render, else [`REFL_PER_FRAME`] a frame, the nearest to the camera
    /// first, after the environment of the bake (docs/engine/render3d.md, "Reflection probes").
    fn encode_reflections(&mut self, commands: &mut Commands<'_>) -> Result<(), Error> {
        let Some(r) = &self.reflections else {
            return Ok(());
        };
        if self.light.baked.is_none() || self.env_update.is_some() || self.lighting_pending {
            return Ok(());
        }
        let eye = self
            .last_camera
            .map_or(Vec3::ZERO, |c| Vec3::from(c.position));
        let mut todo: Vec<usize> = (0..r.probes.len()).filter(|&i| !r.ready[i]).collect();
        if todo.is_empty() {
            return Ok(());
        }
        if !r.all_pending {
            let dist = |i: usize| {
                let b = &r.probes[i].influence;
                box_distance(
                    &Aabb {
                        min: Vec3::from(b.0),
                        max: Vec3::from(b.1),
                    },
                    eye,
                )
            };
            todo.sort_by(|&a, &b| dist(a).total_cmp(&dist(b)));
            todo.truncate(REFL_PER_FRAME);
        }
        for i in todo {
            self.encode_reflection_probe(commands, i)?;
        }
        let r = self
            .reflections
            .as_mut()
            .expect("this function returned above without reflections");
        r.all_pending = false;
        r.buffer = reflection_buffer(&self.device, &r.probes, &r.ready);
        Ok(())
    }

    /// Draws the room from probe `i` into the scratch cube map with the baked light, and
    /// filters it into the slice of the probe: one mip for each roughness.
    fn encode_reflection_probe(
        &mut self,
        commands: &mut Commands<'_>,
        i: usize,
    ) -> Result<(), Error> {
        let (point, scratch, depth_tex, cubes) = {
            let r = self.reflections.as_ref().expect(ONE_CALLER_REFLECTIONS);
            (
                Vec3::from(r.probes[i].capture),
                r.scratch.clone(),
                r.scratch_depth.clone(),
                r.cubes.clone(),
            )
        };
        self.choose_lamps(point, None);
        let faces = cube_faces();
        let projection = cube_projection();
        for (face, (right, up, forward)) in faces.iter().enumerate() {
            let view = Mat4::from_axes(point, *right, *up, *forward);
            let view_proj = projection.mul(&view);
            let mut uniforms = self.frame_uniforms(view_proj, point, true);
            uniforms.gi[1] = 1.0;
            let frustum = Frustum::from_view_projection(&view_proj);
            self.drawing_probe = true;
            let drawn = self.draw_cube_face(
                commands,
                "render3d reflection probe face",
                (&scratch, &depth_tex),
                face as u32,
                &uniforms,
                &frustum,
            );
            self.drawing_probe = false;
            drawn?;
        }
        backend::cube_mips(&self.device, commands, &scratch)?;
        let mips = backend::mip_levels(&cubes);
        for level in 0..mips {
            self.filter_cube(
                commands,
                CubeFilter::Prefilter,
                &scratch,
                (&cubes, i as u32 * 6, level),
                roughness_of(level, mips),
                REFL_SIZE as f32,
            )?;
        }
        self.reflections
            .as_mut()
            .expect(ONE_CALLER_REFLECTIONS)
            .ready[i] = true;
        Ok(())
    }

    /// Draws the cube map from the probe, then filters it into the prefiltered and the
    /// irradiance cube maps.
    fn encode_environment(&mut self, commands: &mut Commands<'_>) -> Result<(), Error> {
        let env = self.environment.as_ref().expect(ENVIRONMENT_KEPT);
        let textures = [
            env.cube.clone(),
            env.depth.clone(),
            env.prefiltered.clone(),
            env.irradiance.clone(),
        ];
        self.encode_environment_steps(commands, &textures, 0..7)
    }

    /// Steps of the environment into `textures` (cube, depth, prefiltered, irradiance):
    /// steps 0 to 5 draw one face each, step 6 makes the mipmaps and the filters.
    fn encode_environment_steps(
        &mut self,
        commands: &mut Commands<'_>,
        textures: &[Texture; 4],
        steps: std::ops::Range<u32>,
    ) -> Result<(), Error> {
        let probe_point = self.environment.as_ref().expect(ENVIRONMENT_KEPT).probe;
        self.choose_lamps(probe_point, None);
        let env = self.environment.as_ref().expect(ENVIRONMENT_KEPT);
        let [cube, depth_tex, prefiltered, irradiance] = textures.clone();
        let (probe, size) = (env.probe, env.size);
        let faces = cube_faces();
        let projection = cube_projection();
        for (face, (right, up, forward)) in faces.iter().enumerate() {
            if !steps.contains(&(face as u32)) {
                continue;
            }
            let view = Mat4::from_axes(probe, *right, *up, *forward);
            let view_proj = projection.mul(&view);
            let mut uniforms = self.frame_uniforms(view_proj, probe, false);
            uniforms.gi[1] = 1.0;
            let frustum = Frustum::from_view_projection(&view_proj);
            self.draw_cube_face(
                commands,
                "render3d environment face",
                (&cube, &depth_tex),
                face as u32,
                &uniforms,
                &frustum,
            )?;
        }
        if !steps.contains(&6) {
            return Ok(());
        }
        backend::cube_mips(&self.device, commands, &cube)?;
        let source_size = size as f32;
        let mips = backend::mip_levels(&prefiltered);
        for level in 0..mips {
            self.filter_cube(
                commands,
                CubeFilter::Prefilter,
                &cube,
                (&prefiltered, 0, level),
                roughness_of(level, mips),
                source_size,
            )?;
        }
        self.filter_cube(
            commands,
            CubeFilter::Irradiance,
            &cube,
            (&irradiance, 0, 0),
            1.0,
            source_size,
        )
    }

    /// The work of the spine-title atlas in this frame (see [`crate::atlas::Atlas::update`]).
    fn encode_spines(&mut self, commands: &mut Commands<'_>, camera: &Camera, frustum: &Frustum) {
        if !self.stale_rects.is_empty()
            && let Some(books) = &self.book_buffer
        {
            backend::clear_rects(&self.device, commands, books, &self.stale_rects);
            self.stale_rects.clear();
        }
        match (
            self.atlas.as_mut(),
            self.worker.as_ref(),
            self.book_buffer.as_ref(),
        ) {
            (Some(atlas), Some(worker), Some(books)) => atlas.update(
                &self.device,
                worker,
                commands,
                books,
                camera.position.into(),
                (camera.yaw, camera.pitch),
                frustum,
                &self.book_chunks,
                &mut self.covers,
            ),
            (_, Some(worker), _) => crate::atlas::receive_covers(worker, &mut self.covers),
            _ => {}
        }
    }

    /// The moved books of this frame, with the rectangles of their titles and their covers.
    /// A moved book without a cover gets the plain cover.
    fn moved_books(
        &mut self,
        commands: &mut Commands<'_>,
        moved: &[MovedBook],
    ) -> Result<Vec<MovedDraw>, Error> {
        // The pages of a book that no frame moves go: the book is back on its shelf.
        self.covers
            .keep_pages(|book| moved.iter().any(|m| m.index == book));
        let mut draws = Vec::with_capacity(moved.len());
        for m in moved {
            let mut instance = self
                .atlas
                .as_ref()
                .map_or(m.instance, |a| a.on_gpu(m.index, m.instance));
            instance.atlas_rect = self.atlas.as_ref().map_or([-1.0; 4], |a| a.rect(m.index));
            if !self.covers.has(m.index, false) {
                let source = self.plain_cover(m.index, &m.instance);
                self.ensure_worker();
                self.covers.request(
                    self.worker.as_ref().expect(WORKER_MADE),
                    m.index,
                    source,
                    self.frame_number,
                );
            }
            if m.pages && !self.covers.has(m.index, true) && !self.covers.has_spread(m.index) {
                // The first printed page, drawn once on the worker: the read asks for it
                // from its first frame, a second or more before the cover opens.
                let source = CoverSource::Page {
                    text: self.atlas.as_ref().and_then(|a| a.text(m.index)),
                    style: m.instance.style,
                    size: m.instance.size,
                };
                self.ensure_worker();
                self.covers.request(
                    self.worker.as_ref().expect(WORKER_MADE),
                    m.index,
                    source,
                    self.frame_number,
                );
            }
            let cover =
                self.covers
                    .texture(&self.device, m.index, false, commands, self.frame_number)?;
            let page = if m.pages {
                self.covers
                    .texture(&self.device, m.index, true, commands, self.frame_number)?
            } else {
                None
            };
            // The pages of the reader where the user has read; else the first printed page
            // at the start of the book.
            let spread = page.as_ref().and(self.covers.spread(m.index));
            let (pages, share) = match spread {
                Some(left) => (PAGE_SPREAD | if left { PAGE_LEFT } else { 0 }, m.share),
                None => (page.is_some() as u32 * PAGE_TITLE, 0.0),
            };
            let under = self.surface_under(m);
            draws.push(MovedDraw {
                index: m.index,
                instance,
                open: m.open,
                lying: m.lying,
                cover,
                page,
                pages,
                share,
                hand: m.hand,
                light_shift: m.light_shift,
                under,
            });
        }
        Ok(draws)
    }

    /// The occlusion culling of the frame (docs/engine/render3d.md, "Occlusion culling"): the boxes
    /// of the meshes and of the far chunks of books in the view go to the culling kernel,
    /// which tests them against the depth of the occluders. Gives the slot of the frame.
    fn encode_culling(
        &mut self,
        commands: &mut Commands<'_>,
        uniforms: &FrameUniforms,
        frustum: &Frustum,
        eye: Vec3,
        focal: f32,
        (out_w, out_h): (u64, u64),
    ) -> Result<Option<usize>, Error> {
        if self.vertex_buffer.is_none() || self.index_buffer.is_none() {
            return Ok(None);
        }
        let corner = |v: Vec3| [v.x, v.y, v.z, 0.0];
        let mut objects: Vec<CullObject> = Vec::new();
        let mut args: Vec<MeshArgs> = Vec::new();
        let mut args_of = vec![u32::MAX; self.meshes.len()];
        for (i, mesh) in self.meshes.iter().enumerate() {
            if !mesh.cullable
                || self.materials[mesh.material].decal
                || !frustum.intersects(&mesh.bounds)
            {
                continue;
            }
            let (offset, count) = mesh.detail_at(eye, focal);
            if count == 0 {
                continue;
            }
            args_of[i] = args.len() as u32;
            objects.push(CullObject {
                lo: corner(mesh.bounds.min),
                hi: corner(mesh.bounds.max),
                kind: 0,
                a: args.len() as u32,
                ..CullObject::default()
            });
            args.push(MeshArgs {
                index_count: count as u32,
                index_start: (offset / size_of::<u32>() as u64) as u32,
                ..MeshArgs::default()
            });
        }
        let tested_meshes = args.len() as u32;
        let mut tested_books = 0;
        if self.book_buffer.is_some() {
            for lod in self.box_chunks(frustum, eye) {
                objects.push(CullObject {
                    lo: corner(lod.bounds.min),
                    hi: corner(lod.bounds.max),
                    kind: 1,
                    a: lod.start,
                    b: lod.count,
                    pad: 0,
                });
                tested_books += lod.count;
            }
        }

        // The buffers of this frame: a frame in flight keeps its own.
        let slot = self.culling.next;
        self.culling.next = (slot + 1) % CULL_SLOTS;
        let need = (
            objects.len() * size_of::<CullObject>(),
            args.len() * size_of::<MeshArgs>(),
            self.book_count as usize * size_of::<u32>(),
        );
        let fits = |s: &CullSlot| {
            s.capacity.0 >= need.0.max(1)
                && s.capacity.1 >= need.1.max(1)
                && s.capacity.2 >= need.2.max(1)
        };
        if self.culling.slots.len() <= slot || !fits(&self.culling.slots[slot]) {
            // Room for all meshes and chunks of books: a new size comes only with a new bake.
            let capacity = (
                ((self.meshes.len() + self.lod_chunks.len()).max(objects.len())
                    * size_of::<CullObject>())
                .max(64),
                (self.meshes.len().max(args.len()) * size_of::<MeshArgs>()).max(64),
                need.2.max(64),
            );
            let new = backend::new_cull_slot(&self.device, capacity);
            if self.culling.slots.len() <= slot {
                self.culling.slots.push(new);
            } else {
                self.culling.slots[slot] = new;
            }
        }
        let s = &mut self.culling.slots[slot];
        s.tested_books = tested_books;
        s.tested_meshes = tested_meshes;
        backend::write_cull_slot(&self.device, s, &objects, &args, &BOOK_ARGS);
        self.culling.args_of = args_of;

        // The depth of the occluders: the opaque meshes of the light map in the view.
        let (w, h) = (out_w.div_ceil(CULL_SCALE), out_h.div_ceil(CULL_SCALE));
        if self
            .culling
            .depth
            .as_ref()
            .is_none_or(|d| (d.1, d.2) != (w, h))
        {
            let texture = backend::occluder_depth(&self.device, w, h);
            self.culling.depth = Some((texture, w, h));
        }
        let depth_texture = self
            .culling
            .depth
            .as_ref()
            .expect("the lines above made the depth of the occluders")
            .0
            .clone();
        let meshes = self.occluder_meshes(frustum);
        self.encode_occluders(commands, uniforms, &depth_texture, &meshes)?;

        if !objects.is_empty() {
            let params = CullParams {
                view_proj: uniforms.view_proj,
                size: [w as u32, h as u32],
                count: objects.len() as u32,
                pad: 0,
            };
            self.dispatch_culling(commands, slot, &params, &depth_texture)?;
        }
        Ok(Some(slot))
    }

    /// What the occlusion culling of the last frame tested and drew (docs/engine/render3d.md,
    /// "Occlusion culling"), or `None` if it was off. Call it after the GPU completed the
    /// frame.
    pub fn last_occlusion(&self) -> Option<Occlusion> {
        let s = &self.culling.slots[self.culling.last?];
        let (drawn_books, drawn_meshes) = backend::read_culling(&self.device, s)?;
        Some(Occlusion {
            tested_books: s.tested_books,
            drawn_books,
            tested_meshes: s.tested_meshes,
            drawn_meshes,
        })
    }

    /// The lens over the tone-mapped picture `ldr`, whose render area is `area`, into the
    /// output (docs/engine/render3d.md, "Lens"): the bloom chain at a quarter of the output and
    /// below, then one pass that samples the picture through the lens and adds the glow.
    pub(crate) fn encode_lens(
        &mut self,
        commands: &mut Commands<'_>,
        ldr: &Texture,
        area: [f32; 2],
        output: &backend::Output,
        mut post: PostUniforms,
    ) -> Result<(), Error> {
        let (out_w, out_h) = {
            let t = self.targets();
            (t.width, t.height)
        };
        let bloom_on = post.lens[0] > 0.0;
        if bloom_on && self.targets().bloom.is_empty() {
            let levels = (0..BLOOM_LEVELS)
                .map(|i| {
                    let d = 4u64 << i;
                    backend::bloom_level(
                        &self.device,
                        out_w.div_ceil(d).max(1),
                        out_h.div_ceil(d).max(1),
                    )
                })
                .collect();
            self.targets.as_mut().expect(TARGETS_MADE).bloom = levels;
        }
        let levels = self.targets().bloom.clone();
        // The content of each level: the render area, a quarter of it, then halves.
        let content = |i: usize| -> (u64, u64) {
            let d = 4u64 << i;
            (
                ((out_w as f32 * area[0]) / d as f32).ceil().max(1.0) as u64,
                ((out_h as f32 * area[1]) / d as f32).ceil().max(1.0) as u64,
            )
        };
        let source_params = |t: &Texture, w: u64, h: u64| -> [f32; 4] {
            let (tw, th) = (t.width() as f32, t.height() as f32);
            [w as f32 / tw, h as f32 / th, 1.0 / tw, 1.0 / th]
        };
        if bloom_on {
            let mut u = post;
            let (sw, sh) = (
                (out_w as f32 * area[0]).round() as u64,
                (out_h as f32 * area[1]).round() as u64,
            );
            u.bloom = source_params(ldr, sw, sh);
            self.bloom_pass(commands, BloomStep::Bright, &levels[0], content(0), ldr, &u)?;
            for i in 1..BLOOM_LEVELS {
                let (w, h) = content(i - 1);
                u.bloom = source_params(&levels[i - 1], w, h);
                self.bloom_pass(
                    commands,
                    BloomStep::Down,
                    &levels[i],
                    content(i),
                    &levels[i - 1],
                    &u,
                )?;
            }
            for i in (1..BLOOM_LEVELS).rev() {
                let (w, h) = content(i);
                u.bloom = source_params(&levels[i], w, h);
                self.bloom_pass(
                    commands,
                    BloomStep::Up,
                    &levels[i - 1],
                    content(i - 1),
                    &levels[i],
                    &u,
                )?;
            }
            let (w, h) = content(0);
            post.bloom = source_params(&levels[0], w, h);
        }
        post.params[2] = area[0];
        post.params[3] = area[1];
        let bloom = if bloom_on { &levels[0] } else { ldr };
        self.lens_pass(commands, output, ldr, bloom, &post)
    }

    fn ensure_targets(&mut self, width: u64, height: u64, samples: u64) {
        if let Some(t) = &self.targets
            && t.width == width
            && t.height == height
            && t.samples == samples
        {
            return;
        }
        self.targets = Some(self.new_targets(width, height, samples));
    }

    /// The render targets of the frame being encoded.
    pub(crate) fn targets(&self) -> &Targets {
        self.targets.as_ref().expect(TARGETS_MADE)
    }

    pub(crate) fn ao_targets(&mut self) -> AoTargets {
        let (device, caps) = (&self.device, &self.caps);
        let t = self.targets.as_mut().expect(TARGETS_MADE);
        let (w, h) = (t.width.div_ceil(2), t.height.div_ceil(2));
        t.ao.get_or_insert_with(|| backend::new_ao_targets(device, caps, w, h))
            .clone()
    }

    /// A colour texture of the size of the targets, made when a frame first needs it.
    pub(crate) fn target_texture(&mut self, format: PixelFormat) -> Texture {
        let device = &self.device;
        let t: &mut Targets = self.targets.as_mut().expect(TARGETS_MADE);
        let (w, h) = (t.width, t.height);
        let slot = if format == HDR_FORMAT {
            &mut t.resolve
        } else {
            &mut t.scaled
        };
        slot.get_or_insert_with(|| backend::picture_texture(device, format, w, h))
            .clone()
    }
}

fn roughness_of(level: u32, mips: u32) -> f32 {
    if mips > 1 {
        level as f32 / (mips - 1) as f32
    } else {
        0.0
    }
}

#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
