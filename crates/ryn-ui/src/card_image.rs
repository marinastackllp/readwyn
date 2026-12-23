//! The painter of the card images that leave the computer as PNG: the summary card of year
//! in review (`crate::stats::review_image`) and the card of a review of a book
//! (`crate::book::review_image`). A card paints at twice its size on the canvas of the
//! page pictures (`crate::reader::snapshot::Canvas`): Core Graphics and Core Text on
//! macOS, tiny-skia and cosmic-text with the bundled faces on Linux and Windows, the
//! engines that GPUI draws text with on each system (`docs/reading/stats.md`, "The
//! image").

use std::path::Path;

use gpui::{Context, Hsla};
use ryn_view::reader::layout::FragmentFont;
use ryn_view::stats::ImageCover;

use crate::reader::snapshot::{Canvas, PathStep, rgba_image};
use crate::theme::BOOK_FACE;
use crate::window::LibraryWindow;

/// The scale of the PNG: two pixels for each point of the card.
pub const SCALE: f32 = 2.;
/// The radius of a cover (`.cover`).
pub const COVER_RADIUS: f32 = 4.;

/// A place on the card, in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The canvas of a card of `width` × `height` points.
pub struct Painter<C: Canvas> {
    pub canvas: C,
    width: u32,
    height: u32,
}

impl<C: Canvas> Painter<C> {
    pub fn new(width: f32, height: f32) -> Painter<C> {
        let (w, h) = ((width * SCALE) as u32, (height * SCALE) as u32);
        Painter {
            canvas: C::new(SCALE, None, w as usize, h as usize),
            width: w,
            height: h,
        }
    }

    pub fn font(&mut self, family: &str, size: f32, bold: bool) -> Option<C::Font> {
        self.styled_font(
            family,
            size,
            FragmentFont {
                bold,
                ..FragmentFont::default()
            },
        )
    }

    pub fn styled_font(&mut self, family: &str, size: f32, font: FragmentFont) -> Option<C::Font> {
        self.canvas.font(family, font, size)
    }

    /// The width of `text` in `font`, 0 without the font.
    pub fn width(&mut self, text: &str, font: Option<&C::Font>) -> f32 {
        font.map_or(0., |font| self.canvas.bounds(text, font).width)
    }

    pub fn fill(&mut self, color: Hsla, place: Place) {
        self.canvas.fill(color, place.x, place.y, place.w, place.h);
    }

    pub fn rounded(&mut self, color: Hsla, place: Place, r: f32) {
        let Place { x, y, w, h } = place;
        let (x, y, w, h, r) = (x as f64, y as f64, w as f64, h as f64, r as f64);
        let steps = [
            PathStep::Move(x + r, y),
            PathStep::Line(x + w - r, y),
            PathStep::Quad(x + w, y, x + w, y + r),
            PathStep::Line(x + w, y + h - r),
            PathStep::Quad(x + w, y + h, x + w - r, y + h),
            PathStep::Line(x + r, y + h),
            PathStep::Quad(x, y + h, x, y + h - r),
            PathStep::Line(x, y + r),
            PathStep::Quad(x, y, x + r, y),
            PathStep::Close,
        ];
        self.canvas.fill_path(color, &steps);
    }

    /// Text with its top at `y`, in a line `height` high, as CSS places it.
    pub fn text(
        &mut self,
        text: &str,
        font: Option<&C::Font>,
        color: Hsla,
        x: f32,
        y: f32,
        height: f32,
    ) {
        let Some(font) = font else { return };
        let bounds = self.canvas.bounds(text, font);
        let baseline = y + (height - (bounds.ascent + bounds.descent)) / 2. + bounds.ascent;
        self.canvas.text(text, font, color, (x, baseline), &[]);
    }

    /// A cover: the blank cover, and the picture over it, cut to fill the place. A cover
    /// without a picture shows its title in `ink`, as the card does
    /// (`ryn_view::stats::grid_title`).
    pub fn cover(&mut self, cover: &ImageCover, blank: Hsla, ink: Hsla, place: Place) {
        self.rounded(blank, place, COVER_RADIUS);
        let decoded = cover.picture.as_deref().and_then(|p| image::open(p).ok());
        let Some(decoded) = decoded else {
            self.cover_title(&cover.title, ink, place);
            return;
        };
        let mut picture = decoded
            .resize_to_fill(
                (place.w * SCALE) as u32,
                (place.h * SCALE) as u32,
                image::imageops::FilterType::Triangle,
            )
            .to_rgba8();
        round_corners(&mut picture, COVER_RADIUS * SCALE);
        let Place { x, y, w, h } = place;
        self.canvas.image(&rgba_image(picture), x, y, w, h, None);
    }

