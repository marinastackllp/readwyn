//! The recorded runs of the 3D library offscreen (`docs/library/3d.md`, "Recorded runs"):
//! the sizes and the refresh rates that the VM cannot show (a 5K display, 120 Hz).
//!
//! ```text
//! cargo run --release -p ryn-scene3d --example runbench -- RUN COUNT WIDTH HEIGHT HZ [dusk] [passes] [scale=S]
//! ```
//!
//! `passes` prints the GPU time of each render pass over the frames of the run (the vertex stage,
//! the fragment stage, and the whole pass from its first to its last sample, which overlaps the
//! passes before it: min / p50 / p95 in milliseconds), and the triangles of the meshes, the books,
//! and the draws of each frame (`Renderer::set_pass_timing` of the Metal renderer). `scale=S` turns
//! the adaptive quality off and renders every frame at its lowest detail with the render scale S
//! (no shadows, no occlusion, no fine detail). `noculling` turns the occlusion culling off.
//!
//! It builds the sample library of COUNT books (the sample of the tests of
//! `ryn-library3d`, with statuses), its scene, and a renderer with the light bake
//! (`RENDER_LIGHT_CACHE` names a cache folder), and plays the run file RUN at HZ frames per
//! second of the simulation: the movement, the glides, and the books taken out, as the view
//! of the app does. Each frame goes to the GPU on its own command buffer, and the bench
//! waits for it: the GPU time of each frame is exact, and a frame of more than one refresh
//! period of the GPU would miss the display. The packed assets of the app bundle come from
//! `READWYN_LIBRARY3D_ASSETS`.
//!
//! The app plays the same files in the VM (`tools/readwyn-vm 3d-runs`), where the display
//! decides the frame times.

#[path = "../../ryn-library3d/tests/common/mod.rs"]
mod common;

use std::path::{Path, PathBuf};
use std::time::Instant;

use ryn_library3d::layout::Pick;
use ryn_library3d::movement::run::{Action, Clock, Run, Start, index_at, summary};
use ryn_library3d::movement::{Input, Player, Pose, Transition, Vec3};
use ryn_render3d::{Camera, Frame, MovedBook, Renderer, Settings};
use ryn_scene3d::{Library3d, Light, TAKE_OUT_TIME};

/// The time that a book takes back to its shelf (the view of the app).
const PUT_BACK_TIME: f64 = 0.45;
const FOV_DEGREES: f32 = 55.0;

fn fonts_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-ui/assets/fonts")
}

/// The time from the submission of a frame to its completion on Linux (docs/engine/render3d.md,
/// "Linux"): wgpu gives no GPU times of a command buffer.
#[cfg(not(target_os = "macos"))]
fn gpu_time_ms(command_buffer: &ryn_render3d::CommandBufferRef) -> f64 {
    command_buffer.gpu_ms()
}

#[cfg(target_os = "macos")]
fn gpu_time_ms(command_buffer: &metal::CommandBufferRef) -> f64 {
    use objc::{msg_send, sel, sel_impl};
    let start: f64 = unsafe { msg_send![command_buffer, GPUStartTime] };
    let end: f64 = unsafe { msg_send![command_buffer, GPUEndTime] };
    (end - start) * 1000.0
}

#[cfg(target_os = "macos")]
fn frame_gpu_ms(renderer: &Renderer, last: &metal::CommandBufferRef) -> f64 {
    renderer
        .frame_span()
        .map_or_else(|| gpu_time_ms(last), |s| s.gpu_ms(last))
}

#[cfg(not(target_os = "macos"))]
fn frame_gpu_ms(_: &Renderer, last: &ryn_render3d::CommandBufferRef) -> f64 {
    gpu_time_ms(last)
}

fn forward(pose: &Pose) -> Vec3 {
    let (sy, cy) = pose.yaw.sin_cos();
    let (sp, cp) = pose.pitch.sin_cos();
    Vec3::new(-sy * cp, sp, -cy * cp)
}

