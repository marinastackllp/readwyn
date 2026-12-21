//! The native parts of the 3D library: the locked pointer, the raw movement of the mouse,
//! and Reduce Motion (on Linux, the animations of the desktop: `crate::motion`).
//!
//! Mouse look must follow the hand exactly: no acceleration and no smoothing
//! (`docs/library/3d.md`, "The locked pointer and mouse look"). macOS applies its
//! acceleration curve to the pointer and to the deltas of `NSEvent`. The GameController
//! framework gives the raw movement of a mouse (`GCMouse`, `mouseMovedHandler`, macOS 11
//! and later), without acceleration. A trackpad is not a `GCMouse`: its one-finger move
//! comes only as `NSEvent` deltas, from a local event monitor. While a `GCMouse` reported a
//! movement in the last [`RAW_HOLD`], the monitor ignores the `NSEvent` deltas, so that a
//! mouse does not count twice.
//!
//! The view uses `GCMouse` for these reasons. A patch of GPUI that gives the deltas of
//! `NSEvent` would still have the acceleration of macOS. IOKit HID needs the permission
//! "Input Monitoring". `GCMouse` needs no permission and gives raw counts.
//!
//! While the pointer is locked, the cursor is hidden, it does not move
//! (`CGAssociateMouseAndMouseCursorPosition(false)`), and it stays at the middle of the
//! window, under the crosshair.
//!
//! On Linux and on Windows, GPUI locks the pointer (`gpui::Window::lock_pointer`, a
//! Readwyn patch of `vendor/gpui`): on Wayland through `zwp_pointer_constraints_v1` and
//! `zwp_relative_pointer_v1`, on X11 through a grab, the raw motion of XInput 2, and
//! warps, and on Windows through the raw input of the mouse (`WM_INPUT`), `ClipCursor`,
//! and warps. On Windows the movement is the raw input of the mouse, without the
//! acceleration of Windows; the cursor of an absolute pointer (the pointer of a VM or of a
//! remote desktop) is not held at the middle of the window, and the view turns by the
//! difference of its positions. The lock needs the window, so the view applies it at each frame
//! ([`Pointer::apply`]). The motion comes in points, x to the right and y down. A Wayland
//! compositor without the two protocols leaves the pointer free: the crosshair shows, and
//! the mouse does not turn the view.
//!
//! Nothing here runs unless the app turns it on ([`enable`]): the tests of the UI run on
//! the host and must never take the pointer of the user.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use parking_lot::Mutex;

/// The time after a raw mouse movement during which the deltas of `NSEvent` do not
/// count.
pub const RAW_HOLD: Duration = Duration::from_millis(250);

/// The raw counts of a mouse for one point of movement. A mouse of 800 to 1,600 counts
/// per inch moves the view about as far as the pointer would move without acceleration.
pub const COUNTS_PER_POINT: f64 = 3.0;

static ENABLED: AtomicBool = AtomicBool::new(false);

/// The environment variable that makes the pointer log each lock and each movement on
/// standard error, for the checks in the VMs.
pub const LOG_VAR: &str = "READWYN_POINTER_LOG";

/// Lets the 3D library lock the pointer and read the mouse. The app calls it at start;
/// the tests do not.
pub fn enable() {
    ENABLED.store(true, Ordering::SeqCst);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::SeqCst)
}

/// The movement since the last frame, in points: x to the right, y down.
#[derive(Debug, Default)]
struct Deltas {
    dx: f64,
    dy: f64,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    last_raw: Option<Instant>,
    /// Wakes the view at the first movement since the last frame (`Pointer::wake_on_move`).
    wake: Option<UnboundedSender<()>>,
}

impl Deltas {
    fn add(&mut self, dx: f64, dy: f64) {
        let still = self.dx == 0.0 && self.dy == 0.0;
        self.dx += dx;
        self.dy += dy;
        if still
            && (self.dx, self.dy) != (0.0, 0.0)
            && let Some(wake) = &self.wake
        {
            let _ = wake.unbounded_send(());
        }
    }
}

#[derive(Default)]
pub struct Pointer {
    locked: bool,
    deltas: Arc<Mutex<Deltas>>,
    #[cfg(target_os = "macos")]
    mac: mac::State,
    #[cfg(not(target_os = "macos"))]
    held: Option<gpui::PointerLock>,
    #[cfg(not(target_os = "macos"))]
    asked: bool,
}

impl Pointer {
    pub fn is_locked(&self) -> bool {
        self.locked
    }

