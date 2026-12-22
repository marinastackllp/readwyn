//! Shows one screen of the app in one theme, over the sample data of the Readwyn design
//! system's previews, so a screen capture compares with the preview.
//!
//! This binary opens a window. It runs only in the VM: the driver `ryn-vnc capture` sets
//! `RYN_CAPTURE=1`. Without the variable the binary exits at once with status 0, so a
//! plain `cargo test` opens no window.
//!
//! Usage: `capture THEME SCREEN`, or `capture --serve CONTROL`. THEME is `light` or `dark`,
//! with an accent after a hyphen (`dark-mint`). The default of `SCREENS` of
//! `tools/readwyn-vm` lists the screens of a full run. `show` takes more screens.
//!
//! With `--serve`, one process shows many screens, one after another, on the requests in the
//! file CONTROL (`capture_parts/serve.rs`). The captures of Linux use it, and the captures
//! of macOS start one process for each screen. Each screen shows as in a new process: one
//! backend serves every screen (`DesignBackend::show`), and `serve::clear` resets the state
//! that outlives a screen. The screens of `serve::own_process` get a process of their own.
//!
//! The covers of the sample books are in the binary (`capture/covers.rs`): the files of
//! `design/quire/covers/`, which `ryn-make-brand covers` draws. No variable names another
//! folder of covers, so a capture never shows the cover of a publisher.
//!
//! `RYN_SCRIPT_FONTS` names a folder with the Readwyn fonts of scripts, as `Script Fonts/` of
//! the app holds them (`capture_parts/readwyn_fonts.rs`): each script with files there draws
//! with its Readwyn font, and the capture assumes no font of the system for it.
//!
//! `SCREEN@WIDTH` shows SCREEN in a window WIDTH px wide, for example `book-long-end@1074`.
//!
//! With THEME and SCREEN, the binary opens a window and stays open until it is killed. It
//! prints the screen bounds of the window content as `CONTENT x y width height` once the
//! screen is ready.
//!
//! On a Linux build machine without a desktop (for example an Incus container of the build
//! server), the binary captures a screen under an X server without a screen
//! (`docs/platforms/linux.md`, "Captures on a build machine without a screen"). `RYN_CAPTURE`
//! is set only on that machine, so the window opens there, not on the Mac:
//!
//! - Install the packages `xvfb`, `openbox`, `imagemagick`, and `mesa-vulkan-drivers`
//!   (lavapipe, the Vulkan driver that runs on the CPU).
//! - Build the binary with `cargo test -p ryn-ui --test capture --no-run`. The last line of
//!   the build gives its path: `Executable tests/capture.rs (target/debug/deps/capture-<hash>)`.
//! - Start the X server and a window manager: `Xvfb :99 -screen 0 1600x1200x24 -nolisten tcp`
//!   and `DISPLAY=:99 openbox`.
//! - Start `DISPLAY=:99 VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json RYN_CAPTURE=1
//!   <binary> THEME SCREEN`. When the binary prints `CONTENT`, wait 3.5 s, because the window
//!   manager can move the window. Then crop the screen to the last `CONTENT` bounds:
//!   `DISPLAY=:99 import -window root -crop <width>x<height>+<x>+<y> +repage OUT.png`. Then
//!   stop the binary. The scale of the X server is 1, so the bounds are pixels.
//! - For a hover capture, install `xdotool` and run `DISPLAY=:99 xdotool mousemove X Y` after
//!   the binary prints `CONTENT`. Then wait about 1.5 s before the crop.
//! - Render a board on the same machine with headless Chrome: `google-chrome --headless=new
//!   --no-sandbox --hide-scrollbars --window-size=<w>,<h> --screenshot=OUT.png file://<copy
//!   of the board>`. Chrome as root needs `--no-sandbox`. The size comes from
//!   `design/quire/canvas.json`. In the copy, link `quire.css` by its absolute path, and for
//!   the Dark scheme replace `class="win light"` with `class="win dark"`.
//!
//! Under openbox, the window manager draws the frame of the window, so the app draws no
//! window controls in the top bar, and the crop leaves out the frame.

#[path = "capture_parts/comics.rs"]
mod comics;
#[path = "capture_parts/maths.rs"]
mod maths;
#[path = "capture_parts/readwyn_fonts.rs"]
mod readwyn_fonts;
#[path = "capture_parts/serve.rs"]
mod serve;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::Focusable;
use gpui::{
    App, AppContext, AsyncApp, Bounds, WindowBounds, WindowHandle, WindowOptions, point, px, size,
};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderView;
use ryn_ui::reader::bookmarks::ContentsTab;
use ryn_ui::window::{Menu, MenuSpot};
use ryn_view::reader::model::HighlightPopover;
use ryn_view::state::{BookTab, FacetKind, Layout, NotebookView, Screen};

const ADDED_FONT: u64 = 77;

#[path = "capture/stats.rs"]
mod stats_samples;

#[path = "capture/health.rs"]
mod health_samples;

#[path = "capture/series.rs"]
mod series_samples;

#[path = "capture/smart.rs"]
mod smart_samples;

#[path = "capture/listen.rs"]
mod listen_samples;

#[path = "capture/annotations.rs"]
mod annotation_samples;
#[path = "capture/backend_calls.rs"]
mod backend_calls;
#[path = "capture/books.rs"]
mod book_samples;
#[path = "capture/chapters.rs"]
mod chapter_samples;
#[path = "capture/covers.rs"]
mod cover_samples;
#[path = "capture/design_backend.rs"]
mod design_backend;
#[path = "capture/device_import.rs"]
mod device_import;
#[path = "capture/find.rs"]
mod find_samples;
#[path = "capture/library_screens.rs"]
mod library_screens;
#[path = "capture/lookup.rs"]
mod lookup_samples;
#[path = "capture/open_screen.rs"]
mod open_screen;
#[path = "capture/scripts.rs"]
mod scripts;
#[path = "capture/set_up.rs"]
mod set_up;
#[path = "capture/settings.rs"]
mod settings_screens;
#[path = "capture/sync.rs"]
mod sync_samples;