    /// The title of a cover without a picture: wrapped at a word in the lines that fit the
    /// cover, at the size at which its widest word fits, or none if it is not readable.
    fn cover_title(&mut self, title: &str, ink: Hsla, place: Place) {
        let Some(largest) = self.font(BOOK_FACE, ryn_view::stats::GRID_TITLE_MAX, false) else {
            return;
        };
        let canvas = &mut self.canvas;
        let widest = ryn_text::line_break::unbreakable_parts(title)
            .into_iter()
            .map(|(_, word)| canvas.bounds(word, &largest).width)
            .fold(0., f32::max);
        let Some(fit) = ryn_view::stats::grid_title(place.w, place.h, widest) else {
            return;
        };
        let Some(font) = self.font(BOOK_FACE, fit.size, false) else {
            return;
        };
        let canvas = &mut self.canvas;
        let room = place.w - 2. * fit.padding;
        let lines = crate::fit::fit_lines(title, room, fit.lines, &mut |text| {
            canvas.bounds(text, &font).width
        });
        for (n, line) in lines.iter().enumerate() {
            let y = place.y + fit.padding + n as f32 * fit.line_height;
            self.text(
                line,
                Some(&font),
                ink,
                place.x + fit.padding,
                y,
                fit.line_height,
            );
        }
    }

    /// The mark of the app (`design/brand/`), its top left corner at (x, y).
    pub fn mark(&mut self, color: Hsla, x: f32, y: f32, scale: f32) {
        const POINTS: [(f32, f32); 8] = [
            (17., 4.),
            (47., 4.),
            (48., 56.),
            (40., 45.),
            (32., 53.5),
            (24., 45.),
            (16., 56.),
            (16., 5.),
        ];
        let mut steps: Vec<PathStep> = POINTS
            .iter()
            .enumerate()
            .map(|(i, (px, py))| {
                let (px, py) = (
                    (x + (px - 16.) * scale) as f64,
                    (y + (py - 4.) * scale) as f64,
                );
                if i == 0 {
                    PathStep::Move(px, py)
                } else {
                    PathStep::Line(px, py)
                }
            })
            .collect();
        steps.push(PathStep::Close);
        self.canvas.fill_path(color, &steps);
    }

    /// The five stars of `rating` (quarter stars, 0 to 20) from (x, y), each `size` points
    /// wide and high, `step` points apart: full stars in `full`, the rest in `empty`. A
    /// star in part is the left part of a star in `full` over an empty star.
    pub fn stars(
        &mut self,
        rating: Option<u8>,
        x: f32,
        y: f32,
        size: f32,
        step: f32,
        colors: [Hsla; 2],
    ) {
        let [full, empty] = colors;
        for (i, star) in ryn_view::format::stars(rating).into_iter().enumerate() {
            let points = star_points(x + i as f32 * step + size / 2., y + size / 2., size / 2.);
            let all: Vec<(f32, f32)> = points.to_vec();
            let color = if star.is_full() { full } else { empty };
            self.polygon(color, &all);
            if star.is_part() {
                // The star cut at the share of its width that is on.
                let left = x + i as f32 * step;
                let part = clip_left(&all, left + size * star.share());
                if part.len() >= 3 {
                    self.polygon(full, &part);
                }
            }
        }
    }