    pub fn lock(&mut self) {
        if self.locked {
            return;
        }
        self.locked = true;
        let mut deltas = self.deltas.lock();
        (deltas.dx, deltas.dy, deltas.last_raw) = (0.0, 0.0, None);
        drop(deltas);
        #[cfg(target_os = "macos")]
        if enabled() {
            self.mac.lock(self.deltas.clone());
        }
    }

    pub fn unlock(&mut self) {
        if !self.locked {
            return;
        }
        self.locked = false;
        #[cfg(target_os = "macos")]
        if enabled() {
            self.mac.unlock();
        }
        #[cfg(not(target_os = "macos"))]
        {
            if self.held.take().is_some() && log_on() {
                eprintln!("3D pointer: unlocked");
            }
            self.asked = false;
        }
    }

    /// Applies the lock to the window of the view. The view calls it at each frame. On
    /// Linux and on Windows, the lock of GPUI needs the window: the first frame after
    /// [`Pointer::lock`] asks for it, once. On macOS, [`Pointer::lock`] needs no window
    /// and this does nothing.
    pub fn apply(&mut self, window: &gpui::Window) {
        #[cfg(not(target_os = "macos"))]
        if enabled() && self.locked && !self.asked {
            self.asked = true;
            self.held = window.lock_pointer(self.sink());
            if log_on() {
                eprintln!("3D pointer: locked; GPUI lock: {}", self.held.is_some());
            }
        }
        let _ = window;
    }

    pub fn sink(&self) -> impl FnMut(gpui::Point<f64>) + 'static {
        let deltas = self.deltas.clone();
        let log = log_on();
        move |delta| {
            if log {
                eprintln!("3D pointer: moved {:.2} {:.2}", delta.x, delta.y);
            }
            deltas.lock().add(delta.x, delta.y);
        }
    }

    pub fn take(&mut self) -> (f64, f64) {
        let mut d = self.deltas.lock();
        let out = (d.dx, d.dy);
        d.dx = 0.0;
        d.dy = 0.0;
        out
    }

    /// The wakes of the view: one at the first movement since the last frame ([`take`]).
    /// A view where nothing moves draws no frame (`ryn_view::library3d::state::Motion`), so
    /// a movement of the mouse must ask for one. The native parts give the movements
    /// outside GPUI: the GameController framework, the event monitor of macOS, and the
    /// pointer lock of GPUI on Linux and Windows.
    ///
    /// [`take`]: Pointer::take
    pub fn wake_on_move(&mut self) -> UnboundedReceiver<()> {
        let (wake, wakes) = futures::channel::mpsc::unbounded();
        self.deltas.lock().wake = Some(wake);
        wakes
    }

    /// Adds a movement, as the native parts do. For the tests.
    pub fn push(&self, dx: f64, dy: f64) {
        self.deltas.lock().add(dx, dy);
    }
}

fn log_on() -> bool {
    std::env::var_os(LOG_VAR).is_some()
}

impl Drop for Pointer {
    fn drop(&mut self) {
        self.unlock();
    }
}

/// The refresh rate of the screen of `window` (`NSScreen.maximumFramesPerSecond`: 60, or
/// 120 on a ProMotion display), for the adaptive quality of the renderer. None without a
/// native window, or unless the app turned the native parts on (the test window of GPUI
/// has no window handle).
pub fn refresh_rate(window: &gpui::Window) -> Option<f32> {
    #[cfg(target_os = "macos")]
    if enabled() {
        return mac::refresh_rate(window);
    }
    let _ = window;
    None
}

#[cfg(target_os = "macos")]
mod mac {
    use std::sync::Arc;
    use std::time::Instant;

    use block::{ConcreteBlock, RcBlock};
    use core_graphics::geometry::CGPoint;
    use objc::runtime::{Class, Object};
    use objc::{class, msg_send, sel, sel_impl};
    use parking_lot::Mutex;

    use super::{COUNTS_PER_POINT, Deltas, RAW_HOLD};

    type Id = *mut Object;

