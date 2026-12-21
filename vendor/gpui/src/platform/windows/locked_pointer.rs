//! Readwyn: the pointer lock of Windows (see `Window::lock_pointer`, and
//! `vendor/gpui/READWYN.md`, "The change: the pointer lock of Linux and Windows").
//!
//! While the pointer is locked:
//!
//! - The window gets the raw input of the mouse (`RegisterRawInputDevices`, `WM_INPUT`).
//!   `RawMouse` (`src/platform/pointer_lock.rs`) turns each report into a movement: a
//!   relative device (a mouse, a touchpad) moves by its raw motion, without the
//!   acceleration of Windows. An absolute device (a tablet, the pointer of a VM or of a
//!   remote desktop) moves by the difference of two of its positions.
//! - The cursor is hidden: `WM_SETCURSOR` sets no cursor, and a change of the cursor
//!   style is only recorded. The unlock sets the recorded cursor again.
//! - `ClipCursor` holds the cursor in the client area while the window is the foreground
//!   window. The clip follows the window at `WM_ACTIVATE`, `WM_SIZE`, `WM_MOVE`, and
//!   `WM_DPICHANGED`, and ends when the window stops being active.
//! - After each motion of a relative device, its cursor goes back to the middle of the
//!   window, so that it never stops at an edge. The cursor of an absolute device stays
//!   where the device puts it: a warp would break the difference of its positions.
//! - `WM_MOUSEMOVE` does not reach GPUI, and `WM_NCHITTEST` gives the client area
//!   everywhere: the resize edges inside the client area do not show or act.
//!
//! One window of the process holds the lock at a time: a new lock frees the lock before
//! it. The unlock runs at the next turn of the message loop, because a `PointerLock` can
//! drop while the window state is borrowed. The window closing frees the lock.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use ::util::ResultExt;
use windows::Win32::{
    Foundation::{HWND, LPARAM, POINT, RECT, WPARAM},
    Graphics::Gdi::ClientToScreen,
    UI::{
        Input::{
            GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTDEVICE_FLAGS,
            RAWINPUTHEADER, RID_INPUT, RIDEV_REMOVE, RIM_TYPEMOUSE, RegisterRawInputDevices,
        },
        WindowsAndMessaging::{
            ClipCursor, GetClientRect, GetCursorPos, GetForegroundWindow, GetSystemMetrics,
            HCURSOR, HTCLIENT, IsIconic, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN,
            SM_CYVIRTUALSCREEN, SetCursor, SetCursorPos, WA_INACTIVE, WM_ACTIVATE, WM_DESTROY,
            WM_DPICHANGED, WM_INPUT, WM_MOUSEMOVE, WM_MOVE, WM_NCHITTEST, WM_SETCURSOR, WM_SIZE,
        },
    },
};

use super::{HiLoWord, WM_GPUI_CURSOR_STYLE_CHANGED, WindowsWindowInner};
use crate::{Point, RelativeMotionCallback, platform::pointer_lock::RawMouse};

/// The usage page of the generic desktop controls in the raw input of Windows (HID).
const USAGE_PAGE_GENERIC: u16 = 0x01;
/// The usage of a mouse on the usage page of the generic desktop controls (HID).
const USAGE_MOUSE: u16 = 0x02;

/// The lock of the pointer of one window.
struct Lock {
    /// The number of the lock. The unlock of an older lock does nothing.
    id: u64,
    hwnd: HWND,
    /// The callback of the motion. It is out of the lock while it runs.
    on_motion: Option<RelativeMotionCallback>,
    mouse: RawMouse,
}

thread_local! {
    /// The lock of the pointer, if a window of the main thread holds it.
    static LOCK: RefCell<Option<Lock>> = const { RefCell::new(None) };
    /// The number of the last lock.
    static LAST_ID: Cell<u64> = const { Cell::new(0) };
}

/// The window that holds the lock of the pointer.
fn locked_hwnd() -> Option<HWND> {
    LOCK.with(|lock| {
        lock.try_borrow()
            .ok()
            .and_then(|lock| lock.as_ref().map(|lock| lock.hwnd))
    })
}

/// The number of the lock of the pointer.
fn lock_id() -> Option<u64> {
    LOCK.with(|lock| {
        lock.try_borrow()
            .ok()
            .and_then(|lock| lock.as_ref().map(|lock| lock.id))
    })
}