    fn polygon(&mut self, color: Hsla, points: &[(f32, f32)]) {
        let mut steps: Vec<PathStep> = points
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                if i == 0 {
                    PathStep::Move(x as f64, y as f64)
                } else {
                    PathStep::Line(x as f64, y as f64)
                }
            })
            .collect();
        steps.push(PathStep::Close);
        self.canvas.fill_path(color, &steps);
    }

    /// The crossed-out eye of the icon `EyeOff`, `size` points square with its top left at
    /// `x`, `y`: the outline of an eye and its pupil, with a slash from the top left to the
    /// bottom right. A band of `panel` around the slash cuts the eye, as in the icon.
    pub fn eye_off(&mut self, color: Hsla, panel: Hsla, x: f32, y: f32, size: f32) {
        // The icon draws on a grid of 24 units with lines of 2 units.
        let s = size as f64 / 24.;
        let at = |u: f64, v: f64| (x as f64 + u * s, y as f64 + v * s);
        let point = |u: f64, v: f64| {
            let (a, b) = at(u, v);
            PathStep::Move(a, b)
        };
        let cubic = |u1: f64, v1: f64, u2: f64, v2: f64, u: f64, v: f64| {
            let (a1, b1) = at(u1, v1);
            let (a2, b2) = at(u2, v2);
            let (a, b) = at(u, v);
            PathStep::Cubic(a1, b1, a2, b2, a, b)
        };
        let eye = [
            point(2., 12.),
            cubic(5.5, 6.5, 18.5, 6.5, 22., 12.),
            cubic(18.5, 17.5, 5.5, 17.5, 2., 12.),
            PathStep::Close,
        ];
        // A circle of radius 3 in four cubic curves.
        const K: f64 = 3. * 0.552_284_7;
        let pupil = [
            point(15., 12.),
            cubic(15., 12. + K, 12. + K, 15., 12., 15.),
            cubic(12. - K, 15., 9., 12. + K, 9., 12.),
            cubic(9., 12. - K, 12. - K, 9., 12., 9.),
            cubic(12. + K, 9., 15., 12. - K, 15., 12.),
            PathStep::Close,
        ];
        let line = 2. * s;
        self.canvas.stroke(color, line, &eye);
        self.canvas.stroke(color, line, &pupil);
        let (a, b) = at(3., 3.);
        let (c, d) = at(21., 21.);
        let slash = [PathStep::Move(a, b), PathStep::Line(c, d)];
        self.canvas.stroke(panel, 5. * s, &slash);
        self.canvas.stroke(color, line, &slash);
    }

    /// The brand of a card (`.brand`): the mark of 20 × 20 points in `accent` at (x, y),
    /// and the name of the app in `font` 8 points to its right.
    pub fn brand(&mut self, x: f32, y: f32, colors: BrandColors, font: Option<&C::Font>) {
        let mark = Place {
            x,
            y,
            w: BRAND,
            h: BRAND,
        };
        self.rounded(colors.accent, mark, 5.);
        self.mark(colors.on_accent, x + 6.5, y + 4., 7. / 32.);
        self.text(
            ryn_text::text!("stats-image-app"),
            font,
            colors.ink_2,
            x + BRAND + 8.,
            y + 2.,
            16.,
        );
    }

    /// The pixels of the card: straight RGBA, with transparent corners.
    pub fn finish(self) -> image::RgbaImage {
        let (w, h) = (self.width, self.height);
        let pixels = straight_rgba(self.canvas.into_bytes());
        image::RgbaImage::from_raw(w, h, pixels).unwrap_or_else(|| image::RgbaImage::new(w, h))
    }
}

/// The ten points of a star of five points with its centre at (cx, cy) and its outer
/// points `r` from the centre, clockwise from the top point: the outer points at the even
/// indexes, the inner points at the odd ones. Point 5 is the bottom inner point.
fn star_points(cx: f32, cy: f32, r: f32) -> [(f32, f32); 10] {
    // The inner radius of the regular star: r × sin(18°) / sin(54°). The star sits a
    // little low in its box, as the glyph "★" does.
    let inner = r * 0.381_966;
    let cy = cy + r * 0.1;
    std::array::from_fn(|i| {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.;
        let radius = if i % 2 == 0 { r } else { inner };
        (cx + radius * angle.cos(), cy + radius * angle.sin())
    })
}

/// The size of the mark of the brand (`.brand .lg`), in points.
pub const BRAND: f32 = 20.;

/// The colours of the brand of a card.
#[derive(Debug, Clone, Copy)]
pub struct BrandColors {
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub ink_2: Hsla,
}

/// Makes the corners of `picture` transparent outside a radius of `radius` pixels, with a
/// soft edge of one pixel. The canvas has no clip, so the picture carries the round
/// corners of the cover itself.
fn round_corners(picture: &mut image::RgbaImage, radius: f32) {
    let (w, h) = (picture.width() as f32, picture.height() as f32);
    for (x, y, pixel) in picture.enumerate_pixels_mut() {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let dx = (radius - px).max(px - (w - radius)).max(0.);
        let dy = (radius - py).max(py - (h - radius)).max(0.);
        if dx == 0. || dy == 0. {
            continue;
        }
        let outside = (dx * dx + dy * dy).sqrt() - radius;
        let cover = (0.5 - outside).clamp(0., 1.);
        pixel.0[3] = (pixel.0[3] as f32 * cover).round() as u8;
    }
}

