//! What only a window of the system shows: the events of AppKit, the frame requests of an idle
//! window, and the frame of a window on its screen. A test that needs none of these belongs in
//! `crates/ryn-ui-layout`, which the gate runs.
//!
//! This binary has no libtest harness, because GPUI must create its app on the main thread of the
//! process.

use std::cell::Cell;
use std::path::PathBuf;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{AppContext, AsyncApp, ListOffset, WindowHandle, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;
use ryn_view::state::Layout;

type Library = WindowHandle<LibraryWindow>;
type Running<'a> = Pin<Box<dyn Future<Output = ()> + 'a>>;
type Test = (
    &'static str,
    for<'a> fn(&'a mut AsyncApp, Library) -> Running<'a>,
);

const TESTS: &[Test] = &[
    #[cfg(target_os = "macos")]
    (
        "a_notch_of_a_mouse_wheel_moves_the_list_in_steps_and_not_at_once",
        |cx, window| Box::pin(a_notch_moves_the_list_in_steps(cx, window)),
    ),
    (
        "a_window_at_rest_uses_almost_no_cpu_and_its_next_frame_still_comes",
        |cx, window| Box::pin(a_window_at_rest(cx, window)),
    ),
    (
        "settings_takes_the_height_of_its_tab_and_stays_on_the_screen",
        |cx, _| Box::pin(settings_takes_the_height_of_its_tab(cx)),
    ),
];

const BOOKS: u64 = 600;
const LIMIT: Duration = Duration::from_secs(10);

struct Backend;

impl PartialBackend for Backend {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![LibraryInfo {
            id: LibraryId("main".into()),
            name: "Main".into(),
            data_folder: PathBuf::from("/libraries/main"),
        }])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok((1..=BOOKS).map(book).collect())
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
}

fn book(id: u64) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec!["An Author".into()],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec!["eng".into()],
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

async fn pause(cx: &AsyncApp, time: Duration) {
    cx.background_executor().timer(time).await;
}

/// It reads the window and asks for no frame.
async fn wait_for<T: gpui::Render>(
    cx: &mut AsyncApp,
    window: WindowHandle<T>,
    what: &str,
    done: impl Fn(&T, &gpui::Window) -> bool,
) {
    let started = Instant::now();
    while !window
        .update(cx, |view, window, _| done(view, window))
        .expect("the window is open")
    {
        assert!(started.elapsed() < LIMIT, "timed out: {what}");
        pause(cx, Duration::from_millis(10)).await;
    }
}

async fn show_line(cx: &mut AsyncApp, window: Library, line: u64) {
    window
        .update(cx, |view, _, cx| {
            view.scroll_books_to(ListOffset {
                item_ix: line as usize,
                offset_in_item: px(0.),
            });
            cx.notify();
        })
        .unwrap();
    // Only a draw measures the line.
    wait_for(cx, window, "the new line", |view, _| {
        view.book_in_view(BookId(line + 1))
    })
    .await;
}

#[cfg(target_os = "macos")]
async fn a_notch_moves_the_list_in_steps(cx: &mut AsyncApp, window: Library) {
    show_line(cx, window, 0).await;
    let top = |cx: &mut AsyncApp| {
        window
            .update(cx, |view, _, _| {
                let top = view.books_list_top();
                (top.item_ix, f32::from(top.offset_in_item))
            })
            .unwrap()
    };
    let start = top(cx);
    wheel_notch(-3);
    assert_eq!(top(cx), start, "the notch moved the list at once");
    let mut places = vec![start];
    let started = Instant::now();
    while places.len() < 4 {
        assert!(started.elapsed() < LIMIT, "the list stands: {places:?}");
        pause(cx, Duration::from_millis(4)).await;
        let now = top(cx);
        if places.last() != Some(&now) {
            places.push(now);
        }
    }
}

/// Without the pause of the frame requests, an idle window takes 1.0 to 1.6 % of a CPU
/// (`vendor/gpui/READWYN.md`).
async fn a_window_at_rest(cx: &mut AsyncApp, window: Library) {
    show_line(cx, window, 0).await;
    pause(cx, Duration::from_secs(2)).await;
    let (cpu, start) = (ryn_test_rules::cpu::process_cpu_time(), Instant::now());
    pause(cx, Duration::from_secs(3)).await;
    let used = ryn_test_rules::cpu::process_cpu_time() - cpu;
    let percent = used.as_secs_f64() / start.elapsed().as_secs_f64() * 100.;
    println!("a window at rest uses {percent:.2} % of a CPU");
    assert!(percent < 0.5, "a window at rest uses {percent:.2} % CPU");

    // With `test-support`, GPUI draws a change at once. Only the display runs this callback.
    let came = Rc::new(Cell::new(false));
    let set = came.clone();
    window
        .update(cx, |_, window, _| {
            window.on_next_frame(move |_, _| set.set(true));
        })
        .unwrap();
    wait_for(cx, window, "a frame after the rest", |_, _| came.get()).await;
}

