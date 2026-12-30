//! The GPUI user interface.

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
pub mod book_sources;
mod card_image;
mod chooser_answer;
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

pub fn application() -> gpui::Result<Application> {
    Ok(Application::try_new()?.with_assets(assets::Assets))
}

/// Call it after the install of the hook that reports a crash. GPUI catches the panic of the end of
/// the X server, and the app quits with its stores: that is no crash.
#[cfg(target_os = "linux")]
pub fn report_no_end_of_display() {
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        if !gpui::is_end_of_display_panic() {
            report(panic);
        }
    }));
}

pub fn install(cx: &mut App) {
    fonts::register(cx);
    if !cx.has_global::<theme::ActiveTheme>() {
        cx.set_global(theme::ActiveTheme(theme::Theme::default_theme()));
    }
    cx.bind_keys(key_bindings());
    menus::install(cx);
    cx.on_action(|_: &Quit, cx: &mut App| {
        cx.defer(|cx| {
            if quit_may_go_on(cx) {
                cx.quit();
            }
        });
    });
    // Quit of the Dock menu, a logout, and a restart of the Mac end the app without `Quit`. On
    // Linux, SIGTERM and SIGHUP do.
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

/// In the order of the keymap: a later binding wins over an earlier one.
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

pub fn app_bindings() -> Vec<KeyBinding> {
    [
        crate::keys::binding("cmd-q", Quit, None),
        crate::keys::binding("cmd-k", FocusSearch, None),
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

/// Never call it inside an update of the library window: that window cannot take the quit then, and
/// the quit goes on without the question.
fn quit_may_go_on(cx: &mut App) -> bool {
    may_go_on(LibraryWindow::close_may_go_on, cx)
}

pub(crate) fn restart(cx: &mut App) {
    cx.defer(|cx| {
        if may_go_on(LibraryWindow::restart_may_go_on, cx) {
            start_again(cx);
        }
    });
}

pub(crate) fn start_again(cx: &mut App) {
    #[cfg(target_os = "linux")]
    if let Ok(program) = std::env::current_exe() {
        cx.set_restart_path(ryn_api::child::executable(&program));
    }
    cx.restart();
}

pub(crate) fn switch_may_go_on(cx: &mut App) -> bool {
    may_go_on(LibraryWindow::switch_may_go_on, cx)
}

pub(crate) fn held_before_switch(cx: &mut App) -> window::HeldBeforeCall {
    library_window(cx)
        .and_then(|handle| {
            handle
                .update(cx, |view, _, cx| view.held_before_switch(cx))
                .ok()
        })
        .unwrap_or_default()
}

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

pub(crate) fn library_window(cx: &App) -> Option<gpui::WindowHandle<LibraryWindow>> {
    cx.active_window()
        .and_then(|w| w.downcast::<LibraryWindow>())
        .or_else(|| {
            cx.windows()
                .iter()
                .find_map(|w| w.downcast::<LibraryWindow>())
        })
}

pub fn library_window_open(cx: &App) -> bool {
    cx.windows()
        .iter()
        .any(|w| w.downcast::<LibraryWindow>().is_some())
}

fn window_size(cx: &App) -> gpui::Size<gpui::Pixels> {
    let mut wanted = size(px(1280.), px(800.));
    if let Some(display) = cx.primary_display() {
        let screen = display.bounds().size;
        wanted.width = wanted.width.min(screen.width * 0.95);
        wanted.height = wanted.height.min(screen.height * 0.9);
    }
    wanted
}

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

pub static OPEN_URLS: parking_lot::Mutex<Vec<String>> = parking_lot::Mutex::new(Vec::new());

pub fn run(backend: Arc<dyn ryn_api::Backend>, failed: fn(&str) -> !) {
    // Never in the tests: the 3D library may then lock the pointer and read the mouse.
    library3d::native::enable();
    // On Linux, the first read of the settings portal starts now.
    motion::watch();
    let no_window = move |error: &dyn std::fmt::Display| -> ! {
        eprintln!("readwyn: the window did not open: {error:#}");
        failed(ryn_text::text!("window-start-failed-no-window"))
    };
    let app = application().unwrap_or_else(|error| no_window(&error));
    app.on_open_urls(|urls| OPEN_URLS.lock().extend(urls));
    app.run(move |cx: &mut App| {
        install(cx);
        // Before `theme::apply`: a setting of the system that comes after it applies the theme again.
        a11y::watch(cx);
        let stored = shared::appearance_store(cx).read(backend.as_ref());
        theme::apply(stored, cx);
        shared::set_backend(backend.clone(), cx);
        app_icon::show(stored.accent, cx);
        presence::watch(cx);
        let opened = cx.open_window(window_options(cx), |window, cx| {
            let view = cx.new(|cx| {
                let mut view = LibraryWindow::new(backend, window, cx);
                view.start_first_run(cx);
                view
            });
            let weak = view.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                weak.update(cx, |view, cx| view.close_may_go_on(window, cx))
                    .unwrap_or(true)
            });
            view
        });
        if let Err(error) = opened {
            no_window(&error);
        }
        cx.on_window_closed(|cx| {
            if !library_window_open(cx) {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
        #[cfg(target_os = "macos")]
        end_without_exit_handlers(cx);
        #[cfg(debug_assertions)]
        test_panic(cx);
    });
}

/// AppKit ends the app with `exit`, which runs the C++ destructors of ONNX Runtime while a stopped
/// voice can still load its model on another thread: that thread then crashes the process.
#[cfg(any(target_os = "macos", all(test, unix)))]
fn end_without_exit_handlers(cx: &mut App) {
    cx.on_app_quit(|cx| {
        // The effect runs after the windows closed and their stores ran.
        cx.defer(|_| {
            #[cfg(target_os = "macos")]
            app_language_reaches_the_disk();
            // SAFETY: `_exit` takes a status and only ends the process.
            unsafe { libc::_exit(0) }
        });
        async {}
    })
    .detach();
}

/// `ryn_platform::languages` keeps the language of the app in `NSUserDefaults`, which writes later.
#[cfg(target_os = "macos")]
fn app_language_reaches_the_disk() {
    use objc::{class, msg_send, sel, sel_impl};
    // SAFETY: `standardUserDefaults` returns the shared object, and `synchronize` takes no argument.
    unsafe {
        let defaults: *mut objc::runtime::Object =
            msg_send![class!(NSUserDefaults), standardUserDefaults];
        let _: objc::runtime::BOOL = msg_send![defaults, synchronize];
    }
}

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

#[cfg(all(test, target_os = "linux"))]
#[path = "lib_restart_of_a_replaced_app_tests.rs"]
mod restart_of_a_replaced_app_tests;

#[cfg(all(test, unix))]
#[path = "lib_end_without_exit_handlers_tests.rs"]
mod end_without_exit_handlers_tests;

#[cfg(all(test, target_os = "linux"))]
#[path = "lib_signal_quits_the_app_tests.rs"]
mod signal_quits_the_app_tests;

#[cfg(all(test, target_os = "linux"))]
#[path = "lib_end_of_the_x_server_tests.rs"]
mod end_of_the_x_server_tests;
