//! A GPUI window that shows a small 3D room drawn by `ryn-render3d`, under a GPUI text
//! label (docs/engine/render3d.md, "The GPUI frame hook").
//!
//! Each frame, the view paints the next pixel buffer of a ring with
//! `Window::paint_surface` and asks for the next animation frame. The Metal frame encoder of
//! the window renders the scene into that pixel buffer, in the same command queue and
//! before GPUI's own pass. The encoder logs the time between frames.
//!
//! The window opens only with `RENDER3D_DEMO_WINDOW=1`, so that a run on the host by
//! mistake opens nothing: the window runs only in the VM (docs/platforms/vm-macos.md).
//! `RENDER3D_DEMO_SECONDS=N` quits after N seconds and prints the frame times.
//! `RENDER3D_DEMO_SKIP_3D=1` encodes no 3D work: the frame times of GPUI alone.
//! `render3d-demo --offscreen OUT.png` renders the room without a window.
//! `render3d-demo --bench W H [BOOKS]` renders frames of W × H without a window, one at a
//! time. Without BOOKS, it renders 120 frames for each of four settings, and prints the GPU
//! time of each setting: p50, p95, max, and the first frame. With BOOKS, the scene is a library
//! of that many books with spine titles (`src/library.rs`), and the camera walks along a
//! shelf.
//! `render3d-demo --bake BOOKS` bakes the light of a library of that many books, day and
//! dusk, and prints the time (`RYN_BAKE_LOG=1` prints the work of the bake,
//! `RENDER3D_CACHE=DIR` uses a cache folder, `RENDER3D_SOFT=1` the software tracer).
//! `render3d-demo --shots DIR` renders a library at 0.3 m, 1 m, and 3 m from its shelves,
//! in daylight and at dusk, into PNG files.

#[cfg(target_os = "macos")]
mod library;

#[cfg(target_os = "macos")]
fn main() {
    demo::run();
}

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
mod demo {
    use std::{
        cell::RefCell,
        rc::Rc,
        time::{Duration, Instant},
    };

    use crate::library::Light;
    use core_video::pixel_buffer::CVPixelBuffer;
    use gpui::{
        App, AppContext, Application, Bounds, Context, IntoElement, ParentElement, Render, Styled,
        Window, WindowBounds, WindowOptions, canvas, div, px, rgba, size,
    };
    use ryn_render3d::{
        AdaptiveQuality, BookInstance, Camera, Environment, Frame, Lamp, LampKind, LightBake,
        LightStatus, Material, Mesh, PixelBufferRing, Renderer, Scene, Settings, SpineAtlasConfig,
        SpineFonts, Sun, SunShadow,
    };

    #[derive(Default)]
    struct Shared {
        scene: Scene,
        renderer: Option<Renderer>,
        ring: Option<PixelBufferRing>,
        pending: Option<(CVPixelBuffer, Camera)>,
        frames: Vec<Instant>,
        encode_ms: Vec<f64>,
        gpu_ms: std::sync::Arc<std::sync::Mutex<Vec<f64>>>,
        error: Option<String>,
    }

    struct Demo {
        shared: Rc<RefCell<Shared>>,
        start: Instant,
        label: String,
        last_label: Instant,
    }

