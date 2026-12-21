//! Measures Readwyn with one test library, for `docs/engine/performance-targets.md`.
//!
//! Usage: `perf HOME LIBRARY OUT`. HOME holds the test libraries that
//! `tools/make-library` made. The binary starts as the app starts, with LIBRARY as the
//! library that shows first, and measures:
//!
//! - the cold start: from the process start to the end of the first frame that draws the
//!   library's books;
//! - each screen switch, filter, sort, status tab, find, and library switch: from the call
//!   to the end of the first frame that draws its result (the frame's draw and present,
//!   [`Driver::timed`]);
//! - the frame times while the grid and the list scroll and while the reader turns pages:
//!   GPUI's own measure of each frame (`ZED_MEASUREMENTS`), its draw and its present;
//! - the CPU use while idle on each screen, while scrolling, and while turning pages;
//! - the resident memory (RSS) on each screen, after the first and the third visit of
//!   every screen, and at its peak.
//!
//! It writes the results to OUT as JSON. With OUT `-`, it stops after the cold start: a
//! warm-up run. `tools/perf-table` (`ryn-perf-table`) makes the table of
//! `docs/engine/performance.md` from the results of each library.
//!
//! The binary opens a window. It runs only in the VM, through `tools/readwyn-vm perf`.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use gpui::{
    App, AppContext, AsyncApp, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    WindowHandle, canvas, div,
};
use ryn_api::calls::*;
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::{BookTab, FacetKind, Layout, Screen, status_tabs};

mod sys {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    fn usage() -> libc::rusage_info_v2 {
        let mut info: libc::rusage_info_v2 = unsafe { std::mem::zeroed() };
        let status = unsafe {
            libc::proc_pid_rusage(
                libc::getpid(),
                libc::RUSAGE_INFO_V2,
                &mut info as *mut _ as *mut libc::rusage_info_t,
            )
        };
        assert_eq!(status, 0, "proc_pid_rusage");
        info
    }

    /// The resident memory of the process (RSS).
    pub fn rss() -> u64 {
        usage().ri_resident_size
    }

    /// The memory footprint in bytes, as Activity Monitor shows it.
    pub fn footprint() -> u64 {
        usage().ri_phys_footprint
    }

    pub fn peak_rss() -> u64 {
        let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
        unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
        // macOS gives bytes.
        usage.ru_maxrss as u64
    }

    /// The CPU time of the process: user and system, all threads (`ryn_test_rules::cpu`).
    pub fn cpu() -> Duration {
        ryn_test_rules::cpu::process_cpu_time()
    }

    pub fn process_start() -> SystemTime {
        let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
        let got = unsafe {
            libc::proc_pidinfo(
                libc::getpid(),
                libc::PROC_PIDTBSDINFO,
                0,
                &mut info as *mut _ as *mut libc::c_void,
                size,
            )
        };
        assert_eq!(got, size, "proc_pidinfo");
        UNIX_EPOCH + Duration::new(info.pbi_start_tvsec, info.pbi_start_tvusec as u32 * 1000)
    }
}

// GPUI's frame measure: with ZED_MEASUREMENTS=1, GPUI writes "frame duration: <time>"
// to stderr after the draw and the present of each frame. A thread reads stderr through
// a pipe, keeps those lines with the time they arrived, and passes every other line on.

#[derive(Clone, Copy, Debug)]
struct FrameSample {
    end: Instant,
    duration: Duration,
}

/// GPUI's measure of each frame: its draw and its present. A frame time of the table is
/// this time less the drawable wait ([`WAITS`]) that ended inside the frame
/// (`frame_stats`). The table also shows the frame time with the wait.
static FRAMES: Mutex<Vec<FrameSample>> = Mutex::new(Vec::new());
/// The draw of each frame, without its present: from the start of the root view's render
/// to the end of the paint.
static DRAWS: Mutex<Vec<FrameSample>> = Mutex::new(Vec::new());
/// The CPU time of the main thread in each draw: a draw much longer than its CPU time
/// waited, for example because the VM did not run the thread.
static DRAW_CPU: Mutex<Vec<FrameSample>> = Mutex::new(Vec::new());

fn thread_cpu() -> Duration {
    ryn_test_rules::cpu::thread_cpu_time()
}

fn parse_duration(text: &str) -> Option<Duration> {
    let text = text.trim();
    let (number, unit) = text.split_at(text.find(|c: char| c.is_alphabetic() || c == 'µ')?);
    let value: f64 = number.parse().ok()?;
    let seconds = match unit {
        "s" => value,
        "ms" => value / 1e3,
        "µs" | "us" => value / 1e6,
        "ns" => value / 1e9,
        _ => return None,
    };
    Some(Duration::from_secs_f64(seconds))
}

fn capture_frame_measures() {
    unsafe {
        let mut fds = [0; 2];
        assert_eq!(libc::pipe(fds.as_mut_ptr()), 0);
        let original = libc::dup(2);
        libc::dup2(fds[1], 2);
        libc::close(fds[1]);
        let read = std::fs::File::from_raw_fd(fds[0]);
        let mut out = std::fs::File::from_raw_fd(original);
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(read).lines() {
                let Ok(line) = line else { break };
                if let Some(duration) = line
                    .strip_prefix("frame duration: ")
                    .and_then(parse_duration)
                {
                    FRAMES.lock().unwrap().push(FrameSample {
                        end: Instant::now(),
                        duration,
                    });
                } else {
                    let _ = writeln!(out, "{line}");
                }
            }
        });
    }
}

use std::os::fd::FromRawFd;

/// The waits for a free drawable: the present of a frame waits while the GPU and the
/// window server hold every drawable of the layer. In the VM, the virtual GPU holds them
/// for up to a frame even when the frame has almost nothing to draw. The wait is
/// back-pressure, not work of the app, and it changes from run to run.
static WAITS: Mutex<Vec<FrameSample>> = Mutex::new(Vec::new());

/// Times `-[CAMetalLayer nextDrawable]`, which GPUI calls in the present of each frame.
mod drawable_wait {
    use std::ffi::{c_char, c_void};
    use std::sync::atomic::{AtomicPtr, Ordering};
    use std::time::Instant;

    use super::{FrameSample, WAITS};

    #[link(name = "objc")]
    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> *const c_void;
        fn sel_registerName(name: *const c_char) -> *const c_void;
        fn class_getInstanceMethod(class: *const c_void, sel: *const c_void) -> *mut c_void;
        fn method_setImplementation(method: *mut c_void, imp: *const c_void) -> *const c_void;
    }

    type NextDrawable = extern "C" fn(*mut c_void, *const c_void) -> *mut c_void;

    static ORIGINAL: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

    extern "C" fn next_drawable(layer: *mut c_void, sel: *const c_void) -> *mut c_void {
        let original: NextDrawable =
            unsafe { std::mem::transmute(ORIGINAL.load(Ordering::SeqCst)) };
        let start = Instant::now();
        let drawable = original(layer, sel);
        let end = Instant::now();
        WAITS.lock().unwrap().push(FrameSample {
            end,
            duration: end - start,
        });
        drawable
    }

    pub fn install() {
        unsafe {
            let class = objc_getClass(c"CAMetalLayer".as_ptr());
            assert!(!class.is_null(), "no CAMetalLayer class");
            let method = class_getInstanceMethod(class, sel_registerName(c"nextDrawable".as_ptr()));
            assert!(!method.is_null(), "no nextDrawable method");
            let original = method_setImplementation(method, next_drawable as *const c_void);
            ORIGINAL.store(original as *mut c_void, Ordering::SeqCst);
        }
    }
}

fn frames_between(from: Instant, to: Instant) -> Vec<FrameSample> {
    samples_between(&FRAMES, from, to)
}

fn samples_between(list: &Mutex<Vec<FrameSample>>, from: Instant, to: Instant) -> Vec<FrameSample> {
    list.lock()
        .unwrap()
        .iter()
        .filter(|f| f.end >= from && f.end <= to)
        .copied()
        .collect()
}