fn camera(pose: &Pose) -> Camera {
    Camera {
        position: [pose.eye.x as f32, pose.eye.y as f32, pose.eye.z as f32],
        yaw: pose.yaw as f32,
        pitch: pose.pitch as f32,
        fov_y: FOV_DEGREES.to_radians(),
        ..Camera::default()
    }
}

struct Take {
    slot: usize,
    time: f64,
    back: bool,
}

struct Sim {
    player: Player,
    keys: Input,
    moving: Option<(Transition, f64, Option<usize>)>,
    take: Option<Take>,
    reading: Option<(ryn_scene3d::read::Read, f64)>,
    returning: Option<(ryn_scene3d::read::Return, f64)>,
}

impl Sim {
    fn read_frame(&self, library: &Library3d) -> Option<ryn_scene3d::read::ReadFrame> {
        if let Some((ret, t)) = &self.returning {
            return Some(library.return_frame(ret, t.min(ret.duration())));
        }
        let (plan, t) = self.reading.as_ref()?;
        Some(library.read_frame(plan, t.min(plan.duration())))
    }

    fn pose_in(&self, library: &Library3d) -> Pose {
        self.read_frame(library)
            .map_or_else(|| self.pose(), |f| f.pose)
    }

    fn pose(&self) -> Pose {
        match &self.moving {
            Some((Transition::Glide(g), t, _)) => g.pose_at(*t),
            Some((Transition::Fade(f), t, _)) => f.at(*t).pose,
            None => self.player.pose(),
        }
    }

    fn put_back(&mut self) {
        if let Some(t) = &mut self.take
            && !t.back
        {
            let done = (t.time / TAKE_OUT_TIME).min(1.0);
            t.back = true;
            t.time = (1.0 - done) * PUT_BACK_TIME;
        }
    }

    fn act(&mut self, library: &Library3d, action: Action, look_speed: f64) {
        match action {
            Action::Down(keys) => {
                keys.iter().for_each(|k| k.apply(&mut self.keys, true));
                if self.keys.moves() {
                    // A movement key stops a read where it is, as the view of the app does.
                    if let Some((plan, t)) = self.reading.take() {
                        let stop = library.cancel_read(&plan, t);
                        self.player = Player::take_over(library.world(), stop.pose);
                    }
                    if let Some((ret, t)) = self.returning.take() {
                        let stop = library.cancel_return(&ret, t);
                        self.player = Player::take_over(library.world(), stop.pose);
                    }
                    let pose = self.pose();
                    if self.moving.take().is_some() {
                        self.player = Player::take_over(library.world(), pose);
                    }
                    self.put_back();
                }
            }
            Action::Up(keys) => keys.iter().for_each(|k| k.apply(&mut self.keys, false)),
            Action::Look(dx, dy) => self.player.look(dx, dy, look_speed),
            Action::Sweep { .. } => {}
            Action::Glide(share) => {
                let slot = index_at(share, library.len());
                let start = self.pose();
                let route = library.route_to_book(start.eye, slot);
                self.moving = Some((route.transition(start, false), 0.0, Some(slot)));
                self.keys = Input::default();
            }
            Action::Place(share) => {
                let place = index_at(share, library.layout.places.len());
                let start = self.pose();
                if let Some(route) = library.route_to_place(start.eye, place) {
                    self.moving = Some((route.transition(start, false), 0.0, None));
                }
                self.keys = Input::default();
            }
            Action::Take | Action::Click => {
                let pose = self.pose();
                match library.pick(pose.eye, forward(&pose)) {
                    Some(Pick::Book(slot)) => {
                        self.keys = Input::default();
                        self.take = Some(Take {
                            slot,
                            time: 0.0,
                            back: false,
                        });
                    }
                    Some(Pick::Sign(place)) | Some(Pick::DirectoryLine { place, .. })
                        if action == Action::Click =>
                    {
                        if let Some(route) = library.route_to_place(pose.eye, place) {
                            self.moving = Some((route.transition(pose, false), 0.0, None));
                        }
                    }
                    _ => {}
                }
            }
            Action::Back => self.put_back(),
            Action::Read => {
                if let Some(t) = self.take.take_if(|t| !t.back) {
                    let plan = library.read(t.slot, self.pose(), t.time, false);
                    self.reading = Some((plan, 0.0));
                    self.keys = Input::default();
                }
            }
            Action::Snapshot(_) => {}
            Action::Search(text) => {
                let results = library.search.search(&library.books, &text);
                if let Some(m) = results.matches.first() {
                    let start = self.pose();
                    let route = library.route_to_book(start.eye, m.position);
                    self.moving = Some((route.transition(start, false), 0.0, Some(m.position)));
                    self.keys = Input::default();
                }
            }
            Action::Aim(aim) => {
                if let Some(aim) = library.layout.aim_point(aim) {
                    self.moving = None;
                    self.player =
                        Player::take_over(library.world(), Pose::looking_at(aim.eye, aim.point));
                }
            }
        }
    }

