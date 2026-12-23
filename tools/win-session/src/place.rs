//! A window that grows after it opens (Settings) keeps its top edge on Windows, so its bottom can
//! pass the bottom of the screen or the taskbar.

/// x, y, width, and height, in screen pixels.
pub type Bounds = (i32, i32, i32, i32);

const SLACK: i32 = 2;

/// The content has no title bar, so its top edge can be lower than the top of the client area.
pub fn holds_content(client: Bounds, content: Bounds) -> bool {
    let near = |a: i32, b: i32| (a - b).abs() <= SLACK;
    near(client.0, content.0)
        && near(client.2, content.2)
        && near(client.1 + client.3, content.1 + content.3)
}

pub fn lift(top: i32, bottom: i32, area_top: i32, area_bottom: i32) -> i32 {
    if bottom <= area_bottom {
        return 0;
    }
    (bottom - area_bottom).min(top - area_top).max(0)
}

pub fn lifted(bounds: Bounds, lift: i32) -> Bounds {
    (bounds.0, bounds.1 - lift, bounds.2, bounds.3)
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