use annotation_samples::*;
use book_samples::*;
use chapter_samples::*;
use cover_samples::*;
use design_backend::*;
use find_samples::*;
use library_screens::*;
use lookup_samples::*;
use open_screen::*;
use scripts::*;
use set_up::*;
use settings_screens::*;
use sync_samples::*;

fn stress_title(screen: &str, id: u64) -> Option<&'static str> {
    match (screen, id) {
        ("notebook-long" | "book-long", 1) => Some(LONG_TITLE),
        _ => None,
    }
}

/// The accessibility settings of the boards. The system of the capture can ask for less
/// motion, and no board but `SettingsAccessibility.dc.html` has Less motion on ("Less
/// motion is on: pages fade." of Settings › Reading). That board has "Shapes, not only
/// colours" on too.
fn board_accessibility(screen: &str) -> ryn_api::Accessibility {
    let on = screen == "settings-accessibility";
    ryn_api::Accessibility {
        less_motion: Some(on),
        shapes: on.then_some(true),
        ..Appearance::default().accessibility
    }
}

/// The screens of an empty library: `Welcome.dc.html` and the import sheets over it.
fn empty_library(screen: &str) -> bool {
    matches!(
        screen,
        "welcome"
            | "welcome-device"
            | "welcome-import-stopped"
            | "import"
            | "import-sandbox"
            | "first-run"
    ) || screen.starts_with("introduction-")
}

/// The calibre library of `Import.dc.html` and `ImportSandbox.dc.html`: "Calibre Library"
/// in the home folder of the user of the capture, so that the sheet can name the home
/// folder "~".
fn calibre_folder() -> PathBuf {
    std::env::var_os("HOME")
        .map_or_else(|| PathBuf::from("/Users/admin"), PathBuf::from)
        .join("Calibre Library")
}

/// The screens whose board shows a toast. A toast goes 5 seconds after it shows, and the
/// capture comes later: these screens keep it, as a toast under the pointer.
fn holds_toast(screen: &str) -> bool {
    matches!(
        screen,
        "added"
            | "comic-import-error"
            | "health-small-cover-settled"
            | "notebook-edit"
            | "offline"
            | "sync-done"
            | "sync-kindle-collections-done"
            | "library-file-error"
            | "toast-long"
            | "toast-stack"
            | "library-add-progress"
            | "library-remove-undo"
    )
}

/// The screens whose board has no device card: the empty library, the import, Library
/// health (`Health*.dc.html`), and the library that does not answer
/// (`LibraryOffline.dc.html`).
fn no_device(screen: &str) -> bool {
    empty_library(screen) && !matches!(screen, "welcome-device" | "welcome-import-stopped")
        || matches!(screen, "import-progress" | "offline")
        || screen.starts_with("health-")
}

/// The screen whose sample of `capture/stats.rs` a Stats screen shows. `StatsBookMenu` is
/// the menu over a book of the month of `Stats.dc.html`: without its sample, the stats
/// never came, and the capture timed out waiting for them.
fn stats_sample_screen(screen: &str) -> &str {
    match screen {
        "stats-book-menu" => "stats",
        other => other,
    }
}

/// The screens of the books on the connected Kobo (`LibraryOnDevice.dc.html`,
/// `LibraryListOnDevice.dc.html`).
fn on_device_screen(screen: &str) -> bool {
    matches!(
        screen,
        "library-on-device" | "library-list-on-device" | "library-device-hints"
    )
}

/// The window position of the right-click on the word at canonical offset `offset`: at
/// the start of the word, near the bottom of its line.
fn word_point(r: &ReaderView, width: f32, offset: u32) -> (f32, f32) {
    let layout = r.layout(r.model.place.spread.chapter).unwrap();
    for index in 0..r.pages_per_spread() {
        let Some(page) = layout.pages.get(r.model.place.spread.page + index) else {
            continue;
        };
        for line in &page.lines {
            if let Some(f) = line
                .fragments
                .iter()
                .find(|f| f.start <= offset && offset < f.end())
            {
                let (left, top) = r.text_origin(width, index).unwrap();
                return (left + f.x + 14.0, top + line.top + line.height - 6.0);
            }
        }
    }
    panic!("the word is not on the spread");
}

async fn wait_for(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    what: &str,
    done: impl Fn(&LibraryWindow, &App) -> bool,
) {
    let started = Instant::now();
    loop {
        let ready = window
            .update(cx, |view, _, cx| !view.is_busy() && done(view, cx))
            .expect("the window is open");
        if ready {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "timed out waiting for {what}"
        );
        cx.background_executor()
            .timer(Duration::from_millis(30))
            .await;
    }
}

/// One screen to show: THEME and SCREEN of the command line, or of a request of
/// `--serve`.
struct Request {
    dark: bool,
    accent: Accent,
    /// SCREEN without its `@WIDTH`, `-end`, and `-larger` parts.
    screen: String,
    book_end: bool,
    /// `import-progress-quit`: Quit over the import, and its alert
    /// (`QuitWhileImporting.dc.html`).
    quit: bool,
    larger: ryn_api::LargerText,
    window_size: gpui::Size<gpui::Pixels>,
}

