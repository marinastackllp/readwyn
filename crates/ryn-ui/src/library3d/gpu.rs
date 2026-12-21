//! The renderer of the 3D library inside the window (`docs/engine/render3d.md`, "The flow of a
//! frame in the app").
//!
//! On macOS, the view and the Metal frame encoder of the window share a [`Gpu`]. In its
//! paint, the view takes the next pixel buffer of the ring, stores it with the camera and
//! the moved books of the frame ([`Gpu::pending`]), and paints it with
//! `Window::paint_surface`. Before the window draws the frame, the encoder renders the
//! stored frame into that pixel buffer. The encoder runs while the window state is locked:
//! it never calls into GPUI.
//!
//! On Linux, GPUI has no surface of its own and no frame encoder. In its paint, the view
//! renders the frame into the next target of its own ring ([`Gpu::encode_linux`]) and
//! starts the read of the target; it paints the last frame that the GPU completed as an
//! image ([`Gpu::collect`]). The picture is one to three frames late (`docs/platforms/linux.md`,
//! "The 3D library").

#[cfg(target_os = "macos")]
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
#[cfg(target_os = "macos")]
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
use core_video::pixel_buffer::CVPixelBuffer;
use parking_lot::Mutex;
#[cfg(target_os = "macos")]
use ryn_render3d::PixelBufferRing;
use ryn_render3d::{
    AdaptiveQuality, BookInstance, Camera, Frame, LightStatus, MovedBook, OpenPages, Renderer,
    Scene, Settings, SpineAtlasConfig, SpineFonts, SpineImages, SpineText, Texture,
};
use ryn_scene3d::Light;
use ryn_view::library3d::state;

#[cfg(target_os = "macos")]
pub type Target = CVPixelBuffer;
#[cfg(not(target_os = "macos"))]
pub type Target = ryn_render3d::PixelBuffer;

#[cfg(target_os = "macos")]
type DeviceRef = metal::DeviceRef;
#[cfg(target_os = "macos")]
type CommandBufferRef = metal::CommandBufferRef;
#[cfg(not(target_os = "macos"))]
type DeviceRef = ryn_render3d::Device;

/// The command buffers of a frame for its whole GPU time (docs/engine/render3d.md, "The command
/// buffers of a frame").
#[cfg(target_os = "macos")]
type Span = Option<ryn_render3d::FrameSpan>;
#[cfg(not(target_os = "macos"))]
type Span = ();
#[cfg(not(target_os = "macos"))]
type CommandBufferRef = ryn_render3d::CommandBufferRef;

/// The time of the fade from the light without the bake to the baked light: the renderer
/// mixes the light over 0.5 s, and the exposure follows it.
const LIGHT_FADE: Duration = Duration::from_millis(500);

/// The number of moved books whose cover the renderer keeps: 4, the last moved first. A
/// book that the user takes out again uses the kept cover and does not call the backend
/// (`Gpu::kept`). It is the number of covers that the renderer keeps (`MAX_COVERS` of
/// `ryn_render3d`'s atlas).
pub const KEPT_COVERS: usize = 4;

/// The refresh rate that the adaptive quality (`Renderer::set_adaptive_quality`) follows
/// if the screen of the window does not give its own (`native::refresh_rate`, from
/// `NSScreen.maximumFramesPerSecond` on macOS): 60 Hz.
pub const DEFAULT_REFRESH: f32 = 60.0;

