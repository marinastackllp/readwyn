use super::*;

/// The share of the screen that the window takes at most. A taller tab scrolls.
const MAX_SHARE: f32 = 0.8;

pub(super) fn max_height(window: Option<&Window>, cx: &App) -> Option<f32> {
    #[cfg(target_os = "macos")]
    {
        if let Some(visible) = mac::visible_height(window) {
            return Some(visible as f32 * MAX_SHARE);
        }
    }
    let display = match window {
        Some(window) => window.display(cx),
        None => cx.primary_display(),
    }?;
    Some(f32::from(display.bounds().size.height) * MAX_SHARE)
}

#[cfg(any(target_os = "macos", windows, test))]
pub(super) fn kept_in_area(top: f64, height: f64, area_top: f64, area_bottom: f64) -> (f64, f64) {
    let height = height.min(area_bottom - area_top);
    (top.max(area_top).min(area_bottom - height), height)
}

/// GPUI cannot move a window on Linux (Wayland leaves its place to the compositor), so there only
/// the height changes.
pub(super) fn resize_keep_top(window: &mut Window, height: f32, cx: &mut Context<SettingsWindow>) {
    let zoom = window.zoom();
    let mut height = height * zoom;
    if let Some(most) = max_height(Some(window), cx) {
        height = height.min(most);
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(native) = mac::retained_window(window) {
            cx.spawn(async move |_, _| mac::set_content_height(native, height as f64))
                .detach();
            return;
        }
    }
    #[cfg(windows)]
    {
        if let Some(hwnd) = win::handle(window) {
            let height = f64::from(height * window.scale_factor());
            cx.spawn(async move |_, _| win::set_content_height(hwnd, height))
                .detach();
            return;
        }
    }
    let _ = cx;
    let width = window.viewport_size().width * zoom;
    window.resize(size(width, px(height)));
}

#[cfg(target_os = "macos")]
mod mac {
    use objc::runtime::{Object, YES};
    use objc::{class, msg_send, sel, sel_impl};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    }

    pub fn visible_height(window: Option<&gpui::Window>) -> Option<f64> {
        unsafe {
            let screen: *mut Object = match window {
                Some(window) => {
                    let handle = HasWindowHandle::window_handle(window).ok()?;
                    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
                        return None;
                    };
                    let view = appkit.ns_view.as_ptr() as *mut Object;
                    let native: *mut Object = msg_send![view, window];
                    if native.is_null() {
                        return None;
                    }
                    msg_send![native, screen]
                }
                None => msg_send![class!(NSScreen), mainScreen],
            };
            if screen.is_null() {
                return None;
            }
            let visible: Rect = msg_send![screen, visibleFrame];
            Some(visible.height)
        }
    }

    /// `set_content_height` releases it.
    pub fn retained_window(window: &gpui::Window) -> Option<usize> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return None;
        };
        let view = appkit.ns_view.as_ptr() as *mut Object;
        unsafe {
            let native: *mut Object = msg_send![view, window];
            if native.is_null() {
                return None;
            }
            let _: *mut Object = msg_send![native, retain];
            Some(native as usize)
        }
    }

    pub fn set_content_height(native: usize, height: f64) {
        let native = native as *mut Object;
        unsafe {
            let frame: Rect = msg_send![native, frame];
            let content: Rect = msg_send![native, contentRectForFrameRect: frame];
            let mut full = height + (frame.height - content.height);
            let mut y = frame.y + frame.height - full;
            let screen: *mut Object = msg_send![native, screen];
            if !screen.is_null() {
                // AppKit counts up from the bottom of the screen: the negated values count down.
                let visible: Rect = msg_send![screen, visibleFrame];
                let (top, kept) = super::kept_in_area(
                    -(frame.y + frame.height),
                    full,
                    -(visible.y + visible.height),
                    -visible.y,
                );
                full = kept;
                y = -top - full;
            }
            let new = Rect {
                x: frame.x,
                y,
                width: frame.width,
                height: full,
            };
            let _: () = msg_send![native, setFrame: new display: YES];
            let _: () = msg_send![native, release];
        }
    }
}

#[cfg(windows)]
mod win {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClientRect, GetWindowRect, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
    };

    pub fn handle(window: &gpui::Window) -> Option<isize> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return None;
        };
        Some(win32.hwnd.get())
    }

    /// `height` is in device pixels.
    pub fn set_content_height(hwnd: isize, height: f64) {
        let hwnd = HWND(hwnd as *mut core::ffi::c_void);
        let mut frame = RECT::default();
        let mut client = RECT::default();
        // SAFETY: `hwnd` is the window of a GPUI window, which lives while its window is
        // open; a closed window makes the calls fail, and nothing changes then.
        unsafe {
            if GetWindowRect(hwnd, &mut frame).is_err() || GetClientRect(hwnd, &mut client).is_err()
            {
                return;
            }
            let full = height + f64::from((frame.bottom - frame.top) - client.bottom);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let (top, full) = if GetMonitorInfoW(monitor, &mut info).as_bool() {
                super::kept_in_area(
                    f64::from(frame.top),
                    full,
                    f64::from(info.rcWork.top),
                    f64::from(info.rcWork.bottom),
                )
            } else {
                (f64::from(frame.top), full)
            };
            let _ = SetWindowPos(
                hwnd,
                None,
                frame.left,
                top.round() as i32,
                frame.right - frame.left,
                full.round() as i32,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(test)]
#[path = "window_size_tests.rs"]
mod tests;