/// The app's backend with the library of the test first. `core` is the client of the
/// app with its default setup: the server of this Mac in the process.
struct FirstLibrary {
    core: Arc<ryn_client::Client>,
    first: String,
}

impl ryn_api::PartialBackend for FirstLibrary {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        let mut libraries = self.core.libraries()?;
        libraries.sort_by_key(|l| l.name != self.first);
        Ok(libraries)
    }
    fn create_library(&self, name: &str) -> ApiResult<LibraryInfo> {
        logged("create_library", || self.core.create_library(name))
    }
    fn default_calibre_library(&self) -> PathBuf {
        logged("default_calibre_library", || {
            self.core.default_calibre_library()
        })
    }
    fn import_calibre(&self, source: Option<PathBuf>) -> ApiResult<ImportReport> {
        logged("import_calibre", || self.core.import_calibre(source))
    }
    fn compact(&self, library: &LibraryId) -> ApiResult<CompactReport> {
        logged("compact", || self.core.compact(library))
    }
    fn list_books(&self, library: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        logged("list_books", || self.core.list_books(library, query))
    }
    fn facets(&self, library: &LibraryId) -> ApiResult<Facets> {
        logged("facets", || self.core.facets(library))
    }
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        logged("book", || self.core.book(library, book))
    }
    fn library_3d_cover(&self, library: &LibraryId, book: BookId) -> ApiResult<Option<Vec<u8>>> {
        logged("library_3d_cover", || {
            self.core.library_3d_cover(library, book)
        })
    }
    fn library_3d_spines(
        &self,
        library: &LibraryId,
        books: &[BookId],
    ) -> ApiResult<Vec<Option<Library3dSpine>>> {
        logged("library_3d_spines", || {
            self.core.library_3d_spines(library, books)
        })
    }
    fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        logged("add_books", || self.core.add_books(library, files))
    }
    fn convert_library(&self, library: &LibraryId) -> ApiResult<ConversionReport> {
        logged("convert_library", || self.core.convert_library(library))
    }
    fn remove_book(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        logged("remove_book", || self.core.remove_book(library, book))
    }
    fn book_file(&self, library: &LibraryId, book: BookId) -> ApiResult<PathBuf> {
        logged("book_file", || self.core.book_file(library, book))
    }
    fn set_status(
        &self,
        library: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        logged("set_status", || self.core.set_status(library, book, status))
    }
    fn set_shelf(&self, library: &LibraryId, book: BookId, shelf: &str, on: bool) -> ApiResult<()> {
        logged("set_shelf", || {
            self.core.set_shelf(library, book, shelf, on)
        })
    }
    fn set_rating(&self, library: &LibraryId, book: BookId, rating: Option<u8>) -> ApiResult<()> {
        logged("set_rating", || self.core.set_rating(library, book, rating))
    }
    fn set_review(
        &self,
        library: &LibraryId,
        book: BookId,
        review: Option<String>,
    ) -> ApiResult<()> {
        logged("set_review", || self.core.set_review(library, book, review))
    }
    fn record_progress(&self, library: &LibraryId, book: BookId, percent: f32) -> ApiResult<()> {
        logged("record_progress", || {
            self.core.record_progress(library, book, percent)
        })
    }
    fn fetch_metadata(&self, library: &LibraryId, book: BookId) -> ApiResult<FetchReport> {
        logged("fetch_metadata", || self.core.fetch_metadata(library, book))
    }
    fn count_words(&self, library: &LibraryId, book: BookId) -> ApiResult<WordCountReport> {
        logged("count_words", || self.core.count_words(library, book))
    }
    fn detect_device(&self) -> ApiResult<Option<DeviceInfo>> {
        logged("detect_device", || self.core.detect_device())
    }
    fn send_to_device(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<SendReport> {
        logged("send_to_device", || {
            self.core.send_to_device(library, books)
        })
    }
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        logged("detect_devices", || self.core.detect_devices())
    }
    fn preview_device_sync(
        &self,
        library: &LibraryId,
        device: &Path,
        direction: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        logged("preview_device_sync", || {
            self.core.preview_device_sync(library, device, direction)
        })
    }
    fn apply_device_sync(
        &self,
        library: &LibraryId,
        preview: u64,
        choices: &SyncChoices,
    ) -> ApiResult<SyncReport> {
        logged("apply_device_sync", || {
            self.core.apply_device_sync(library, preview, choices)
        })
    }
    fn device_books(&self, library: &LibraryId) -> ApiResult<DeviceContents> {
        logged("device_books", || self.core.device_books(library))
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        logged("device_options", || self.core.device_options())
    }
    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        logged("set_device_options", || {
            self.core.set_device_options(options)
        })
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        logged("services", || self.core.services())
    }
    fn begin_connect(&self, service: &str) -> ApiResult<AuthStart> {
        logged("begin_connect", || self.core.begin_connect(service))
    }
    fn finish_connect(&self, service: &str) -> ApiResult<()> {
        logged("finish_connect", || self.core.finish_connect(service))
    }
    fn preview_service_sync(
        &self,
        library: &LibraryId,
        service: &str,
    ) -> ApiResult<ServiceSyncPreview> {
        logged("preview_service_sync", || {
            self.core.preview_service_sync(library, service)
        })
    }
    fn sync_service(
        &self,
        library: &LibraryId,
        service: &str,
        changes: &[ServiceChange],
    ) -> ApiResult<ServiceSyncReport> {
        logged("sync_service", || {
            self.core.sync_service(library, service, changes)
        })
    }
    fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        logged("open_reader", || self.core.open_reader(library, book))
    }
    fn reader_chapter(
        &self,
        library: &LibraryId,
        book: BookId,
        index: u32,
    ) -> ApiResult<RenderChapter> {
        logged("reader_chapter", || {
            self.core.reader_chapter(library, book, index)
        })
    }
    fn close_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        logged("close_reader", || self.core.close_reader(library, book))
    }
    fn set_reading_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        logged("set_reading_position", || {
            self.core.set_reading_position(library, book, position)
        })
    }
    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        logged("reader_settings", || self.core.reader_settings())
    }
    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        logged("set_reader_settings", || {
            self.core.set_reader_settings(settings)
        })
    }
    fn appearance(&self) -> ApiResult<Appearance> {
        logged("appearance", || self.core.appearance())
    }
    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        logged("set_appearance", || self.core.set_appearance(appearance))
    }
    fn create_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        highlight: &NewHighlight,
    ) -> ApiResult<Annotation> {
        logged("create_highlight", || {
            self.core.create_highlight(library, book, highlight)
        })
    }
    fn update_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        logged("update_highlight", || {
            self.core.update_highlight(library, book, id, change)
        })
    }
    fn delete_highlight(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        logged("delete_highlight", || {
            self.core.delete_highlight(library, book, id)
        })
    }
    fn search_book(&self, library: &LibraryId, book: BookId, query: &str) -> ApiResult<BookSearch> {
        logged("search_book", || {
            self.core.search_book(library, book, query)
        })
    }
    fn match_contexts(
        &self,
        library: &LibraryId,
        book: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        logged("match_contexts", || {
            self.core.match_contexts(library, book, matches)
        })
    }
    fn reading_stats(&self, query: &StatsQuery) -> ApiResult<ReadingStats> {
        logged("reading_stats", || self.core.reading_stats(query))
    }
    fn year_review(&self, query: &StatsQuery, year: i32) -> ApiResult<YearReview> {
        logged("year_review", || self.core.year_review(query, year))
    }
    fn year_review_card(&self, library: &LibraryId) -> ApiResult<Option<ReviewTeaser>> {
        logged("year_review_card", || self.core.year_review_card(library))
    }
    fn close_year_review_card(&self, library: &LibraryId, year: i32) -> ApiResult<()> {
        logged("close_year_review_card", || {
            self.core.close_year_review_card(library, year)
        })
    }
}