#[derive(Default)]
pub struct Gpu {
    /// A scene that waits for its renderer: the encoder makes the renderer with the
    /// device of the window, and drops the renderer of the scene before.
    pub scene: Option<Scene>,
    pub texts: Option<Vec<SpineText>>,
    pub light: Option<Light>,
    /// The folder of the light cache of the waiting scene (`ryn_scene3d::light_cache::folder`).
    pub cache_dir: Option<PathBuf>,
    pub book_updates: Vec<(u32, BookInstance)>,
    pub open_pages: Vec<(u32, Option<OpenPages>)>,
    pub covers: Vec<(u32, Texture)>,
    /// The books that were moved last with the current renderer, the last one first, and
    /// whether the renderer got a cover image for each. The renderer keeps the covers of
    /// the last [`KEPT_COVERS`] moved books (`Renderer::set_cover`).
    kept: VecDeque<(u32, bool)>,
    pub spines: Option<Arc<dyn SpineImages>>,
    pub refresh_hz: Option<f32>,
    /// The time when the user asked for the scene (the entry, or a new scheme): the start
    /// of the times of the log.
    pub asked: Option<Instant>,
    pub renderer: Option<Renderer>,
    #[cfg(target_os = "macos")]
    ring: Option<PixelBufferRing>,
    #[cfg(not(target_os = "macos"))]
    linux: Linux,
    pub pending: Option<Pending>,
    pub frames: u64,
    pub first_frame: Option<Instant>,
    pub light_settled: bool,
    current_light: Option<Light>,
    current_dir: Option<PathBuf>,
    exposure: Option<(f32, f32, Instant)>,
    hz_sent: Option<f32>,
    opening_logged: bool,
    spines_logged: bool,
    pub accent: [f32; 3],
    accent_sent: Option<[f32; 3]>,
    /// The error of a renderer that cannot draw the scene: no GPU (on Linux, no Vulkan
    /// device), no renderer, no target, or a frame that did not encode. The view reads it
    /// at each render and shows the state "failed"
    /// (`Library3dView::follow_renderer`). An error after which the renderer still draws
    /// (the spine titles, the books changed in place) only goes to the log. A frame that
    /// does not encode gives the error only after [`state::FAILED_FRAMES`] in a row
    /// (`Gpu::frame_failed`).
    pub error: Option<String>,
    /// The frames that did not encode, in a row.
    frame_errors: state::FrameErrors,
    pub times: Option<FrameTimes>,
    pub snapshot: Option<PathBuf>,
}

pub struct Pending {
    pub buffer: Target,
    pub camera: Camera,
    pub moved: Vec<MovedBook>,
    pub state: &'static str,
}

#[derive(Default)]
pub struct FrameTimes {
    last: Option<Instant>,
    /// The time since the frame before, in milliseconds.
    pub intervals: Vec<f64>,
    pub states: Vec<&'static str>,
    /// The CPU time of the encoder in each frame (`Renderer::encode_frame`), in
    /// milliseconds.
    pub encode: Vec<f64>,
    /// The GPU time of the 3D frame of each frame (by its index), in milliseconds. The
    /// GPU gives it when the frame is done.
    pub gpu: Arc<Mutex<Vec<(usize, f64)>>>,
    pub size: (u32, u32),
    pub gpu_memory: u64,
}

impl FrameTimes {
    /// The GPU time of each frame, in the order of the intervals (0 if the GPU has not
    /// given it yet).
    pub fn gpu_times(&self) -> Vec<f64> {
        let mut out = vec![0.0; self.intervals.len()];
        for &(i, ms) in self.gpu.lock().iter() {
            if let Some(slot) = out.get_mut(i) {
                *slot = ms;
            }
        }
        out
    }

    #[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
    fn frame(
        &mut self,
        device: &DeviceRef,
        command_buffer: &CommandBufferRef,
        span: Span,
        state: &'static str,
        size: (u32, u32),
        encode: f64,
    ) {
        let now = Instant::now();
        if let Some(last) = self.last {
            let index = self.intervals.len();
            self.intervals
                .push(now.duration_since(last).as_secs_f64() * 1000.0);
            self.states.push(state);
            self.encode.push(encode);
            let sink = self.gpu.clone();
            #[cfg(target_os = "macos")]
            {
                let handler = block::ConcreteBlock::new(move |cb: &metal::CommandBufferRef| {
                    let ms = span
                        .as_ref()
                        .map_or_else(|| gpu_time_ms(cb), |s| s.gpu_ms(cb));
                    sink.lock().push((index, ms));
                })
                .copy();
                command_buffer.add_completed_handler(&handler);
            }
            // On Linux the time runs from the submission to the completion: it also counts
            // the waits of the queue (docs/engine/render3d.md, "Linux").
            #[cfg(not(target_os = "macos"))]
            command_buffer.add_completed_handler(move |ms| {
                sink.lock().push((index, ms));
            });
        }
        self.last = Some(now);
        self.size = size;
        self.gpu_memory = device.current_allocated_size();
    }
}

/// A pixel buffer that the completion handler of a command buffer reads on another thread.
#[cfg(target_os = "macos")]
struct SendBuffer(CVPixelBuffer);

// SAFETY: a CVPixelBuffer is a reference-counted Core Foundation object; the handler only
// reads its pixels after the GPU wrote them.
#[cfg(target_os = "macos")]
unsafe impl Send for SendBuffer {}

