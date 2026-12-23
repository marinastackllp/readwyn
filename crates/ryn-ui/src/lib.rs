//! The GPUI user interface.
//!
//! The UI draws the screen, handles input, calls the [`ryn_api::Backend`], and renders the
//! view state. It holds no business logic and depends on no storage, sync-service,
//! device, or importer crate.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::sync::Arc;

use gpui::{
    App, AppContext, Application, Bounds, Context, KeyBinding, TitlebarOptions, Window,
    WindowBounds, WindowOptions, actions, point, px, size,
};

pub mod a11y;
pub mod about;
pub mod app_icon;
pub mod assets;
mod background;
pub mod book;
mod card_image;
pub mod chrome;
pub mod comic;
pub mod covers;
pub mod crash;
mod device_art;
pub mod edit;
pub mod fit;
pub mod fonts;
pub mod health;
pub mod help;
pub mod images;
pub mod import;
pub mod input;
pub mod intro;
pub mod job_notice;
pub mod keys;
pub mod languages;
pub mod library;
pub mod library3d;
pub mod listen;
pub mod many;
pub mod menus;
mod motion;
pub mod notebook;
pub mod omnibus;
pub mod opened;
pub mod picture;
pub mod presence;
pub mod reader;
pub mod series;
pub mod server;
pub mod settings;
pub mod shared;
pub mod sheet;
pub mod shortcuts;
pub mod smart;
mod sound;
mod start_folder;
pub mod stats;
pub mod sync;
pub mod theme;
pub mod ui;
pub mod update;
pub mod window;

pub use window::LibraryWindow;

actions!(
    readwyn,
    [Quit, FocusSearch, About, OpenSettings, EnterLibrary3d]
);

pub fn application() -> Application {
    Application::new().with_assets(assets::Assets)
}

pub fn install(cx: &mut App) {
    fonts::register(cx);
    if !cx.has_global::<theme::ActiveTheme>() {
        cx.set_global(theme::ActiveTheme(theme::Theme::default_theme()));
    }
    cx.bind_keys(key_bindings());
    menus::install(cx);
    // The action runs inside the update of its window, and `quit_may_go_on` updates the
    // library window: it waits for the end of that update.
    cx.on_action(|_: &Quit, cx: &mut App| {
        cx.defer(|cx| {
            if quit_may_go_on(cx) {
                cx.quit();
            }
        });
    });
    // Quit of the Dock menu, a logout, and a restart of the Mac end the app without `Quit`.
    cx.on_should_quit(quit_may_go_on);
    cx.on_action(|_: &About, cx: &mut App| {
        about::open(cx);
    });
    cx.on_action(|_: &shortcuts::OpenShortcuts, cx: &mut App| {
        shortcuts::open(cx);
    });
    cx.on_action(|_: &help::OpenHelp, cx: &mut App| help::open(cx));
    cx.on_action(|_: &OpenSettings, cx: &mut App| {
        settings::open(None, cx);
    });
    cx.set_menus(menus::menus());
}

