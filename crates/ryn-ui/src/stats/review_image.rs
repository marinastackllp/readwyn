//! The image of year in review: the summary card as a PNG (`YearReviewSummary.dc.html`),
//! for "Copy image" and "Save as image…". The image is the card at twice its size
//! ([`SCALE`]): 840 × 1280 pixels, with transparent corners, in the faces of the card. The
//! PNG is the only thing of year in review that leaves the computer.
//!
//! One painter serves the three systems: this module lays out the card once and paints
//! with `crate::card_image::Painter` (the faces, the shapes, the covers, the stars, the
//! brand, and the PNG; the image of a review uses it too) on the canvas of the page
//! pictures of the curl turns (`Canvas` of `crate::reader::snapshot`). On macOS the canvas
//! is Core Graphics and Core Text. On Linux and Windows it is tiny-skia, and cosmic-text
//! with swash, with the bundled faces of the app. Reason: each canvas draws text with the
//! engine that GPUI draws the screen with on that system, so the image has the faces of the
//! card on the screen. The canvas exists for the page pictures, so the image adds no
//! dependency and no size to the app. A painter with the renderer of GPUI is not possible:
//! GPUI renders only to a window, not to a bitmap.
//!
//! Linux and Windows paint the same pixels: the test `the_png_matches_its_reference_image`
//! compares the card with `review_image_reference.png` on both. macOS paints the same layout
//! with the antialiasing of Core Graphics, so its pixels differ slightly.
//!
//! The covers are the grid of the card (`cover_places`). The image has no line "12 of
//! 12", so its room is larger than the room on the screen, and its covers can be larger. A
//! cover without a picture shows its title as the card does (`ryn_view::stats::grid_title`),
//! measured and wrapped with the canvas (`crate::fit::fit_lines`). The figures
//! (`figure_places`) wrap at a word, as on the screen; a word wider than the column breaks
//! inside the word.

use gpui::Hsla;
use ryn_view::stats::ImageCover;

pub use crate::card_image::SCALE;
use crate::card_image::{BRAND, BrandColors, Painter, Place};
use crate::reader::snapshot::{Canvas, Surface};

/// The size of the card in points.
pub const WIDTH: f32 = 420.;
pub const HEIGHT: f32 = 640.;

/// The left edge of the words, the covers, and the mark.
const LEFT: f32 = 32.;
/// The gap between the parts of the card (`.yc`, `gap: 14px`).
const GAP: f32 = 14.;
/// The mark of the app is 30 above the bottom edge (`.brand`).
const BRAND_BOTTOM: f32 = 30.;

/// What the summary card shows, owned, so it paints on another thread.
#[derive(Debug, Clone)]
pub struct Summary {
    pub kicker: String,
    pub headline: String,
    /// (value, label) in the order of the grid.
    pub figures: Vec<(String, String)>,
    pub covers: Vec<ImageCover>,
    pub panel: Hsla,
    pub ink: Hsla,
    pub ink_2: Hsla,
    pub accent: Hsla,
    pub accent_ink: Hsla,
    pub on_accent: Hsla,
    pub cover_blank: Hsla,
    pub ui_face: String,
    /// The face of the headline: `theme::HEADLINE_FACE` in the app.
    pub headline_face: String,
    /// The face of the figures: `theme::TITLE_FACE` in the app.
    pub figure_face: String,
}

/// The room of the covers starts under the figures that start at `top`: the gap under the
/// figures, and the gap over the covers (`.fill`, which is empty when the room is full).
fn covers_top(figures: &[FigurePlace], top: f32) -> f32 {
    let bottom = figures
        .iter()
        .map(|f| f.label_y + LABEL_LINE)
        .fold(top - GAP, f32::max);
    bottom + 2. * GAP
}

/// The places of `count` covers: the grid of the card (`ryn_view::stats::summary_grid`)
/// in the room from `top` to the mark, centred on the card. As on the card, the room gives
/// the size of the covers, and the grid is centred between the last label of the figures,
/// 2 gaps over `top`, and the mark, one gap under the room.
fn cover_places(count: usize, top: f32) -> Vec<Place> {
    let bottom = HEIGHT - BRAND_BOTTOM - BRAND - GAP;
    let grid = ryn_view::stats::summary_grid(count, WIDTH - 2. * LEFT, bottom - top);
    let (label, mark) = (top - 2. * GAP, bottom + GAP);
    let y = (label + mark - grid.height()) / 2.;
    (0..grid.count)
        .map(|i| {
            let (dx, dy) = grid.place(i);
            Place {
                x: LEFT + grid.left + dx,
                y: y + dy,
                w: grid.cover_w,
                h: grid.cover_h,
            }
        })
        .collect()
}