#[cfg(target_os = "macos")]
fn save_when_done(command_buffer: &metal::CommandBufferRef, buffer: CVPixelBuffer, path: PathBuf) {
    let buffer = Mutex::new(Some(SendBuffer(buffer)));
    let handler = block::ConcreteBlock::new(move |_: &metal::CommandBufferRef| {
        let Some(SendBuffer(buffer)) = buffer.lock().take() else {
            return;
        };
        use core_video::pixel_buffer::kCVPixelBufferLock_ReadOnly;
        if buffer.lock_base_address(kCVPixelBufferLock_ReadOnly) != 0 {
            return;
        }
        let (w, h, row) = (
            buffer.get_width(),
            buffer.get_height(),
            buffer.get_bytes_per_row(),
        );
        let base = unsafe { buffer.get_base_address() } as *const u8;
        let mut bgra = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            let line = unsafe { std::slice::from_raw_parts(base.add(y * row), w * 4) };
            bgra.extend_from_slice(line);
        }
        buffer.unlock_base_address(kCVPixelBufferLock_ReadOnly);
        // The PNG is made on its own thread: the completion handlers of Metal run one
        // after another, and a slow one delays the frames after it (a snapshot took
        // 90 ms in the VM, and the run counted a missed frame).
        save_png(bgra, w as u32, h as u32, path.clone());
    })
    .copy();
    command_buffer.add_completed_handler(&handler);
}

fn save_png(bgra: Vec<u8>, width: u32, height: u32, path: PathBuf) {
    std::thread::spawn(move || {
        let rgba = bgra
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|px| [px[2], px[1], px[0], 255])
            .collect();
        let image = ryn_render3d::Image {
            width,
            height,
            rgba,
        };
        match image.save_png(&path) {
            Ok(()) => eprintln!("3D run: snapshot {}", path.display()),
            Err(e) => eprintln!("3D run: snapshot {}: {e}", path.display()),
        }
    });
}

#[cfg(target_os = "macos")]
fn gpu_time_ms(command_buffer: &metal::CommandBufferRef) -> f64 {
    use objc::{msg_send, sel, sel_impl};
    let start: f64 = unsafe { msg_send![command_buffer, GPUStartTime] };
    let end: f64 = unsafe { msg_send![command_buffer, GPUEndTime] };
    (end - start) * 1000.0
}

pub(crate) fn fonts() -> SpineFonts {
    let data = |name: &str| crate::fonts::data(name).map(Arc::from);
    SpineFonts {
        serif: data("Literata-SemiBold"),
        serif_bold: data("Literata-Bold"),
        serif_regular: data("Literata-Regular"),
        sans: data("Geist-SemiBold"),
    }
}

impl Gpu {
    #[cfg(target_os = "macos")]
    pub fn next_buffer(&mut self, width: u32, height: u32) -> Option<CVPixelBuffer> {
        if self
            .ring
            .as_ref()
            .is_none_or(|r| r.width() != width || r.height() != height)
        {
            self.ring = PixelBufferRing::new(width, height).ok();
        }
        Some(self.ring.as_mut()?.next_buffer().clone())
    }

    pub fn note_moved(&mut self, book: u32) {
        if self.kept.front().is_some_and(|&(b, _)| b == book) {
            return;
        }
        let given = match self.kept.iter().position(|&(b, _)| b == book) {
            Some(i) => self.kept.remove(i).is_some_and(|(_, given)| given),
            None => false,
        };
        self.kept.push_front((book, given));
        self.kept.truncate(KEPT_COVERS);
    }

    pub fn give_cover(&mut self, book: u32, image: Texture) {
        self.note_moved(book);
        if let Some(kept) = self.kept.iter_mut().find(|(b, _)| *b == book) {
            kept.1 = true;
        }
        self.covers.push((book, image));
    }

    pub fn has_cover(&self, book: u32) -> bool {
        self.covers.iter().any(|(b, _)| *b == book)
            || self.kept.iter().any(|&(b, given)| b == book && given)
            || self
                .renderer
                .as_ref()
                .is_some_and(|r| r.has_cover_image(book))
    }

