//! The light of a frame: the bake, the metering, the lamps, and the uniforms of the frame
//! (docs/engine/render3d.md, "Baked light", "Exposure", and "Lamps").

use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
        mpsc,
    },
    time::Instant,
};

use crate::{
    Camera, Error, MAX_LAMPS, MovedBook, ShadowQuality, backend,
    gpu::{FrameUniforms, GpuLamp, ProbeGridGpu},
    light::{LightBake, LightStatus, baker},
    math::{Frustum, Mat4, Vec3},
};

use super::{
    BakeJob, BakedGpu, LIGHT_FADE, METERING_RANGE, METERING_TIME, Renderer, VIEW_METERING_DOWN,
    VIEW_METERING_RANGE,
};

impl Renderer {
    /// Sets the configuration of the light bake (docs/engine/render3d.md, "Baked light"). Call it
    /// before the first frame: the bake starts with the first frame. A later call starts a
    /// new bake; the light of the old bake stays until the new one is done.
    pub fn set_light_bake(&mut self, config: LightBake) {
        if config == self.light.config && (self.light.job.is_some() || self.light.baked.is_some()) {
            return;
        }
        let mut input = (*self.light.input).clone();
        input.config = config.clone();
        self.light.input = Arc::new(input);
        self.light.config = config;
        self.light.job = None;
        if !self.light.config.enabled {
            self.light.baked = None;
            self.light.status = LightStatus::Off;
        } else if self.light.baked.is_none() {
            self.light.status = LightStatus::Baking { progress: 0.0 };
        }
    }

    pub fn light_status(&self) -> LightStatus {
        match (&self.light.job, &self.light.status) {
            (Some(job), LightStatus::Baking { .. }) => LightStatus::Baking {
                progress: job.progress.load(Ordering::Relaxed) as f32 / 1000.0,
            },
            (_, status) => status.clone(),
        }
    }

    /// The median light of the light-mapped surfaces after the bake, by area (a mesh with a
    /// finer light map does not count more): the radiance of a white diffuse surface at the
    /// median place, the sun included. A photograph of a room is exposed for the room, not
    /// for the sun outside: an exposure of about 0.5 / level shows the room as a photograph
    /// exposed for its walls in daylight (`ryn_scene3d::exposure`; docs/engine/render3d.md,
    /// "Exposure").
    pub fn light_level(&self) -> Option<f32> {
        self.light
            .baked
            .as_ref()
            .map(|b| b.level)
            .filter(|l| *l > 0.0)
    }

    /// Waits until the light bake is done (or failed), for tools and tests. The app never
    /// waits: it asks [`Renderer::light_status`].
    pub fn wait_for_light(&mut self) -> LightStatus {
        self.start_bake();
        self.poll_bake(true);
        self.light_status()
    }