/// Logs the draws of the frames that ended between `start` and `end` that took 10 ms or
/// more: for example the layout of the first spread of the reader in "Open reader".
fn log_draws(start: Instant, end: Instant) {
    for draw in DRAWS.lock().unwrap().iter() {
        let ms = draw.duration.as_secs_f64() * 1000.;
        if draw.end > start && draw.end <= end && ms >= 10. {
            eprintln!(
                "  draw: {ms:.1} ms, ending at {:.1} ms",
                (draw.end - start).as_secs_f64() * 1000.
            );
        }
    }
}

/// True while [`Driver::idle`] measures: [`logged`] then logs each call.
static IN_IDLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn logged<T>(what: &str, call: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = call();
    let ms = start.elapsed().as_secs_f64() * 1000.;
    if ms >= 10. || IN_IDLE.load(std::sync::atomic::Ordering::Relaxed) {
        eprintln!("  backend {what}: {ms:.1} ms");
    }
    result
}

/// The queries of the search measurements (`docs/reading/search.md`, "1. Goals", G2): the
/// most frequent words and phrases, frequent words in a rare order, a long phrase, rare
/// words, a word in no book, a Tamil word, and a CJK character.
const SEARCHES: [&str; 14] = [
    "the",
    "of",
    "and",
    "of the",
    "and the",
    "it was in the",
    "the the",
    "of and",
    "it was the best of times, it was the worst of times",
    "whale",
    "sherlock holmes",
    "xyzzy",
    "வந்தியத்தேவன்",
    "中",
];

// The window root: the library window, and a mark that paints last in each frame.

type Check = Box<dyn Fn(&LibraryWindow, &App) -> bool>;

type WindowCheck = dyn Fn(&LibraryWindow, &App) -> bool;

/// A condition that a frame must show, and the end of the paint of the first frame that
/// shows it.
struct Probe {
    check: Check,
    shown: Option<Instant>,
}

#[derive(Default)]
struct Marks {
    probe: RefCell<Option<Probe>>,
    frames: Cell<u64>,
    /// The start of the render of the frame that draws now, and the CPU time of the main
    /// thread then.
    render_start: Cell<Option<(Instant, Duration)>>,
}

struct PerfRoot {
    inner: Entity<LibraryWindow>,
    marks: Rc<Marks>,
}

impl Render for PerfRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let marks = self.marks.clone();
        marks.render_start.set(Some((Instant::now(), thread_cpu())));
        let inner = self.inner.clone();
        div().size_full().child(self.inner.clone()).child(
            canvas(
                |_, _, _| {},
                move |_, _, _, cx| {
                    marks.frames.set(marks.frames.get() + 1);
                    if let Some((start, cpu)) = marks.render_start.take() {
                        let end = Instant::now();
                        DRAWS.lock().unwrap().push(FrameSample {
                            end,
                            duration: end - start,
                        });
                        DRAW_CPU.lock().unwrap().push(FrameSample {
                            end,
                            duration: thread_cpu().saturating_sub(cpu),
                        });
                    }
                    let mut probe = marks.probe.borrow_mut();
                    if let Some(probe) = probe.as_mut()
                        && probe.shown.is_none()
                        && (probe.check)(inner.read(cx), cx)
                    {
                        probe.shown = Some(Instant::now());
                    }
                },
            )
            .absolute()
            .size_0(),
        )
    }
}

// Native scroll-wheel events. The VM gives no scroll wheel, and GPUI's own dispatch is not
// public: the harness makes the event that a trackpad makes and gives it to GPUI's view.

mod native {
    use std::ffi::c_void;

    use objc::runtime::{Class, Object};
    use objc::{class, msg_send, sel, sel_impl};

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGSize {
        width: f64,
        height: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGRect {
        origin: CGPoint,
        size: CGSize,
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventCreateScrollWheelEvent2(
            source: *const c_void,
            units: u32,
            wheel_count: u32,
            wheel1: i32,
            wheel2: i32,
            wheel3: i32,
        ) -> *mut c_void;
        fn CGEventSetLocation(event: *mut c_void, location: CGPoint);
        fn CGEventSetIntegerValueField(event: *mut c_void, field: u32, value: i64);
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(cf: *const c_void);
    }

    /// `kCGScrollEventUnitPixel` and `kCGScrollWheelEventIsContinuous`.
    const UNIT_PIXEL: u32 = 0;
    const IS_CONTINUOUS: u32 = 88;

    pub fn gpui_view() -> Option<*mut Object> {
        let gpui = Class::get("GPUIView")?;
        unsafe {
            let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
            let windows: *mut Object = msg_send![app, windows];
            let count: usize = msg_send![windows, count];
            for i in 0..count {
                let window: *mut Object = msg_send![windows, objectAtIndex: i];
                let content: *mut Object = msg_send![window, contentView];
                if content.is_null() {
                    continue;
                }
                let subviews: *mut Object = msg_send![content, subviews];
                let n: usize = msg_send![subviews, count];
                for j in 0..n {
                    let view: *mut Object = msg_send![subviews, objectAtIndex: j];
                    let is_gpui: bool = msg_send![view, isKindOfClass: gpui];
                    if is_gpui {
                        return Some(view);
                    }
                }
            }
        }
        None
    }

    /// Scrolls by `dy` points (positive: the content moves up) with the pointer at
    /// (`x`, `y`) in the window, from its top left.
    pub fn scroll(view: *mut Object, dy: f32, x: f32, y: f32) {
        unsafe {
            let frame: CGRect = msg_send![view, frame];
            let screens: *mut Object = msg_send![class!(NSScreen), screens];
            let primary: *mut Object = msg_send![screens, objectAtIndex: 0usize];
            let screen: CGRect = msg_send![primary, frame];
            let event = CGEventCreateScrollWheelEvent2(
                std::ptr::null(),
                UNIT_PIXEL,
                1,
                -(dy.round() as i32),
                0,
                0,
            );
            CGEventSetIntegerValueField(event, IS_CONTINUOUS, 1);
            // An event without a window has its location in screen coordinates, which
            // GPUI reads as the location in its window: from the bottom left.
            CGEventSetLocation(
                event,
                CGPoint {
                    x: x as f64,
                    y: screen.size.height - (frame.size.height - y as f64),
                },
            );
            let ns_event: *mut Object = msg_send![class!(NSEvent), eventWithCGEvent: event];
            let _: () = msg_send![view, scrollWheel: ns_event];
            CFRelease(event);
        }
    }
}

const SETTLE: Duration = Duration::from_millis(1500);
/// The progress in percent at which the reader opens the book that the library shows
/// first: the progress that `tools/make-library` gives that book (`LATEST_PROGRESS`, and
/// 3 % more for a book that the user reads now).
const OPEN_PERCENT: f32 = 43.;
const IDLE: Duration = Duration::from_secs(5);
/// The longest wait for a result. A result that takes longer is recorded as this time.
const TIMEOUT: Duration = Duration::from_secs(60);
/// The longest time of one scroll phase or one set of page turns.
const PHASE_LIMIT: Duration = Duration::from_secs(40);

#[derive(Default, serde::Serialize)]
struct FrameStats {
    frames: usize,
    p50_ms: f64,
    p95_ms: f64,
    max_ms: f64,
    /// Frames over 16.7 ms.
    over_budget: usize,
    /// The frames that the probe mark counted: draws of the window.
    draws: u64,
    /// The draw alone (render, layout, prepaint, paint), without the present.
    draw_p95_ms: f64,
    draw_max_ms: f64,
    /// The CPU time of the main thread in the longest draw.
    draw_max_cpu_ms: f64,
    /// The frame without its wait for a free drawable: the app's own work of the frame.
    work_p50_ms: f64,
    work_p95_ms: f64,
    work_max_ms: f64,
    /// Frames whose work is over 16.7 ms.
    work_over_budget: usize,
    wait_p95_ms: f64,
    wait_max_ms: f64,
    cpu_percent: f64,
    seconds: f64,
}

fn sorted_ms(samples: &[FrameSample]) -> Vec<f64> {
    let mut ms: Vec<f64> = samples
        .iter()
        .map(|f| f.duration.as_secs_f64() * 1e3)
        .collect();
    ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    ms
}

fn quantile(ms: &[f64], q: f64) -> f64 {
    if ms.is_empty() {
        0.
    } else {
        ms[((ms.len() - 1) as f64 * q).round() as usize]
    }
}

fn frame_stats(from: Instant, draws: u64, cpu: Duration, wall: Duration) -> FrameStats {
    let to = Instant::now();
    let frames = frames_between(from, to);
    let ms = sorted_ms(&frames);
    let draw_samples = samples_between(&DRAWS, from, to);
    let draw_cpu = samples_between(&DRAW_CPU, from, to);
    let longest = draw_samples
        .iter()
        .enumerate()
        .max_by_key(|(_, d)| d.duration)
        .map(|(i, _)| i);
    let draw_max_cpu_ms = longest
        .and_then(|i| draw_cpu.get(i))
        .map_or(0., |c| c.duration.as_secs_f64() * 1e3);
    let draw_ms = sorted_ms(&draw_samples);
    // The wait of a frame is the drawable wait that ended inside the frame.
    let waits = samples_between(&WAITS, from, to);
    let mut wait_ms = Vec::new();
    let mut work_ms: Vec<f64> = frames
        .iter()
        .map(|f| {
            let start = f.end - f.duration;
            let wait = waits
                .iter()
                .filter(|w| w.end >= start && w.end <= f.end)
                .map(|w| w.duration)
                .sum::<Duration>();
            wait_ms.push(wait.as_secs_f64() * 1e3);
            (f.duration.saturating_sub(wait)).as_secs_f64() * 1e3
        })
        .collect();
    work_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    wait_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let at = |q: f64| quantile(&ms, q);
    FrameStats {
        frames: ms.len(),
        p50_ms: at(0.5),
        p95_ms: at(0.95),
        max_ms: ms.last().copied().unwrap_or(0.),
        over_budget: ms.iter().filter(|&&m| m > 1000. / 60.).count(),
        draws,
        draw_p95_ms: quantile(&draw_ms, 0.95),
        draw_max_ms: draw_ms.last().copied().unwrap_or(0.),
        draw_max_cpu_ms,
        work_p50_ms: quantile(&work_ms, 0.5),
        work_p95_ms: quantile(&work_ms, 0.95),
        work_max_ms: work_ms.last().copied().unwrap_or(0.),
        work_over_budget: work_ms.iter().filter(|&&m| m > 1000. / 60.).count(),
        wait_p95_ms: quantile(&wait_ms, 0.95),
        wait_max_ms: wait_ms.last().copied().unwrap_or(0.),
        cpu_percent: cpu.as_secs_f64() / wall.as_secs_f64() * 100.,
        seconds: wall.as_secs_f64(),
    }
}

#[derive(Default, serde::Serialize)]
struct Idle {
    cpu_percent: f64,
    /// Frames drawn while idle. Zero means that nothing redraws.
    frames: u64,
    rss_mb: f64,
    footprint_mb: f64,
}

#[derive(Default, serde::Serialize)]
struct Results {
    library: String,
    books: usize,
    cold_start_ms: f64,
    switches: BTreeMap<String, Vec<f64>>,
    queries: BTreeMap<String, Vec<f64>>,
    searches: BTreeMap<String, Vec<f64>>,
    library_switches: BTreeMap<String, f64>,
    scroll: BTreeMap<String, FrameStats>,
    page_turns: BTreeMap<String, FrameStats>,
    idle: BTreeMap<String, Idle>,
    /// The time from the reader at the middle of the book to the end of the count of its
    /// pages (`ReaderView::paginate_slice`), on the first visit.
    reader_count_ms: f64,
    rss_first_visit_mb: f64,
    rss_third_visit_mb: f64,
    /// The peak RSS of the run before the library switches, because the library switches
    /// load the other libraries.
    peak_rss_mb: f64,
    footprint_first_visit_mb: f64,
    footprint_third_visit_mb: f64,
}

fn mb(bytes: u64) -> f64 {
    bytes as f64 / (1024. * 1024.)
}

struct Driver {
    window: WindowHandle<PerfRoot>,
    marks: Rc<Marks>,
    results: Rc<RefCell<Results>>,
    out: PathBuf,
}

impl Driver {
    async fn sleep(cx: &AsyncApp, time: Duration) {
        cx.background_executor().timer(time).await;
    }

