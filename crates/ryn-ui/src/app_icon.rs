//! The app icon follows the accent. Each accent has its own icon in
//! `design/brand/app-icon/`, made by `tools/make-brand`. While the app runs, the Dock
//! and About Readwyn show the icon of the current accent. While the app is closed, the
//! Dock tile plug-in (`macos/dock-tile/`) shows it. The colour scheme does not change
//! the icon.
//!
//! In `Readwyn.app` on macOS 26 and later, every icon follows the system icon style
//! (Default, Dark, Clear, Tinted). The Cobalt icon is the bundle icon. Each other accent
//! has an accent icon helper: a small app whose bundle icon is the `.icon` of the accent.
//! The system draws the icon of a helper in the current style, so the app shows that icon,
//! and draws it again when the style changes.
//!
//! The app carries no helper. The core makes each helper in the data folder of the app
//! (`docs/storage.md`, "Accent icons") from the icon of the accent, which it downloads from
//! readwyn.com, and from the program `Contents/Helpers/readwyn-icon` of the app. Until the
//! helper is ready, and on macOS 12 to 15, the app shows the flat icon of the accent
//! ([`png`]). The download needs no question: the user chose the accent. A download that
//! fails leaves the flat icon; the next start or change of the accent tries again.

use std::path::{Path, PathBuf};

use gpui::App;
use ryn_api::Accent;

macro_rules! icon {
    ($accent:literal) => {
        icon!($accent, "512")
    };
    ($accent:literal, $size:literal) => {
        include_bytes!(concat!(
            "../../../design/brand/app-icon/",
            $accent,
            "/readwyn-",
            $accent,
            "-",
            $size,
            ".png"
        ))
    };
}

/// The distributed notification that tells the Dock tile plug-in the new accent. Its
/// object is the accent id ([`Accent::id`]).
pub const ACCENT_CHANGED: &str = "com.readwyn.Readwyn.accent";

/// The global preferences that change how the system draws icons: the icon style, and
/// the dark mode (for the "Auto" variants of the styles).
pub const STYLE_KEYS: [&str; 2] = ["AppleIconAppearanceTheme", "AppleInterfaceStyle"];

/// The 512 px flat app icon of `accent`, with the macOS drop shadow, as a PNG: the Dock
/// icon while the accent has no helper. 512 px is the largest Dock tile on a Retina display;
/// the app draws a helper icon at the same size (`PIXELS`).
pub fn png(accent: Accent) -> &'static [u8] {
    match accent {
        Accent::Cobalt => icon!("cobalt"),
        Accent::Mint => icon!("mint"),
        Accent::Ember => icon!("ember"),
        Accent::Lime => icon!("lime"),
        Accent::Magenta => icon!("magenta"),
    }
}

/// The 256 px flat app icon of `accent`, with the macOS drop shadow, as a PNG: the icon
/// of About Readwyn, 128 pt at 2x. GPUI keeps each decoded image for the life of the
/// app; at 256 px that is 0.25 MB, at 1024 px 4 MB.
pub fn png_256(accent: Accent) -> &'static [u8] {
    match accent {
        Accent::Cobalt => icon!("cobalt", "256"),
        Accent::Mint => icon!("mint", "256"),
        Accent::Ember => icon!("ember", "256"),
        Accent::Lime => icon!("lime", "256"),
        Accent::Magenta => icon!("magenta", "256"),
    }
}

/// The program of the accent icon helpers in the app at `bundle`: each helper links to it.
pub fn program_in(bundle: &str) -> PathBuf {
    Path::new(bundle).join("Contents/Helpers/readwyn-icon")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Bundle,
    Helper,
    /// The flat PNG: a bare binary has no bundle icon and no helpers, macOS 12 to 15 have
    /// no icon styles, and a helper can still download.
    Png,
}

pub fn source(accent: Accent, bundle_has_icon: bool, helper_ready: bool) -> Source {
    match accent {
        Accent::Cobalt if bundle_has_icon => Source::Bundle,
        Accent::Cobalt => Source::Png,
        _ if helper_ready => Source::Helper,
        _ => Source::Png,
    }
}

/// True if the app downloads the icon of `accent` to make its helper: in an app with a
/// bundle icon, on macOS 26 and later (`styled`), for an accent other than Cobalt whose
/// helper is not ready.
pub fn downloads_icon(
    accent: Accent,
    bundle_has_icon: bool,
    styled: bool,
    helper_ready: bool,
) -> bool {
    accent != Accent::Cobalt && bundle_has_icon && styled && !helper_ready
}