    pub(crate) fn start_bake(&mut self) {
        let l = &mut self.light;
        if !l.config.enabled || l.job.is_some() || !matches!(l.status, LightStatus::Baking { .. }) {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let progress = Arc::new(AtomicU32::new(0));
        let (device, input, p) = (self.device.clone(), l.input.clone(), progress.clone());
        let spawned = std::thread::Builder::new()
            .name("ryn-render3d light bake".into())
            .spawn(move || {
                let _ = tx.send(baker::run(&device, &input, &p));
            });
        match spawned {
            Ok(_) => l.job = Some(BakeJob { rx, progress }),
            Err(e) => l.status = LightStatus::Failed(e.to_string()),
        }
    }

    pub(crate) fn poll_bake(&mut self, wait: bool) {
        let Some(job) = &self.light.job else {
            return;
        };
        let result = if wait {
            job.rx.recv().map_err(|_| mpsc::TryRecvError::Disconnected)
        } else {
            job.rx.try_recv()
        };
        let result = match result {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err(Error("the bake thread stopped".into())),
        };
        self.light.job = None;
        match result {
            Ok(r) => {
                self.light.status = LightStatus::Ready {
                    from_cache: r.from_cache,
                    millis: r.millis,
                };
                self.vertex_buffer = r.vertex_buffer;
                self.index_buffer = r.index_buffer;
                self.meshes = r.draws;
                self.light.baked = Some(BakedGpu {
                    level: r.level,
                    room_levels: r.room_levels,
                    contacts: r.contacts,
                    atlas: r.atlas,
                    books: r.books,
                    probes: r.probes,
                    grid: r.grid,
                    tops: r.tops,
                });
                self.gpu.light_map_changed();
                // An offscreen render shows the full light at once; a window fades it in.
                self.light.fade_from = (!wait).then(Instant::now);
                // The reflections of the probe now see the baked light: at once offscreen,
                // over the next frames in a window.
                if let Some(r) = self.reflections.as_mut() {
                    r.ready.iter_mut().for_each(|x| *x = false);
                    r.all_pending = wait;
                }
                if wait {
                    self.lighting_pending = true;
                } else if let Some(env) = &self.environment {
                    let textures = backend::environment_textures(&self.device, env.size);
                    self.env_update = Some((textures, 0));
                }
            }
            Err(e) => self.light.status = LightStatus::Failed(e.0),
        }
    }

    /// The weight of the baked light: 0 without it, rising to 1 while it fades in.
    pub(crate) fn light_weight(&mut self) -> f32 {
        if self.light.baked.is_none() {
            return 0.0;
        }
        match self.light.fade_from {
            Some(t) => {
                let w = t.elapsed().as_secs_f32() / LIGHT_FADE.as_secs_f32();
                if w >= 1.0 {
                    self.light.fade_from = None;
                    1.0
                } else {
                    w.max(0.01)
                }
            }
            None => 1.0,
        }
    }

    /// The factor of the exposure from the room metering (docs/engine/render3d.md, "Exposure"): a
    /// camera meters what it looks at. The light level of the rooms at the camera and at 1.5,
    /// 3, and 5 m along the view give the level of the view (their geometric mean); the
    /// factor is (the light level of the scene / the level of the view) to the power
    /// `Settings::room_metering`. It follows the view into another room over about
    /// [`METERING_TIME`].
    pub(crate) fn metering_factor(&mut self, camera: &Camera) -> f32 {
        let k = self.active.room_metering;
        let target = match (&self.light.baked, k > 0.0) {
            (Some(b), true) if b.level > 0.0 => {
                let rooms = &self.light.input.interior;
                // The level of the smallest box that holds `p`.
                let level_at = |p: Vec3| {
                    rooms
                        .iter()
                        .zip(&b.room_levels)
                        .filter(|((lo, hi), l)| {
                            **l > 0.0
                                && (0..3)
                                    .all(|i| p.to_array()[i] >= lo[i] && p.to_array()[i] <= hi[i])
                        })
                        .min_by(|((a0, a1), _), ((b0, b1), _)| {
                            let vol = |lo: &[f32; 3], hi: &[f32; 3]| {
                                (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2])
                            };
                            vol(a0, a1).total_cmp(&vol(b0, b1))
                        })
                        .map(|(_, l)| *l)
                };
                let eye = Vec3::from(camera.position);
                let forward = camera.forward();
                let logs: Vec<f32> = [0.0, 1.5, 3.0, 5.0]
                    .iter()
                    .filter_map(|&d| level_at(eye + forward * d))
                    .map(f32::ln)
                    .collect();
                if logs.is_empty() {
                    1.0
                } else {
                    let view = (logs.iter().sum::<f32>() / logs.len() as f32).exp();
                    (b.level / view)
                        .powf(k)
                        .clamp(1.0 / METERING_RANGE, METERING_RANGE)
                }
            }
            _ => 1.0,
        };
        let now = Instant::now();
        let factor = match self.metering {
            Some((f, t)) => {
                let dt = now.duration_since(t).as_secs_f32();
                // After a pause (an offscreen render, a hidden view), at once.
                if dt > 1.0 {
                    target
                } else {
                    f + (target - f) * (1.0 - (-dt / (METERING_TIME / 3.0)).exp())
                }
            }
            None => target,
        };
        self.metering = Some((factor, now));
        factor
    }