    fn update<T>(
        &self,
        cx: &mut AsyncApp,
        f: impl FnOnce(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>) -> T,
    ) -> T {
        self.window
            .update(cx, |root, window, cx| {
                root.inner.update(cx, |view, cx| f(view, window, cx))
            })
            .expect("the window is open")
    }

    fn read<T>(&self, cx: &mut AsyncApp, f: impl FnOnce(&LibraryWindow, &App) -> T) -> T {
        self.window
            .update(cx, |root, _, cx| f(root.inner.read(cx), cx))
            .expect("the window is open")
    }

    /// True if no backend call runs, and the reader (if open) has its page and no turn.
    fn quiet(&self, cx: &mut AsyncApp) -> bool {
        self.read(cx, |view, cx| {
            !view.is_busy()
                && view.reader.as_ref().is_none_or(|r| {
                    let r = r.read(cx);
                    !r.is_loading()
                        && !r.is_turning()
                        && r.layout(r.model.place.spread.chapter).is_some()
                })
        })
    }

    /// Writes the results so far, so a run that stops early leaves them.
    fn save(&self) {
        let json = serde_json::to_string_pretty(&*self.results.borrow()).unwrap();
        std::fs::write(&self.out, json).expect("the results are written");
    }

    async fn settle(&self, cx: &mut AsyncApp, extra: Duration) {
        let started = Instant::now();
        while !self.quiet(cx) {
            if started.elapsed() > 2 * TIMEOUT {
                eprintln!("TIMEOUT: the window did not settle");
                break;
            }
            Self::sleep(cx, Duration::from_millis(10)).await;
        }
        Self::sleep(cx, extra).await;
    }

    /// Runs `action`, and returns the time in milliseconds from its start to the end of
    /// the first frame that passes `check`: the end of its draw and present. The check of a
    /// row waits for the data of the result. The covers that decode after that frame do not
    /// count.
    ///
    /// Before the call, the run waits until the screen settles for 300 ms. After such a
    /// pause, the VM runs the first work about four times slower. So the time of a row with
    /// much work after the call, for example "To 10,000 books", is mostly that slow start.
    async fn timed(
        &self,
        cx: &mut AsyncApp,
        what: &str,
        action: impl FnOnce(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>),
        check: impl Fn(&LibraryWindow, &App) -> bool + 'static,
    ) -> f64 {
        self.settle(cx, Duration::from_millis(300)).await;
        *self.marks.probe.borrow_mut() = Some(Probe {
            check: Box::new(check),
            shown: None,
        });
        let start = Instant::now();
        self.update(cx, action);
        let shown = loop {
            if let Some(shown) = self.marks.probe.borrow().as_ref().and_then(|p| p.shown) {
                break shown;
            }
            if start.elapsed() > TIMEOUT {
                eprintln!("TIMEOUT: {what}: no frame showed it");
                break start + TIMEOUT;
            }
            Self::sleep(cx, Duration::from_millis(1)).await;
        };
        *self.marks.probe.borrow_mut() = None;
        // The frame ends after its present: GPUI's measure of the frame arrives then.
        Self::sleep(cx, Duration::from_millis(50)).await;
        let end = FRAMES
            .lock()
            .unwrap()
            .iter()
            .find(|f| f.end >= shown)
            .map_or(shown, |f| f.end);
        let ms = (end - start).as_secs_f64() * 1e3;
        eprintln!(
            "{what}: {ms:.1} ms [footprint {} MB, RSS {} MB]",
            sys::footprint() >> 20,
            sys::rss() >> 20
        );
        log_draws(start, end);
        ms
    }