    /// True when the light of the renderer is ready (or failed, or off) and its exposure
    /// fade is over: the frames from now on are the frames of a visit.
    /// True while the renderer has work for the next frames (`state::Motion::renderer`):
    /// a scene that waits for its renderer, the bake of the light and its fade, the books,
    /// the pages, and the covers that wait for a frame, the titles of the spines, a frame
    /// to draw again after an error, and on Linux the frames in work.
    pub fn busy(&self) -> bool {
        let waits = self.scene.is_some()
            || !self.book_updates.is_empty()
            || !self.open_pages.is_empty()
            || !self.covers.is_empty()
            || self.retries_frame();
        let renderer = self
            .renderer
            .as_ref()
            .is_some_and(|r| !self.light_settled || self.exposure.is_some() || r.spines_busy());
        #[cfg(not(target_os = "macos"))]
        let waits = waits || self.in_work();
        waits || renderer
    }

    pub fn steady(&self) -> bool {
        self.renderer.is_some() && self.light_settled && self.exposure.is_none()
    }

    pub fn opening_ends(&mut self) -> bool {
        let since = self.first_frame.map(|t| t.elapsed());
        let ends = state::opening_ends(self.frames, self.light_settled, since);
        if ends && !self.opening_logged {
            self.opening_logged = true;
            let light = self.renderer.as_ref().map(Renderer::light_status);
            eprintln!(
                "3D library: the scene shows {} ms after the request; light {light:?}",
                ms(self.asked),
            );
        }
        ends
    }

