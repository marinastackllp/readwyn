use gpui::Hsla;
use ryn_view::stats::ImageCover;

pub use crate::card_image::SCALE;
use crate::card_image::{BRAND, BrandColors, Painter, Place};
use crate::reader::snapshot::{Canvas, Surface};

pub const WIDTH: f32 = 420.;
pub const HEIGHT: f32 = 640.;

const LEFT: f32 = 32.;
const GAP: f32 = 14.;
const BRAND_BOTTOM: f32 = 30.;

#[derive(Debug, Clone)]
pub struct Summary {
    pub kicker: String,
    pub headline: String,
    /// (value, label).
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
    pub headline_face: String,
    pub figure_face: String,
}

fn covers_top(figures: &[FigurePlace], top: f32) -> f32 {
    let bottom = figures
        .iter()
        .map(|f| f.label_y + f.label_lines.len() as f32 * LABEL_LINE)
        .fold(top - GAP, f32::max);
    bottom + 2. * GAP
}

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

#[derive(Debug, Clone, PartialEq)]
struct FigurePlace {
    x: f32,
    y: f32,
    lines: Vec<String>,
    label_y: f32,
    label_lines: Vec<String>,
}

const HEADLINE_LINE: f32 = 40.;
const VALUE_LINE: f32 = 28.;
const LABEL_LINE: f32 = 16.;
const ROW_GAP: f32 = 14.;
const COLUMN_GAP: f32 = 18.;

fn text_lines(text: &str, width: f32, measure: &mut dyn FnMut(&str) -> f32) -> Vec<String> {
    crate::fit::fit_lines(text, width, usize::MAX, measure)
}

fn figure_places(
    figures: &[(String, String)],
    top: f32,
    measure: &mut dyn FnMut(&str) -> f32,
    measure_label: &mut dyn FnMut(&str) -> f32,
) -> Vec<FigurePlace> {
    let column = (WIDTH - 2. * LEFT - COLUMN_GAP) / 2.;
    let mut out = Vec::new();
    let mut y = top;
    for pair in figures.chunks(2) {
        let mut bottom = y;
        for (j, (value, label)) in pair.iter().enumerate() {
            let lines = text_lines(value, column, measure);
            let label_lines = text_lines(label, column, measure_label);
            let label_y = y + lines.len().max(1) as f32 * VALUE_LINE;
            bottom = bottom.max(label_y + label_lines.len() as f32 * LABEL_LINE);
            out.push(FigurePlace {
                x: LEFT + j as f32 * (column + COLUMN_GAP),
                y,
                lines,
                label_y,
                label_lines,
            });
        }
        y = bottom + ROW_GAP;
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
    let headline_lines = text_lines(&s.headline, WIDTH - 2. * LEFT, &mut |text| {
        p.width(text, headline.as_ref())
    });
    for line in &headline_lines {
        p.text(line, headline.as_ref(), s.ink, x, y, HEADLINE_LINE);
        y += HEADLINE_LINE;
    }
    y += 14.;
    let measured = std::cell::RefCell::new(&mut p);
    let places = figure_places(
        &s.figures,
        y,
        &mut |text| measured.borrow_mut().width(text, value.as_ref()),
        &mut |text| measured.borrow_mut().width(text, small.as_ref()),
    );
    for place in &places {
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
        for (n, line) in place.label_lines.iter().enumerate() {
            let line_y = place.label_y + n as f32 * LABEL_LINE;
            p.text(line, small.as_ref(), s.ink_2, place.x, line_y, LABEL_LINE);
        }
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

pub fn paint(summary: &Summary) -> image::RgbaImage {
    paint_on::<Surface>(summary)
}

#[cfg(test)]
#[path = "review_image_tests.rs"]
mod tests;