impl Request {
    fn new(theme: &str, screen: &str) -> Request {
        let theme = theme.to_owned();
        let screen = screen.to_owned();
        let (scheme, accent) = theme.split_once('-').unwrap_or((theme.as_str(), "cobalt"));
        let dark = match scheme {
            "light" => false,
            "dark" => true,
            other => panic!("unknown scheme {other}"),
        };
        let accent: Accent = serde_json::from_value(serde_json::Value::String(accent.to_owned()))
            .unwrap_or_else(|_| panic!("unknown accent {accent}"));
        let (screen, width) = match screen.split_once('@') {
            Some((base, width)) => (
                base.to_owned(),
                Some(width.parse::<f32>().expect("a window width after @")),
            ),
            None => (screen, None),
        };
        // `book-long-end` and `book-highlights-long-end` show the tab scrolled to its end.
        let (screen, book_end) = match screen.strip_suffix("-end") {
            Some(base) if base.starts_with("book-") || base.starts_with("comic-book") => {
                (base.to_owned(), true)
            }
            _ => (screen, false),
        };
        // `import-progress-quit`: the screen `import-progress` with the alert of Quit.
        let (screen, quit) = match screen.strip_suffix("-quit") {
            Some("import-progress") => ("import-progress".to_owned(), true),
            _ => (screen, false),
        };
        // `library-larger` and each other `-larger` screen show the screen with "Larger text"
        // at 125 % (`LibraryLarger.dc.html`, `BookLarger`, `ReaderLarger`, `SettingsLarger`),
        // and `-larger-150`, `-larger-175`, and `-larger-200` at the other sizes
        // (`LibraryLarger150.dc.html` ...).
        let mut larger = ryn_api::LargerText::Off;
        let mut screen = screen;
        for (suffix, size) in [
            ("-larger", ryn_api::LargerText::Percent125),
            ("-larger-150", ryn_api::LargerText::Percent150),
            ("-larger-175", ryn_api::LargerText::Percent175),
            ("-larger-200", ryn_api::LargerText::Percent200),
        ] {
            if let Some(base) = screen.strip_suffix(suffix) {
                screen = base.to_owned();
                larger = size;
                break;
            }
        }
        let mut window_size = if screen.ends_with("-narrow")
            || matches!(
                screen.as_str(),
                "libraries-many" | "footnote-long" | "footnote-long-end" | "reader-title-long"
            ) {
            size(px(960.), px(640.))
        } else if screen == "reader-wide" {
            size(px(1920.), px(1000.))
        } else if let Some(width) = contents_case_width(&screen) {
            size(px(width), px(800.))
        } else if screen.starts_with("edit-section")
            || screen.starts_with("edit-many")
            || matches!(
                screen.as_str(),
                "edit"
                    | "edit-more"
                    | "edit-voice"
                    | "edit-spine"
                    | "merge"
                    | "health-edit-details"
                    | "review-to"
            )
        {
            // The size of `EditDetails.dc.html`, `EditDetailsVoice`, `EditDetailsSection`,
            // `EditDetailsSpine`, `EditDetailsMany`, `EpubMerge`, `HealthEditDetails`, and
            // `SyncReviewTo`; `merge-bar` (`EpubMergeBar.dc.html`) is 800 px high.
            size(px(1280.), px(880.))
        } else if screen == "review" {
            // `SyncReview.dc.html`.
            size(px(1280.), px(840.))
        } else if screen == "notebook" {
            // `Notebook.dc.html`, down to the note of the blue highlight.
            size(px(1280.), px(1000.))
        } else if screen == "notebook-edit" {
            // `NotebookEdit.dc.html`, down to the highlights that this copy does not have.
            size(px(1280.), px(1090.))
        } else if screen == "notebook-words" {
            // `NotebookWords.dc.html`, down to the rule under the last word "vellichor".
            size(px(1280.), px(870.))
        } else if screen == "offline" {
            // `LibraryOffline.dc.html`: the card "Waiting to send" and the toast sit as on the
            // board.
            size(px(1280.), px(850.))
        } else {
            size(px(1280.), px(800.))
        };
        if let Some(width) = width {
            window_size.width = px(width);
        }
        Request {
            dark,
            accent,
            screen,
            book_end,
            quit,
            larger,
            window_size,
        }
    }
}

/// The window width of each capture screen of the contents panel that shows one case of
/// the column (`docs/reading/reader.md`, "The pages and the turn buttons"). These screens
/// have no board: each is a manual look that no text lies under the panel.
///
/// - `reader-contents-narrow-margins`, 974 px: the column does not fit right of the panel
///   and gets narrower beside it.
/// - `reader-contents-one-page`, 1127 px: the column of one page fits; the sheet stands at
///   the right of the window, and the ground left of it is under 32 px.
/// - `reader-contents-one-page-narrow-margins`, 1040 px: the wider column of Narrow margins
///   does not fit, where the column of Medium margins fits.
/// - `reader-contents-curl`, 974 px: a curl turn of one page beside the panel.
/// - `reader-contents-slide`, 1100 px: a slide turn of a page that keeps its column, with
///   the sheet at the right of the window.
fn contents_case_width(screen: &str) -> Option<f32> {
    match screen {
        "reader-contents-narrow-margins" | "reader-contents-curl" => Some(974.),
        "reader-contents-one-page" => Some(1127.),
        "reader-contents-one-page-narrow-margins" => Some(1040.),
        "reader-contents-slide" => Some(1100.),
        _ => None,
    }
}