    fn step(&mut self, library: &Library3d, dt: f64) {
        if let Some((plan, time)) = &mut self.reading {
            // In a run the reader does not open: "‹ Back" comes at once, and the user
            // walks back to where they stood.
            *time += dt;
            if *time >= plan.duration() {
                self.returning = Some((library.return_from(plan, false), 0.0));
                self.reading = None;
            }
            return;
        }
        if let Some((ret, time)) = &mut self.returning {
            *time += dt;
            if *time >= ret.duration() {
                self.player = Player::take_over(library.world(), ret.from);
                self.returning = None;
            }
            return;
        }
        if let Some((transition, time, then)) = &mut self.moving {
            *time += dt;
            if *time >= transition.duration() {
                let end = match transition {
                    Transition::Glide(g) => g.pose_at(g.duration()),
                    Transition::Fade(f) => f.to,
                };
                let then = *then;
                self.moving = None;
                self.player = Player::take_over(library.world(), end);
                if let Some(slot) = then {
                    self.take = Some(Take {
                        slot,
                        time: 0.0,
                        back: false,
                    });
                }
            }
        } else {
            let out = self.take.as_ref().is_some_and(|t| !t.back);
            let keys = if out { Input::default() } else { self.keys };
            self.player.update(library.world(), &keys, dt);
        }
        if let Some(t) = &mut self.take {
            t.time += dt;
            if t.back && t.time >= PUT_BACK_TIME {
                self.take = None;
            }
        }
    }

    fn moved(&self, library: &Library3d, pose: &Pose) -> Vec<MovedBook> {
        if let Some((plan, t)) = &self.reading {
            return vec![library.read_moved(plan, t.min(plan.duration()))];
        }
        if let Some((ret, t)) = &self.returning {
            return vec![library.return_moved(ret, t.min(ret.duration()))];
        }
        let Some(t) = &self.take else {
            return Vec::new();
        };
        let time = if t.back {
            (1.0 - t.time / PUT_BACK_TIME).max(0.0) * TAKE_OUT_TIME
        } else {
            t.time
        };
        vec![library.moved_book(t.slot, pose, time)]
    }