    /// Waits for the frame that passes the check of the probe that is set, and returns
    /// the time of its draw.
    async fn wait_probe(&self, cx: &mut AsyncApp, start: Instant, what: &str) -> Instant {
        loop {
            if let Some(shown) = self.marks.probe.borrow().as_ref().and_then(|p| p.shown) {
                return shown;
            }
            if start.elapsed() > TIMEOUT {
                eprintln!("TIMEOUT: {what}: no frame showed it");
                return start + TIMEOUT;
            }
            Self::sleep(cx, Duration::from_millis(1)).await;
        }
    }

    /// [`Self::timed`] with a second check from the same start: the times in
    /// milliseconds to the end of the first frame that passes `check`, and to the end of
    /// the first frame that passes `then` (for example the screen with kept figures, and
    /// then the screen with the new count).
    async fn timed_twice(
        &self,
        cx: &mut AsyncApp,
        what: &str,
        then_what: &str,
        action: impl FnOnce(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>),
        check: impl Fn(&LibraryWindow, &App) -> bool + 'static,
        then: impl Fn(&LibraryWindow, &App) -> bool + 'static,
    ) -> (f64, f64) {
        self.settle(cx, Duration::from_millis(300)).await;
        let then: Rc<WindowCheck> = Rc::new(then);
        *self.marks.probe.borrow_mut() = Some(Probe {
            check: Box::new(check),
            shown: None,
        });
        let start = Instant::now();
        self.update(cx, action);
        let first = self.wait_probe(cx, start, what).await;
        // The probe is set before the read, so a count that comes in between still
        // draws a frame that the probe sees.
        let probe_then = then.clone();
        *self.marks.probe.borrow_mut() = Some(Probe {
            check: Box::new(move |v, cx| probe_then(v, cx)),
            shown: None,
        });
        let second = if self.read(cx, |v, cx| then(v, cx)) {
            first
        } else {
            self.wait_probe(cx, start, then_what).await
        };
        *self.marks.probe.borrow_mut() = None;
        // The frame ends after its present: GPUI's measure of the frame arrives then.
        Self::sleep(cx, Duration::from_millis(50)).await;
        let end_of = |shown: Instant| {
            FRAMES
                .lock()
                .unwrap()
                .iter()
                .find(|f| f.end >= shown)
                .map_or(shown, |f| f.end)
        };
        let a = (end_of(first) - start).as_secs_f64() * 1e3;
        let b = (end_of(second) - start).as_secs_f64() * 1e3;
        eprintln!(
            "{what}: {a:.1} ms; {then_what}: {b:.1} ms [footprint {} MB, RSS {} MB]",
            sys::footprint() >> 20,
            sys::rss() >> 20
        );
        log_draws(start, end_of(second));
        (a, b)
    }

    /// Records the time of a window of its own (Settings, About Readwyn): from `start` to
    /// now. This time does not wait for the end of a frame.
    fn record_window(&self, start: Instant, what: &str) {
        let ms = start.elapsed().as_secs_f64() * 1e3;
        eprintln!("{what}: {ms:.1} ms");
        self.results
            .borrow_mut()
            .switches
            .entry(what.to_owned())
            .or_default()
            .push(ms);
    }

    async fn switch(
        &self,
        cx: &mut AsyncApp,
        what: &str,
        action: impl FnOnce(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>),
        check: impl Fn(&LibraryWindow, &App) -> bool + 'static,
    ) {
        let ms = self.timed(cx, what, action, check).await;
        self.results
            .borrow_mut()
            .switches
            .entry(what.to_owned())
            .or_default()
            .push(ms);
    }

    async fn query(
        &self,
        cx: &mut AsyncApp,
        what: &str,
        action: impl FnOnce(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>),
    ) {
        let ms = self.timed(cx, what, action, |v, _| !v.is_busy()).await;
        self.results
            .borrow_mut()
            .queries
            .entry(what.to_owned())
            .or_default()
            .push(ms);
    }

    /// A search: from the call to the end of the first frame that shows its result.
    async fn search(
        &self,
        cx: &mut AsyncApp,
        what: &str,
        action: impl FnOnce(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>),
        check: impl Fn(&LibraryWindow, &App) -> bool + 'static,
    ) {
        let ms = self.timed(cx, what, action, check).await;
        self.results
            .borrow_mut()
            .searches
            .entry(what.to_owned())
            .or_default()
            .push(ms);
    }

    /// The CPU use and the frames drawn while nothing happens, and the memory. The CPU use
    /// is the CPU time of the process (user and system, all threads) over [`IDLE`], as a
    /// share of one core. The measure starts after the screen settles for [`SETTLE`]. In
    /// the reader, it starts after the count of the pages ends ([`Self::visit_all`]).
    async fn idle(&self, cx: &mut AsyncApp, screen: &str) {
        self.settle(cx, SETTLE).await;
        let frames = self.marks.frames.get();
        let (cpu, wall) = (sys::cpu(), Instant::now());
        // The log names each call of the backend in the idle: a call that draws a frame
        // says what drew it. The wait is one sleep: a wake-up to watch the frames is CPU
        // time of the process, and the row measures it.
        IN_IDLE.store(true, std::sync::atomic::Ordering::Relaxed);
        Self::sleep(cx, IDLE).await;
        IN_IDLE.store(false, std::sync::atomic::Ordering::Relaxed);
        let cpu = sys::cpu() - cpu;
        let wall = wall.elapsed();
        let idle = Idle {
            cpu_percent: cpu.as_secs_f64() / wall.as_secs_f64() * 100.,
            frames: self.marks.frames.get() - frames,
            rss_mb: mb(sys::rss()),
            footprint_mb: mb(sys::footprint()),
        };
        eprintln!(
            "idle {screen}: {:.2} % CPU, {} frames, {:.0} MB",
            idle.cpu_percent, idle.frames, idle.rss_mb
        );
        self.results
            .borrow_mut()
            .idle
            .insert(screen.to_owned(), idle);
    }

    /// Scrolls the books of the library: one wheel event of `step` points in each frame,
    /// for `frames` frames, for each pair of `steps`. Each event is a native scroll-wheel
    /// event that the GPUI view receives, as from a trackpad. Each run scrolls 180 frames of
    /// 40 points, then 120 frames of 160 points: the grid and the list from the top of the
    /// library, and the reader in the view Scroll from the middle chapter of the book.
    async fn scroll(&self, cx: &mut AsyncApp, name: &str, steps: &[(f32, usize)]) {
        self.settle(cx, SETTLE).await;
        let view = native::gpui_view().expect("the GPUI view");
        let draws = self.marks.frames.get();
        let (cpu, start) = (sys::cpu(), Instant::now());
        for &(step, frames) in steps {
            let phase = Instant::now();
            for _ in 0..frames {
                if phase.elapsed() > PHASE_LIMIT {
                    eprintln!("LIMIT: scroll {name} stopped after {:.0?}", phase.elapsed());
                    break;
                }
                native::scroll(view, step, 700., 500.);
                let ticked = Rc::new(Cell::new(false));
                let t = ticked.clone();
                self.window
                    .update(cx, |_, window, _| {
                        window.on_next_frame(move |_, _| t.set(true))
                    })
                    .unwrap();
                while !ticked.get() {
                    Self::sleep(cx, Duration::from_millis(1)).await;
                }
            }
        }
        Self::sleep(cx, Duration::from_millis(100)).await;
        let (cpu, wall) = (sys::cpu() - cpu, start.elapsed());
        let stats = frame_stats(start, self.marks.frames.get() - draws, cpu, wall);
        eprintln!(
            "scroll {name}: {} frames, p95 {:.1} ms, max {:.1} ms, {} over; without the drawable wait p95 {:.1} ms, max {:.1} ms, {} over; draw max {:.1} ms; {:.0} % CPU",
            stats.frames,
            stats.p95_ms,
            stats.max_ms,
            stats.over_budget,
            stats.work_p95_ms,
            stats.work_max_ms,
            stats.work_over_budget,
            stats.draw_max_ms,
            stats.cpu_percent
        );
        self.results
            .borrow_mut()
            .scroll
            .insert(name.to_owned(), stats);
    }