fn main() {
    if std::env::var_os("RYN_CAPTURE").is_none() {
        eprintln!(
            "capture: skipped: this binary opens a window; run it with tools/readwyn-vm capture"
        );
        return;
    }
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.iter().any(|a| a == "--list") {
        return;
    }
    if arguments.get(1).is_some_and(|a| a == "--serve") {
        let Some(control) = arguments.get(2) else {
            eprintln!("usage: capture --serve CONTROL");
            std::process::exit(2);
        };
        serve::run(PathBuf::from(control));
        return;
    }
    let (Some(theme), Some(screen)) = (arguments.get(1).cloned(), arguments.get(2).cloned()) else {
        eprintln!("usage: capture THEME SCREEN | capture --serve CONTROL");
        std::process::exit(2);
    };
    capture_languages(&screen);
    let request = Request::new(&theme, &screen);
    ryn_ui::application().run(move |cx: &mut App| {
        ryn_ui::install(cx);
        let backend = Arc::new(DesignBackend::new(&request.screen));
        cx.spawn(async move |cx| {
            let shown = show(cx, &backend, &request).await;
            let (window, overlay) = (shown.window, shown.overlay);
            let screen = &request.screen;
            // On X11 the window manager can move a window after it maps: the bounds come
            // again, and the capture takes the last ones (`ryn-vnc capture`, tools/vnc).
            if cfg!(target_os = "linux") {
                for _ in 0..6 {
                    cx.background_executor()
                        .timer(Duration::from_millis(500))
                        .await;
                    settle_pointer(cx, window, screen);
                    let _ = window.update(cx, |_, window, _| print_content(window));
                    if let Some(overlay) = overlay {
                        let _ = overlay.update(cx, |_, window, _| print_content(window));
                    }
                }
                // The driver takes the shot some seconds after the last bounds.
                for _ in 0..20 {
                    cx.background_executor()
                        .timer(Duration::from_millis(500))
                        .await;
                    settle_pointer(cx, window, screen);
                }
            }
        })
        .detach();
    });
}

/// The windows of a screen: the library window, and the Settings, About, or other window
/// over it.
struct Shown {
    window: WindowHandle<LibraryWindow>,
    overlay: Option<gpui::AnyWindowHandle>,
}

