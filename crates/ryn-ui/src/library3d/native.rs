//! macOS applies its acceleration to the deltas of `NSEvent`, so a mouse uses `GCMouse`: it gives
//! raw counts and needs no permission (IOKit HID needs "Input Monitoring").
//! A trackpad is not a `GCMouse`: its moves come only as `NSEvent` deltas.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use parking_lot::Mutex;

/// A mouse also gives `NSEvent` deltas: for this time they do not count, else it counts twice.
pub const RAW_HOLD: Duration = Duration::from_millis(250);

/// A mouse of 800 to 1,600 counts per inch then turns the view about as far as the pointer would
/// move without acceleration.
pub const COUNTS_PER_POINT: f64 = 3.0;

static ENABLED: AtomicBool = AtomicBool::new(false);

pub const LOG_VAR: &str = "READWYN_POINTER_LOG";

/// Never call it in a test: the lock takes the pointer of the user.
pub fn enable() {
    ENABLED.store(true, Ordering::SeqCst);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::SeqCst)
}

/// In points: x to the right, y down.
#[derive(Debug, Default)]
struct Deltas {
    dx: f64,
    dy: f64,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    last_raw: Option<Instant>,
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

    /// A still view draws no frame, and the movements come from outside GPUI: the first one since
    /// the last frame must ask for a frame.
    pub fn wake_on_move(&mut self) -> UnboundedReceiver<()> {
        let (wake, wakes) = futures::channel::mpsc::unbounded();
        self.deltas.lock().wake = Some(wake);
        wakes
    }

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

pub fn refresh_rate(window: &gpui::Window) -> Option<f32> {
    #[cfg(target_os = "macos")]
    if enabled() {
        return mac::refresh_rate(window);
    }
    let _ = window;
    None
}

#[cfg(any(target_os = "macos", test))]
fn frames_per_second(has_rate: bool, read: impl FnOnce() -> isize) -> Option<f32> {
    let fps = has_rate.then(read)?;
    (fps > 0).then_some(fps as f32)
}

#[cfg(target_os = "macos")]
mod mac {
    use std::sync::Arc;
    use std::time::Instant;

    use block::{ConcreteBlock, RcBlock};
    use core_graphics::geometry::CGPoint;
    use objc::runtime::{BOOL, Class, NO, Object};
    use objc::{class, msg_send, sel, sel_impl};
    use parking_lot::Mutex;

    use super::{COUNTS_PER_POINT, Deltas, RAW_HOLD, frames_per_second};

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

    /// Moved, and dragged with each button.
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

    /// Core Graphics has its origin at the top left of the main display.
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
            // Only macOS 12 and later have it.
            let has_rate: BOOL =
                msg_send![screen, respondsToSelector: sel!(maximumFramesPerSecond)];
            frames_per_second(has_rate != NO, || msg_send![screen, maximumFramesPerSecond])
        }
    }
}

#[cfg(test)]
#[path = "native_tests.rs"]
mod tests;