    pub fn run() {
        let args: Vec<String> = std::env::args().collect();
        if let [_, flag, out] = args.as_slice()
            && flag == "--offscreen"
        {
            let mut renderer =
                Renderer::with_default_device(&room(), Settings::default()).expect("renderer");
            let camera = Camera {
                position: [0.0, 1.65, 2.2],
                pitch: -0.08,
                ..Camera::default()
            };
            let image = renderer
                .render_image(
                    &Frame {
                        camera,
                        moved_books: &[],
                    },
                    1280,
                    800,
                )
                .expect("render");
            image.save_png(std::path::Path::new(out)).expect("png");
            let scene = room();
            println!(
                "{:?}; {} books, {} meshes",
                renderer.capabilities(),
                scene.books.len(),
                scene.meshes.len()
            );
            return;
        }
        if let [_, flag, w, h] = args.as_slice()
            && flag == "--bench"
        {
            bench(w.parse().unwrap(), h.parse().unwrap());
            return;
        }
        if let [_, flag, w, h, books] = args.as_slice()
            && flag == "--bench"
        {
            bench_library(
                w.parse().unwrap(),
                h.parse().unwrap(),
                books.parse().unwrap(),
            );
            return;
        }
        if let [_, flag, books] = args.as_slice()
            && flag == "--bake"
        {
            for light in [Light::Day, Light::Dusk] {
                let start = Instant::now();
                let (scene, _) = crate::library::library(books.parse().unwrap(), light);
                let mut renderer =
                    Renderer::with_default_device(&scene, Settings::default()).expect("renderer");
                renderer.set_light_bake(LightBake {
                    cache_dir: std::env::var_os("RENDER3D_CACHE").map(Into::into),
                    hardware_ray_tracing: std::env::var("RENDER3D_SOFT").is_err(),
                    samples: std::env::var("RENDER3D_SAMPLES")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(LightBake::default().samples),
                    ..LightBake::default()
                });
                let status = renderer.wait_for_light();
                println!(
                    "{books} books, {light:?}: {status:?}, {:.0} ms in all",
                    start.elapsed().as_secs_f64() * 1000.0
                );
            }
            return;
        }
        if let [_, flag, dir] = args.as_slice()
            && flag == "--shots"
        {
            shots(std::path::Path::new(dir));
            return;
        }
        if std::env::var("RENDER3D_DEMO_WINDOW").as_deref() != Ok("1") {
            eprintln!(
                "render3d-demo: the window opens only with RENDER3D_DEMO_WINDOW=1 (in the VM)"
            );
            std::process::exit(2);
        }
        let seconds: Option<u64> = std::env::var("RENDER3D_DEMO_SECONDS")
            .ok()
            .and_then(|s| s.parse().ok());
        Application::new().run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            cx.open_window(options, |window, cx| {
                let shared = Rc::new(RefCell::new(Shared {
                    scene: room(),
                    ..Shared::default()
                }));
                let hook_shared = shared.clone();
                let skip_3d = std::env::var("RENDER3D_DEMO_SKIP_3D").as_deref() == Ok("1");
                window.set_metal_frame_encoder(Some(Box::new(move |device, command_buffer| {
                    let mut s = hook_shared.borrow_mut();
                    let s = &mut *s;
                    if s.renderer.is_none() && s.error.is_none() {
                        match Renderer::new(device, &s.scene, Settings::default()) {
                            Ok(r) => {
                                eprintln!("render3d: device {:?}", r.capabilities());
                                s.renderer = Some(r);
                            }
                            Err(e) => s.error = Some(e.to_string()),
                        }
                    }
                    let (Some(renderer), Some((buffer, camera))) =
                        (s.renderer.as_mut(), s.pending.take())
                    else {
                        return;
                    };
                    let start = Instant::now();
                    if skip_3d {
                        s.encode_ms.push(0.0);
                        s.frames.push(Instant::now());
                        return;
                    }
                    if let Err(e) = renderer.encode_frame(
                        command_buffer,
                        &buffer,
                        &Frame {
                            camera,
                            moved_books: &[],
                        },
                    ) {
                        s.error = Some(e.to_string());
                    }
                    s.encode_ms.push(start.elapsed().as_secs_f64() * 1000.0);
                    s.frames.push(Instant::now());
                    let gpu_ms = s.gpu_ms.clone();
                    let block = block::ConcreteBlock::new(move |cb: &metal::CommandBufferRef| {
                        gpu_ms.lock().unwrap().push(gpu_time_ms(cb));
                    })
                    .copy();
                    command_buffer.add_completed_handler(&block);
                })));
                cx.new(|cx| {
                    if let Some(seconds) = seconds {
                        cx.spawn(async move |this, cx| {
                            cx.background_executor()
                                .timer(Duration::from_secs(seconds))
                                .await;
                            let _ = this.update(cx, |demo: &mut Demo, cx| {
                                demo.report();
                                cx.quit();
                            });
                        })
                        .detach();
                    }
                    Demo {
                        shared,
                        start: Instant::now(),
                        label: String::new(),
                        last_label: Instant::now(),
                    }
                })
            })
            .unwrap();
            cx.activate(true);
        });
    }

    fn gpu_time_ms(command_buffer: &metal::CommandBufferRef) -> f64 {
        use objc::{msg_send, sel, sel_impl};
        let start: f64 = unsafe { msg_send![command_buffer, GPUStartTime] };
        let end: f64 = unsafe { msg_send![command_buffer, GPUEndTime] };
        (end - start) * 1000.0
    }

    fn bench(width: u32, height: u32) {
        for settings in [
            Settings::default(),
            Settings {
                shadows: ryn_render3d::ShadowQuality::Hard,
                ..Settings::default()
            },
            Settings {
                render_scale: 0.75,
                ..Settings::default()
            },
            Settings {
                msaa_samples: 1,
                ..Settings::default()
            },
        ] {
            let mut renderer = Renderer::with_default_device(&room(), settings).expect("renderer");
            let queue = renderer.device().new_command_queue();
            let mut ring = PixelBufferRing::new(width, height).expect("ring");
            let mut gpu = Vec::new();
            for i in 0..120 {
                let t = i as f32 / 60.0;
                let camera = Camera {
                    position: [1.2 * (t * 0.35).sin(), 1.65, 1.8],
                    yaw: 0.3 * t.sin(),
                    ..Camera::default()
                };
                let command_buffer = queue.new_command_buffer();
                renderer
                    .encode_frame(
                        command_buffer,
                        ring.next_buffer(),
                        &Frame {
                            camera,
                            moved_books: &[],
                        },
                    )
                    .expect("frame");
                command_buffer.commit();
                command_buffer.wait_until_completed();
                gpu.push(gpu_time_ms(command_buffer));
            }
            let first = gpu[0];
            let mut steady = gpu[1..].to_vec();
            steady.sort_by(|a, b| a.partial_cmp(b).unwrap());
            println!(
                "{width} × {height}, scale {}, {}× MSAA, shadows {:?}: GPU p50 {:.2} ms, p95 {:.2} ms, max {:.2} ms; first frame {first:.2} ms",
                settings.render_scale,
                settings.msaa_samples,
                settings.shadows,
                steady[steady.len() / 2],
                steady[steady.len() * 95 / 100],
                steady[steady.len() - 1],
            );
        }
    }

    fn fonts() -> SpineFonts {
        SpineFonts::from_dir(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ryn-ui/assets/fonts"
        )))
    }

    fn library_renderer(books: usize, light: Light, settings: Settings) -> Renderer {
        let (scene, texts) = crate::library::library(books, light);
        let mut renderer = Renderer::with_default_device(&scene, settings).expect("renderer");
        renderer
            .set_spine_texts(texts, fonts(), SpineAtlasConfig::default())
            .expect("spine texts");
        // The terracotta accent of Quire.
        renderer.set_accent([0.55, 0.16, 0.07]);
        renderer
    }

    /// Renders the views of the visual check.
    fn shots(dir: &std::path::Path) {
        std::fs::create_dir_all(dir).expect("folder");
        let x = -0.45 + 0.03;
        let views = [
            (
                "near",
                Camera {
                    position: [x, 1.56, -2.41],
                    pitch: -0.12,
                    ..Camera::default()
                },
                1600,
                1000,
            ),
            (
                "near-5k",
                Camera {
                    position: [x - 0.1, 1.56, -2.41],
                    pitch: -0.12,
                    ..Camera::default()
                },
                2880,
                1800,
            ),
            (
                "1m",
                Camera {
                    position: [x, 1.6, -1.71],
                    pitch: -0.15,
                    ..Camera::default()
                },
                1600,
                1000,
            ),
            (
                "low",
                Camera {
                    position: [x + 0.2, 1.1, -1.9],
                    pitch: -0.35,
                    yaw: 0.1,
                    ..Camera::default()
                },
                1600,
                1000,
            ),
            (
                "3m",
                Camera {
                    position: [-0.4, 1.6, 0.29],
                    pitch: -0.05,
                    ..Camera::default()
                },
                1600,
                1000,
            ),
        ];
        for light in [Light::Day, Light::Dusk] {
            // The sample room has one small window: a higher exposure gives the light of a
            // room with more daylight.
            let settings = Settings {
                exposure: if light == Light::Day { 1.7 } else { 1.2 },
                ..Settings::default()
            };
            let mut renderer = library_renderer(1400, light, settings);
            // Expose as a camera does: for the walls of the room (docs/engine/render3d.md,
            // "Exposure").
            println!("light: {:?}", renderer.wait_for_light());
            if let Some(level) = renderer.light_level() {
                let key = if light == Light::Day { 0.55 } else { 0.2 };
                renderer.set_settings(Settings {
                    exposure: key / level,
                    ..settings
                });
                println!("light level {level:.4}: exposure {:.2}", key / level);
            }
            for (name, camera, w, h) in &views {
                let start = Instant::now();
                let image = renderer
                    .render_image_settled(
                        &Frame {
                            camera: *camera,
                            moved_books: &[],
                        },
                        *w,
                        *h,
                    )
                    .expect("render");
                let path = dir.join(format!(
                    "{name}-{}.png",
                    format!("{light:?}").to_lowercase()
                ));
                image.save_png(&path).expect("png");
                let s = renderer.spine_status();
                println!(
                    "{}: {} titles shown, {} drawn ({:.2} ms each), uploads {:.4} ms each, settled in {:.0} ms",
                    path.display(),
                    s.shown,
                    s.drawn,
                    s.draw_ms / s.drawn.max(1) as f64,
                    s.upload_ms / s.uploaded.max(1) as f64,
                    start.elapsed().as_secs_f64() * 1000.0
                );
            }
        }
    }

    fn walk(i: usize) -> Camera {
        let t = (i % 240) as f32 / 60.0;
        Camera {
            position: [-2.5 + 1.2 * t, 1.6, -1.6],
            yaw: 0.25 * (t * 0.8).sin(),
            pitch: -0.1,
            ..Camera::default()
        }
    }

    fn bench_frame(
        renderer: &mut Renderer,
        queue: &metal::CommandQueue,
        ring: &mut PixelBufferRing,
        i: usize,
    ) -> (f64, f64) {
        let command_buffer = queue.new_command_buffer();
        let c = Instant::now();
        renderer
            .encode_frame(
                command_buffer,
                ring.next_buffer(),
                &Frame {
                    camera: walk(i),
                    moved_books: &[],
                },
            )
            .expect("frame");
        let cpu = c.elapsed().as_secs_f64() * 1000.0;
        command_buffer.commit();
        command_buffer.wait_until_completed();
        (gpu_time_ms(command_buffer), cpu)
    }

    fn percentiles(v: &[f64]) -> String {
        let mut v = v.to_vec();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if v.is_empty() {
            return "no frames".into();
        }
        format!(
            "min {:.2} ms, p10 {:.2} ms, p50 {:.2} ms, p95 {:.2} ms, max {:.2} ms",
            v[0],
            v[v.len() / 10],
            v[v.len() / 2],
            v[v.len() * 95 / 100],
            v[v.len() - 1]
        )
    }

    fn bench_library(width: u32, height: u32, books: usize) {
        {
            let start = Instant::now();
            let mut renderer = library_renderer(books, Light::Day, Settings::default());
            let queue = renderer.device().new_command_queue();
            let mut ring = PixelBufferRing::new(width, height).expect("ring");
            let mut gpu = Vec::new();
            let mut i = 0;
            while matches!(renderer.light_status(), LightStatus::Baking { .. }) {
                gpu.push(bench_frame(&mut renderer, &queue, &mut ring, i).0);
                i += 1;
            }
            let mut after = Vec::new();
            for k in 0..60 {
                after.push(bench_frame(&mut renderer, &queue, &mut ring, i + k).0);
            }
            println!(
                "{books} books, {width} × {height}, while the light bakes ({:?}, {:.0} ms): {} frames, GPU {}; the 60 frames after: GPU {}",
                renderer.light_status(),
                start.elapsed().as_secs_f64() * 1000.0,
                gpu.len(),
                percentiles(&gpu[1.min(gpu.len())..]),
                percentiles(&after),
            );
        }
        for (settings, adaptive) in [
            (Settings::default(), false),
            (
                Settings {
                    render_scale: 0.75,
                    ..Settings::default()
                },
                false,
            ),
            (
                Settings {
                    msaa_samples: 1,
                    ..Settings::default()
                },
                false,
            ),
            (Settings::default(), true),
        ] {
            let start = Instant::now();
            let mut renderer = library_renderer(books, Light::Day, settings);
            let setup = start.elapsed().as_secs_f64() * 1000.0;
            renderer.wait_for_light();
            if adaptive {
                renderer.set_adaptive_quality(Some(AdaptiveQuality::for_refresh_rate(120.0)));
            }
            let queue = renderer.device().new_command_queue();
            let mut ring = PixelBufferRing::new(width, height).expect("ring");
            let mut gpu = Vec::new();
            let mut cpu = Vec::new();
            for i in 0..240 {
                let (g, c) = bench_frame(&mut renderer, &queue, &mut ring, i);
                gpu.push(g);
                cpu.push(c);
            }
            let first = gpu[0];
            let s = renderer.spine_status();
            println!(
                "{books} books, {width} × {height}, scale {}, {}× MSAA{}: GPU {}; first frame {first:.2} ms; encode CPU {}; setup {setup:.0} ms; {} titles drawn ({:.2} ms each on the worker), upload {:.4} ms each",
                settings.render_scale,
                settings.msaa_samples,
                match renderer.quality_state() {
                    Some(q) => format!(", adaptive at 120 Hz (ends at {q:?})"),
                    None => String::new(),
                },
                percentiles(&gpu[1..]),
                percentiles(&cpu[1..]),
                s.drawn,
                s.draw_ms / s.drawn.max(1) as f64,
                s.upload_ms / s.uploaded.max(1) as f64,
            );
        }
    }

    impl Demo {
        fn report(&self) {
            let s = self.shared.borrow();
            let skip = s
                .frames
                .iter()
                .position(|t| t.duration_since(self.start) > Duration::from_secs(1))
                .unwrap_or(0);
            let frames = &s.frames[skip..];
            let mut intervals: Vec<f64> = frames
                .windows(2)
                .map(|w| (w[1] - w[0]).as_secs_f64() * 1000.0)
                .collect();
            let mut encode: Vec<f64> = s.encode_ms[skip..].to_vec();
            let mut gpu: Vec<f64> = s
                .gpu_ms
                .lock()
                .unwrap()
                .iter()
                .skip(skip)
                .copied()
                .collect();
            gpu.sort_by(|a, b| a.partial_cmp(b).unwrap());
            if !gpu.is_empty() {
                println!(
                    "render3d-demo: 3D command buffer on the GPU: p50 {:.2} ms, p95 {:.2} ms, max {:.2} ms",
                    gpu[gpu.len() / 2],
                    gpu[gpu.len() * 95 / 100],
                    gpu[gpu.len() - 1]
                );
            }
            if intervals.is_empty() {
                println!("render3d-demo: no frames; error {:?}", s.error);
                return;
            }
            intervals.sort_by(|a, b| a.partial_cmp(b).unwrap());
            encode.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mean = intervals.iter().sum::<f64>() / intervals.len() as f64;
            let pct = |v: &[f64], p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
            let long = intervals
                .iter()
                .filter(|&&i| i > 1.5 * pct(&intervals, 0.5))
                .count();
            println!(
                "render3d-demo: {} frames; interval mean {mean:.2} ms ({:.1} fps), p50 {:.2}, p95 {:.2}, p99 {:.2}, max {:.2} ms; {long} intervals over 1.5 × p50; encode CPU p50 {:.3} ms, max {:.3} ms; error {:?}",
                intervals.len() + 1,
                1000.0 / mean,
                pct(&intervals, 0.5),
                pct(&intervals, 0.95),
                pct(&intervals, 0.99),
                intervals[intervals.len() - 1],
                pct(&encode, 0.5),
                encode[encode.len() - 1],
                s.error,
            );
        }
    }

    impl Render for Demo {
        fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            window.request_animation_frame();
            if self.last_label.elapsed() > Duration::from_millis(500) {
                let s = self.shared.borrow();
                let n = s.frames.len();
                if n > 30 {
                    let ms = (s.frames[n - 1] - s.frames[n - 31]).as_secs_f64() * 1000.0 / 30.0;
                    self.label = format!("{:.1} fps · {ms:.2} ms per frame", 1000.0 / ms);
                }
                self.last_label = Instant::now();
            }
            let t = self.start.elapsed().as_secs_f32();
            let shared = self.shared.clone();
            div()
                .size_full()
                .relative()
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let scale = window.scale_factor();
                            let w = (f32::from(bounds.size.width) * scale).round() as u32;
                            let h = (f32::from(bounds.size.height) * scale).round() as u32;
                            if w == 0 || h == 0 {
                                return;
                            }
                            let mut s = shared.borrow_mut();
                            if s.ring
                                .as_ref()
                                .is_none_or(|r| r.width() != w || r.height() != h)
                            {
                                s.ring = PixelBufferRing::new(w, h).ok();
                            }
                            let Some(ring) = s.ring.as_mut() else { return };
                            let buffer = ring.next_buffer().clone();
                            let camera = Camera {
                                position: [
                                    1.2 * (t * 0.35).sin(),
                                    1.65,
                                    1.6 + 0.6 * (t * 0.23).cos(),
                                ],
                                yaw: 0.35 * (t * 0.3).sin(),
                                pitch: -0.08 + 0.05 * (t * 0.5).sin(),
                                fov_y: 55f32.to_radians(),
                                ..Camera::default()
                            };
                            s.pending = Some((buffer.clone(), camera));
                            window.paint_surface(bounds, buffer);
                        },
                    )
                    .size_full(),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(48.0))
                        .left(px(24.0))
                        .px(px(14.0))
                        .py(px(8.0))
                        .rounded(px(8.0))
                        .bg(rgba(0x1c1a17cc))
                        .text_color(rgba(0xf4efe6ff))
                        .text_size(px(18.0))
                        .child(format!("GPUI text over the 3D library  {}", self.label)),
                )
        }
    }

    fn hash(i: u32, salt: u32) -> f32 {
        let mut x = i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
        x ^= x >> 15;
        x = x.wrapping_mul(0x2C1B_3C6D);
        x ^= x >> 12;
        (x & 0xFFFF) as f32 / 65535.0
    }

    fn room() -> Scene {
        let (floor, plaster, birch, ceiling) = (0, 1, 2, 3);
        let materials = vec![
            Material {
                base_color: [0.42, 0.27, 0.15],
                roughness: 0.55,
                ..Material::default()
            },
            Material {
                base_color: [0.80, 0.78, 0.73],
                roughness: 0.95,
                ..Material::default()
            },
            Material {
                base_color: [0.72, 0.58, 0.40],
                roughness: 0.6,
                ..Material::default()
            },
            Material {
                base_color: [0.88, 0.88, 0.86],
                roughness: 0.95,
                ..Material::default()
            },
        ];
        // The walls and the ceiling are 10 cm thick, so that no light leaks at their edges.
        let mut meshes = vec![
            Mesh::quad([-3.0, 0.0, 3.0], [6.0, 0.0, 0.0], [0.0, 0.0, -6.0], floor),
            Mesh::cuboid([0.0, 3.05, 0.0], [6.2, 0.1, 6.2], ceiling),
        ];
        let mut walls = Mesh::cuboid([0.0, 1.5, -3.05], [6.2, 3.2, 0.1], plaster);
        walls.append(&Mesh::cuboid([3.05, 1.5, 0.0], [0.1, 3.2, 6.2], plaster));
        walls.append(&Mesh::cuboid([0.0, 1.5, 3.05], [6.2, 3.2, 0.1], plaster));
        walls.append(&Mesh::cuboid([-3.05, 1.5, 2.05], [0.1, 3.2, 2.1], plaster));
        walls.append(&Mesh::cuboid([-3.05, 1.5, -2.05], [0.1, 3.2, 2.1], plaster));
        walls.append(&Mesh::cuboid([-3.05, 0.45, 0.0], [0.1, 0.9, 2.0], plaster));
        walls.append(&Mesh::cuboid([-3.05, 2.75, 0.0], [0.1, 0.7, 2.0], plaster));
        meshes.push(walls);

        let mut wood = Mesh {
            material: birch,
            ..Mesh::default()
        };
        let mut books = Vec::new();
        let shelf_ys: Vec<f32> = (0..7).map(|k| 0.08 + k as f32 * 0.34).collect();
        for bay in 0..3 {
            let x0 = -1.35 + bay as f32 * 0.9;
            for side in [x0, x0 + 0.9] {
                wood.append(&Mesh::cuboid([side, 1.1, -2.85], [0.02, 2.2, 0.3], birch));
            }
            for &y in &shelf_ys {
                wood.append(&Mesh::cuboid(
                    [x0 + 0.45, y, -2.85],
                    [0.88, 0.02, 0.3],
                    birch,
                ));
                let mut x = x0 + 0.02;
                let end = x0 + 0.02 + 0.86 * 0.86;
                let mut i = books.len() as u32;
                while x < end {
                    let thick = 0.018 + 0.03 * hash(i, 1);
                    let height = 0.19 + 0.09 * hash(i, 2);
                    let depth = 0.14 + 0.06 * hash(i, 3);
                    let hue = hash(i, 4);
                    let color = palette(hue, 0.6 + 0.4 * hash(i, 5));
                    books.push(BookInstance {
                        position: [
                            x + thick / 2.0,
                            y + 0.01 + height / 2.0,
                            -2.99 + 0.0 + depth / 2.0 + 0.0,
                        ],
                        size: [thick, height, depth],
                        color,
                        roughness: 0.5 + 0.3 * hash(i, 6),
                        occlusion: 0.8,
                        ..BookInstance::default()
                    });
                    x += thick + 0.001;
                    i += 1;
                }
            }
        }
        meshes.push(wood);

        Scene {
            meshes,
            materials,
            books,
            sun: Some(Sun {
                direction: [-1.0, 0.75, 0.35],
                color: [1.0, 0.95, 0.88],
                intensity: 6.0,
                shadow: Some(SunShadow {
                    center: [0.0, 1.5, 0.0],
                    radius: 5.0,
                    map_size: 2048,
                }),
            }),
            lamps: vec![Lamp {
                position: [1.6, 2.0, -2.0],
                color: [1.0, 0.75, 0.5],
                intensity: 1.2,
                range: 4.0,
                kind: LampKind::Point,
            }],
            environment: Environment {
                probe: Some([0.0, 1.5, 0.0]),
                intensity: 1.0,
                ambient: [0.04, 0.045, 0.05],
                size: 128,
            },
            background: [0.55, 0.75, 1.1],
            ..Scene::default()
        }
    }

    fn palette(hue: f32, value: f32) -> [f32; 3] {
        let colors = [
            [0.30, 0.05, 0.04],
            [0.06, 0.16, 0.10],
            [0.05, 0.08, 0.22],
            [0.45, 0.30, 0.08],
            [0.20, 0.19, 0.17],
            [0.55, 0.50, 0.42],
        ];
        let c = colors[((hue * colors.len() as f32) as usize).min(colors.len() - 1)];
        c.map(|v| v * value)
    }
}
