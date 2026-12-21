//! The calls of Windows: input with `SendInput`, and the screen with GDI.

use std::path::Path;
use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CDS_TYPE, ChangeDisplaySettingsW,
    ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, DEVMODEW, DIB_RGB_COLORS,
    DISP_CHANGE_SUCCESSFUL, DM_PELSHEIGHT, DM_PELSWIDTH, DeleteDC, DeleteObject,
    ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW, GetDC, GetDIBits, ReleaseDC, SRCCOPY,
    SelectObject,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MOUSE_EVENT_FLAGS,
    MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP,
    MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEINPUT,
    SendInput, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClientRect, GetSystemMetrics, GetWindowRect, GetWindowThreadProcessId,
    IsWindowVisible, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SetCursorPos, SetWindowPos, SystemParametersInfoW,
};
use windows::core::{BOOL, PCWSTR};

use crate::actions::{Action, Stroke};
use crate::place::{self, Bounds};

/// Screen pixels are pixels of the screen, whatever the scale of the display.
pub fn physical_pixels() {
    // SAFETY: no preconditions; a second call fails harmlessly.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

fn send(inputs: &[INPUT]) -> Result<(), String> {
    // SAFETY: the inputs are valid structures of their size.
    let sent = unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
    if sent as usize == inputs.len() {
        Ok(())
    } else {
        Err(format!("SendInput sent {sent} of {} inputs", inputs.len()))
    }
}

/// A relative move of the mouse by `dx`, `dy` (mickeys): Windows gives it to raw input, as
/// the move of a real mouse.
fn relative(dx: i32, dy: i32) -> INPUT {
    let mut input = mouse(MOUSEEVENTF_MOVE, 0);
    input.Anonymous.mi.dx = dx;
    input.Anonymous.mi.dy = dy;
    input
}

fn mouse(flags: MOUSE_EVENT_FLAGS, data: i32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: data as u32,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn key(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    let flags = if crate::actions::is_extended(vk) {
        flags | KEYEVENTF_EXTENDEDKEY
    } else {
        flags
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn buttons(n: u8) -> (MOUSE_EVENT_FLAGS, MOUSE_EVENT_FLAGS) {
    match n {
        2 => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
        3 => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
        _ => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
    }
}

fn stroke(stroke: &Stroke) -> Result<(), String> {
    let mut inputs: Vec<INPUT> = stroke
        .modifiers
        .iter()
        .map(|m| key(*m, 0, KEYBD_EVENT_FLAGS(0)))
        .collect();
    inputs.push(key(stroke.key, 0, KEYBD_EVENT_FLAGS(0)));
    inputs.push(key(stroke.key, 0, KEYEVENTF_KEYUP));
    inputs.extend(
        stroke
            .modifiers
            .iter()
            .rev()
            .map(|m| key(*m, 0, KEYEVENTF_KEYUP)),
    );
    send(&inputs)
}

pub fn run(action: &Action) -> Result<(), String> {
    match action {
        Action::Move(x, y) => {
            // SAFETY: no preconditions.
            unsafe { SetCursorPos(*x, *y) }.map_err(|e| format!("SetCursorPos: {e}"))
        }
        Action::Nudge(dx, dy) => send(&[relative(*dx, *dy)]),
        Action::Click(n) => {
            let (down, up) = buttons(*n);
            send(&[mouse(down, 0), mouse(up, 0)])
        }
        Action::DoubleClick(n) => {
            let (down, up) = buttons(*n);
            send(&[mouse(down, 0), mouse(up, 0), mouse(down, 0), mouse(up, 0)])
        }
        Action::MouseDown(n) => send(&[mouse(buttons(*n).0, 0)]),
        Action::MouseUp(n) => send(&[mouse(buttons(*n).1, 0)]),
        Action::Key(s) => stroke(s),
        Action::KeyDown(vk) => send(&[key(*vk, 0, KEYBD_EVENT_FLAGS(0))]),
        Action::KeyUp(vk) => send(&[key(*vk, 0, KEYEVENTF_KEYUP)]),
        Action::Type(text) => {
            for unit in text.encode_utf16() {
                send(&[
                    key(0, unit, KEYEVENTF_UNICODE),
                    key(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
                ])?;
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(())
        }
        // One notch is 120 units of the wheel.
        Action::Scroll(n) => send(&[mouse(MOUSEEVENTF_WHEEL, n.saturating_mul(120))]),
        Action::Pause(d) => {
            std::thread::sleep(*d);
            Ok(())
        }
        Action::Shot(path) => shot(path, None),
        Action::Display(width, height) => display(*width, *height),
    }
}

/// Sets the resolution of the main display to `width` × `height` for this session. The
/// registry keeps the old resolution: a restart of the VM gives it back.
fn display(width: u32, height: u32) -> Result<(), String> {
    let mut mode = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    // SAFETY: `mode` is a DEVMODEW with its size set.
    if !unsafe { EnumDisplaySettingsW(PCWSTR::null(), ENUM_CURRENT_SETTINGS, &mut mode) }.as_bool()
    {
        return Err("EnumDisplaySettingsW failed".into());
    }
    if mode.dmPelsWidth == width && mode.dmPelsHeight == height {
        return Ok(());
    }
    mode.dmPelsWidth = width;
    mode.dmPelsHeight = height;
    mode.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT;
    // SAFETY: `mode` is a valid DEVMODEW.
    let result = unsafe { ChangeDisplaySettingsW(Some(&mode), CDS_TYPE(0)) };
    if result == DISP_CHANGE_SUCCESSFUL {
        Ok(())
    } else {
        Err(format!(
            "ChangeDisplaySettingsW {width} × {height}: {}",
            result.0
        ))
    }
}

/// The visible top-level windows.
pub fn visible_windows() -> Result<Vec<HWND>, String> {
    let mut windows: Vec<HWND> = Vec::new();
    let list = &raw mut windows;
    // SAFETY: `collect` gets a pointer to `windows`, which lives until `EnumWindows`
    // returns.
    unsafe {
        EnumWindows(Some(collect), LPARAM(list as isize))
            .map_err(|e| format!("EnumWindows: {e}"))?;
    }
    Ok(windows)
}

/// The callback of `EnumWindows`: adds each visible window to the list that `list` points
/// to.
unsafe extern "system" fn collect(hwnd: HWND, list: LPARAM) -> BOOL {
    // SAFETY: `visible_windows` passes a pointer to its list, which outlives the
    // enumeration.
    unsafe {
        if IsWindowVisible(hwnd).as_bool() {
            let windows = &mut *(list.0 as *mut Vec<HWND>);
            windows.push(hwnd);
        }
    }
    BOOL(1)
}

/// The client area of `hwnd` on the screen.
fn client_bounds(hwnd: HWND) -> Option<Bounds> {
    let mut rect = RECT::default();
    let mut origin = POINT::default();
    // SAFETY: `hwnd` is a window that `EnumWindows` gave; both values are valid.
    unsafe {
        GetClientRect(hwnd, &mut rect).ok()?;
        if !ClientToScreen(hwnd, &mut origin).as_bool() {
            return None;
        }
    }
    Some((
        origin.x,
        origin.y,
        rect.right - rect.left,
        rect.bottom - rect.top,
    ))
}

/// Moves the window of the process `pid` that shows `content` (the bounds of a `CONTENT`
/// line) up into the work area of the screen, over the taskbar (`place::lift`), and
/// returns the content bounds after the move. A window on the work area stays.
pub fn fit_in_work_area(pid: u32, content: Bounds) -> Result<Bounds, String> {
    let window = visible_windows()?.into_iter().find_map(|hwnd| {
        let mut owner = 0;
        // SAFETY: `hwnd` is a window that `EnumWindows` gave.
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut owner)) };
        let client = client_bounds(hwnd)?;
        (owner == pid && place::holds_content(client, content)).then_some((hwnd, client))
    });
    let Some((hwnd, client)) = window else {
        return Err(format!("no window of the capture shows {content:?}"));
    };
    let mut area = RECT::default();
    // SAFETY: SPI_GETWORKAREA writes one RECT.
    unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&raw mut area).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .map_err(|e| format!("SystemParametersInfoW: {e}"))?;
    let up = place::lift(client.1, client.1 + client.3, area.top, area.bottom);
    if up == 0 {
        return Ok(content);
    }
    let mut frame = RECT::default();
    // SAFETY: `hwnd` is a window that `EnumWindows` gave; `frame` is a valid RECT.
    unsafe {
        GetWindowRect(hwnd, &mut frame).map_err(|e| format!("GetWindowRect: {e}"))?;
        SetWindowPos(
            hwnd,
            None,
            frame.left,
            frame.top - up,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .map_err(|e| format!("SetWindowPos: {e}"))?;
    }
    Ok(place::lifted(content, up))
}

/// The bounds of the whole screen: the virtual screen of every display.
fn screen() -> (i32, i32, i32, i32) {
    // SAFETY: no preconditions.
    unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        )
    }
}

/// Writes the screen, or the part `bounds` (x, y, width, height), to a PNG file.
pub fn shot(path: &Path, bounds: Option<(i32, i32, i32, i32)>) -> Result<(), String> {
    let (x, y, w, h) = bounds.unwrap_or_else(screen);
    if w <= 0 || h <= 0 {
        return Err(format!("an empty part of the screen: {w} × {h}"));
    }
    let mut pixels = vec![0u8; (w as usize) * (h as usize) * 4];
    // SAFETY: each GDI object is released below; the buffer holds w × h pixels of 4 bytes.
    unsafe {
        let screen = GetDC(None);
        let memory = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(memory, bitmap.into());
        let copied = BitBlt(memory, 0, 0, w, h, Some(screen), x, y, SRCCOPY | CAPTUREBLT);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                // A negative height: the rows go from the top down.
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        SelectObject(memory, old);
        let lines = GetDIBits(
            memory,
            bitmap,
            0,
            h as u32,
            Some(pixels.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(memory);
        ReleaseDC(None, screen);
        copied.map_err(|e| format!("BitBlt: {e}"))?;
        if lines != h {
            return Err(format!("GetDIBits gave {lines} of {h} lines"));
        }
    }
    // BGRA to RGBA, opaque.
    for px in pixels.chunks_exact_mut(4) {
        px.swap(0, 2);
        px[3] = 255;
    }
    crate::write_png(path, w as u32, h as u32, &pixels)
}