    /// The factor of the exposure from the metering of the view: the exposure that brings
    /// the centre-weighted mean of the last metered view to `Settings::view_key`, to the
    /// power `Settings::view_metering`, from 1/4 to 2.5, over [`METERING_TIME`] (at once
    /// after a pause).
    pub(crate) fn view_metering_factor(&mut self, room_exposure: f32) -> f32 {
        let k = self.active.view_metering;
        let measured = *self.view_log.lock();
        let target = match measured {
            Some(log) if k > 0.0 => (self.active.view_key / (room_exposure * log.exp()))
                .powf(k)
                .clamp(1.0 / VIEW_METERING_DOWN, VIEW_METERING_RANGE),
            _ => 1.0,
        };
        let now = Instant::now();
        let factor = match self.view_factor {
            Some((f, t)) => {
                let dt = now.duration_since(t).as_secs_f32();
                if dt > 1.0 {
                    target
                } else {
                    f + (target - f) * (1.0 - (-dt / (METERING_TIME / 3.0)).exp())
                }
            }
            None => target,
        };
        self.view_factor = Some((factor, now));
        factor
    }

    /// The light map of the surface under a moved book that lies on it (docs/engine/render3d.md,
    /// "The open book"): the light-map coordinates of the highest chart that faces up within
    /// 12 cm under the middle of the book, and its share of the light (`MovedBook::lying`).
    /// Zeros: none (a book in the air, or no light map under it).
    ///
    /// A book that lies on a surface takes the light of that surface. The unwrap keeps each
    /// chart of the light map that faces up (the tops of the tables, the shelves, the
    /// floors), and the shader (`book_baked_light` in `shaders/scene.metal`) reads the light
    /// map at the point under each fragment:
    /// - A face that looks up takes the light of the top. A side of the book takes a part of
    ///   it, and the light that the top in front of it reflects. The visibility of the sun is
    ///   the visibility of the top.
    /// - The light mixes from the irradiance probes to the light of the top with `lying`,
    ///   while the book goes down.
    /// - Reason: the irradiance probes are 0.3 to 0.5 m apart. With them alone, a cover under
    ///   a reading lamp at dusk had twice the light of the table and read washed out, another
    ///   book between two lamps came out darker than the table, and with the shadow filter
    ///   off the book took a hard shadow while the table under it took the soft baked one.
    pub(crate) fn surface_under(&self, m: &MovedBook) -> ([f32; 4], [f32; 4]) {
        let none = ([0.0; 4], [0.0; 4]);
        if m.lying <= 0.0 {
            return none;
        }
        let Some(b) = self.light.baked.as_ref() else {
            return none;
        };
        match crate::light::unwrap::top_under(&b.tops, m.instance.position, 0.12) {
            Some(t) => (
                [t.uv[0][0], t.uv[0][1], t.uv[0][2], t.y],
                [t.uv[1][0], t.uv[1][1], t.uv[1][2], m.lying.min(1.0)],
            ),
            None => none,
        }
    }