async fn settings_takes_the_height_of_its_tab(cx: &mut AsyncApp) {
    let settings = cx
        .update(|cx| ryn_ui::settings::open(Some(Tab::Services), cx))
        .unwrap()
        .expect("the Settings window opens");
    let height = |cx: &mut AsyncApp| {
        settings
            .update(cx, |_, window, _| window.viewport_size().height)
            .unwrap()
    };
    let mut short = height(cx);
    loop {
        pause(cx, Duration::from_millis(300)).await;
        let now = height(cx);
        if now == short {
            break;
        }
        short = now;
    }

    show_tab(cx, settings, Tab::Reading);
    wait_for(cx, settings, "a taller window for Reading", |_, window| {
        window.viewport_size().height > short + px(100.)
    })
    .await;
    let (bounds, content, screen) = settings
        .update(cx, |_, window, cx| {
            let screen = window.display(cx).unwrap().bounds();
            (window.bounds(), window.viewport_size().height, screen)
        })
        .unwrap();
    println!("Services {short}, Reading {content}, {bounds:?} on {screen:?}");
    assert!(
        bounds.top() >= screen.top() && bounds.bottom() <= screen.bottom(),
        "{bounds:?} on {screen:?}"
    );
    assert!(
        content <= screen.size.height * 0.8,
        "{content} on {screen:?}"
    );

    show_tab(cx, settings, Tab::Services);
    wait_for(cx, settings, "the height of Services again", |_, window| {
        window.viewport_size().height == short
    })
    .await;
    settings
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
}

fn show_tab(cx: &mut AsyncApp, settings: WindowHandle<SettingsWindow>, tab: Tab) {
    settings
        .update(cx, |view, window, cx| view.show_tab(tab, window, cx))
        .unwrap();
}

#[cfg(target_os = "macos")]
fn wheel_notch(lines: i32) {
    use core_graphics::geometry::{CGPoint, CGRect};
    use objc::runtime::{Class, Object};
    use objc::{class, msg_send, sel, sel_impl};
    use std::ffi::c_void;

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
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(cf: *const c_void);
    }
    const UNIT_LINE: u32 = 1;

    unsafe {
        let gpui = Class::get("GPUIView").expect("GPUI has a view class");
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let windows: *mut Object = msg_send![app, windows];
        let count: usize = msg_send![windows, count];
        let view = (0..count)
            .find_map(|i| {
                let window: *mut Object = msg_send![windows, objectAtIndex: i];
                let content: *mut Object = msg_send![window, contentView];
                if content.is_null() {
                    return None;
                }
                let subviews: *mut Object = msg_send![content, subviews];
                let n: usize = msg_send![subviews, count];
                (0..n).find_map(|j| {
                    let view: *mut Object = msg_send![subviews, objectAtIndex: j];
                    let is_gpui: bool = msg_send![view, isKindOfClass: gpui];
                    is_gpui.then_some(view)
                })
            })
            .expect("the window has a GPUI view");
        let frame: CGRect = msg_send![view, frame];
        let screens: *mut Object = msg_send![class!(NSScreen), screens];
        let primary: *mut Object = msg_send![screens, objectAtIndex: 0usize];
        let screen: CGRect = msg_send![primary, frame];
        let event = CGEventCreateScrollWheelEvent2(std::ptr::null(), UNIT_LINE, 1, lines, 0, 0);
        // GPUI reads the screen location of an event without a window as a location in its window,
        // from the bottom left.
        CGEventSetLocation(
            event,
            CGPoint::new(
                frame.size.width / 2.,
                screen.size.height - frame.size.height / 2.,
            ),
        );
        let ns_event: *mut Object = msg_send![class!(NSEvent), eventWithCGEvent: event];
        let _: () = msg_send![view, scrollWheel: ns_event];
        CFRelease(event);
    }
}

thread_local! {
    static RUNNING: Cell<&'static str> = const { Cell::new("the start of the app") };
}

/// `ryn-test-log target` and `tools/repair` read these lines of libtest.
fn summary(result: &str, passed: usize, failed: usize, filtered: usize) {
    println!(
        "\ntest result: {result}. {passed} passed; {failed} failed; 0 ignored; 0 measured; \
         {filtered} filtered out; finished in 0.00s"
    );
}

fn main() {
    if std::env::var_os("RYN_WINDOW_TESTS").is_none() {
        eprintln!("skipped: these tests open windows; run them with tools/readwyn-vm test");
        return;
    }
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.iter().any(|a| a == "--list") {
        if !arguments.iter().any(|a| a == "--ignored") {
            for (name, _) in TESTS {
                println!("{name}: test");
            }
        }
        return;
    }
    let named = |name: &str| arguments.iter().any(|a| a == name);
    let all = !TESTS.iter().any(|(name, _)| named(name));
    let tests: Vec<Test> = TESTS
        .iter()
        .filter(|(name, _)| all || named(name))
        .copied()
        .collect();
    let filtered = TESTS.len() - tests.len();

    // A panic cannot unwind through the frames of AppKit: the process would abort without a result.
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        report(panic);
        println!("test {} ... FAILED", RUNNING.get());
        summary("FAILED", 0, 1, TESTS.len() - 1);
        std::process::exit(101);
    }));

    println!("running {} tests", tests.len());
    ryn_ui::application().unwrap().run(move |cx| {
        ryn_ui::install(cx);
        let window = cx
            .open_window(ryn_ui::window_options(cx), |window, cx| {
                cx.new(|cx| LibraryWindow::new(Arc::new(Backend), window, cx))
            })
            .expect("the window opens");
        cx.activate(true);
        cx.spawn(async move |cx| {
            window
                .update(cx, |view, _, cx| view.set_layout(Layout::List, cx))
                .unwrap();
            wait_for(cx, window, "the list", |view, _| {
                !view.is_busy() && view.state.library.rows.len() == BOOKS as usize
            })
            .await;
            for (name, test) in &tests {
                RUNNING.set(name);
                test(cx, window).await;
                println!("test {name} ... ok");
            }
            summary("ok", tests.len(), 0, filtered);
            std::process::exit(0);
        })
        .detach();
    });
}