impl WindowsWindowInner {
    /// Locks the pointer to the window `hwnd` (see `PlatformWindow::lock_pointer`).
    pub(crate) fn lock_pointer(
        self: &Rc<Self>,
        hwnd: HWND,
        on_motion: RelativeMotionCallback,
    ) -> Option<Box<dyn FnOnce()>> {
        // A new lock frees the lock before it.
        end_lock(None);
        if let Err(error) = register_raw_mouse(hwnd) {
            log::error!("unable to lock the pointer: no raw input of the mouse: {error}");
            return None;
        }
        let id = LAST_ID.with(|last| {
            let id = last.get() + 1;
            last.set(id);
            id
        });
        let stored = LOCK.with(|lock| match lock.try_borrow_mut() {
            Ok(mut lock) => {
                *lock = Some(Lock {
                    id,
                    hwnd,
                    on_motion: Some(on_motion),
                    mouse: RawMouse::default(),
                });
                true
            }
            Err(_) => false,
        });
        if !stored {
            unregister_raw_mouse();
            return None;
        }
        unsafe { SetCursor(None) };
        if is_foreground(hwnd) {
            warp_to_middle(hwnd);
            clip_to_client(hwnd);
        }
        let this = Rc::downgrade(self);
        let executor = self.executor.clone();
        Some(Box::new(move || {
            executor
                .spawn(async move {
                    if lock_id() == Some(id) {
                        end_lock(this.upgrade().as_deref());
                    }
                })
                .detach();
        }))
    }