/// Shows the screen of `request` over `backend`: opens its windows, brings them to the
/// state of the board, and prints `DISPLAY`, `POPOVER`, and `CONTENT` once the screen is
/// ready.
async fn show(cx: &mut AsyncApp, backend: &Arc<DesignBackend>, request: &Request) -> Shown {
    let Request {
        dark,
        accent,
        book_end,
        quit,
        larger,
        window_size,
        ..
    } = *request;
    let screen = request.screen.clone();
    backend.show(&screen);
    let backend: Arc<dyn Backend> = backend.clone();
    let window = cx
        .update(|cx| {
            ryn_ui::theme::activate(dark, accent, cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.), px(40.)),
                    window_size,
                ))),
                titlebar: Some(ryn_ui::titlebar()),
                // The window chrome of Linux, as `ryn_ui::window_options` asks for it; on
                // macOS both are None.
                window_decorations: ryn_ui::chrome::decorations(),
                app_id: ryn_ui::chrome::app_id(),
                ..Default::default()
            };
            let window = cx
                .open_window(options, |window, cx| {
                    cx.new(|cx| LibraryWindow::new(backend, window, cx))
                })
                .expect("the window opens");
            cx.activate(true);
            window
        })
        .expect("the app runs");
    wait_for(cx, window, "the library", |v, _| {
        if empty_library(&screen) {
            return v.state.library.loaded;
        }
        let books = match screen.as_str() {
            "import-progress" => 6,
            "added" => 12,
            "comic-import-error" => 11,
            "library-filter-genre" => 7,
            s if smart_samples::is_filter_screen(s) => 7,
            "library-sort-author" | "group-series-list" => 10,
            _ => 12,
        };
        // A device that needs access has no contents to read.
        v.state.library.rows.len() == books
            && (v.state.sync.device_contents.is_some()
                || matches!(screen.as_str(), "sync-access" | "sync-none")
                || mtp_blocked_screen(&screen)
                || no_device(&screen))
    })
    .await;
    window
        .update(cx, |view, window, cx| {
            set_up_screen(view, window, cx, &screen, dark, accent, larger)
        })
        .unwrap();
    match screen.as_str() {
        "health-merge" | "health-fix-case" | "health-one-name" => {
            wait_for(cx, window, "the panel", |v, _| {
                // The fixes open over the list of their check.
                v.state.health.health.is_some()
                    && (screen == "health-merge" || v.state.health.findings.is_some())
            })
            .await;
            window
                .update(cx, |view, _, cx| match screen.as_str() {
                    "health-merge" => view.open_duplicate_merge(0, cx),
                    "health-fix-case" => view.open_fix(health::FixRequest::Case { book: None }, cx),
                    _ => view.open_fix(
                        health::FixRequest::OneName {
                            book: BookId(32),
                            keep: None,
                        },
                        cx,
                    ),
                })
                .unwrap();
            wait_for(cx, window, "the sheet", |v, _| {
                match &v.state.health.sheet {
                    Some(ryn_view::health::HealthSheet::Merge(m)) => m.plan.is_some(),
                    Some(ryn_view::health::HealthSheet::Fix(f)) => f.preview.is_some(),
                    None => false,
                }
            })
            .await;
            // `HealthFixCase`: the author change stays unticked.
            if screen == "health-fix-case" {
                window
                    .update(cx, |view, _, cx| view.toggle_fix_change(2, cx))
                    .unwrap();
            }
        }
        "health-duplicates"
        | "health-checks"
        | "health-checks-not-read"
        | "health-small-cover-fetch"
        | "health-small-cover-running"
        | "health-missing-fetch"
        | "health-missing-running"
        | "health-missing-found"
        | "health-missing-none"
        | "health-missing-review" => {
            wait_for(cx, window, "the panel", |v, _| {
                v.state.health.health.is_some() && v.state.health.findings.is_some()
            })
            .await;
        }
        // `HealthChecksIgnored`: "Show 2 ignored" under the findings of Missing
        // details.
        "health-checks-ignored" => {
            wait_for(cx, window, "the panel", |v, _| {
                v.state.health.health.is_some() && v.state.health.findings.is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.toggle_ignored_findings(cx))
                .unwrap();
            // The first ignored finding shows: in a translation the findings above it can
            // put it under the end of the window. English shows it without a scroll.
            for _ in 0..10 {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                window
                    .update(cx, |view, _, cx| {
                        if view.reveal_ignored_findings() {
                            cx.notify();
                        }
                    })
                    .unwrap();
            }
        }
        // `HealthEditDetails`: "Edit details" of the finding of Frankenstein opens
        // the sheet over the panel, and the user types a description.
        "health-edit-details" => {
            wait_for(cx, window, "the panel", |v, _| {
                v.state.health.health.is_some() && v.state.health.findings.is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| {
                    view.edit_from_health(BookId(8), ryn_view::health::EditFrom::Plain, window, cx)
                })
                .unwrap();
            wait_for(cx, window, "the sheet", |v, _| v.edit_open()).await;
            window
                .update(cx, |view, _, cx| {
                    let form = view.edit_form_mut().unwrap();
                    form.values.description =
                        "Victor Frankenstein builds a creature from dead matter and gives it life."
                            .into();
                    view.edit_changed(cx);
                })
                .unwrap();
        }
        // `HealthSmallCoverSettled`: "Fetch a cover" of a book that no source has
        // a taller cover for, then the toast.
        "health-small-cover-settled" => {
            wait_for(cx, window, "the panel", |v, _| {
                v.state.health.health.is_some() && v.state.health.findings.is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| {
                    view.edit_from_health(
                        BookId(1),
                        ryn_view::health::EditFrom::FetchCover,
                        window,
                        cx,
                    )
                })
                .unwrap();
            wait_for(cx, window, "the toast", |v, _| {
                v.state.notices.message.as_deref() == Some(ryn_view::health::no_taller_cover())
            })
            .await;
        }
        _ => {}
    }
    // The Settings or About window of the screen: its content is the capture.
    let mut overlay: Option<gpui::AnyWindowHandle> = None;
    match screen.as_str() {
        other if comics::opens_reader(other) => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            let private = screen == "comic-bookmarks-private";
            window
                .update(cx, |view, _, cx| view.open_reader_as(private, cx))
                .unwrap();
            wait_for(cx, window, "the comic", |v, _| v.comic.is_some()).await;
            window
                .update(cx, |view, _, cx| {
                    let comic = view.comic.clone().unwrap();
                    comic.update(cx, |comic, cx| match screen.as_str() {
                        "comic-fit-width" => comic.set_fit(ryn_view::comic::layout::Fit::Width, cx),
                        "comic-zoom" => comic.set_zoom(1.5, cx),
                        // `ComicReaderError.dc.html`: a bookmark that the disk refused.
                        "comic-error" => comic.show_notice(
                            ryn_view::reader::source::Notice::failure(
                                ryn_api::fault::Fault::ReadOnly.message(),
                            ),
                            cx,
                        ),
                        // `ComicReaderFullScreen.dc.html`: the window keeps its size.
                        "comic-full-screen" => {
                            let _ = comic.full_screen.state.toggle(false);
                            cx.notify();
                        }
                        other if comics::shows_bookmarks(other) => {
                            comic.toggle_bookmarks(cx);
                            if other == "comic-bookmarks-remove" {
                                comic.show_remove("page-2", cx);
                            }
                        }
                        _ => {}
                    });
                })
                .unwrap();
            wait_for(cx, window, "the pages", |v, cx| {
                v.comic
                    .as_ref()
                    .is_some_and(|c| c.read(cx).pages_ready() && c.read(cx).bookmark_pages_ready())
            })
            .await;
            if comics::shows_bookmarks(&screen) {
                // The pages of the rows decode after they extract.
                cx.background_executor()
                    .timer(Duration::from_millis(800))
                    .await;
            }
        }
        "comic-book" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
        }
        "comic-book-details" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.set_book_tab(BookTab::Details, window, cx)
                })
                .unwrap();
            if book_end {
                // `comic-book-details-end`: the rest of the tab.
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                window
                    .update(cx, |view, _, cx| {
                        view.scroll_book_to_end();
                        cx.notify();
                    })
                    .unwrap();
            }
        }
        other if other.starts_with("stats") => {
            wait_for(cx, window, "the stats", |v, _| {
                v.state.stats.stats.is_some()
            })
            .await;
            // "More actions" of the first book of Books finished over Stats, with
            // its Status submenu (`StatsBookMenu`).
            if other == "stats-book-menu" {
                window
                    .update(cx, |view, _, cx| {
                        let first = view
                            .state
                            .stats
                            .stats
                            .as_ref()
                            .and_then(|s| s.finished.first())
                            .map(|b| b.row.id);
                        if let Some(book) = first {
                            view.open_book_menu_over_stats(book, 0, cx);
                        }
                    })
                    .unwrap();
                wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                window
                    .update(cx, |view, _, cx| view.open_more_status(cx))
                    .unwrap();
            }
            if other.ends_with("-end") {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                window
                    .update(cx, |view, _, cx| {
                        view.scroll_stats_to_end();
                        cx.notify();
                    })
                    .unwrap();
            }
        }
        other if stats_samples::story_screen(other).is_some() => {
            let (pick, moment) = stats_samples::story_screen(other).unwrap();
            wait_for(cx, window, "the story", |v, _| {
                v.state
                    .stats
                    .story
                    .as_ref()
                    .is_some_and(|s| s.review.is_some())
            })
            .await;
            window
                .update(cx, |view, _, cx| {
                    // The card at a set time, with the clock stopped, so that each capture
                    // draws the same bar and the same words (`docs/reading/stats.md`, "The
                    // story plays").
                    view.stop_story_clock();
                    if let Some(story) = view.state.stats.story.as_mut() {
                        use ryn_view::stats::{self as v, StoryCard};
                        let cards = story.cards();
                        let index = match pick {
                            stats_samples::StoryPick::Index(i) => i,
                            stats_samples::StoryPick::Last => cards.len() - 1,
                            stats_samples::StoryPick::Kind(is) => cards
                                .iter()
                                .position(|c| matches!(c, StoryCard::Review(r) if is(r)))
                                .expect("the card of the screen"),
                        };
                        let shown = match (cards.get(index), moment) {
                            (Some(StoryCard::Shelf(_)), stats_samples::StoryMoment::Breath) => {
                                Duration::from_millis(2500)
                            }
                            (Some(StoryCard::Shelf(shelf)), stats_samples::StoryMoment::Glide) => {
                                v::BREATH_TIME + v::ShelfTimes::of(shelf).glide / 10
                            }
                            // The shelf at its last words, both shown.
                            (Some(StoryCard::Shelf(shelf)), _) => {
                                v::ShelfTimes::of(shelf).total() - Duration::from_secs(1)
                            }
                            // A framing card with all its lines.
                            (Some(StoryCard::Framing(_)), _) => {
                                v::FRAMING_TIME - Duration::from_millis(500)
                            }
                            _ => v::CARD_TIME / 2,
                        };
                        story.index = index;
                        story.play.shown = shown;
                    }
                    if moment == stats_samples::StoryMoment::MusicOpen {
                        view.open_story_pill();
                    }
                    cx.notify();
                })
                .unwrap();
        }
        "library-card" | "library-year-row" => {
            wait_for(cx, window, "the card", |v, _| v.state.stats.card.is_some()).await;
        }
        "drop" | "drop-skip" | "drop-refused" => {
            wait_for(cx, window, "the drop overlay", |v, _| {
                v.drop_view().is_some()
            })
            .await;
        }
        // After the drop: the first new book selected, every dropped book pulsing.
        "dropped" => {
            wait_for(cx, window, "the drop overlay", |v, _| {
                v.drop_view().is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| {
                    view.drop_files(window, cx);
                    view.drag_exited(cx);
                })
                .unwrap();
            wait_for(cx, window, "the dropped books", |v, _| {
                !v.pulsing().is_empty()
            })
            .await;
        }
        "review" => {
            wait_for(cx, window, "the review", |v, _| {
                v.state.sync.dialog.is_some()
            })
            .await;
        }
        "review-long" | "review-to" | "review-kindle-collections" => {
            wait_for(cx, window, "the review", |v, _| {
                v.state.sync.dialog.is_some()
            })
            .await;
        }
        // `SyncReviewTo`, the end of the sheet: the "Left out" rows with the shelf of a
        // Kobo system collection.
        "review-to-shelf" => {
            wait_for(cx, window, "the review", |v, _| {
                v.state.sync.dialog.is_some()
            })
            .await;
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            window
                .update(cx, |view, _, cx| {
                    view.scroll_review_to_end();
                    cx.notify();
                })
                .unwrap();
        }
        // `SyncServiceReview` (Persuasion and the rating of Piranesi not ticked) and
        // `SyncServiceReviewFrom`.
        "service-review" | "service-review-from" | "service-syncing" | "service-done" => {
            wait_for(cx, window, "the review of the sync", |v, _| {
                v.state
                    .sync
                    .service_review
                    .as_ref()
                    .is_some_and(|r| !r.is_fetching())
            })
            .await;
            let from = screen == "service-review-from";
            let sync = matches!(screen.as_str(), "service-syncing" | "service-done");
            let done = screen == "service-done";
            window
                .update(cx, |view, _, cx| {
                    if let Some(review) = &mut view.state.sync.service_review {
                        review.toggle_book(BookId(4));
                        review.toggle_change(BookId(7), &ryn_api::ServiceField::Rating);
                        if from {
                            review.tab = ryn_view::sync::ServiceTab::FromService;
                        }
                    }
                    // `SyncServiceSyncing` and `SyncServiceDone`: Sync, and the report of
                    // `SyncServiceDone`.
                    if sync {
                        view.state.sync.service_sync_request();
                    }
                    if done {
                        view.state.apply_service_sync(service_sync_report_sample());
                    }
                    cx.notify();
                })
                .unwrap();
        }
        // `ImportGoodreadsNotExport`, `ImportGoodreadsReview`, `ImportGoodreadsNothing`, and
        // `ImportGoodreadsDone`: the plan of the chosen file came; the last one imports.
        "goodreads-import-not-export"
        | "goodreads-import-review"
        | "goodreads-import-nothing"
        | "goodreads-import-done" => {
            wait_for(cx, window, "the plan of the export", |v, _| {
                v.state.sync.service_review.as_ref().is_some_and(|r| {
                    !r.is_fetching() || r.import.as_ref().is_some_and(|i| i.error.is_some())
                })
            })
            .await;
            if screen == "goodreads-import-done" {
                window
                    .update(cx, |view, _, cx| view.import_goodreads_review(cx))
                    .unwrap();
                wait_for(cx, window, "the summary of the import", |v, _| {
                    v.state.sync.service_review.as_ref().is_some_and(|r| {
                        matches!(
                            r.phase,
                            ryn_view::sync::service_review::ServicePhase::Done(_)
                        )
                    })
                })
                .await;
            }
        }
        // `SyncKoboUnknownDatabase`, the end: "Not available on this Kobo" and the
        // rest. `SyncServiceNoKey`: the reading services at the end of the screen.
        "sync-kobo-unknown-end" | "sync-no-key" => {
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            window
                .update(cx, |view, _, cx| {
                    view.scroll_sync_to_end();
                    cx.notify();
                })
                .unwrap();
        }
        "sync-kindle-collections-done" => {
            wait_for(cx, window, "the review", |v, _| {
                v.state.sync.dialog.is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| view.apply_sync(window, cx))
                .unwrap();
            wait_for(cx, window, "the applied sync", |v, _| {
                v.state.sync.last.is_some() && v.state.notices.busy.is_none()
            })
            .await;
        }
        "sync-done" => {
            wait_for(cx, window, "the review", |v, _| {
                v.state.sync.dialog.is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| view.apply_sync(window, cx))
                .unwrap();
            wait_for(cx, window, "the applied sync", |v, _| {
                v.state.sync.last.is_some() && v.state.notices.busy.is_none()
            })
            .await;
        }
        "sync-eject" => {
            window
                .update(cx, |view, window, cx| view.eject_device(window, cx))
                .unwrap();
        }
        // `SyncRename`: the name of the Kobo in edit.
        "sync-rename" => {
            wait_for(cx, window, "the record of the device", |v, _| {
                v.state.sync.rename_target().is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| view.start_device_rename(window, cx))
                .unwrap();
        }
        // `LibraryDeviceMenu`: the menu of the device card, with the changes counted.
        "library-device-menu" => {
            wait_for(cx, window, "the counts", |v, _| {
                v.state.sync.counts.is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.toggle_menu(Menu::Device, cx))
                .unwrap();
        }
        // `BookSentEject`: the toast of a send, with "Eject device".
        "book-sent-eject" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, _, cx| {
                    view.sent_to_device(SendReport {
                        copied: vec![BookId(1)],
                        ..Default::default()
                    });
                    cx.notify();
                })
                .unwrap();
        }
        "book-long" | "book-details-long" | "book-highlights-long" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            let tab = match screen.as_str() {
                "book-details-long" => BookTab::Details,
                "book-highlights-long" => BookTab::Highlights,
                _ => BookTab::Overview,
            };
            window
                .update(cx, |view, window, cx| view.set_book_tab(tab, window, cx))
                .unwrap();
            if screen == "book-details-long" || book_end {
                // The end of the content: the Progress row and the padding under it.
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                window
                    .update(cx, |view, _, cx| {
                        view.scroll_book_to_end();
                        cx.notify();
                    })
                    .unwrap();
            }
        }
        "edit-voice-none" | "edit-long" | "edit-authors-many" | "edit-description-end" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.open_edit(window, cx);
                    let field = match screen.as_str() {
                        "edit-long" => Some("title"),
                        "edit-authors-many" => Some("authors"),
                        "edit-description-end" => Some("description"),
                        _ => None,
                    };
                    if let Some(field) = field {
                        let input = view.edit_input(field).unwrap();
                        if field == "authors" {
                            input.update(cx, |input, cx| input.set_text("Kal", cx));
                        }
                        window.focus(&input.focus_handle(cx));
                    }
                })
                .unwrap();
            if screen == "edit-description-end" {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                window
                    .update(cx, |_, window, cx| {
                        window.dispatch_action(Box::new(ryn_ui::input::DocumentEnd), cx)
                    })
                    .unwrap();
            }
        }
        "notebook-words-long" => {
            wait_for(cx, window, "the words", |v, _| {
                v.state.notebook.words.is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.hover_word(Some(0), cx))
                .unwrap();
        }
        // `NotebookWords.dc.html`: the group "perfunctory" open, and "forlorn" under
        // the pointer.
        "notebook-words" => {
            wait_for(cx, window, "the words", |v, _| {
                v.state.notebook.words.is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| {
                    view.toggle_word_group("perfunctory", cx);
                    view.hover_word(Some(2), cx);
                })
                .unwrap();
        }
        "words-empty" => {
            wait_for(cx, window, "the words", |v, _| {
                v.state.notebook.words.is_some()
            })
            .await;
        }
        // `NotebookContext`: the context of "wadded" open.
        "notebook-context" => {
            wait_for(cx, window, "the notebook", |v, _| {
                v.annotation_input(1).is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.toggle_context(0, cx))
                .unwrap();
        }
        // `NotebookEdit`: the note of "wadded" in its editor, the highlights that
        // this copy does not have, and the toast of a delete with Undo.
        "notebook-edit" => {
            wait_for(cx, window, "the notebook", |v, _| {
                v.annotation_input(5).is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.delete_annotation(5, cx))
                .unwrap();
            // The highlights after the deleted one move up (`middlemarch_rest`).
            wait_for(cx, window, "the delete", |v, _| {
                v.state
                    .book
                    .dialog_annotation(5)
                    .is_none_or(|a| a.id != "gone")
                    && v.state.notices.message.is_some()
            })
            .await;
            window
                        .update(cx, |view, window, cx| {
                            view.edit_annotation(1, window, cx);
                            let editor = view.annotation_editor(1).unwrap();
                            editor.update(cx, |input, cx| {
                                input.set_text(
                                    "The joke lands harder on the second read. Book club: start here, then the Finale.",
                                    cx,
                                )
                            });
                            view.hover_highlight(Some(3), cx);
                        })
                        .unwrap();
        }
        // A search for "Dorothea" in the highlights and notes.
        "notebook-search" => {
            wait_for(cx, window, "the notebook", |v, _| {
                v.annotation_input(2).is_some()
            })
            .await;
            window
                .update(cx, |view, _, cx| view.set_notebook_query("dorothea", cx))
                .unwrap();
        }
        // `BookHighlights`: the Highlights tab, "If we had a keen vision" under
        // the pointer. `BookHighlightsExport`: its Export menu open.
        // `BookHighlightsColour`: the colour menu of that highlight open.
        "book-highlights" | "book-highlights-export" | "book-highlights-colour" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.set_book_tab(BookTab::Highlights, window, cx);
                    view.hover_highlight(Some(2), cx);
                    match screen.as_str() {
                        "book-highlights-export" => view.toggle_menu(Menu::NotebookExport, cx),
                        "book-highlights-colour" => view.toggle_menu(Menu::HighlightColour(2), cx),
                        _ => {}
                    }
                })
                .unwrap();
        }
        s if smart_samples::is_sheet_screen(s) => {
            wait_for(cx, window, "the count", |v, _| {
                v.smart_form()
                    .is_some_and(|f| f.panel().title != "Counting…")
            })
            .await;
        }
        // "notebook-rest" is the notebook with no highlight under the pointer.
        "notebook" | "notebook-rest" | "notebook-long" => {
            wait_for(cx, window, "the notebook", |v, _| {
                v.annotation_input(2).is_some()
            })
            .await;
            if screen == "notebook" {
                window
                    .update(cx, |view, _, cx| view.hover_highlight(Some(1), cx))
                    .unwrap();
            }
        }
        _ => open_book_screen(cx, window, &screen, book_end, &mut overlay).await,
    }
    // `QuitWhileImporting`: Quit while the import runs in the app asks first. The design
    // backend gives the background server, whose import goes on after a quit: the board
    // shows the server in the app.
    if quit {
        window
            .update(cx, |view, window, cx| {
                if let Some(status) = view.state.server.status.as_mut() {
                    status.background = false;
                }
                assert!(!view.close_may_go_on(window, cx), "the quit did not ask");
            })
            .unwrap();
    }
    // From 150 %, the least size of a window grows past 1280 × 800 on the display of
    // the VM (`crate::a11y::apply_zoom_to`). The boards show a 1280 × 800 window, as on
    // a small display: the window takes that size again, and the Settings window the
    // width of its board (`SettingsLarger175.dc.html`: 694 px of layout at 175 %, 608
    // px at 200 %).
    if larger > ryn_api::LargerText::Percent125 {
        cx.background_executor()
            .timer(Duration::from_millis(300))
            .await;
        window
            .update(cx, |_, window, _| {
                window.set_min_size(window_size);
                window.resize(window_size);
            })
            .unwrap();
        if let Some(overlay) = overlay {
            let width = match larger {
                ryn_api::LargerText::Percent175 => Some(694. * 1.75),
                ryn_api::LargerText::Percent200 => Some(608. * 2.),
                _ => None,
            };
            if let Some(width) = width {
                overlay
                    .update(cx, |_, window, _| {
                        let height = window.bounds().size.height;
                        let size = size(px(width), height);
                        window.set_min_size(size);
                        window.resize(size);
                    })
                    .unwrap();
            }
        }
    }
    cx.background_executor()
        .timer(Duration::from_millis(1500))
        .await;
    settle_pointer(cx, window, &screen);
    window
        .update(cx, |view, window, cx| {
            if let Some(display) = cx.primary_display() {
                let screen = display.bounds().size;
                println!(
                    "DISPLAY {} {}",
                    f32::from(screen.width),
                    f32::from(screen.height)
                );
            }
            // The lookup popover or the menu, for a comparison with the preview.
            if let Some(reader) = view.reader.clone() {
                let (popover, menu) = reader.read(cx).lookup_bounds();
                if let Some(b) = popover.or(menu) {
                    println!(
                        "POPOVER {} {} {} {}",
                        f32::from(b.origin.x),
                        f32::from(b.origin.y),
                        f32::from(b.size.width),
                        f32::from(b.size.height)
                    );
                }
            }
            print_content(window);
        })
        .unwrap();
    // The capture takes the last CONTENT line: the Settings or About window.
    if let Some(overlay) = overlay {
        overlay
            .update(cx, |_, window, _| print_content(window))
            .unwrap();
    }
    Shown { window, overlay }
}