    fn make_renderer(&mut self, device: &DeviceRef, scene: Scene) {
        self.renderer = None;
        self.frames = 0;
        self.first_frame = None;
        self.light_settled = false;
        self.exposure = None;
        self.hz_sent = None;
        self.opening_logged = false;
        self.spines_logged = false;
        self.accent_sent = None;
        self.current_light = self.light.take();
        self.kept.clear();
        self.current_dir = self.cache_dir.take();
        let start = Instant::now();
        let settings = Settings {
            exposure: ryn_scene3d::exposure(self.current_light.unwrap_or(Light::Day), None),
            ..ryn_scene3d::settings(self.current_light.unwrap_or(Light::Day))
        };
        match Renderer::new(device, &scene, settings) {
            Ok(mut renderer) => {
                if let Some(texts) = self.texts.take()
                    && let Err(e) =
                        renderer.set_spine_texts(texts, fonts(), SpineAtlasConfig::default())
                {
                    // The scene shows without the spine titles.
                    eprintln!("3D library: the spine titles: {e}");
                }
                renderer.set_spine_images(self.spines.clone());
                // The bake starts with the first frame (docs/engine/render3d.md, "Baked light").
                renderer.set_light_bake(ryn_scene3d::light_bake(
                    self.current_light.unwrap_or(Light::Day),
                    self.current_dir.clone(),
                ));
                eprintln!(
                    "3D library: renderer of {} books in {:.0} ms ({} ms after the request)",
                    scene.books.len(),
                    start.elapsed().as_secs_f64() * 1000.0,
                    ms(self.asked),
                );
                self.renderer = Some(renderer);
            }
            // Not UI text: the error goes to the log (`follow_renderer`).
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    /// Follows the bake: when the light is ready, it logs the times, starts the exposure
    /// fade, removes old cache files, and turns on the adaptive quality. The frames while
    /// the light bakes share the GPU with the bake and are no measure of the frames to
    /// come; the frames of the fade are, and the quality settles during the fade, before
    /// the user walks.
    fn follow_light(&mut self) {
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };
        if !self.light_settled {
            let status = renderer.light_status();
            if matches!(status, LightStatus::Baking { .. }) {
                return;
            }
            self.light_settled = true;
            let light = self.current_light.unwrap_or(Light::Day);
            let level = renderer.light_level();
            let to = ryn_scene3d::exposure(light, level);
            let from = renderer.settings().exposure;
            self.exposure = Some((from, to, Instant::now()));
            eprintln!(
                "3D library: first lit frame {} ms after the request ({status:?}); level \
                 {level:?}, exposure {to:.2}",
                ms(self.asked),
            );
            if let Some(dir) = self.current_dir.clone() {
                // The cache file of this scene is the newest (written now) or one of the
                // kept files (read now).
                std::thread::spawn(move || {
                    ryn_scene3d::light_cache::prune(&dir, ryn_scene3d::light_cache::KEEP)
                });
            }
        }
        let hz = self.refresh_hz.unwrap_or(DEFAULT_REFRESH);
        if self.hz_sent != Some(hz) {
            renderer.set_adaptive_quality(Some(AdaptiveQuality::for_refresh_rate(hz)));
            self.hz_sent = Some(hz);
            eprintln!("3D library: adaptive quality for {hz} Hz");
        }
        if let Some((from, to, start)) = self.exposure {
            let t = (start.elapsed().as_secs_f32() / LIGHT_FADE.as_secs_f32()).min(1.0);
            let k = t * t * (3.0 - 2.0 * t);
            renderer.set_settings(Settings {
                exposure: from + (to - from) * k,
                ..renderer.settings()
            });
            if t >= 1.0 {
                self.exposure = None;
            }
        }
    }

    pub fn encode(&mut self, device: &DeviceRef, command_buffer: &CommandBufferRef) {
        if let Some(scene) = self.scene.take() {
            self.make_renderer(device, scene);
        }
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };
        if !self.book_updates.is_empty() {
            let updates = std::mem::take(&mut self.book_updates);
            match renderer.update_books(&updates) {
                Ok(()) => eprintln!("3D library: {} books changed in place", updates.len()),
                // The scene shows the books as they were.
                Err(e) => eprintln!("3D library: the books changed in place: {e}"),
            }
        }
        for (book, pages) in self.open_pages.drain(..) {
            renderer.set_open_pages(book, pages);
        }
        for (book, image) in self.covers.drain(..) {
            renderer.set_cover(book, Some(image));
        }
        let Some(pending) = self.pending.take() else {
            return;
        };
        if self.accent_sent != Some(self.accent) {
            renderer.set_accent(self.accent);
            self.accent_sent = Some(self.accent);
        }
        let frame = Frame {
            camera: pending.camera,
            moved_books: &pending.moved,
        };
        let started = Instant::now();
        let encoded = renderer.encode_frame(command_buffer, &pending.buffer, &frame);
        let encode_ms = started.elapsed().as_secs_f64() * 1000.0;
        let encoded_ok = encoded.is_ok();
        match encoded {
            Ok(_) => {
                self.frames += 1;
                #[cfg(not(target_os = "macos"))]
                {
                    self.linux.encoded = true;
                }
                self.first_frame.get_or_insert_with(Instant::now);
                if !self.spines_logged {
                    let status = renderer.spine_status();
                    if status.wanted > 0 && !renderer.spines_busy() {
                        self.spines_logged = true;
                        eprintln!(
                            "3D library: the near spines show {} ms after the request: {} spines, {} images",
                            ms(self.asked),
                            status.shown,
                            status.images_uploaded,
                        );
                    }
                }
                if let Some(path) = self.snapshot.take() {
                    #[cfg(target_os = "macos")]
                    save_when_done(command_buffer, pending.buffer.clone(), path);
                    // On Linux the read of the target gives the pixels (`Gpu::collect`).
                    #[cfg(not(target_os = "macos"))]
                    {
                        self.linux.snapshot = Some(path);
                    }
                }
                if let Some(times) = self.times.as_mut() {
                    let size = (
                        pending.buffer.get_width() as u32,
                        pending.buffer.get_height() as u32,
                    );
                    #[cfg(target_os = "macos")]
                    let span = renderer.frame_span();
                    #[cfg(not(target_os = "macos"))]
                    let span = ();
                    times.frame(device, command_buffer, span, pending.state, size, encode_ms);
                }
            }
            // Not UI text: the error goes to the log (`frame_failed`).
            Err(e) => self.frame_failed(e.to_string()),
        }
        if encoded_ok {
            self.frame_errors.drawn();
        }
        self.follow_light();
    }

    /// A frame did not encode. The error goes to the log, and the view draws the next
    /// frame again. After [`state::FAILED_FRAMES`] in a row, the renderer has failed: the
    /// view shows the state "failed" (`Gpu::error`).
    pub fn frame_failed(&mut self, error: String) {
        // Not UI text: a line of the log.
        eprintln!("3D library: a frame did not encode: {error}");
        if self.frame_errors.failed() {
            self.error = Some(error);
        }
    }

    /// True after a frame that did not encode: the view asks for the next frame.
    pub fn retries_frame(&self) -> bool {
        self.frame_errors.retries()
    }
}

fn ms(t: Option<Instant>) -> u128 {
    t.map_or(0, |t| t.elapsed().as_millis())
}

#[cfg(target_os = "macos")]
pub fn encoder(gpu: Rc<RefCell<Gpu>>) -> gpui::MetalFrameEncoder {
    Box::new(move |device, command_buffer| {
        if let Ok(mut gpu) = gpu.try_borrow_mut() {
            gpu.encode(device, command_buffer);
        }
    })
}

