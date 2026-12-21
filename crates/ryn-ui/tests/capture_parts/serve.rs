//! `capture --serve CONTROL`: one process shows many screens, one after another, on the
//! requests of the driver `ryn-vnc capture` (tools/vnc/src/capture.rs).
//!
//! The driver writes one request into the file CONTROL, and replaces it with the next one:
//!
//! - `show N THEME SCREEN`: the process shows SCREEN in THEME, as `capture THEME SCREEN`
//!   does. It prints `SHOW N THEME SCREEN`, then the lines `DISPLAY`, `POPOVER`, and
//!   `CONTENT` of the screen, then the lines `CONTENT` again each time that the window
//!   manager moves a window, and `READY N` once the bounds stayed the same for 0.5 s.
//! - `clear N`: the process closes every window, resets the state that outlives a screen,
//!   and prints `CLEARED N`. The driver then takes the frame of the screen without the
//!   windows (`judge` of the driver).
//!
//! N grows with each request. A process that must end before SCREEN prints `RESTART N` and
//! exits: the driver starts a new process, which reads the same request at its start
//! (`own_process`). The first request comes before the start of the app: its languages
//! come before the first text, as in `capture THEME SCREEN`.
//!
//! A process ends 10 minutes after the last request.

use super::*;

use std::path::Path;

/// The time after which a process without a new request ends.
const IDLE_LIMIT: Duration = Duration::from_secs(600);

/// The steady time of the bounds before `READY`, and the longest wait for it. The window
/// manager can move a window after it maps (X11). The first bounds come 1.5 s after the
/// window opens (`show`).
const STEADY: Duration = Duration::from_millis(500);
const STEADY_LIMIT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, PartialEq)]
enum Control {
    Show {
        n: u64,
        theme: String,
        screen: String,
    },
    Clear {
        n: u64,
    },
}

fn parse(text: &str) -> Option<Control> {
    let mut words = text.split_whitespace();
    let kind = words.next()?;
    let n = words.next()?.parse().ok()?;
    match kind {
        "show" => Some(Control::Show {
            n,
            theme: words.next()?.to_owned(),
            screen: words.next()?.to_owned(),
        }),
        "clear" => Some(Control::Clear { n }),
        _ => None,
    }
}

fn read(control: &Path) -> Option<Control> {
    parse(&std::fs::read_to_string(control).ok()?)
}

/// True if SCREEN needs a process of its own. The decisions of `capture_languages` hold
/// for the whole process: the language of the app (`ryn_text::set_language`) and the
/// fonts of the system (`system_fonts::assume`). A font that the reader adds
/// (`reader-text-added`) stays in the text system of the process.
fn own_process(screen: &str) -> bool {
    screen.starts_with("library-language-offer")
        || screen.starts_with("reader-text-added")
        || matches!(screen, "han-forms" | "reader-script-offer")
}

pub fn run(control: PathBuf) {
    let started = Instant::now();
    let first = loop {
        if let Some(request @ Control::Show { .. }) = read(&control) {
            break request;
        }
        if started.elapsed() > Duration::from_secs(60) {
            eprintln!("capture: no request in {}", control.display());
            std::process::exit(2);
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    if let Control::Show { screen, .. } = &first {
        capture_languages(screen);
    }
    ryn_ui::application().run(move |cx: &mut App| {
        ryn_ui::install(cx);
        // The X11 client of GPUI stops when its last window closes: a window that never
        // maps keeps the process between two screens (`vendor/gpui/READWYN.md`, "A hidden
        // window on X11").
        let keeper = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        point(px(0.), px(0.)),
                        size(px(1.), px(1.)),
                    ))),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Keeper),
            )
            .expect("the hidden window opens");
        let backend = Arc::new(DesignBackend::new(""));
        cx.spawn(async move |cx| serve(cx, backend, control, first, keeper.into()).await)
            .detach();
    });
}

