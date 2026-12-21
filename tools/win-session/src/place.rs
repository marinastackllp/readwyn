//! The place of a window of a capture on the screen. A window that grows after it opens
//! (Settings takes the height of its tab) keeps its top edge on Windows, so its bottom can
//! pass the bottom of the screen, or stand under the taskbar. `capture` moves such a window
//! up into the work area before the shot, so that the capture shows the whole window.

/// Bounds on the screen: x, y, width, and height, in screen pixels.
pub type Bounds = (i32, i32, i32, i32);

/// The largest difference, in screen pixels, between the client area of a window and the
/// content bounds of a `CONTENT` line of the same window: the bounds of GPUI are in points,
/// and the scale rounds them.
const SLACK: i32 = 2;

/// True if the client area `client` of a window is the content `content` of a `CONTENT`
/// line: the same left edge, width, and bottom edge. The content of a window has no title
/// bar, so its top edge can be lower than the top of the client area.
pub fn holds_content(client: Bounds, content: Bounds) -> bool {
    let near = |a: i32, b: i32| (a - b).abs() <= SLACK;
    near(client.0, content.0)
        && near(client.2, content.2)
        && near(client.1 + client.3, content.1 + content.3)
}

/// How far to move a window up, in screen pixels, so that its bottom edge `bottom` is on
/// the work area (`area_top` to `area_bottom`). The top edge `top` of the window frame
/// stays in the work area: a window taller than the work area moves only up to its top.
pub fn lift(top: i32, bottom: i32, area_top: i32, area_bottom: i32) -> i32 {
    if bottom <= area_bottom {
        return 0;
    }
    (bottom - area_bottom).min(top - area_top).max(0)
}

/// `bounds` moved up by `lift` pixels.
pub fn lifted(bounds: Bounds, lift: i32) -> Bounds {
    (bounds.0, bounds.1 - lift, bounds.2, bounds.3)
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