#[cfg(not(target_os = "macos"))]
#[derive(Default)]
struct Linux {
    device: Option<ryn_render3d::Device>,
    queue: Option<ryn_render3d::CommandQueue>,
    targets: Vec<ryn_render3d::PixelBuffer>,
    size: (u32, u32),
    next: usize,
    reads: std::collections::VecDeque<(usize, Option<PathBuf>)>,
    snapshot: Option<PathBuf>,
    encoded: bool,
    shown: Option<Arc<gpui::RenderImage>>,
}

/// The targets of the ring of Linux: the encoder renders into one while the GPU draws or
/// reads the two others.
#[cfg(not(target_os = "macos"))]
const TARGETS: usize = 3;

#[cfg(not(target_os = "macos"))]
impl Gpu {
    /// The next target for a view of `width` × `height` device pixels, or `None` while
    /// every target has a frame in work: the encoder then skips the frame, so that the
    /// frames do not pile up on a slow GPU. A new size makes new targets.
    pub fn next_buffer(&mut self, width: u32, height: u32) -> Option<Target> {
        let l = &mut self.linux;
        if l.size != (width, height) || l.targets.is_empty() {
            l.targets = (0..TARGETS)
                .map(|_| ryn_render3d::new_pixel_buffer(width, height))
                .collect::<Result<_, _>>()
                // Not UI text: the error goes to the log (`follow_renderer`).
                .map_err(|e| self.error = Some(e.to_string()))
                .ok()?;
            l.size = (width, height);
            l.next = 0;
            l.reads.clear();
        }
        if l.reads.len() >= TARGETS || l.targets[l.next].reading() {
            return None;
        }
        Some(l.targets[l.next].clone())
    }

    pub fn encode_linux(&mut self) {
        if self.pending.is_none() {
            return;
        }
        if self.linux.device.is_none() {
            match ryn_render3d::Device::system_default() {
                Some(device) => {
                    self.linux.queue = Some(device.new_command_queue());
                    self.linux.device = Some(device);
                }
                None => {
                    // Not UI text: an error for developers.
                    self.error = Some("no Vulkan GPU".into());
                    self.pending = None;
                    return;
                }
            }
        }
        let (Some(device), Some(queue)) = (self.linux.device.take(), self.linux.queue.take())
        else {
            return;
        };
        let target = self.linux.next;
        let command_buffer = queue.new_command_buffer();
        self.linux.encoded = false;
        self.encode(&device, command_buffer);
        if self.linux.encoded {
            command_buffer.commit();
            self.linux.targets[target].read_async();
            let snapshot = self.linux.snapshot.take();
            self.linux.reads.push_back((target, snapshot));
            self.linux.next = (target + 1) % TARGETS;
        }
        self.linux.device = Some(device);
        self.linux.queue = Some(queue);
    }

    /// Takes the frames that the GPU completed, in their order: the last one becomes the
    /// picture that shows. A snapshot of a recorded run saves its frame. The picture before
    /// goes from the sprite atlas of `window`.
    pub fn collect(&mut self, window: &mut gpui::Window) {
        while let Some(&(index, _)) = self.linux.reads.front() {
            let Some(target) = self.linux.targets.get(index) else {
                self.linux.reads.clear();
                break;
            };
            let (w, h) = (target.get_width() as u32, target.get_height() as u32);
            match target.take_bgra() {
                Some(bgra) => {
                    let (_, snapshot) = self.linux.reads.pop_front().unwrap_or_default();
                    if let Some(path) = snapshot {
                        save_png(bgra.clone(), w, h, path);
                    }
                    // GPUI keeps the pixels of an image as BGRA.
                    let Some(buffer) = image::RgbaImage::from_raw(w, h, bgra) else {
                        continue;
                    };
                    let picture = Arc::new(gpui::RenderImage::new(smallvec::smallvec![
                        image::Frame::new(buffer)
                    ]));
                    if let Some(old) = self.linux.shown.replace(picture) {
                        window.drop_image(old).ok();
                    }
                }
                None if target.reading() => break,
                None => {
                    self.linux.reads.pop_front();
                }
            }
        }
    }

    pub fn shown(&self) -> Option<Arc<gpui::RenderImage>> {
        self.linux.shown.clone()
    }

    pub fn in_work(&self) -> bool {
        !self.linux.reads.is_empty()
    }
}

#[cfg(test)]
#[path = "gpu_tests.rs"]
mod tests;
