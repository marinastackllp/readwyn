//! The rules of the page reader of a comic, apart from GPUI: which pages show together,
//! where they go in the pages area, and what the footer says (`docs/reading/comics.md`).

use ryn_api::{ComicPage, ReadingDirection};

pub use ryn_api::Spread;

pub const FIT_INSET_Y: f32 = 16.0;
pub const FIT_INSET_X: f32 = 72.0;
pub const NARROW_INSET_X: f32 = 24.0;
/// A window narrower than the reader's width for the turn buttons: the box has
/// [`NARROW_INSET_X`] at each side, and no turn buttons show.
pub fn narrow(width: f32) -> bool {
    width < crate::reader::TURN_BUTTONS_WIDTH
}
pub const TURN_INSET: f32 = 16.0;
pub const DEFAULT_ASPECT: f32 = 2.0 / 3.0;
pub const ZOOM_STEP: f32 = 1.25;
pub const MIN_ZOOM: f32 = 1.0;
/// The largest zoom of the comic reader, as a factor of the fit. A zoom step, a pinch, or
/// a scroll with ⌘ stops there (`docs/reading/comics.md`, "The page reader").
pub const MAX_ZOOM: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fit {
    #[default]
    Page,
    Width,
}

pub fn page_line(spread: Spread, total: usize) -> String {
    if spread.first == spread.last {
        ryn_text::text!("comic-page", page = spread.first + 1, total = total)
    } else {
        ryn_text::text!(
            "comic-pages",
            first = spread.first + 1,
            last = spread.last + 1,
            total = total
        )
    }
}

pub fn time_left_text(seconds: Option<u64>) -> Option<String> {
    let seconds = seconds.filter(|s| *s > 0)?;
    let minutes = seconds.div_ceil(60);
    let time = match (minutes / 60, minutes % 60) {
        (0, m) => ryn_text::text!("comic-time-minutes", minutes = m),
        (h, 0) => ryn_text::text!("comic-time-hours", hours = h),
        (h, m) => ryn_text::text!("comic-time-hours-minutes", hours = h, minutes = m),
    };
    Some(ryn_text::text!("comic-time-left", time = time))
}

pub fn aspect(pages: &[ComicPage], index: usize) -> f32 {
    let of = |p: &ComicPage| (!p.is_corrupt()).then(|| p.width as f32 / p.height as f32);
    if let Some(a) = pages.get(index).and_then(of) {
        return a;
    }
    (1..pages.len())
        .flat_map(|d| [index.checked_sub(d), Some(index + d)])
        .flatten()
        .filter_map(|i| pages.get(i).filter(|p| !p.spread).and_then(of))
        .next()
        .unwrap_or(DEFAULT_ASPECT)
}

/// One page in the pages area, in pixels from its top left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub page: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// The pages from left to right.
    pub pages: Vec<Placed>,
    pub max_scroll: (f32, f32),
    pub content: (f32, f32),
}

/// Where the pages of `spread` go in a pages area of `area` (width, height), with `fit`,
/// `zoom` (1 is the fit), and `scroll` (from the top left; clamped). `narrow` is a
/// window without the turn buttons ([`narrow`]). The pages of a spread have one height
/// and touch at the spine. The earlier page is at the left, and at the right for a
/// comic that reads from right to left.
#[allow(clippy::too_many_arguments)]
pub fn frame(
    pages: &[ComicPage],
    spread: Spread,
    direction: ReadingDirection,
    area: (f32, f32),
    narrow: bool,
    fit: Fit,
    zoom: f32,
    scroll: (f32, f32),
) -> Frame {
    let inset_x = if narrow { NARROW_INSET_X } else { FIT_INSET_X };
    let box_w = (area.0 - 2.0 * inset_x).max(1.0);
    let box_h = (area.1 - 2.0 * FIT_INSET_Y).max(1.0);
    let aspects: Vec<(usize, f32)> = spread.pages().map(|i| (i, aspect(pages, i))).collect();
    let sum: f32 = aspects.iter().map(|(_, a)| a).sum::<f32>().max(0.01);
    let fitted = match fit {
        Fit::Page => box_h.min(box_w / sum),
        Fit::Width => box_w / sum,
    };
    let height = fitted * zoom.clamp(MIN_ZOOM, MAX_ZOOM);
    let width = height * sum;
    let total = (width + 2.0 * inset_x, height + 2.0 * FIT_INSET_Y);
    let max_scroll = ((total.0 - area.0).max(0.0), (total.1 - area.1).max(0.0));
    let scroll = clamp_scroll(scroll, max_scroll);
    let left = if max_scroll.0 > 0.0 {
        inset_x - scroll.0
    } else {
        (area.0 - width) / 2.0
    };
    let top = if max_scroll.1 > 0.0 {
        FIT_INSET_Y - scroll.1
    } else {
        (area.1 - height) / 2.0
    };
    let mut ordered = aspects;
    if direction == ReadingDirection::RightToLeft {
        ordered.reverse();
    }
    let mut x = left;
    let placed = ordered
        .into_iter()
        .map(|(page, a)| {
            let p = Placed {
                page,
                x,
                y: top,
                width: height * a,
                height,
            };
            x += height * a;
            p
        })
        .collect();
    Frame {
        pages: placed,
        max_scroll,
        content: total,
    }
}

/// `scroll` inside 0 and `max_scroll` on each axis.
pub fn clamp_scroll(scroll: (f32, f32), max_scroll: (f32, f32)) -> (f32, f32) {
    (
        scroll.0.clamp(0.0, max_scroll.0),
        scroll.1.clamp(0.0, max_scroll.1),
    )
}

pub fn step_zoom(zoom: f32, zoom_in: bool) -> f32 {
    let next = if zoom_in {
        zoom * ZOOM_STEP
    } else {
        zoom / ZOOM_STEP
    };
    // Steps that land near the fit snap to it.
    if (next - 1.0).abs() < 0.02 {
        1.0
    } else {
        next.clamp(MIN_ZOOM, MAX_ZOOM)
    }
}

pub fn zoom_label(zoom: f32) -> String {
    ryn_text::percent((zoom * 100.0).round() as u32)
}

/// The share of the track that is filled, and where the thumb is, from the left: the
/// fill grows from the left, or from the right for a comic that reads from right to
/// left.
pub fn track_share(percent: f32, direction: ReadingDirection) -> (f32, f32) {
    let share = (percent / 100.0).clamp(0.0, 1.0);
    match direction {
        ReadingDirection::LeftToRight => (share, share),
        ReadingDirection::RightToLeft => (share, 1.0 - share),
    }
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