/// A figure of the grid: its value in lines of 28 points from `y`, its label at `label_y`.
#[derive(Debug, Clone, PartialEq)]
struct FigurePlace {
    x: f32,
    y: f32,
    lines: Vec<String>,
    label_y: f32,
}

/// A line of a value (`.sum b`) and of a label (`.sum span`), and the gaps of the grid.
const VALUE_LINE: f32 = 28.;
const LABEL_LINE: f32 = 16.;
const ROW_GAP: f32 = 14.;
const COLUMN_GAP: f32 = 18.;

/// The lines of the value of a figure in a column `width` wide: wrapped at a word as the
/// card on the screen wraps it, never cut.
fn figure_lines(value: &str, width: f32, measure: &mut dyn FnMut(&str) -> f32) -> Vec<String> {
    crate::fit::fit_lines(value, width, usize::MAX, measure)
}

/// The places of the figures in two columns from `top`. A row is as high as its highest
/// value, as a row of the grid of the board (`.sum`). `measure` gives the width of a
/// value.
fn figure_places(
    figures: &[(String, String)],
    top: f32,
    measure: &mut dyn FnMut(&str) -> f32,
) -> Vec<FigurePlace> {
    let column = (WIDTH - 2. * LEFT - COLUMN_GAP) / 2.;
    let mut out = Vec::new();
    let mut y = top;
    for pair in figures.chunks(2) {
        let row: Vec<Vec<String>> = pair
            .iter()
            .map(|(value, _)| figure_lines(value, column, measure))
            .collect();
        let lines = row.iter().map(Vec::len).max().unwrap_or(1).max(1);
        for (j, lines) in row.into_iter().enumerate() {
            out.push(FigurePlace {
                x: LEFT + j as f32 * (column + COLUMN_GAP),
                y,
                label_y: y + lines.len().max(1) as f32 * VALUE_LINE,
                lines,
            });
        }
        y += lines as f32 * VALUE_LINE + LABEL_LINE + ROW_GAP;
    }
    out
}

fn paint_on<C: Canvas>(summary: &Summary) -> image::RgbaImage {
    let mut p = Painter::<C>::new(WIDTH, HEIGHT);
    let s = summary;
    let card = Place {
        x: 0.,
        y: 0.,
        w: WIDTH,
        h: HEIGHT,
    };
    p.rounded(s.panel, card, 20.);
    let kicker = p.font(&s.ui_face, 12.5, true);
    let headline = p.font(&s.headline_face, 34., false);
    let value = p.font(&s.figure_face, 22., false);
    let small = p.font(&s.ui_face, 12., false);
    let (x, mut y) = (LEFT, 34.);
    p.text(
        &crate::theme::KICKER.set(&s.kicker),
        kicker.as_ref(),
        s.accent_ink,
        x,
        y,
        17.,
    );
    y += 17. + 14.;
    p.text(&s.headline, headline.as_ref(), s.ink, x, y, 40.);
    y += 40. + 14.;
    let places = match value.as_ref() {
        Some(font) => {
            let canvas = &mut p.canvas;
            figure_places(&s.figures, y, &mut |text| canvas.bounds(text, font).width)
        }
        None => Vec::new(),
    };
    for (place, (_, label)) in places.iter().zip(&s.figures) {
        for (n, line) in place.lines.iter().enumerate() {
            let line_y = place.y + n as f32 * VALUE_LINE;
            p.text(
                line,
                value.as_ref(),
                s.accent_ink,
                place.x,
                line_y,
                VALUE_LINE,
            );
        }
        p.text(
            label,
            small.as_ref(),
            s.ink_2,
            place.x,
            place.label_y,
            LABEL_LINE,
        );
    }
    let covers = cover_places(s.covers.len(), covers_top(&places, y));
    for (cover, place) in s.covers.iter().zip(covers) {
        p.cover(cover, s.cover_blank, s.ink, place);
    }
    let colors = BrandColors {
        accent: s.accent,
        on_accent: s.on_accent,
        ink_2: s.ink_2,
    };
    p.brand(x, HEIGHT - BRAND_BOTTOM - BRAND, colors, small.as_ref());
    p.finish()
}

/// The summary card as an image of 840 × 1280 pixels, with transparent corners.
pub fn paint(summary: &Summary) -> image::RgbaImage {
    paint_on::<Surface>(summary)
}

#[cfg(test)]
#[path = "review_image_tests.rs"]
mod tests;