    async fn page_turns(&self, cx: &mut AsyncApp, kind: PageTurn, count: usize) {
        let reader = self
            .read(cx, |v, _| v.reader.clone())
            .expect("the reader is open");
        let settings = cx.update(|cx| reader.read(cx).model.doc.settings).unwrap();
        cx.update(|cx| {
            reader.update(cx, |r, cx| {
                r.set_settings(
                    ReaderSettings {
                        page_turn: kind,
                        ..settings
                    },
                    cx,
                )
            })
        })
        .unwrap();
        self.settle(cx, SETTLE).await;
        let draws = self.marks.frames.get();
        let (cpu, start) = (sys::cpu(), Instant::now());
        for _ in 0..count {
            if start.elapsed() > PHASE_LIMIT {
                eprintln!(
                    "LIMIT: page turns {kind:?} stopped after {:.0?}",
                    start.elapsed()
                );
                break;
            }
            cx.update(|cx| reader.update(cx, |r, cx| r.next_page(cx)))
                .unwrap();
            Self::sleep(cx, Duration::from_millis(5)).await;
            self.settle(cx, Duration::from_millis(50)).await;
        }
        let (cpu, wall) = (sys::cpu() - cpu, start.elapsed());
        let stats = frame_stats(start, self.marks.frames.get() - draws, cpu, wall);
        eprintln!(
            "turns {kind:?}: {} frames, p95 {:.1} ms, max {:.1} ms, {} over; without the drawable wait p95 {:.1} ms, max {:.1} ms, {} over; draw max {:.1} ms; {:.0} % CPU",
            stats.frames,
            stats.p95_ms,
            stats.max_ms,
            stats.over_budget,
            stats.work_p95_ms,
            stats.work_max_ms,
            stats.work_over_budget,
            stats.draw_max_ms,
            stats.cpu_percent
        );
        self.results
            .borrow_mut()
            .page_turns
            .insert(format!("{kind:?}"), stats);
    }

    /// Visits every screen once and times each switch: the list and the grid, the book and
    /// its three tabs, the reader with 5 page turns in the middle chapter, the notebook,
    /// Stats with its four ranges, sync, Settings, and About Readwyn. "After visiting every
    /// screen" in the table means after this visit. The first visit also measures each
    /// screen at rest.
    async fn visit_all(&self, cx: &mut AsyncApp, book: BookId, measure_idle: bool) {
        self.switch(
            cx,
            "Library: grid to list",
            |v, _, cx| v.set_layout(Layout::List, cx),
            |v, _| v.state.library.layout == Layout::List,
        )
        .await;
        if measure_idle {
            self.idle(cx, "Library (list)").await;
        }
        self.switch(
            cx,
            "Library: list to grid",
            |v, _, cx| v.set_layout(Layout::Grid, cx),
            |v, _| v.state.library.layout == Layout::Grid,
        )
        .await;
        if measure_idle {
            self.idle(cx, "Library (grid)").await;
        }
        self.switch(
            cx,
            "Open book",
            move |v, _, cx| v.select_book(book, cx),
            move |v, _| {
                v.state.screen == Screen::Book
                    && v.state
                        .book
                        .detail
                        .as_ref()
                        .is_some_and(|d| d.row.id == book)
                    && !v.is_busy()
            },
        )
        .await;
        if measure_idle {
            self.idle(cx, "Book: Overview").await;
        }
        self.switch(
            cx,
            "Book: Highlights tab",
            |v, window, cx| v.set_book_tab(BookTab::Highlights, window, cx),
            |v, _| {
                v.state.book.book_tab == BookTab::Highlights && v.annotations_open() && !v.is_busy()
            },
        )
        .await;
        if measure_idle {
            self.idle(cx, "Book: Highlights").await;
        }
        self.switch(
            cx,
            "Book: Details tab",
            |v, window, cx| v.set_book_tab(BookTab::Details, window, cx),
            |v, _| v.state.book.book_tab == BookTab::Details,
        )
        .await;
        if measure_idle {
            self.idle(cx, "Book: Details").await;
        }
        self.switch(
            cx,
            "Book: Overview tab",
            |v, window, cx| v.set_book_tab(BookTab::Overview, window, cx),
            |v, _| v.state.book.book_tab == BookTab::Overview,
        )
        .await;
        self.switch(
            cx,
            "Open reader",
            |v, window, cx| v.open_reader(window, cx),
            |v, cx| v.reader.as_ref().is_some_and(|r| r.read(cx).shows_spread()),
        )
        .await;
        // The middle of the book: pages of running text.
        let reader = self.read(cx, |v, _| v.reader.clone()).unwrap();
        let middle = cx
            .update(|cx| reader.read(cx).model.doc.book.chapters.len() as u32 / 2)
            .unwrap();
        cx.update(|cx| reader.update(cx, |r, cx| r.go_to(middle, 0, cx)))
            .unwrap();
        self.settle(cx, Duration::from_millis(300)).await;
        if measure_idle {
            // After it opens, the reader counts the pages of the book in slices. That is
            // work with an end, not idle: the idle starts when the count ends, and the run
            // records how long the count took.
            let counting = Instant::now();
            while cx
                .update(|cx| reader.read(cx).model.counts_missing())
                .unwrap_or(false)
                && counting.elapsed() < Duration::from_secs(120)
            {
                Self::sleep(cx, Duration::from_millis(20)).await;
            }
            let ms = counting.elapsed().as_secs_f64() * 1000.;
            eprintln!("Reader: count of the pages: {ms:.0} ms");
            self.results.borrow_mut().reader_count_ms = ms;
            self.idle(cx, "Reader").await;
        }
        // Each visit turns the same pages. The visits then show the same screens, and the
        // growth of memory from the first visit to the third shows only what leaks.
        self.page_turns_quick(cx, &reader).await;
        self.switch(
            cx,
            "Close reader",
            |v, _, cx| {
                if let Some(reader) = v.reader.clone() {
                    reader.update(cx, |r, cx| r.close(cx));
                }
            },
            |v, _| v.reader.is_none() && v.state.screen == Screen::Book && !v.is_busy(),
        )
        .await;
        self.switch(
            cx,
            "Back to library",
            |v, _, cx| v.back_to_library(cx),
            |v, _| v.state.screen == Screen::Library,
        )
        .await;
        self.switch(
            cx,
            "Rail: Notebook",
            |v, _, cx| v.go(Screen::Notebook, cx),
            |v, _| {
                v.state.screen == Screen::Notebook
                    && v.state.notebook.detail.is_some()
                    && !v.is_busy()
            },
        )
        .await;
        if measure_idle {
            self.idle(cx, "Notebook").await;
        }
        // Stats (`docs/reading/stats.md`): the screen, then each range.
        // The screen shows at once with figures: the figures that Stats kept or, if it has
        // none, the first count; the new count comes after (`docs/reading/stats.md`, "Speed").
        // Both times are recorded.
        let (shown, fresh) = self
            .timed_twice(
                cx,
                "Rail: Stats",
                "Rail: Stats (new count)",
                |v, _, cx| v.go(Screen::Stats, cx),
                |v, _| v.state.screen == Screen::Stats && v.state.stats.stats.is_some(),
                |v, _| {
                    v.state.screen == Screen::Stats
                        && v.state.stats.stats.is_some()
                        && !v.state.stats.stale
                        && !v.is_busy()
                },
            )
            .await;
        for (what, ms) in [("Rail: Stats", shown), ("Rail: Stats (new count)", fresh)] {
            self.results
                .borrow_mut()
                .switches
                .entry(what.to_owned())
                .or_default()
                .push(ms);
        }
        for range in [
            StatsRange::Week,
            StatsRange::Year,
            StatsRange::AllTime,
            StatsRange::Month,
        ] {
            self.switch(
                cx,
                &format!("Stats: {}", range.label()),
                move |v, _, cx| v.choose_stats_range(range, cx),
                move |v, _| {
                    v.state
                        .stats
                        .stats
                        .as_ref()
                        .is_some_and(|s| s.range == range)
                        && !v.is_busy()
                },
            )
            .await;
        }
        if measure_idle {
            self.idle(cx, "Stats").await;
        }
        self.switch(
            cx,
            "Rail: Sync",
            |v, _, cx| v.go(Screen::Sync, cx),
            |v, _| v.state.screen == Screen::Sync && !v.is_busy(),
        )
        .await;
        if measure_idle {
            self.idle(cx, "Sync").await;
        }
        // Settings is its own window: the time runs until it drew its first tab.
        self.settle(cx, Duration::from_millis(300)).await;
        let start = Instant::now();
        self.update(cx, |v, _, cx| v.open_settings(cx));
        loop {
            let drawn = cx
                .update(|cx| {
                    ryn_ui::settings::window(cx)
                        .is_some_and(|w| w.read(cx).is_ok_and(|view| view.drawn()))
                })
                .unwrap_or(false);
            if drawn {
                break;
            }
            if start.elapsed() > TIMEOUT {
                eprintln!("TIMEOUT: Settings did not show");
                break;
            }
            Self::sleep(cx, Duration::from_millis(1)).await;
        }
        self.record_window(start, "Settings");
        if measure_idle {
            self.idle(cx, "Settings").await;
        }
        let _ = cx.update(|cx| {
            if let Some(settings) = ryn_ui::settings::window(cx) {
                let _ = settings.update(cx, |_, window, _| window.remove_window());
            }
        });
        // About Readwyn is its own small window: the time runs until it shows.
        self.settle(cx, Duration::from_millis(300)).await;
        let start = Instant::now();
        self.update(cx, |v, _, cx| v.about(cx));
        while !cx
            .update(|cx| ryn_ui::about::window(cx).is_some())
            .unwrap_or(false)
        {
            if start.elapsed() > TIMEOUT {
                eprintln!("TIMEOUT: About Readwyn did not show");
                break;
            }
            Self::sleep(cx, Duration::from_millis(1)).await;
        }
        self.record_window(start, "About Readwyn");
        if measure_idle {
            self.idle(cx, "About Readwyn").await;
        }
        let _ = cx.update(|cx| {
            if let Some(about) = ryn_ui::about::window(cx) {
                let _ = about.update(cx, |_, window, _| window.remove_window());
            }
        });
        self.switch(
            cx,
            "Rail: Library",
            |v, _, cx| v.go(Screen::Library, cx),
            |v, _| v.state.screen == Screen::Library && !v.state.library.rows.is_empty(),
        )
        .await;
    }