    #[link(name = "GameController", kind = "framework")]
    unsafe extern "C" {}

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGAssociateMouseAndMouseCursorPosition(connected: u32) -> i32;
        fn CGWarpMouseCursorPosition(point: CGPoint) -> i32;
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NSRect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    }

    /// The mask of the mouse movements: moved, and dragged with each button.
    const MOVES: u64 = (1 << 5) | (1 << 6) | (1 << 7) | (1 << 27);

    type MouseBlock = RcBlock<(Id, f32, f32), ()>;

    #[derive(Default)]
    pub struct State {
        monitor: Option<Id>,
        monitor_block: Option<RcBlock<(Id,), Id>>,
        mouse_blocks: Vec<(Id, MouseBlock)>,
        hidden: bool,
    }

    impl State {
        pub fn lock(&mut self, deltas: Arc<Mutex<Deltas>>) {
            unsafe {
                let _: () = msg_send![class!(NSCursor), hide];
                self.hidden = true;
                CGAssociateMouseAndMouseCursorPosition(0);
                warp_to_middle();
                // The deltas of a trackpad, and of a mouse that GameController does not see.
                let events = deltas.clone();
                let block = ConcreteBlock::new(move |event: Id| -> Id {
                    let (dx, dy): (f64, f64) = (msg_send![event, deltaX], msg_send![event, deltaY]);
                    let mut d = events.lock();
                    if d.last_raw.is_none_or(|t| t.elapsed() > RAW_HOLD) {
                        d.add(dx, dy);
                    }
                    event
                })
                .copy();
                let monitor: Id = msg_send![class!(NSEvent),
                    addLocalMonitorForEventsMatchingMask: MOVES
                    handler: &*block];
                if !monitor.is_null() {
                    let _: Id = msg_send![monitor, retain];
                    self.monitor = Some(monitor);
                }
                self.monitor_block = Some(block);
                if let Some(gc_mouse) = Class::get("GCMouse") {
                    let mice: Id = msg_send![gc_mouse, mice];
                    let count: usize = if mice.is_null() {
                        0
                    } else {
                        msg_send![mice, count]
                    };
                    for i in 0..count {
                        let mouse: Id = msg_send![mice, objectAtIndex: i];
                        let input: Id = msg_send![mouse, mouseInput];
                        if input.is_null() {
                            continue;
                        }
                        let raw = deltas.clone();
                        // GameController gives y up; the view takes y down.
                        let block = ConcreteBlock::new(move |_input: Id, dx: f32, dy: f32| {
                            let mut d = raw.lock();
                            d.add(
                                f64::from(dx) / COUNTS_PER_POINT,
                                -f64::from(dy) / COUNTS_PER_POINT,
                            );
                            d.last_raw = Some(Instant::now());
                        })
                        .copy();
                        let _: () = msg_send![input, setMouseMovedHandler: &*block];
                        let _: Id = msg_send![input, retain];
                        self.mouse_blocks.push((input, block));
                    }
                }
            }
        }

        pub fn unlock(&mut self) {
            unsafe {
                for (input, _) in self.mouse_blocks.drain(..) {
                    let nil: Id = std::ptr::null_mut();
                    let _: () = msg_send![input, setMouseMovedHandler: nil];
                    let _: () = msg_send![input, release];
                }
                if let Some(monitor) = self.monitor.take() {
                    let _: () = msg_send![class!(NSEvent), removeMonitor: monitor];
                    let _: () = msg_send![monitor, release];
                }
                self.monitor_block = None;
                CGAssociateMouseAndMouseCursorPosition(1);
                if self.hidden {
                    let _: () = msg_send![class!(NSCursor), unhide];
                    self.hidden = false;
                }
            }
        }
    }

    /// Moves the cursor to the middle of the key window, in the global coordinates of
    /// Core Graphics (the origin at the top left of the main display).
    unsafe fn warp_to_middle() {
        unsafe {
            let app: Id = msg_send![class!(NSApplication), sharedApplication];
            let window: Id = msg_send![app, keyWindow];
            if window.is_null() {
                return;
            }
            let frame: NSRect = msg_send![window, frame];
            let screens: Id = msg_send![class!(NSScreen), screens];
            let count: usize = msg_send![screens, count];
            if count == 0 {
                return;
            }
            let main: Id = msg_send![screens, objectAtIndex: 0usize];
            let main_frame: NSRect = msg_send![main, frame];
            let x = frame.x + frame.w / 2.0;
            let y = main_frame.h - (frame.y + frame.h / 2.0);
            CGWarpMouseCursorPosition(CGPoint::new(x, y));
        }
    }

    pub fn refresh_rate(window: &gpui::Window) -> Option<f32> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return None;
        };
        let view = appkit.ns_view.as_ptr() as Id;
        unsafe {
            let native: Id = msg_send![view, window];
            if native.is_null() {
                return None;
            }
            let screen: Id = msg_send![native, screen];
            if screen.is_null() {
                return None;
            }
            let fps: isize = msg_send![screen, maximumFramesPerSecond];
            (fps > 0).then_some(fps as f32)
        }
    }
}

#[cfg(test)]
#[path = "native_tests.rs"]
mod tests;