    /// Handles a message of the window `hwnd` while it holds the lock of the pointer.
    /// Returns the result of a message that the lock answers. With `None`, the regular
    /// handler of the message runs.
    pub(crate) fn handle_pointer_lock_msg(
        &self,
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Option<isize> {
        if locked_hwnd() != Some(hwnd) {
            return None;
        }
        match msg {
            WM_INPUT => {
                self.handle_raw_input(hwnd, lparam);
                // `DefWindowProcW` frees the raw input.
                None
            }
            WM_MOUSEMOVE if is_foreground(hwnd) => Some(0),
            WM_SETCURSOR if is_foreground(hwnd) => {
                unsafe { SetCursor(None) };
                Some(1)
            }
            WM_NCHITTEST if is_foreground(hwnd) => Some(HTCLIENT as isize),
            WM_GPUI_CURSOR_STYLE_CHANGED => {
                // Only recorded: the unlock sets it.
                self.state.borrow_mut().current_cursor =
                    (lparam.0 != 0).then(|| HCURSOR(lparam.0 as _));
                Some(0)
            }
            WM_ACTIVATE => {
                let active = u32::from(wparam.loword()) != WA_INACTIVE;
                let minimized = wparam.hiword() != 0;
                if active && !minimized {
                    unsafe { SetCursor(None) };
                    clip_to_client(hwnd);
                } else {
                    release_clip();
                }
                None
            }
            WM_SIZE | WM_MOVE | WM_DPICHANGED => {
                if is_foreground(hwnd) && !unsafe { IsIconic(hwnd) }.as_bool() {
                    clip_to_client(hwnd);
                }
                None
            }
            WM_DESTROY => {
                end_lock(None);
                None
            }
            _ => None,
        }
    }

    fn handle_raw_input(&self, hwnd: HWND, lparam: LPARAM) {
        let Some(report) = read_raw_mouse(lparam) else {
            return;
        };
        let scale = f64::from(self.state.borrow().scale_factor);
        let taken = LOCK.with(|lock| {
            let mut lock = lock.try_borrow_mut().ok()?;
            let lock = lock.as_mut()?;
            let motion = lock.mouse.report(
                report.device,
                report.flags,
                report.x,
                report.y,
                absolute_span,
                scale,
            );
            let callback = motion.delta.and_then(|_| lock.on_motion.take());
            Some((lock.id, motion, callback))
        });
        let Some((id, motion, callback)) = taken else {
            return;
        };
        if motion.warp && is_foreground(hwnd) {
            warp_back(hwnd);
        }
        let (Some((dx, dy)), Some(mut callback)) = (motion.delta, callback) else {
            return;
        };
        callback(Point::new(dx, dy));
        // The callback can free the lock or make a new one: it goes back only to its own
        // lock.
        LOCK.with(|lock| {
            if let Ok(mut lock) = lock.try_borrow_mut()
                && let Some(lock) = lock.as_mut()
                && lock.id == id
                && lock.on_motion.is_none()
            {
                lock.on_motion = Some(callback);
            }
        });
    }
}

/// Ends the lock of the pointer, if any: the raw input of the mouse and the clip end.
/// With `restore`, the window of the lock gets the cursor that GPUI asked for last, and
/// the cursor goes to the middle of the window.
fn end_lock(restore: Option<&WindowsWindowInner>) {
    let taken = LOCK.with(|lock| lock.try_borrow_mut().ok().and_then(|mut lock| lock.take()));
    let Some(lock) = taken else {
        return;
    };
    unregister_raw_mouse();
    let foreground = is_foreground(lock.hwnd);
    if foreground {
        release_clip();
    }
    if let Some(window) = restore
        && foreground
    {
        if let Ok(state) = window.state.try_borrow() {
            unsafe { SetCursor(state.current_cursor) };
        }
        warp_to_middle(lock.hwnd);
    }
}

fn register_raw_mouse(hwnd: HWND) -> windows::core::Result<()> {
    let device = RAWINPUTDEVICE {
        usUsagePage: USAGE_PAGE_GENERIC,
        usUsage: USAGE_MOUSE,
        // No flag: the window gets the raw input while it is the foreground window, and
        // the legacy messages of the mouse (the clicks) still come.
        dwFlags: RAWINPUTDEVICE_FLAGS(0),
        hwndTarget: hwnd,
    };
    unsafe { RegisterRawInputDevices(&[device], std::mem::size_of::<RAWINPUTDEVICE>() as u32) }
}

fn unregister_raw_mouse() {
    let device = RAWINPUTDEVICE {
        usUsagePage: USAGE_PAGE_GENERIC,
        usUsage: USAGE_MOUSE,
        dwFlags: RIDEV_REMOVE,
        // `RIDEV_REMOVE` needs no target window.
        hwndTarget: HWND::default(),
    };
    unsafe { RegisterRawInputDevices(&[device], std::mem::size_of::<RAWINPUTDEVICE>() as u32) }
        .log_err();
}

/// One raw report of a mouse: the device, `usFlags`, `lLastX`, and `lLastY`.
struct RawReport {
    device: isize,
    flags: u16,
    x: i32,
    y: i32,
}

/// The report of the mouse of a `WM_INPUT`, or `None` for another device.
fn read_raw_mouse(lparam: LPARAM) -> Option<RawReport> {
    let mut input = RAWINPUT::default();
    let mut size = std::mem::size_of::<RAWINPUT>() as u32;
    let read = unsafe {
        GetRawInputData(
            HRAWINPUT(lparam.0 as _),
            RID_INPUT,
            Some((&raw mut input).cast::<core::ffi::c_void>()),
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if read == 0 || read == u32::MAX || input.header.dwType != RIM_TYPEMOUSE.0 {
        return None;
    }
    // The header says that the data is the report of a mouse.
    let mouse = unsafe { input.data.mouse };
    Some(RawReport {
        device: input.header.hDevice.0 as isize,
        flags: mouse.usFlags.0,
        x: mouse.lLastX,
        y: mouse.lLastY,
    })
}

/// The size in device pixels of the area of an absolute report: the virtual desktop, or
/// the primary monitor.
fn absolute_span(virtual_desktop: bool) -> (f64, f64) {
    let (width, height) = if virtual_desktop {
        (SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN)
    } else {
        (SM_CXSCREEN, SM_CYSCREEN)
    };
    unsafe {
        (
            f64::from(GetSystemMetrics(width)),
            f64::from(GetSystemMetrics(height)),
        )
    }
}

fn is_foreground(hwnd: HWND) -> bool {
    let foreground = unsafe { GetForegroundWindow() };
    foreground == hwnd
}

/// The client area of the window in screen coordinates.
fn client_rect_on_screen(hwnd: HWND) -> Option<RECT> {
    let mut rect = RECT::default();
    unsafe { GetClientRect(hwnd, &mut rect) }.log_err()?;
    let mut top_left = POINT {
        x: rect.left,
        y: rect.top,
    };
    let mut bottom_right = POINT {
        x: rect.right,
        y: rect.bottom,
    };
    unsafe { ClientToScreen(hwnd, &mut top_left) }.ok().ok()?;
    unsafe { ClientToScreen(hwnd, &mut bottom_right) }
        .ok()
        .ok()?;
    Some(RECT {
        left: top_left.x,
        top: top_left.y,
        right: bottom_right.x,
        bottom: bottom_right.y,
    })
}

fn clip_to_client(hwnd: HWND) {
    if let Some(rect) = client_rect_on_screen(hwnd) {
        unsafe { ClipCursor(Some(&rect as *const RECT)) }.log_err();
    }
}

fn release_clip() {
    unsafe { ClipCursor(None) }.log_err();
}

/// The middle of the client area of the window in screen coordinates.
fn middle(hwnd: HWND) -> Option<POINT> {
    let rect = client_rect_on_screen(hwnd)?;
    Some(POINT {
        x: (rect.left + rect.right) / 2,
        y: (rect.top + rect.bottom) / 2,
    })
}

fn warp_to_middle(hwnd: HWND) {
    if let Some(middle) = middle(hwnd) {
        // A warp can fail, for example on the secure desktop; the lock still works.
        let _ = unsafe { SetCursorPos(middle.x, middle.y) };
    }
}

/// Puts the cursor of a relative device back to the middle of the window, if it moved
/// away. A warp makes no raw input.
fn warp_back(hwnd: HWND) {
    let Some(middle) = middle(hwnd) else {
        return;
    };
    let mut cursor = POINT::default();
    if unsafe { GetCursorPos(&mut cursor) }.is_ok()
        && (cursor.x != middle.x || cursor.y != middle.y)
    {
        let _ = unsafe { SetCursorPos(middle.x, middle.y) };
    }
}