/// Where GPUI has the pointer at the shot: on the book under the pointer of the board, or
/// out of the window. The pointer of the system rests where it is, and the window manager
/// can move the window under it after GPUI saw it; GPUI then draws the hover of a row or
/// a tile that is not under the drawn pointer (`library-larger`, `offline`).
fn pointer_spot(screen: &str) -> gpui::Point<gpui::Pixels> {
    match screen {
        // The cover of Persuasion, row 1, column 4 (`LibraryOnDevice.dc.html`).
        "library-on-device" => point(px(842.), px(224.)),
        // The row of Persuasion, the sixth (`LibraryListOnDevice.dc.html`), right of its Send
        // button: rows of 62 px under a head that ends at 145 px.
        "library-list-on-device" => point(px(1000.), px(486.)),
        _ => point(px(-100.), px(-100.)),
    }
}

/// Moves the pointer of GPUI to [`pointer_spot`] in the library window. The reader, the
/// comic reader, and the 3D library keep the pointer: a move there shows the bars or turns
/// the view.
fn settle_pointer(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>, screen: &str) {
    // The screens of the submenus that open on a rest keep the pointer where their steps
    // left it (`open_screen::rest_steps`).
    if screen.starts_with("book-menu-rest-") {
        return;
    }
    let library = window
        .update(cx, |view, _, _| {
            view.reader.is_none() && view.comic.is_none() && view.library3d.is_none()
        })
        .unwrap_or(false);
    if !library {
        return;
    }
    let spot = pointer_spot(screen);
    let _ = cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position: spot,
                pressed_button: None,
                modifiers: gpui::Modifiers::default(),
            }),
            cx,
        );
    });
    // The toast of the board stays, as under the pointer.
    let toast = holds_toast(screen);
    let _ = window.update(cx, |view, _, cx| {
        view.desk.toast_hovered = toast;
        cx.notify();
    });
}

/// Prints the bounds of the content of `window` on the screen, as `CONTENT x y width
/// height`: the window without its title bar.
fn print_content(window: &gpui::Window) {
    let [x, y, width, height] = content_bounds(window);
    println!("CONTENT {x} {y} {width} {height}");
}

/// The bounds of the content of `window` on the screen: x, y, width, and height.
fn content_bounds(window: &gpui::Window) -> [f32; 4] {
    let bounds = window.bounds();
    // The viewport is in the units of the content: "Larger text" divides it by the zoom,
    // and the screen has it times the zoom.
    let zoom = window.zoom();
    let viewport = window.viewport_size();
    let content = gpui::size(viewport.width * zoom, viewport.height * zoom);
    let top = bounds.origin.y + bounds.size.height - content.height;
    [
        f32::from(bounds.origin.x),
        f32::from(top),
        f32::from(content.width),
        f32::from(content.height),
    ]
}