    async fn page_turns_quick(
        &self,
        cx: &mut AsyncApp,
        reader: &Entity<ryn_ui::reader::ReaderView>,
    ) {
        for _ in 0..5 {
            cx.update(|cx| reader.update(cx, |r, cx| r.next_page(cx)))
                .unwrap();
            Self::sleep(cx, Duration::from_millis(5)).await;
            self.settle(cx, Duration::from_millis(20)).await;
        }
    }
}

fn main() {
    if std::env::var_os("RYN_CAPTURE").is_none() {
        eprintln!("this binary opens windows: it runs only in the VM, which sets RYN_CAPTURE");
        return;
    }
    let mut args = std::env::args().skip(1);
    let (Some(home), Some(library), Some(out)) = (args.next(), args.next(), args.next()) else {
        eprintln!("usage: perf HOME LIBRARY OUT");
        std::process::exit(2);
    };
    let started = sys::process_start();
    capture_frame_measures();
    drawable_wait::install();
    let core = Arc::new(ryn_core::Core::production(Path::new(&home)).expect("the core"));
    let libraries = core.libraries().expect("the libraries");
    let current = libraries
        .iter()
        .find(|l| l.name == library)
        .unwrap_or_else(|| panic!("no library “{library}” in {home}"))
        .clone();
    let others: Vec<LibraryInfo> = libraries
        .iter()
        .filter(|l| l.id != current.id)
        .cloned()
        .collect();
    // The client of the app, as `readwyn` builds it: with the default setup, the server
    // of this Mac runs in the process and library calls go to the core directly.
    let identity = ryn_client::Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: "Perf".to_owned(),
    };
    let host = ryn_client::host_of_this_mac(&core, &identity, &ryn_client::NoAgent)
        .expect("the server of this Mac");
    let client = Arc::new(ryn_client::Client::new(
        core,
        host,
        identity,
        ryn_core::system_secrets(&ryn_core::config::Paths::for_home(Path::new(&home))),
        Arc::new(ryn_client::NoAgent),
    ));
    let backend: Arc<dyn Backend> = Arc::new(FirstLibrary {
        core: client,
        first: library.clone(),
    });
    let out = PathBuf::from(out);
    ryn_ui::application().run(move |cx: &mut App| {
        ryn_ui::install(cx);
        let marks = Rc::new(Marks::default());
        *marks.probe.borrow_mut() = Some(Probe {
            check: Box::new(|v, _| {
                v.state.screen == Screen::Library && !v.state.library.rows.is_empty()
            }),
            shown: None,
        });
        let options = ryn_ui::window_options(cx);
        let window = {
            let marks = marks.clone();
            let backend = backend.clone();
            cx.open_window(options, move |window, cx| {
                let inner = cx.new(|cx| LibraryWindow::new(backend, window, cx));
                cx.new(|_| PerfRoot { inner, marks })
            })
            .expect("the window opens")
        };
        cx.activate(true);
        let results = Rc::new(RefCell::new(Results {
            library: library.clone(),
            ..Results::default()
        }));
        let progress = backend.clone();
        let driver = Driver {
            window,
            marks: marks.clone(),
            results: results.clone(),
            out: out.clone(),
        };
        cx.spawn(async move |cx| {
            let d = &driver;
            let shown = loop {
                if let Some(shown) = d.marks.probe.borrow().as_ref().and_then(|p| p.shown) {
                    break shown;
                }
                Driver::sleep(cx, Duration::from_millis(1)).await;
            };
            *d.marks.probe.borrow_mut() = None;
            Driver::sleep(cx, Duration::from_millis(50)).await;
            let end = FRAMES
                .lock()
                .unwrap()
                .iter()
                .find(|f| f.end >= shown)
                .map_or(shown, |f| f.end);
            let now = (Instant::now(), SystemTime::now());
            let end_wall = now.1 - (now.0 - end);
            let cold = end_wall.duration_since(started).unwrap().as_secs_f64() * 1e3;
            eprintln!("cold start: {cold:.0} ms");
            // A warm-up run (OUT is `-`) ends here: the first start of a new binary also
            // checks its signature and loads its pages from disk.
            if d.out == Path::new("-") {
                cx.update(|cx| cx.quit()).ok();
                return;
            }
            {
                let mut r = d.results.borrow_mut();
                r.cold_start_ms = cold;
                r.books = d.read(cx, |v, _| v.state.library.facets.total as usize);
            }
            d.settle(cx, SETTLE).await;
            d.idle(cx, "Library (grid)").await;
            // The book is the latest book that the library added: `tools/make-library` makes
            // it the same text in each library. The page turns and the finds start in the
            // middle chapter of that book. The first row is not that book: the list
            // sorts by the last read, and the last run read a book.
            let book = d.read(cx, |v, _| {
                v.state
                    .library
                    .rows
                    .iter()
                    .max_by_key(|row| (row.date_added, row.id))
                    .expect("a book in the library")
                    .id
            });
            // The reader opens the book at the same place in each run and in each library.
            // The last run moved the place. A progress later than the stored place moves
            // the place (`Core::reader_book`), and a progress equal to the stored progress
            // records nothing: so a progress 1 % lower comes first.
            let shown = d.read(cx, |v, _| v.state.library.current.clone());
            if let Some(shown) = shown {
                for percent in [OPEN_PERCENT - 1., OPEN_PERCENT] {
                    progress
                        .record_progress(&shown, book, percent)
                        .expect("the progress of the first book");
                }
            }
            d.settle(cx, SETTLE).await;

            d.visit_all(cx, book, true).await;
            d.settle(cx, SETTLE).await;
            let (rss1, foot1) = (sys::rss(), sys::footprint());
            d.visit_all(cx, book, false).await;
            d.visit_all(cx, book, false).await;
            d.settle(cx, SETTLE).await;
            let (rss3, foot3) = (sys::rss(), sys::footprint());
            {
                let mut r = d.results.borrow_mut();
                r.rss_first_visit_mb = mb(rss1);
                r.rss_third_visit_mb = mb(rss3);
                r.footprint_first_visit_mb = mb(foot1);
                r.footprint_third_visit_mb = mb(foot3);
            }
            eprintln!(
                "RSS after visit 1: {:.0} MB; after visit 3: {:.0} MB",
                mb(rss1),
                mb(rss3)
            );
            d.save();

            // The find bar comes before the library queries, so its memory reading holds
            // what it uses, not the covers of the queries.
            d.update(cx, move |v, _, cx| v.select_book(book, cx));
            d.settle(cx, SETTLE).await;
            d.update(cx, |v, window, cx| v.open_reader(window, cx));
            d.settle(cx, SETTLE).await;
            let reader = d.read(cx, |v, _| v.reader.clone()).unwrap();
            let middle = cx
                .update(|cx| reader.read(cx).model.doc.book.chapters.len() as u32 / 2)
                .unwrap();
            cx.update(|cx| reader.update(cx, |r, cx| r.go_to(middle, 0, cx)))
                .unwrap();
            d.settle(cx, SETTLE).await;
            for _ in 0..3 {
                for query in SEARCHES {
                    let r = reader.clone();
                    d.search(
                        cx,
                        &format!("Find in the book: \"{query}\""),
                        move |_, _, cx| r.update(cx, |r, cx| r.start_find(query, None, true, cx)),
                        move |v, cx| {
                            v.reader
                                .as_ref()
                                .is_some_and(|r| r.read(cx).find_done(query))
                        },
                    )
                    .await;
                }
            }
            d.idle(cx, "Reader: find").await;
            cx.update(|cx| reader.update(cx, |r, cx| r.close_find(cx)))
                .unwrap();
            d.settle(cx, SETTLE).await;
            cx.update(|cx| reader.update(cx, |r, cx| r.close(cx)))
                .unwrap();
            d.settle(cx, SETTLE).await;
            d.update(cx, |v, _, cx| v.back_to_library(cx));
            d.settle(cx, SETTLE).await;
            d.save();

            let facets = d.read(cx, |v, _| v.state.library.facets.clone());
            for _ in 0..3 {
                for (label, status) in status_tabs() {
                    d.query(cx, &format!("Status tab: {label}"), move |v, _, cx| {
                        v.set_status_tab(status, cx)
                    })
                    .await;
                }
                d.query(cx, "Status tab: All (back)", |v, _, cx| {
                    v.set_status_tab(None, cx)
                })
                .await;
                let filters = [
                    (FacetKind::Shelf, facets.shelves.first()),
                    (FacetKind::Author, facets.authors.first()),
                    (FacetKind::Series, facets.series.first()),
                    (FacetKind::Language, facets.languages.first()),
                ];
                for (kind, value) in filters {
                    let Some(value) = value.map(|v| v.value.clone()) else {
                        continue;
                    };
                    let v2 = value.clone();
                    d.query(cx, &format!("Filter: {kind:?} on"), move |v, _, cx| {
                        v.toggle_facet(kind, &value, cx)
                    })
                    .await;
                    d.query(cx, &format!("Filter: {kind:?} off"), move |v, _, cx| {
                        v.toggle_facet(kind, &v2, cx)
                    })
                    .await;
                }
                d.query(cx, "Search: \"the\"", |v, _, cx| {
                    v.state.library.set_search("the");
                    v.refresh(cx)
                })
                .await;
                d.query(cx, "Search: cleared", |v, _, cx| {
                    v.state.library.set_search("");
                    v.refresh(cx)
                })
                .await;
                for key in SortKey::ALL {
                    d.query(cx, &format!("Sort: {}", key.label()), move |v, _, cx| {
                        v.choose_sort(key, cx)
                    })
                    .await;
                }
                d.query(cx, "Sort: Date added (back)", |v, _, cx| {
                    v.choose_sort(SortKey::DateAdded, cx)
                })
                .await;
            }
            // Leave the sort as it started: date added, descending.
            let descending = d.read(cx, |v, _| v.state.library.query.descending);
            if !descending {
                d.update(cx, |v, _, cx| v.choose_sort(SortKey::DateAdded, cx));
            }

            // Scrolling: a steady scroll, then a fast fling, from the top.
            d.scroll(cx, "grid", &[(40., 180), (160., 120)]).await;
            d.update(cx, |v, _, cx| v.set_layout(Layout::List, cx));
            d.scroll(cx, "list", &[(40., 180), (160., 120)]).await;
            d.update(cx, |v, _, cx| v.set_layout(Layout::Grid, cx));

            d.save();
            d.update(cx, move |v, _, cx| v.select_book(book, cx));
            d.settle(cx, SETTLE).await;
            d.update(cx, |v, window, cx| v.open_reader(window, cx));
            d.settle(cx, SETTLE).await;
            let reader = d.read(cx, |v, _| v.reader.clone()).unwrap();
            let middle = cx
                .update(|cx| reader.read(cx).model.doc.book.chapters.len() as u32 / 2)
                .unwrap();
            cx.update(|cx| reader.update(cx, |r, cx| r.go_to(middle, 0, cx)))
                .unwrap();
            d.settle(cx, SETTLE).await;
            let original = cx.update(|cx| reader.read(cx).model.doc.settings).unwrap();
            for kind in [
                PageTurn::Slide,
                PageTurn::Cover,
                PageTurn::Fade,
                PageTurn::Curl,
                PageTurn::Flip,
            ] {
                d.page_turns(cx, kind, 12).await;
            }
            // The column of the view Scroll, from the middle of the book: a steady scroll,
            // then a fast fling, across the chapters.
            cx.update(|cx| {
                reader.update(cx, |r, cx| {
                    r.set_settings(
                        ReaderSettings {
                            view: ReadingView::Scroll,
                            ..original
                        },
                        cx,
                    )
                })
            })
            .unwrap();
            d.scroll(cx, "reader", &[(40., 180), (160., 120)]).await;
            cx.update(|cx| reader.update(cx, |r, cx| r.set_settings(original, cx)))
                .unwrap();
            cx.update(|cx| reader.update(cx, |r, cx| r.close(cx)))
                .unwrap();
            d.settle(cx, SETTLE).await;
            d.update(cx, |v, _, cx| v.back_to_library(cx));
            d.settle(cx, SETTLE).await;
            d.results.borrow_mut().peak_rss_mb = mb(sys::peak_rss());
            d.save();

            for other in &others {
                let (to, name) = (other.id.clone(), other.name.clone());
                let back = current.id.clone();
                let t = to.clone();
                let ms = d
                    .timed(
                        cx,
                        &format!("Switch to {name}"),
                        move |v, _, cx| v.select_library(to, cx),
                        move |v, _| {
                            v.state.library.current.as_ref() == Some(&t)
                                && !v.state.library.rows.is_empty()
                        },
                    )
                    .await;
                d.results.borrow_mut().library_switches.insert(name, ms);
                let b = back.clone();
                d.timed(
                    cx,
                    "Switch back",
                    move |v, _, cx| v.select_library(back, cx),
                    move |v, _| {
                        v.state.library.current.as_ref() == Some(&b)
                            && !v.state.library.rows.is_empty()
                    },
                )
                .await;
            }

            d.save();
            eprintln!("DONE {}", d.out.display());
            cx.update(|cx| cx.quit()).ok();
        })
        .detach();
    });
}