/// Shows the icon of `accent` in the Dock, and tells the Dock tile plug-in, so that the
/// Dock keeps the icon after the app quits. When the icon style or the dark mode
/// changes, the app shows the icon again. If the helper of the accent is not ready, it
/// starts its download (`downloads_icon`), and shows the icon again at the end. Without a
/// running application (a test), it does nothing.
pub fn show(accent: Accent, cx: &App) {
    #[cfg(target_os = "macos")]
    mac::show(accent, crate::shared::backend(cx));
    #[cfg(not(target_os = "macos"))]
    let _ = (accent, cx);
}

pub fn about() {
    #[cfg(target_os = "macos")]
    mac::about();
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, CString, c_void};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Once, OnceLock};

    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};
    use parking_lot::Mutex;
    use ryn_api::Backend;
    use ryn_view::settings::actions::{accent_icon, download_accent_icon};

    use super::*;

    type Id = *mut Object;

    #[repr(C)]
    struct Size {
        width: f64,
        height: f64,
    }

    #[repr(C)]
    struct Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    }

    /// The size of the bitmap of a helper icon: the largest Dock tile on a Retina display.
    const PIXELS: f64 = 512.0;

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        /// The shared application, or nil before one exists.
        static NSApp: Id;
    }

    #[repr(C)]
    struct Queue {
        _private: [u8; 0],
    }

    unsafe extern "C" {
        /// The main queue. GPUI runs it; AppKit's delayed calls wait there for the next
        /// event.
        static _dispatch_main_q: Queue;
        fn dispatch_time(when: u64, delta: i64) -> u64;
        fn dispatch_after_f(
            when: u64,
            queue: *const Queue,
            context: *mut c_void,
            work: extern "C" fn(*mut c_void),
        );
    }

    static CURRENT: AtomicUsize = AtomicUsize::new(0);

    /// The backend of the app: the core gives the helpers and downloads their icons.
    static BACKEND: Mutex<Option<Arc<dyn Backend>>> = Mutex::new(None);

    /// The accents whose icon downloads now, by their index in [`Accent::ALL`].
    static FETCHING: [AtomicBool; 5] = [const { AtomicBool::new(false) }; 5];

    #[repr(C)]
    struct Version {
        major: isize,
        minor: isize,
        patch: isize,
    }

    /// True on macOS 26 and later: the system draws icons in the icon styles. Earlier
    /// macOS draws the `.icns` of a bundle, and the app shows the flat icon instead.
    fn styled() -> bool {
        static STYLED: OnceLock<bool> = OnceLock::new();
        *STYLED.get_or_init(|| unsafe {
            let info: Id = msg_send![class!(NSProcessInfo), processInfo];
            let version: Version = msg_send![info, operatingSystemVersion];
            version.major >= 26
        })
    }

    /// The running application. Reading `NSApp` does not create one, as
    /// `+[NSApplication sharedApplication]` would.
    fn app() -> Option<Id> {
        let app = unsafe { NSApp };
        (!app.is_null()).then_some(app)
    }

    fn string(text: &str) -> Id {
        let text = CString::new(text)
            .expect("each text is a constant or a path from a C string, without NUL");
        unsafe { msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()] }
    }

    fn bundle_has_icon() -> bool {
        unsafe {
            let bundle: Id = msg_send![class!(NSBundle), mainBundle];
            let name: Id =
                msg_send![bundle, objectForInfoDictionaryKey: string("CFBundleIconName")];
            !name.is_null()
        }
    }

    /// The program of the helpers in this app.
    fn program() -> PathBuf {
        let bundle = unsafe {
            let bundle: Id = msg_send![class!(NSBundle), mainBundle];
            let path: Id = msg_send![bundle, bundlePath];
            let utf8: *const std::ffi::c_char = msg_send![path, UTF8String];
            CStr::from_ptr(utf8).to_string_lossy().into_owned()
        };
        program_in(&bundle)
    }

    /// The helper of `theme` if it is ready. The core hashes the icon (under 2 MB) and reads
    /// the Info.plist and the link, so the main thread asks it. If the Info.plist or the link is
    /// not right (an update of the template, an app that moved), the core writes them again
    /// with their syncs, once.
    fn helper_path(theme: Accent) -> Option<PathBuf> {
        if theme == Accent::Cobalt || !styled() || !bundle_has_icon() {
            return None;
        }
        let backend = BACKEND.lock().clone()?;
        accent_icon(backend.as_ref(), theme, &program())
    }

    fn index_of(theme: Accent) -> usize {
        Accent::ALL.iter().position(|t| *t == theme).unwrap_or(0)
    }

    /// Downloads the icon of `theme` off the main thread, once at a time for each accent.
    /// At the end, the app shows the icon of the current accent again and tells the
    /// Dock tile plug-in.
    fn fetch(theme: Accent) {
        let busy = &FETCHING[index_of(theme)];
        if busy.swap(true, Ordering::SeqCst) {
            return;
        }
        let Some(backend) = BACKEND.lock().clone() else {
            busy.store(false, Ordering::SeqCst);
            return;
        };
        let program = program();
        let started = std::thread::Builder::new()
            // Not UI text: the name of a thread.
            .name("download accent icon".to_owned())
            .spawn(move || {
                let result = download_accent_icon(backend.as_ref(), theme, &program);
                FETCHING[index_of(theme)].store(false, Ordering::SeqCst);
                match result {
                    Ok(_) => after(0.0, downloaded),
                    Err(e) => eprintln!(
                        "readwyn: the icon of {} did not download: {}",
                        theme.label(),
                        e.message
                    ),
                }
            });
        if started.is_err() {
            busy.store(false, Ordering::SeqCst);
        }
    }

    extern "C" fn reapply(_: *mut c_void) {
        if let Some(app) = app() {
            apply(app);
        }
    }

    /// The seconds after which the app shows the icon of a helper again. In the App Sandbox,
    /// the first `iconForFile:` of a helper that the app just made can give the icon with the
    /// badge of an app that cannot open, also with a copy of the program in place of the
    /// link; one second later it gives the right icon (macOS 26.4). `LSRegisterURL` is
    /// refused in the sandbox (-10819), so the app cannot make the system read the helper
    /// first. Each file that a sandboxed app writes gets `com.apple.quarantine` (flags
    /// `0086`), and the app cannot remove it. The quarantine does not change the icon of a
    /// helper.
    const SETTLE_DELAYS: [f64; 2] = [1.0, 3.0];

    fn settle() {
        for delay in SETTLE_DELAYS {
            after(delay, reapply);
        }
    }

    /// The end of a download, on the main queue.
    extern "C" fn downloaded(_: *mut c_void) {
        if let Some(app) = app() {
            apply(app);
            settle();
            tell_plug_in(Accent::ALL[CURRENT.load(Ordering::Relaxed)]);
        }
    }

    /// The Dock tile plug-in shows the accent of the notification, also after the app quits.
    fn tell_plug_in(theme: Accent) {
        unsafe {
            let center: Id = msg_send![class!(NSDistributedNotificationCenter), defaultCenter];
            let _: () = msg_send![
                center,
                postNotificationName: string(ACCENT_CHANGED)
                object: string(theme.id())
                userInfo: std::ptr::null_mut::<Object>()
                deliverImmediately: objc::runtime::YES
            ];
        }
    }

    /// An autoreleased `NSImage` of the PNG `bytes`.
    fn image_of(bytes: &[u8]) -> Id {
        unsafe {
            let data: Id =
                msg_send![class!(NSData), dataWithBytes: bytes.as_ptr() length: bytes.len()];
            let image: Id = msg_send![class!(NSImage), alloc];
            let image: Id = msg_send![image, initWithData: data];
            msg_send![image, autorelease]
        }
    }

    /// The icon of `theme`, or nil for the bundle icon, and where it comes from.
    fn icon(theme: Accent) -> (Id, Source) {
        let path = helper_path(theme);
        let from = source(theme, bundle_has_icon(), path.is_some());
        let icon = match (from, path) {
            (Source::Bundle, _) => std::ptr::null_mut(),
            (Source::Helper, Some(path)) => unsafe {
                let workspace: Id = msg_send![class!(NSWorkspace), sharedWorkspace];
                let icon: Id = msg_send![workspace, iconForFile: string(&path.to_string_lossy())];
                snapshot(icon)
            },
            _ => image_of(png(theme)),
        };
        (icon, from)
    }

    /// An autoreleased `NSImage` of `icon` drawn now, in the current icon style, into a
    /// bitmap. The Dock gets a picture of the icon; the plug-in found that a Dock tile
    /// with the icon itself stays empty in the Dark, Clear and Tinted styles.
    fn snapshot(icon: Id) -> Id {
        let pixels = PIXELS as isize;
        unsafe {
            let bitmap: Id = msg_send![class!(NSBitmapImageRep), alloc];
            let bitmap: Id = msg_send![bitmap,
                initWithBitmapDataPlanes: std::ptr::null_mut::<*mut u8>()
                pixelsWide: pixels
                pixelsHigh: pixels
                bitsPerSample: 8isize
                samplesPerPixel: 4isize
                hasAlpha: objc::runtime::YES
                isPlanar: objc::runtime::NO
                colorSpaceName: string("NSDeviceRGBColorSpace")
                bytesPerRow: 0isize
                bitsPerPixel: 0isize];
            let context: Id =
                msg_send![class!(NSGraphicsContext), graphicsContextWithBitmapImageRep: bitmap];
            let _: () = msg_send![class!(NSGraphicsContext), saveGraphicsState];
            let _: () = msg_send![class!(NSGraphicsContext), setCurrentContext: context];
            let _: () =
                msg_send![icon, drawInRect: Rect { x: 0.0, y: 0.0, width: PIXELS, height: PIXELS }];
            let _: () = msg_send![class!(NSGraphicsContext), restoreGraphicsState];
            let image: Id = msg_send![class!(NSImage), alloc];
            let image: Id = msg_send![image, initWithSize: Size { width: PIXELS, height: PIXELS }];
            let _: () = msg_send![image, addRepresentation: bitmap];
            let _: () = msg_send![bitmap, release];
            msg_send![image, autorelease]
        }
    }

    /// Sets the Dock icon to the icon of the current accent. nil restores the bundle icon.
    /// Gives where the icon came from.
    fn apply(app: Id) -> Source {
        let theme = Accent::ALL[CURRENT.load(Ordering::Relaxed)];
        let (icon, from) = icon(theme);
        unsafe {
            let _: () = msg_send![app, setApplicationIconImage: icon];
        }
        from
    }

    fn style() -> Vec<Option<String>> {
        STYLE_KEYS
            .iter()
            .map(|key| unsafe {
                let defaults: Id = msg_send![class!(NSUserDefaults), standardUserDefaults];
                let value: Id = msg_send![defaults, stringForKey: string(key)];
                (!value.is_null()).then(|| {
                    let utf8: *const std::ffi::c_char = msg_send![value, UTF8String];
                    CStr::from_ptr(utf8).to_string_lossy().into_owned()
                })
            })
            .collect()
    }

    fn after(seconds: f64, work: extern "C" fn(*mut c_void)) {
        unsafe {
            let when = dispatch_time(0, (seconds * 1e9) as i64);
            dispatch_after_f(when, &_dispatch_main_q, std::ptr::null_mut(), work);
        }
    }

    /// The Dock gets a picture of the icon, not the icon, so the app sets it again when
    /// the icon style or the dark mode changes. Another process changes these global
    /// preferences. Key-value observing of the user defaults missed the change back to
    /// the Default style (the key is removed), so the app reads them every
    /// `CHECK_SECONDS`.
    ///
    /// The app can see the change before it draws icons in the new style, so it sets the
    /// icon now and again after each of `REDRAW_DELAYS` seconds.
    fn watch_style() {
        const CHECK_SECONDS: f64 = 2.0;
        const REDRAW_DELAYS: [f64; 3] = [0.0, 1.0, 3.0];
        static LAST: Mutex<Vec<Option<String>>> = Mutex::new(Vec::new());
        static ONCE: Once = Once::new();
        extern "C" fn check(_: *mut c_void) {
            let now = style();
            let mut last = LAST.lock();
            if *last != now {
                *last = now;
                for delay in REDRAW_DELAYS {
                    after(delay, reapply);
                }
            }
            after(CHECK_SECONDS, check);
        }
        ONCE.call_once(|| {
            *LAST.lock() = style();
            after(CHECK_SECONDS, check);
        });
    }

    pub(super) fn show(theme: Accent, backend: Option<Arc<dyn Backend>>) {
        let Some(app) = app() else { return };
        if let Some(backend) = backend {
            *BACKEND.lock() = Some(backend);
        }
        CURRENT.store(index_of(theme), Ordering::Relaxed);
        let from = apply(app);
        if from == Source::Helper {
            // The link of the helper can be new: the app moved.
            settle();
        }
        if downloads_icon(theme, bundle_has_icon(), styled(), from == Source::Helper) {
            fetch(theme);
        }
        watch_style();
        tell_plug_in(theme);
    }

    pub(super) fn about() {
        let Some(app) = app() else { return };
        let keys = [string("ApplicationName"), string("ApplicationVersion")];
        let values = [
            string(ryn_text::text!("about-panel-name")),
            string(env!("CARGO_PKG_VERSION")),
        ];
        unsafe {
            let options: Id = msg_send![
                class!(NSDictionary),
                dictionaryWithObjects: values.as_ptr()
                forKeys: keys.as_ptr()
                count: keys.len()
            ];
            let _: () = msg_send![app, orderFrontStandardAboutPanelWithOptions: options];
        }
    }
}

#[cfg(test)]
#[path = "app_icon_tests.rs"]
mod tests;