    /// Chooses the lamps of a pass: of the lamps whose range reaches into the view, the
    /// [`MAX_LAMPS`] nearest to `point` (by the distance to the edge of their range). A frame
    /// takes at most `Settings::max_lamps` of them, nearest to the camera. The environment
    /// probe and the reflection probes (`frustum` `None`) take the [`MAX_LAMPS`] nearest to
    /// them, of all lamps.
    pub(crate) fn choose_lamps(&mut self, point: Vec3, frustum: Option<&Frustum>) {
        let mut chosen: Vec<(f32, usize)> = self
            .all_lamps
            .iter()
            .enumerate()
            .filter(|(_, (_, bounds))| frustum.is_none_or(|f| f.intersects(bounds)))
            .map(|(i, (l, _))| {
                let p = l.position_range;
                let d = (Vec3::new(p[0], p[1], p[2]) - point).length() - p[3];
                (d, i)
            })
            .collect();
        // A frame lights the lamps of its settings (the adaptive quality lowers them); the
        // environment and the probes all lamps.
        let max = match frustum {
            Some(_) => (self.active.max_lamps as usize).min(MAX_LAMPS),
            None => MAX_LAMPS,
        };
        if chosen.len() > max {
            chosen.select_nth_unstable_by(max, |a, b| a.0.total_cmp(&b.0));
            chosen.truncate(max);
        }
        // A stable order, so that a lamp keeps its slot while the camera moves.
        chosen.sort_by_key(|c| c.1);
        self.lamps = [GpuLamp::default(); MAX_LAMPS];
        for (slot, &(_, i)) in self.lamps.iter_mut().zip(&chosen) {
            *slot = self.all_lamps[i].0;
        }
        self.lamp_count = chosen.len() as u32;
    }

    pub(crate) fn frame_uniforms(
        &self,
        view_proj: Mat4,
        camera: Vec3,
        use_environment: bool,
    ) -> FrameUniforms {
        let (sun_direction, sun_color) = match self.sun {
            Some((d, c)) => ([d.x, d.y, d.z, 1.0], [c[0], c[1], c[2], 0.0]),
            None => ([0.0, 1.0, 0.0, 0.0], [0.0; 4]),
        };
        let mode = match (&self.shadow, self.active.shadows) {
            (None, _) | (_, ShadowQuality::Off) => 0.0,
            (Some(_), ShadowQuality::Hard) => 1.0,
            // While the light bakes, the frames are temporary: the cheap filter.
            (Some(_), ShadowQuality::Soft) if self.light.job.is_some() => 1.0,
            (Some(_), ShadowQuality::Soft) => 2.0,
        };
        let (sun_view_proj, texel, offset) = match &self.shadow {
            Some(s) => (s.view_proj, s.texel, s.normal_offset),
            None => (Mat4::IDENTITY, 0.0, 0.0),
        };
        let env = self.environment.as_ref();
        let a = self.ambient;
        let detail = self.active.fine_detail as u32 as f32;
        let (gi, probes) = match &self.light.baked {
            Some(b) => ([1.0, self.light.weight, detail, 0.0], b.grid),
            None => ([0.0, 0.0, detail, 0.0], ProbeGridGpu::default()),
        };
        FrameUniforms {
            view_proj,
            sun_view_proj,
            camera_position: [camera.x, camera.y, camera.z, 1.0],
            sun_direction,
            sun_color,
            ambient: [
                a[0],
                a[1],
                a[2],
                (use_environment && env.is_some()) as u32 as f32,
            ],
            shadow: [mode, texel, offset, 0.0005],
            env: [
                env.map_or(0.0, |e| e.intensity),
                env.map_or(0.0, |e| (backend::mip_levels(&e.prefiltered) - 1) as f32),
                self.lamp_count as f32,
                0.0,
            ],
            gi,
            probes,
            ao: [0.0; 4],
            ao_area: [0.0; 4],
            refl: [0.0; 4],
            refl_dims: [0.0; 4],
        }
    }

    pub(crate) fn reflection_uniforms(&self, uniforms: &mut FrameUniforms) {
        if let Some(r) = &self.reflections
            && r.ready.iter().any(|&x| x)
            && self.light.baked.is_some()
        {
            uniforms.refl = [r.origin.x, r.origin.y, r.origin.z, r.cell];
            uniforms.refl_dims = [
                (backend::mip_levels(&r.cubes) - 1) as f32,
                r.dims[0] as f32,
                r.dims[1] as f32,
                r.dims[2] as f32,
            ];
        }
    }
}