async fn serve(
    cx: &mut AsyncApp,
    backend: Arc<DesignBackend>,
    control: PathBuf,
    first: Control,
    keeper: gpui::AnyWindowHandle,
) {
    let mut request = first;
    // The windows and the screen that show now, and the last screen of this process.
    let mut shown: Option<(Shown, String)> = None;
    let mut last: Option<String> = None;
    loop {
        match &request {
            Control::Show { n, theme, screen } => {
                if last
                    .as_deref()
                    .is_some_and(|last| own_process(last) || own_process(screen))
                {
                    println!("RESTART {n}");
                    std::process::exit(0);
                }
                if shown.take().is_some() {
                    clear(cx, keeper).await;
                }
                println!("SHOW {n} {theme} {screen}");
                let asked = Request::new(theme, screen);
                let windows = show(cx, &backend, &asked).await;
                settle_bounds(cx, &windows, &asked.screen).await;
                println!("READY {n}");
                shown = Some((windows, asked.screen));
                last = Some(screen.clone());
            }
            Control::Clear { n } => {
                if shown.take().is_some() {
                    clear(cx, keeper).await;
                }
                println!("CLEARED {n}");
            }
        }
        request = next_request(cx, &control, &request, shown.as_ref()).await;
    }
}

/// The bounds of the content of the library window and of the window over it.
fn bounds(cx: &mut AsyncApp, windows: &Shown) -> Vec<[f32; 4]> {
    let mut out = Vec::new();
    if let Ok(b) = windows
        .window
        .update(cx, |_, window, _| content_bounds(window))
    {
        out.push(b);
    }
    if let Some(overlay) = windows.overlay
        && let Ok(b) = overlay.update(cx, |_, window, _| content_bounds(window))
    {
        out.push(b);
    }
    out
}

/// Prints the bounds again each time that they change, until they stay the same for
/// `STEADY`. The last `CONTENT` line is the window over the library window, if the screen
/// has one, as in `show`.
async fn settle_bounds(cx: &mut AsyncApp, windows: &Shown, screen: &str) {
    let tick = Duration::from_millis(250);
    let started = Instant::now();
    let mut steady_since = Instant::now();
    let mut last = bounds(cx, windows);
    while steady_since.elapsed() < STEADY && started.elapsed() < STEADY_LIMIT {
        cx.background_executor().timer(tick).await;
        settle_pointer(cx, windows.window, screen);
        let now = bounds(cx, windows);
        if now != last {
            for [x, y, width, height] in &now {
                println!("CONTENT {x} {y} {width} {height}");
            }
            last = now;
            steady_since = Instant::now();
        }
    }
}

/// Closes every window and resets the state that outlives a screen in the process, so that
/// the next screen shows as in a new process.
async fn clear(cx: &mut AsyncApp, keeper: gpui::AnyWindowHandle) {
    // A speaking screen (`lookup-phrase`) keeps a thread of the backend in `speak`.
    SPEECH_STOPPED.store(true, std::sync::atomic::Ordering::SeqCst);
    let _ = cx.update(|cx| {
        for handle in cx.windows() {
            if handle.window_id() == keeper.window_id() {
                continue;
            }
            let _ = handle.update(cx, |_, window, _| window.remove_window());
        }
    });
    let started = Instant::now();
    while cx.update(|cx| cx.windows().len() > 1).unwrap_or(false)
        && started.elapsed() < Duration::from_secs(2)
    {
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
    let _ = cx.update(|cx| {
        // `theme::activate` of the next screen reads Stronger contrast from it.
        cx.set_global(ryn_ui::theme::ActiveAppearance(Appearance::default()));
        ryn_ui::shared::hub(cx).update(cx, |hub, _| hub.current_library = None);
    });
    ryn_view::reader::model::remembered::forget();
    // The X server and the window manager take the windows off the screen.
    cx.background_executor()
        .timer(Duration::from_millis(100))
        .await;
}

/// Waits for a request other than `handled`, and moves the pointer of GPUI to its spot
/// each 500 ms meanwhile, as `capture THEME SCREEN` does after its bounds.
async fn next_request(
    cx: &mut AsyncApp,
    control: &Path,
    handled: &Control,
    shown: Option<&(Shown, String)>,
) -> Control {
    let started = Instant::now();
    let mut ticks = 0u32;
    loop {
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
        if let Some(request) = read(control)
            && request != *handled
        {
            return request;
        }
        if started.elapsed() > IDLE_LIMIT {
            eprintln!("capture: no request for {} s", IDLE_LIMIT.as_secs());
            std::process::exit(0);
        }
        ticks += 1;
        if ticks.is_multiple_of(5)
            && let Some((windows, screen)) = shown
        {
            settle_pointer(cx, windows.window, screen);
        }
    }
}

/// The view of the window that never maps.
struct Keeper;

impl gpui::Render for Keeper {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        gpui::div()
    }
}
