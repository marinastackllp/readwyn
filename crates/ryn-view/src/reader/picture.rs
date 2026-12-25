use std::path::PathBuf;

use super::layout::{PlacedImage, Rect};
use super::turn::SWIPE_DISTANCE;
use crate::comic::layout::{MAX_ZOOM, MIN_ZOOM, ZOOM_STEP, clamp_scroll, step_zoom};

pub const INSET_X: f32 = 24.0;
pub const INSET_Y: f32 = 16.0;
/// In px on the page, not of the file.
const LEAST_PLATE: f32 = 100.0;
/// A small file that fills a large window looks blurred.
const MOST_STRETCH: f32 = 2.0;
const WHOLE: f32 = 0.9;

#[derive(Debug, Clone, PartialEq)]
pub struct LargePicture {
    pub path: PathBuf,
    pub alt: Option<String>,
    pub size: (f32, f32),
}

impl PlacedImage {
    pub fn large(&self) -> Option<LargePicture> {
        let (width, height) = self.natural.filter(|(w, h)| *w > 0 && *h > 0)?;
        let size = (width as f32, height as f32);
        let ornament = self.has_empty_alt() && self.rect.width.min(self.rect.height) < LEAST_PLATE;
        let whole = self.rect.width >= size.0 * WHOLE;
        (self.link.is_none() && !self.in_line && !ornament && !whole).then(|| LargePicture {
            path: self.path.clone(),
            alt: self.alt.clone().filter(|alt| !alt.trim().is_empty()),
            size,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OpenPicture {
    pub picture: LargePicture,
    /// A factor of the size that fits in the window.
    pub zoom: f32,
    scroll: (f32, f32),
    area: (f32, f32),
}

impl OpenPicture {
    pub fn new(picture: LargePicture) -> OpenPicture {
        OpenPicture {
            picture,
            zoom: MIN_ZOOM,
            scroll: (0.0, 0.0),
            area: (0.0, 0.0),
        }
    }

    pub fn set_area(&mut self, area: (f32, f32)) {
        self.area = area;
        self.scroll = clamp_scroll(self.scroll, self.max_scroll());
    }

    fn fitted(&self) -> (f32, f32) {
        let (width, height) = self.picture.size;
        let room = (
            (self.area.0 - 2.0 * INSET_X).max(1.0),
            (self.area.1 - 2.0 * INSET_Y).max(1.0),
        );
        let scale = (room.0 / width).min(room.1 / height).min(MOST_STRETCH);
        (width * scale, height * scale)
    }

    fn max_scroll(&self) -> (f32, f32) {
        let (width, height) = self.fitted();
        (
            (width * self.zoom + 2.0 * INSET_X - self.area.0).max(0.0),
            (height * self.zoom + 2.0 * INSET_Y - self.area.1).max(0.0),
        )
    }

    /// In the area under the top bar.
    pub fn rect(&self) -> Rect {
        let (width, height) = self.fitted();
        let (width, height) = (width * self.zoom, height * self.zoom);
        let most = self.max_scroll();
        let place = |most: f32, scroll: f32, inset: f32, area: f32, size: f32| {
            if most > 0.0 {
                inset - scroll
            } else {
                (area - size) / 2.0
            }
        };
        Rect {
            x: place(most.0, self.scroll.0, INSET_X, self.area.0, width),
            y: place(most.1, self.scroll.1, INSET_Y, self.area.1, height),
            width,
            height,
        }
    }

    pub fn is_zoomed(&self) -> bool {
        self.zoom != MIN_ZOOM
    }

    /// The point of the picture at `at` stays there.
    pub fn zoom_at(&mut self, zoom: f32, at: (f32, f32)) {
        let before = self.rect();
        let share = (
            ((at.0 - before.x) / before.width).clamp(0.0, 1.0),
            ((at.1 - before.y) / before.height).clamp(0.0, 1.0),
        );
        let zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        self.zoom = if zoom < 1.02 { MIN_ZOOM } else { zoom };
        let after = self.rect();
        let scroll = (
            INSET_X + share.0 * after.width - at.0,
            INSET_Y + share.1 * after.height - at.1,
        );
        self.scroll = clamp_scroll(scroll, self.max_scroll());
    }

    fn middle(&self) -> (f32, f32) {
        (self.area.0 / 2.0, self.area.1 / 2.0)
    }

    pub fn step(&mut self, zoom_in: bool) {
        self.zoom_at(step_zoom(self.zoom, zoom_in), self.middle());
    }

    pub fn fit(&mut self) {
        self.zoom_at(MIN_ZOOM, self.middle());
    }

    pub fn wheel_zoom(&mut self, dy: f32, at: (f32, f32)) {
        self.zoom_at(self.zoom * ZOOM_STEP.powf(dy / SWIPE_DISTANCE), at);
    }

    /// `false`: the click is beside the picture.
    pub fn click(&mut self, at: (f32, f32)) -> bool {
        if !self.rect().contains(at.0, at.1) {
            return false;
        }
        let whole = self.picture.size.0 / self.fitted().0;
        let zoom = if self.is_zoomed() {
            MIN_ZOOM
        } else {
            whole.max(2.0)
        };
        self.zoom_at(zoom, at);
        true
    }

    /// A positive `dx` moves the picture to the right.
    pub fn pan(&mut self, dx: f32, dy: f32) {
        let scroll = (self.scroll.0 - dx, self.scroll.1 - dy);
        self.scroll = clamp_scroll(scroll, self.max_scroll());
    }
}

#[cfg(test)]
#[path = "picture_tests.rs"]
mod tests;