    fn held(&self) -> bool {
        self.moving.is_some()
            || self
                .take
                .as_ref()
                .is_some_and(|t| t.back || t.time < TAKE_OUT_TIME)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 5 {
        eprintln!("usage: runbench RUN COUNT WIDTH HEIGHT HZ [dusk]");
        std::process::exit(2);
    }
    let run = Run::parse(&std::fs::read_to_string(&args[0]).expect("the run file")).expect("a run");
    let count: usize = args[1].parse().expect("COUNT");
    let (width, height): (u32, u32) = (args[2].parse().unwrap(), args[3].parse().unwrap());
    let hz: f64 = args[4].parse().expect("HZ");
    let passes = args.iter().any(|a| a == "passes");
    let fixed_scale: Option<f32> = args
        .iter()
        .find_map(|a| a.strip_prefix("scale="))
        .map(|v| v.parse().expect("scale=S"));
    let light = if args.iter().any(|a| a == "dusk") {
        Light::Dusk
    } else {
        Light::Day
    };
    let open = Instant::now();
    let library = Library3d::new(
        common::library(count),
        ryn_library3d::Tier::for_count(count),
    );
    let scene = library.scene(light);
    let mut renderer =
        Renderer::with_default_device(&scene, ryn_scene3d::settings(light)).expect("renderer");
    drop(scene);
    let cache = std::env::var_os("RENDER_LIGHT_CACHE").map(PathBuf::from);
    renderer.set_light_bake(ryn_scene3d::light_bake(light, cache));
    let _ = renderer.set_spine_texts(
        library.spine_texts(),
        ryn_render3d::SpineFonts::from_dir(&fonts_dir()),
        ryn_render3d::SpineAtlasConfig::default(),
    );
    let queue = renderer.device().new_command_queue();
    let mut ring = ryn_render3d::PixelBufferRing::new(width, height).expect("ring");
    let mut frame = |renderer: &mut Renderer, camera: Camera, moved: &[MovedBook]| {
        let cb = queue.new_command_buffer();
        let t = Instant::now();
        renderer
            .encode_frame(
                cb,
                ring.next_buffer(),
                &Frame {
                    camera,
                    moved_books: moved,
                },
            )
            .expect("frame");
        let cpu = t.elapsed().as_secs_f64() * 1e3;
        cb.commit();
        cb.wait_until_completed();
        (frame_gpu_ms(renderer, cb), cpu)
    };
    let pose = match &run.start {
        Start::Entrance => library.entrance(),
        Start::View(name) => library.layout.view(name).unwrap_or(library.entrance()),
    };
    let mut sim = Sim {
        player: Player::take_over(library.world(), pose),
        keys: Input::default(),
        moving: None,
        take: None,
        reading: None,
        returning: None,
    };
    let mut first = 0;
    while matches!(
        renderer.light_status(),
        ryn_render3d::LightStatus::Baking { .. }
    ) || first < 2
    {
        frame(&mut renderer, camera(&pose), &[]);
        first += 1;
    }
    let open_ms = open.elapsed().as_secs_f64() * 1e3;
    let settings = Settings {
        exposure: ryn_scene3d::exposure(light, renderer.light_level()),
        occlusion_culling: !args.iter().any(|a| a == "noculling"),
        ..ryn_scene3d::settings(light)
    };
    match fixed_scale {
        Some(scale) => renderer.set_settings(Settings {
            render_scale: scale,
            shadows: ryn_render3d::ShadowQuality::Off,
            ambient_occlusion: false,
            fine_detail: false,
            ..settings
        }),
        None => {
            renderer.set_settings(settings);
            // The adaptive quality of the app, for the refresh rate, from the light on; the
            // run starts after the fade of the light (0.5 s), as in the app.
            renderer.set_adaptive_quality(Some(ryn_render3d::AdaptiveQuality::for_refresh_rate(
                hz as f32,
            )));
        }
    }
    if passes && !renderer.set_pass_timing(true) {
        eprintln!("this GPU does not sample timestamps at the stage boundaries");
    }
    for _ in 0..(hz / 2.0) as usize {
        frame(&mut renderer, camera(&pose), &[]);
    }
    let look_speed = 0.0022;
    let dt = 1.0 / hz;
    let mut clock = Clock::default();
    let (mut gpu, mut cpu, mut states) = (Vec::new(), Vec::new(), Vec::new());
    let mut levels = Vec::new();
    let mut pass_times: Vec<(String, Vec<[f64; 3]>)> = Vec::new();
    let mut stats: Vec<[f64; 3]> = Vec::new();
    loop {
        let tick = clock.tick(&run, dt, sim.held());
        for action in tick.actions {
            sim.act(&library, action, look_speed);
        }
        if tick.look != (0.0, 0.0)
            && sim.moving.is_none()
            && sim.reading.is_none()
            && sim.returning.is_none()
        {
            sim.player.look(tick.look.0, tick.look.1, look_speed);
        }
        sim.step(&library, dt);
        let pose = sim.pose_in(&library);
        let moved = sim.moved(&library, &pose);
        let (g, c) = frame(&mut renderer, camera(&pose), &moved);
        for (i, p) in renderer.pass_times().into_iter().enumerate() {
            // The passes by their order in the frame: a label can come more than once.
            let key = format!("{i:02} {}", p.label);
            match pass_times.iter_mut().find(|(k, _)| *k == key) {
                Some((_, v)) => v.push([p.vertex_ms, p.fragment_ms, p.total_ms]),
                None => pass_times.push((key, vec![[p.vertex_ms, p.fragment_ms, p.total_ms]])),
            }
        }
        levels.push(renderer.quality_state().map_or(0, |q| q.level));
        let st = renderer.last_stats();
        stats.push([
            st.mesh_triangles as f64,
            st.drawn_books as f64,
            st.draw_calls as f64,
        ]);
        gpu.push(g);
        cpu.push(c);
        states.push(if sim.reading.is_some() {
            "read"
        } else if sim.returning.is_some() {
            "return"
        } else if sim.moving.is_some() {
            "glide"
        } else if sim.take.is_some() {
            "take"
        } else {
            "walk"
        });
        if tick.done {
            break;
        }
    }
    if passes {
        let spread = |mut v: Vec<f64>, digits: usize| {
            v.sort_by(f64::total_cmp);
            let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
            format!(
                "{:.d$} / {:.d$} / {:.d$}",
                at(0.0),
                at(0.5),
                at(0.95),
                d = digits
            )
        };
        println!("pass (frames): vertex, fragment, whole pass (min / p50 / p95 ms)");
        pass_times.sort_by(|a, b| a.0.cmp(&b.0));
        for (label, v) in &pass_times {
            println!(
                "  {label} ({}): {}, {}, {}",
                v.len(),
                spread(v.iter().map(|t| t[0]).collect(), 2),
                spread(v.iter().map(|t| t[1]).collect(), 2),
                spread(v.iter().map(|t| t[2]).collect(), 2),
            );
        }
        println!("  frame ({}): {}", gpu.len(), spread(gpu.clone(), 2));
        for (k, name) in ["mesh triangles", "drawn books", "draw calls"]
            .iter()
            .enumerate()
        {
            println!(
                "  {name}: {}",
                spread(stats.iter().map(|t| t[k]).collect(), 0)
            );
        }
    }
    let end = sim.pose();
    println!(
        "the run ends at eye {:.2} {:.2} {:.2}",
        end.eye.x, end.eye.y, end.eye.z
    );
    let period = 1000.0 / hz;
    let intervals: Vec<f64> = gpu.iter().map(|g| g.max(period)).collect();
    let s = summary(&intervals, &gpu, hz);
    let c = summary(&cpu, &cpu, hz);
    for (i, g) in gpu.iter().enumerate() {
        if *g > period * 0.8 {
            println!(
                "frame {i} gpu {g:.2} ms cpu {:.2} ms {} level {}",
                cpu[i], states[i], levels[i]
            );
        }
    }
    println!(
        "{} {count} books {light:?} {width} × {height} at {hz} Hz: opened in {open_ms:.0} ms ({:?}); \
         {} frames, GPU p50 {:.2} p95 {:.2} p99 {:.2} max {:.2} ms, over {period:.2} ms: {}; \
         CPU encode p50 {:.2} p95 {:.2} max {:.2} ms; quality {:?}; GPU memory {:.0} MB; {}",
        args[0],
        renderer.light_status(),
        s.frames,
        s.gpu[0],
        s.gpu[1],
        s.gpu[2],
        s.gpu[3],
        s.gpu_over,
        c.interval[0],
        c.interval[1],
        c.interval[3],
        renderer.quality_state(),
        renderer.device().current_allocated_size() as f64 / 1e6,
        if s.gpu_over == 0 { "PASS" } else { "FAIL" },
    );
}