/// Premultiplied B, G, R, A bytes as straight R, G, B, A, the pixels of a PNG.
fn straight_rgba(mut bytes: Vec<u8>) -> Vec<u8> {
    for px in bytes.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            for v in &mut px[..3] {
                *v = ((*v as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    bytes
}

/// The PNG of a card, for the clipboard and for [`save`]. `None` if it was not made: the
/// words of the error go to the log (`docs/ui/text.md`, "Messages of failure").
pub fn png(card: &image::RgbaImage) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    match card.write_to(
        &mut std::io::Cursor::new(&mut bytes),
        image::ImageFormat::Png,
    ) {
        Ok(()) => Some(bytes),
        Err(e) => {
            log::warn!("the PNG of a card: {e}");
            None
        }
    }
}

/// Saves the PNG of a card at `path`, a file that the user chose. The whole PNG is made in
/// memory first and goes to the disk through `fs_temp::replace_chosen`: a save that fails
/// leaves the file that it replaces as it was, and a fault of the last write fails the
/// save. A failure gives the reason that the user reads: the message of its fault, else
/// `shared-choose-another-folder`. The words of the error go to the log.
pub fn save(card: &image::RgbaImage, path: &Path) -> Result<(), String> {
    let other = || ryn_text::text!("shared-choose-another-folder").to_owned();
    let bytes = png(card).ok_or_else(other)?;
    ryn_api::fs_temp::replace_chosen(path, &bytes).map_err(|e| {
        log::warn!("the PNG of a card: {}: {e}", path.display());
        ryn_api::fault::Fault::of_io(path, &e).map_or_else(other, ryn_api::fault::Fault::message)
    })
}

/// The toasts of "Copy image" and "Save as image…" of a card.
#[derive(Clone, Copy)]
pub(crate) struct CardWords {
    pub copied: fn() -> &'static str,
    pub not_copied: fn() -> &'static str,
    pub saved: fn() -> &'static str,
    /// The toast of a card that was not saved, with the reason.
    pub not_saved: fn(&str) -> String,
}

impl LibraryWindow {
    /// "Copy image": the PNG of the card that `paint` gives, on the clipboard of the system.
    pub(crate) fn copy_card(
        &mut self,
        paint: impl FnOnce() -> image::RgbaImage + Send + 'static,
        words: CardWords,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let png = cx
                .background_executor()
                .spawn(async move { png(&paint()) })
                .await;
            let _ = this.update(cx, |view, cx| match png {
                Some(bytes) => {
                    let image = gpui::Image::from_bytes(gpui::ImageFormat::Png, bytes);
                    cx.write_to_clipboard(gpui::ClipboardItem::new_image(&image));
                    view.info((words.copied)(), cx);
                }
                None => view.error((words.not_copied)(), cx),
            });
        })
        .detach();
    }

    /// "Save as image…": the save panel of the system in the pictures folder with the file
    /// name `name`, then the PNG of the card that `paint` gives.
    pub(crate) fn save_card(
        &mut self,
        name: String,
        paint: impl FnOnce() -> image::RgbaImage + Send + 'static,
        words: CardWords,
        cx: &mut Context<Self>,
    ) {
        let folder = crate::start_folder::chooser_start_folder(
            crate::start_folder::Chooser::SaveImage,
            None,
        );
        let path = cx.prompt_for_new_path(&folder, Some(&name));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = path.await else {
                return;
            };
            let saved = cx
                .background_executor()
                .spawn(async move { save(&paint(), &path) })
                .await;
            let _ = this.update(cx, |view, cx| match saved {
                Ok(()) => view.info((words.saved)(), cx),
                Err(reason) => view.error((words.not_saved)(&reason), cx),
            });
        })
        .detach();
    }
}

/// The part of the polygon `points` left of the vertical line at `x` (one pass of
/// Sutherland–Hodgman). A star is not convex, but the part left of a vertical line is
/// one piece for each line through it, so the pass keeps its outline.
fn clip_left(points: &[(f32, f32)], x: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let (a_in, b_in) = (a.0 <= x, b.0 <= x);
        if a_in {
            out.push(a);
        }
        if a_in != b_in {
            let t = (x - a.0) / (b.0 - a.0);
            out.push((x, a.1 + t * (b.1 - a.1)));
        }
    }
    out
}

#[cfg(all(test, unix))]
#[path = "card_image_failed_save_tests.rs"]
mod failed_save_tests;