/// Every key binding of the app, in the order of the keymap: a later binding wins over an
/// earlier one. The window "Keyboard shortcuts" lists the keys of the menus from them.
pub fn key_bindings() -> Vec<KeyBinding> {
    [
        input::bindings(),
        window::bindings(),
        reader::bindings(),
        comic::bindings(),
        settings::bindings(),
        about::bindings(),
        shortcuts::bindings(),
        library3d::bindings(),
        app_bindings(),
        menus::bindings(),
        ui::menu_bindings(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The keys of the app: Quit, Search, Settings, and ⇧⌘L into the 3D library where the
/// system has it (`library3d::AVAILABLE`).
pub fn app_bindings() -> Vec<KeyBinding> {
    [
        crate::keys::binding("cmd-q", Quit, None),
        crate::keys::binding("cmd-k", FocusSearch, None),
        // ⌘F outside a book: the search of the library. The reader binds ⌘F in its deeper
        // context to Find in Book.
        crate::keys::binding("cmd-f", FocusSearch, None),
        crate::keys::binding("cmd-,", OpenSettings, None),
        library3d::AVAILABLE
            .then(|| crate::keys::binding("cmd-shift-l", EnterLibrary3d, None))
            .flatten(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Whether a quit may go on now: Quit (⌘Q, the menu) in another window, for example
/// Settings, or over a view that fills the library window (a book, a comic, the 3D library,
/// the story), and a quit that the system asks for. While an import from calibre runs in the
/// app, or "Edit details" has unsaved changes, the library window comes to the front and
/// asks first (`window::quit`).
/// The library window takes a Quit over its screens itself. Without a library window, the
/// quit goes on. It must not run inside an update of the library window: that window then
/// cannot take the quit, and the quit goes on without the question.
fn quit_may_go_on(cx: &mut App) -> bool {
    may_go_on(LibraryWindow::close_may_go_on, cx)
}

/// Ends the app and starts it again, for example in another language. A restart ends the
/// process as a quit does, so the library window asks first in the same cases
/// ([`quit_may_go_on`]). It can run inside the update of a window.
pub(crate) fn restart(cx: &mut App) {
    cx.defer(|cx| {
        if may_go_on(LibraryWindow::restart_may_go_on, cx) {
            cx.restart();
        }
    });
}

/// Whether a step of another window that shows the libraries of another server may go on now.
/// False shows "Discard N changes?" of the library window in its place.
pub(crate) fn switch_may_go_on(cx: &mut App) -> bool {
    may_go_on(LibraryWindow::switch_may_go_on, cx)
}

/// Whether a step that closes what the library window shows may go on now: `ask` asks the
/// library window, which comes to the front if it shows a question.
fn may_go_on(
    ask: fn(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>) -> bool,
    cx: &mut App,
) -> bool {
    let goes_on = library_window(cx).is_none_or(|handle| {
        handle
            .update(cx, |view, window, cx| {
                let goes_on = ask(view, window, cx);
                if !goes_on {
                    window.activate_window();
                }
                goes_on
            })
            .unwrap_or(true)
    });
    if !goes_on {
        cx.activate(true);
    }
    goes_on
}

/// The library window: the active window, if it is one.
pub(crate) fn library_window(cx: &App) -> Option<gpui::WindowHandle<LibraryWindow>> {
    cx.active_window()
        .and_then(|w| w.downcast::<LibraryWindow>())
        .or_else(|| {
            cx.windows()
                .iter()
                .find_map(|w| w.downcast::<LibraryWindow>())
        })
}

/// True if `cx` has a library window open. The app quits when the last one closes; the
/// Settings and About windows do not keep it running.
pub fn library_window_open(cx: &App) -> bool {
    cx.windows()
        .iter()
        .any(|w| w.downcast::<LibraryWindow>().is_some())
}

/// The reference window of the design: 1280 x 800, or less to fit the main display.
fn window_size(cx: &App) -> gpui::Size<gpui::Pixels> {
    let mut wanted = size(px(1280.), px(800.));
    if let Some(display) = cx.primary_display() {
        let screen = display.bounds().size;
        wanted.width = wanted.width.min(screen.width * 0.95);
        wanted.height = wanted.height.min(screen.height * 0.9);
    }
    wanted
}

/// The window has no title bar: the content runs to the top edge, and the window
/// controls sit at the top of the sidebar.
pub fn titlebar() -> TitlebarOptions {
    let (x, y) = window::CONTROLS_INSET;
    TitlebarOptions {
        title: Some(ryn_text::text!("window-title").into()),
        appears_transparent: true,
        traffic_light_position: Some(point(px(x), px(y))),
    }
}

pub fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            window_size(cx),
            cx,
        ))),
        titlebar: Some(titlebar()),
        window_min_size: Some(size(px(960.), px(640.))),
        window_decorations: chrome::decorations(),
        app_id: chrome::app_id(),
        ..Default::default()
    }
}

/// The URLs that the system or a second start asked the app to open, until the window
/// takes them: book files as `file://` URLs, and these `readwyn://` URLs:
/// `readwyn://server` (Settings › Readwyn server) and `readwyn://server/pair` (with the
/// pairing code), which the menu of the menu bar icon opens, and the link of a book
/// ([`ryn_api::BookLink`]). macOS gives the files to
/// `application:openURLs:` as `file://` URLs, and GPUI passes them here. The window takes
/// them at its activation, at each check of the server (every 2 s), and once the libraries
/// are loaded at a cold start (`LibraryWindow::open_urls`).
pub static OPEN_URLS: parking_lot::Mutex<Vec<String>> = parking_lot::Mutex::new(Vec::new());

/// Runs the app with `backend`. If the system refuses the window, `failed` gets the reason:
/// the app shows the alert of a start that failed (`StartFailed.dc.html`) and ends.
pub fn run(backend: Arc<dyn ryn_api::Backend>, failed: fn(&str) -> !) {
    // The 3D library may lock the pointer and read the mouse in the app (never in the
    // tests).
    library3d::native::enable();
    // Reduce motion: on Linux, the first read of the settings portal starts now.
    motion::watch();
    let app = application();
    app.on_open_urls(|urls| OPEN_URLS.lock().extend(urls));
    app.run(move |cx: &mut App| {
        install(cx);
        // The stored appearance applies before the first frame, and the Dock shows the
        // icon of its accent.
        let stored = ryn_view::settings::actions::stored_appearance(backend.as_ref());
        theme::apply(stored, cx);
        shared::set_backend(backend.clone(), cx);
        app_icon::show(stored.accent, cx);
        // The timers of the library window wait while the app is hidden (`presence`).
        presence::watch(cx);
        let opened = cx.open_window(window_options(cx), |window, cx| {
            let view = cx.new(|cx| {
                let mut view = LibraryWindow::new(backend, window, cx);
                // The first run shows before the library.
                view.start_first_run(cx);
                view
            });
            // The close of the window ends the app: it asks first while an import runs in
            // the app, or while "Edit details" has unsaved changes (`window::quit`).
            let weak = view.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                weak.update(cx, |view, cx| view.close_may_go_on(window, cx))
                    .unwrap_or(true)
            });
            view
        });
        // The system can refuse a window, for example on a Linux session without a GPU driver.
        if let Err(error) = opened {
            eprintln!("readwyn: the window did not open: {error:#}");
            failed(ryn_text::text!("window-start-failed-no-window"));
        }
        cx.on_window_closed(|cx| {
            if !library_window_open(cx) {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
        #[cfg(debug_assertions)]
        test_panic(cx);
    });
}

/// A debug build panics on purpose if `RYN_TEST_PANIC` is set, for the check of the panic
/// hook in the VM (`docs/information/mac-app.md`, "Crash reports"), 2 s after the window
/// opens: `main` on the main thread, `background` on a thread of the background executor of
/// GPUI (the panic cannot unwind out of its callback, and the process aborts), and `thread`
/// on a thread of its own, which ends only that thread. The expected results: `main` writes
/// a new report in `~/Library/Application Support/readwyn/Crash Reports/`, and the app
/// ends. `background` writes a new report, and the app ends with "failed to initiate
/// panic". `thread` writes no new report, and the app keeps running.
#[cfg(debug_assertions)]
fn test_panic(cx: &mut App) {
    let Ok(case) = std::env::var("RYN_TEST_PANIC") else {
        return;
    };
    cx.spawn(async move |cx| {
        cx.background_executor()
            .timer(std::time::Duration::from_secs(2))
            .await;
        match case.as_str() {
            "main" => panic!("RYN_TEST_PANIC: a panic on the main thread"),
            "background" => cx
                .background_spawn(async {
                    panic!("RYN_TEST_PANIC: a panic on the background executor")
                })
                .detach(),
            "thread" => {
                let _ = std::thread::Builder::new()
                    .name("test-panic".to_owned())
                    .spawn(|| panic!("RYN_TEST_PANIC: a panic that ends its thread"));
            }
            other => eprintln!("RYN_TEST_PANIC: no case {other}"),
        }
    })
    .detach();
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
