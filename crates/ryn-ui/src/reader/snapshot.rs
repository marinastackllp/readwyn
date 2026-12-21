//! A picture of one page, for the curl turns.
//!
//! GPUI draws text only upright and unscaled, but it draws an image scaled into any
//! rectangle. A curl turn therefore draws the turning sheet from a picture of its page.
//! This module paints a laid-out page into a bitmap with the text engine that GPUI uses
//! on the platform, so the picture matches the page on the screen: Core Text on macOS
//! (`mac`), and cosmic-text with the bundled fonts on Linux (`linux`).
//!
//! The back of a sheet is the same picture, mirrored, with faint ink: the print of the
//! other side that shows through the paper.
//!
//! The canvas of the platform ([`Canvas`], [`Surface`]) also paints the image of year in
//! review (`crate::stats::review_image`, `docs/reading/stats.md`, "The image").

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Hsla, RenderImage};
use parking_lot::Mutex;

use ryn_api::math::layout::{Item as MathItem, MathBox, PathStep as MathStep};
use ryn_view::reader::layout::{FragmentFont, Page, Rect, Spacing};

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac as platform;

#[cfg(not(target_os = "macos"))]
mod linux;
#[cfg(not(target_os = "macos"))]
use linux as platform;

use super::bookmarks::{RIBBON_HEIGHT, RIBBON_RIGHT, RIBBON_WIDTH};

/// The share of ink that shows through the paper on the back of a sheet.
const SHOW_THROUGH: f32 = 0.14;
/// The width of the soft fold at the spine of a spread, on each page (`.spread`).
pub const SPINE: f32 = 64.0;

#[derive(Debug, Clone)]
pub struct PageLook {
    pub family: String,
    pub spacing: Spacing,
    /// The face of the running head and of the page number: the app face.
    pub folio_family: String,
    pub paper: Hsla,
    pub text: Hsla,
    pub link: Hsla,
    pub rule: Hsla,
    pub muted: Hsla,
    pub spine: Hsla,
    pub ribbon: Hsla,
    pub page_width: f32,
    pub page_height: f32,
    pub margin_x: f32,
    /// The top of the text, from the top edge of the page.
    pub margin_top: f32,
    /// The top of the running head and of the page number, from the top edge, and the
    /// heights of their lines.
    pub head_top: f32,
    pub head_height: f32,
    pub number_top: f32,
    pub number_height: f32,
    /// Device pixels per logical pixel.
    pub scale: f32,
}

/// The size of the running head and of the page number (`.run`, `.folio`).
pub const FOLIO_SIZE: f32 = 11.5;

/// What a page shows, owned, so its picture can paint on another thread.
pub struct OwnedArt {
    pub page: Option<Arc<Page>>,
    pub marks: Vec<(Rect, Hsla)>,
    /// The note marks: the box of each, in text-column coordinates.
    pub notes: Vec<Rect>,
    pub head: Option<String>,
    pub number: Option<usize>,
    pub spine: Option<Spine>,
    pub ribbon: bool,
}

impl OwnedArt {
    pub fn art(&self) -> PageArt<'_> {
        PageArt {
            page: self.page.as_deref(),
            marks: &self.marks,
            notes: &self.notes,
            head: self.head.as_deref(),
            number: self.number,
            spine: self.spine,
            ribbon: self.ribbon,
        }
    }
}

/// What a page shows. `page` is `None` for a blank page.
pub struct PageArt<'a> {
    pub page: Option<&'a Page>,
    pub marks: &'a [(Rect, Hsla)],
    pub notes: &'a [Rect],
    pub head: Option<&'a str>,
    pub number: Option<usize>,
    /// The side of the page that touches the spine of a spread, if any.
    pub spine: Option<Spine>,
    pub ribbon: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spine {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Front,
    /// The back: the page mirrored, with faint ink.
    Back,
}

/// A bitmap in GPUI's byte order (B, G, R, A), `width` x `height` device pixels.
pub struct Bitmap {
    pub width: usize,
    pub height: usize,
    pub bytes: Vec<u8>,
}

impl Bitmap {
    #[cfg(test)]
    pub fn rgb(&self, x: usize, y: usize) -> (u8, u8, u8) {
        let i = (y * self.width + x) * 4;
        (self.bytes[i + 2], self.bytes[i + 1], self.bytes[i])
    }

    pub fn into_image(self) -> Arc<RenderImage> {
        let buffer = image::RgbaImage::from_raw(self.width as u32, self.height as u32, self.bytes)
            .expect("each `Canvas` gives `width` x `height` pixels of 4 bytes");
        Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(
            buffer
        )]))
    }
}

fn faint(ink: Hsla, paper: Hsla, share: f32) -> Hsla {
    let (i, p) = (ink.to_rgb(), paper.to_rgb());
    let mix = |a: f32, b: f32| b + (a - b) * share * i.a;
    gpui::Rgba {
        r: mix(i.r, p.r),
        g: mix(i.g, p.g),
        b: mix(i.b, p.b),
        a: 1.0,
    }
    .into()
}

pub(crate) struct LineBounds {
    pub(crate) width: f32,
    pub(crate) ascent: f32,
    pub(crate) descent: f32,
}

/// One step of a path, in logical pixels.
pub(crate) enum PathStep {
    Move(f64, f64),
    Line(f64, f64),
    /// A quadratic curve: the control point, then the end point.
    Quad(f64, f64, f64, f64),
    /// A cubic curve: the two control points, then the end point.
    Cubic(f64, f64, f64, f64, f64, f64),
    Close,
}

/// What a platform paints a page with. Positions and sizes are in logical pixels, with y
/// down from the top of the page. A canvas of the back mirrors everything that it paints.
pub(crate) trait Canvas: Sized {
    type Font;

    /// A transparent canvas of `width` x `height` device pixels, `scale` device pixels for
    /// each logical pixel. `mirror` is the width of a page whose back the canvas paints: the
    /// canvas mirrors everything across it.
    fn new(scale: f32, mirror: Option<f32>, width: usize, height: usize) -> Self;
    fn font(&mut self, family: &str, font: FragmentFont, size: f32) -> Option<Self::Font>;
    fn fill(&mut self, color: Hsla, x: f32, y: f32, w: f32, h: f32);
    /// Strokes `path` with round caps and joins.
    fn stroke(&mut self, color: Hsla, width: f64, path: &[PathStep]);
    /// Fills the closed `path`.
    fn fill_path(&mut self, color: Hsla, path: &[PathStep]);
    /// Draws `text` with its baseline at (x, y). `gaps` holds the extra space after some
    /// of its letters ([`Spacing::gaps`]).
    fn text(
        &mut self,
        text: &str,
        font: &Self::Font,
        color: Hsla,
        at: (f32, f32),
        gaps: &[(usize, f32)],
    );
    fn bounds(&mut self, text: &str, font: &Self::Font) -> LineBounds;
    fn image(&mut self, image: &Image, x: f32, y: f32, w: f32, h: f32, alpha: Option<f32>);
    /// The pixels in GPUI's byte order (B, G, R, A).
    fn into_bytes(self) -> Vec<u8>;
}

pub type Image = platform::Image;

/// The canvas of this platform. The image of year in review paints on it too
/// (`crate::stats::review_image`).
pub(crate) type Surface = platform::Surface;

/// The image of this platform for the RGBA pixels of `picture`.
pub(crate) fn rgba_image(picture: image::RgbaImage) -> Image {
    Picture {
        width: picture.width() as usize,
        height: picture.height() as usize,
        pixels: Arc::new(picture.into_raw()),
    }
    .image()
}

/// The decoded pictures of a book, each at the size that a page draws it, kept for the
/// next page pictures. The reader keeps one, so the pictures go when the reader closes.
/// The page pictures of a turn paint on a background thread, so the cache is shared: it
/// keeps the pixels, and each paint makes its own image of them.
#[derive(Default)]
pub struct Pictures(Mutex<HashMap<(PathBuf, u32, u32), Option<Picture>>>);

/// The pixels of a decoded picture, in RGBA.
#[derive(Clone)]
struct Picture {
    width: usize,
    height: usize,
    pixels: Arc<Vec<u8>>,
}

impl Picture {
    fn image(&self) -> Image {
        platform::image(self)
    }
}

impl Pictures {
    /// The image file at `path`, scaled down to fit a `width` x `height` pixel box. An
    /// image smaller than the box keeps its own size.
    pub fn get(&self, path: &Path, width: u32, height: u32) -> Option<Image> {
        let key = (path.to_owned(), width, height);
        if let Some(found) = self.0.lock().get(&key) {
            return found.as_ref().map(Picture::image);
        }
        let made = image::open(path).ok().map(|decoded| {
            let rgba = scaled(decoded, width, height);
            Picture {
                width: rgba.width() as usize,
                height: rgba.height() as usize,
                pixels: Arc::new(rgba.into_raw()),
            }
        });
        let image = made.as_ref().map(Picture::image);
        self.0.lock().insert(key, made);
        image
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.0.lock().len()
    }
}

/// The RGBA pixels of `decoded`, scaled down to fit a `width` x `height` pixel box. An
/// image smaller than the box keeps its own size. The scale works in premultiplied colour,
/// so the colour of a transparent pixel does not show at the edge of an opaque one: the
/// title page of Standard Ebooks (black letters with a white stroke on a transparent
/// ground) has no grey fringe. The page pictures of the curl turns and the print use it.
fn scaled(decoded: image::DynamicImage, width: u32, height: u32) -> image::RgbaImage {
    let mut rgba = decoded.to_rgba8();
    if rgba.width() <= width && rgba.height() <= height {
        return rgba;
    }
    for pixel in rgba.pixels_mut() {
        let a = u32::from(pixel.0[3]);
        for c in &mut pixel.0[..3] {
            *c = ((u32::from(*c) * a + 127) / 255) as u8;
        }
    }
    let mut small = image::DynamicImage::ImageRgba8(rgba)
        .resize(
            width.max(1),
            height.max(1),
            image::imageops::FilterType::Triangle,
        )
        .into_rgba8();
    for pixel in small.pixels_mut() {
        let a = u32::from(pixel.0[3]);
        for c in &mut pixel.0[..3] {
            *c = match a {
                0 => 0,
                _ => ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8,
            };
        }
    }
    small
}

struct Painter<'a, C> {
    canvas: C,
    look: &'a PageLook,
    side: Side,
    pictures: &'a Pictures,
}

impl<C: Canvas> Painter<'_, C> {
    fn ink(&self, color: Hsla) -> Hsla {
        match self.side {
            Side::Front => color,
            Side::Back => faint(color, self.look.paper, SHOW_THROUGH),
        }
    }

    fn fill(&mut self, color: Hsla, x: f32, y: f32, w: f32, h: f32) {
        let color = self.ink(color);
        self.canvas.fill(color, x, y, w, h);
    }

    /// Draws a note mark in `rect` of the page: the note icon in the muted ink, in the
    /// room that the layout keeps after the highlight (`.nm`). The icon is
    /// `assets/icons/note.svg`.
    fn note_mark(&mut self, rect: &Rect) {
        let look = self.look;
        let (x, y) = (
            (look.margin_x + rect.x) as f64,
            (look.margin_top + rect.y) as f64,
        );
        // The icon fills the rect, on its 16-unit grid.
        let k = rect.width as f64 / 16.0;
        let at = |u: f64, v: f64| (x + u * k, y + v * k);
        let mut path: Vec<(char, [f64; 4])> = vec![
            ('M', [3.0, 3.0, 0.0, 0.0]),
            ('L', [13.0, 3.0, 0.0, 0.0]),
            ('Q', [14.0, 3.0, 14.0, 4.0]),
            ('L', [14.0, 10.0, 0.0, 0.0]),
            ('Q', [14.0, 11.0, 13.0, 11.0]),
            ('L', [7.5, 11.0, 0.0, 0.0]),
            ('L', [4.5, 13.5, 0.0, 0.0]),
            ('L', [4.5, 11.0, 0.0, 0.0]),
            ('L', [3.0, 11.0, 0.0, 0.0]),
            ('Q', [2.0, 11.0, 2.0, 10.0]),
            ('L', [2.0, 4.0, 0.0, 0.0]),
            ('Q', [2.0, 3.0, 3.0, 3.0]),
            ('Z', [0.0; 4]),
        ];
        path.extend([
            ('M', [5.0, 6.0, 0.0, 0.0]),
            ('L', [11.0, 6.0, 0.0, 0.0]),
            ('M', [5.0, 8.5, 0.0, 0.0]),
            ('L', [9.0, 8.5, 0.0, 0.0]),
        ]);
        let steps: Vec<PathStep> = path
            .into_iter()
            .map(|(op, p)| {
                let (px, py) = at(p[0], p[1]);
                match op {
                    'M' => PathStep::Move(px, py),
                    'L' => PathStep::Line(px, py),
                    'Q' => {
                        let (qx, qy) = at(p[2], p[3]);
                        PathStep::Quad(px, py, qx, qy)
                    }
                    _ => PathStep::Close,
                }
            })
            .collect();
        let color = self.ink(look.muted);
        self.canvas.stroke(color, 1.6 * k, &steps);
    }

    fn text(&mut self, text: &str, font: &C::Font, color: Hsla, x: f32, y: f32) {
        self.spaced_text(text, font, color, (x, y), &[]);
    }

    /// Draws the drawing of a formula with its baseline at `(x, y)`, as the page paints
    /// it (`docs/engine/maths.md`, "The drawing").
    fn math(&mut self, math: &MathBox, color: Hsla, (x, y): (f32, f32)) {
        let family = self.look.family.clone();
        for item in &math.items {
            match item {
                MathItem::Glyphs(glyphs) => {
                    let font = FragmentFont::of_math(glyphs.style);
                    if let Some(face) = self.canvas.font(&family, font, glyphs.size) {
                        self.text(&glyphs.text, &face, color, x + glyphs.x, y + glyphs.y);
                    }
                }
                MathItem::Rule(rule) => {
                    self.fill(color, x + rule.x, y + rule.y, rule.width, rule.height);
                }
                MathItem::Path(shape) => {
                    let at = |px: f32, py: f32| ((x + px) as f64, (y + py) as f64);
                    let steps: Vec<PathStep> = shape
                        .steps
                        .iter()
                        .map(|step| match *step {
                            MathStep::MoveTo(px, py) => {
                                let (px, py) = at(px, py);
                                PathStep::Move(px, py)
                            }
                            MathStep::LineTo(px, py) => {
                                let (px, py) = at(px, py);
                                PathStep::Line(px, py)
                            }
                            MathStep::CurveTo(ax, ay, bx, by, px, py) => {
                                let (ax, ay) = at(ax, ay);
                                let (bx, by) = at(bx, by);
                                let (px, py) = at(px, py);
                                PathStep::Cubic(ax, ay, bx, by, px, py)
                            }
                        })
                        .collect();
                    let ink = self.ink(color);
                    match shape.stroke {
                        Some(width) => self.canvas.stroke(ink, f64::from(width), &steps),
                        None => self.canvas.fill_path(ink, &steps),
                    }
                }
            }
        }
    }

    fn spaced_text(
        &mut self,
        text: &str,
        font: &C::Font,
        color: Hsla,
        at: (f32, f32),
        gaps: &[(usize, f32)],
    ) {
        let color = self.ink(color);
        self.canvas.text(text, font, color, at, gaps);
    }

    /// Draws one line of small text in the app face, centred in a band of the text
    /// column `height` px tall, cut with an ellipsis if it is too wide.
    fn folio(&mut self, text: &str, top: f32, height: f32) {
        let look = self.look;
        let Some(font) = self
            .canvas
            .font(&look.folio_family, FragmentFont::default(), FOLIO_SIZE)
        else {
            return;
        };
        let column = look.page_width - 2.0 * look.margin_x;
        let mut shown = text.to_owned();
        let mut bounds = self.canvas.bounds(&shown, &font);
        while bounds.width > column && !shown.is_empty() {
            shown.pop();
            let trimmed = format!("{}…", shown.trim_end());
            bounds = self.canvas.bounds(&trimmed, &font);
            if bounds.width <= column {
                shown = trimmed;
                break;
            }
        }
        let (ascent, descent) = (bounds.ascent, bounds.descent);
        let x = look.margin_x + (column - bounds.width) / 2.0;
        let baseline = top + (height - (ascent + descent)) / 2.0 + ascent;
        self.text(&shown, &font, look.muted, x, baseline);
    }

    fn page(&mut self, page: &Page, marks: &[(Rect, Hsla)]) {
        let look = self.look;
        let (ox, oy) = (look.margin_x, look.margin_top);
        for (rect, color) in marks {
            self.fill(*color, ox + rect.x, oy + rect.y, rect.width, rect.height);
        }
        for rule in &page.rules {
            self.fill(look.rule, ox + rule.x, oy + rule.y, rule.width, rule.height);
        }
        for line in &page.lines {
            let baseline = oy + line.top + line.baseline;
            // The label of a printed note is in the UI face, in accent-ink, without the
            // letter space of the text (`.fnote .lb`). The picture has no weight 600: bold
            // is the nearest.
            if let Some(marker) = line.marker.as_ref().filter(|m| m.note)
                && let Some(font) = self.canvas.font(
                    &look.folio_family,
                    FragmentFont {
                        bold: true,
                        ..FragmentFont::default()
                    },
                    marker.size,
                )
            {
                self.text(&marker.text, &font, look.link, ox + marker.x, baseline);
            } else if let Some(marker) = &line.marker
                && let Some(font) =
                    self.canvas
                        .font(&look.family, FragmentFont::default(), marker.size)
            {
                let gaps = look.spacing.gaps(&marker.text, marker.size);
                let at = (ox + marker.x, baseline);
                self.spaced_text(&marker.text, &font, look.text, at, &gaps);
            }
            for (index, fragment) in line
                .fragments
                .iter()
                .chain(&line.hyphen)
                .chain(&line.generated)
                .enumerate()
            {
                let Some(font) = self.canvas.font(&look.family, fragment.font, fragment.size)
                else {
                    continue;
                };
                let color = if fragment.link.is_some() {
                    look.link
                } else {
                    look.text
                };
                let (x, y) = (ox + fragment.x, baseline + fragment.shift);
                if let Some(math) = &fragment.math {
                    self.math(math, color, (x, y));
                    continue;
                }
                let gaps = look
                    .spacing
                    .of(fragment.font)
                    .gaps(&fragment.text, fragment.size);
                self.spaced_text(&fragment.text, &font, color, (x, y), &gaps);
                // The lines go on over the space to the next word of their run.
                let width = fragment.width + line.rule_gap(index);
                if fragment.underline {
                    self.fill(color, x, y + fragment.size * 0.12, width, 1.0);
                }
                if fragment.strikethrough {
                    self.fill(color, x, y - fragment.size * 0.3, width, 1.0);
                }
                if fragment.overline {
                    self.fill(color, x, y - fragment.size * 0.8, width, 1.0);
                }
            }
        }
        for image in &page.images {
            let scale = self.look.scale;
            let Some(picture) = self.pictures.get(
                &image.path,
                (image.rect.width * scale).ceil() as u32,
                (image.rect.height * scale).ceil() as u32,
            ) else {
                continue;
            };
            // Fit the picture in its rectangle, as the page does.
            let (iw, ih) = (picture.width() as f32, picture.height() as f32);
            let rect = image.rect;
            let fit = (rect.width / iw).min(rect.height / ih);
            let (w, h) = (iw * fit, ih * fit);
            let x = ox + rect.x + (rect.width - w) / 2.0;
            let y = oy + rect.y + (rect.height - h) / 2.0;
            let alpha = (self.side == Side::Back).then_some(SHOW_THROUGH);
            self.canvas.image(&picture, x, y, w, h, alpha);
        }
    }

    /// The ribbon of a marked page (`.ribbon`): a band with a notch at its end, drawn in
    /// rows of a device pixel.
    fn ribbon(&mut self) {
        let look = self.look;
        let (width, height) = (RIBBON_WIDTH, RIBBON_HEIGHT);
        let left = look.page_width - RIBBON_RIGHT - width;
        let row = 1.0 / look.scale.max(1.0);
        // On a whole device pixel: a row between two pixels would come out pale.
        let notch = (height * 0.8 / row).round() * row;
        self.fill(look.ribbon, left, 0.0, width, notch);
        let mut y = notch;
        while y < height {
            // Each half narrows to its outer edge at the end of the ribbon.
            let half = width / 2.0 * (y + row / 2.0 - notch) / (height - notch);
            let band = width / 2.0 - half;
            self.fill(look.ribbon, left, y, band, row);
            self.fill(look.ribbon, left + width - band, y, band, row);
            y += row;
        }
    }

    /// The soft fold at the spine of a spread: the `spine` shade at the edge that touches
    /// the spine, fading to nothing 64 px into the page, as the reader draws it.
    fn spine(&mut self, spine: Spine) {
        const STRIPS: usize = 32;
        let look = self.look;
        let strip = SPINE / STRIPS as f32;
        let shade = look.spine;
        for i in 0..STRIPS {
            // Strip 0 touches the spine.
            let share = 1.0 - (i as f32 + 0.5) / STRIPS as f32;
            let x = match spine {
                Spine::Left => i as f32 * strip,
                Spine::Right => look.page_width - (i as f32 + 1.0) * strip,
            };
            let color = Hsla {
                a: shade.a * share,
                ..shade
            };
            self.fill(color, x, 0.0, strip, look.page_height);
        }
    }
}

/// Text measurements with the text engine of the painter, for a layout without a window:
/// `tools/book-styles` lays out a chapter with it and paints the pages with [`paint`]. The
/// widths are natural: [`ryn_view::reader::layout::Spaced`] adds the spaces.
pub struct PaintMeasure {
    family: String,
    canvas: std::cell::RefCell<platform::Surface>,
    widths: std::cell::RefCell<HashMap<(String, FragmentFont, u32), f32>>,
}

impl PaintMeasure {
    pub fn new(family: &str) -> PaintMeasure {
        PaintMeasure {
            family: family.to_owned(),
            canvas: std::cell::RefCell::new(<platform::Surface as Canvas>::new(1.0, None, 1, 1)),
            widths: std::cell::RefCell::new(HashMap::new()),
        }
    }

    fn bounds(&self, text: &str, font: FragmentFont, size: f32) -> Option<LineBounds> {
        let mut canvas = self.canvas.borrow_mut();
        let face = canvas.font(&self.family, font, size)?;
        Some(canvas.bounds(text, &face))
    }
}

impl ryn_view::reader::layout::Measure for PaintMeasure {
    fn width(&self, text: &str, font: FragmentFont, size: f32) -> f32 {
        let key = (text.to_owned(), font, size.to_bits());
        if let Some(width) = self.widths.borrow().get(&key) {
            return *width;
        }
        let width = self.bounds(text, font, size).map_or(0.0, |b| b.width);
        self.widths.borrow_mut().insert(key, width);
        width
    }

    fn metrics(&self, font: FragmentFont, size: f32) -> (f32, f32) {
        // Not UI text: the letters that the app measures for the ascent and the descent.
        self.bounds("Hg", font, size)
            .map_or((size * 0.8, size * 0.2), |b| (b.ascent, b.descent))
    }

    fn x_for_char(&self, text: &str, font: FragmentFont, size: f32, index: usize) -> f32 {
        let end = text
            .char_indices()
            .nth(index)
            .map_or(text.len(), |(i, _)| i);
        self.width(&text[..end], font, size)
    }

    fn char_at_x(&self, text: &str, font: FragmentFont, size: f32, x: f32) -> usize {
        let mut best = (0, x.abs());
        for (index, (byte, c)) in text.char_indices().enumerate() {
            let edge = self.width(&text[..byte + c.len_utf8()], font, size);
            let distance = (edge - x).abs();
            if distance < best.1 {
                best = (index + 1, distance);
            }
        }
        best.0
    }
}

pub fn paint(art: &PageArt, look: &PageLook, side: Side, pictures: &Pictures) -> Bitmap {
    let width = (look.page_width * look.scale).round().max(1.0) as usize;
    let height = (look.page_height * look.scale).round().max(1.0) as usize;
    let mut painter = Painter {
        canvas: platform::Surface::new(
            look.scale,
            (side == Side::Back).then_some(look.page_width),
            width,
            height,
        ),
        look,
        side,
        pictures,
    };
    let paper = Hsla {
        a: 1.0,
        ..look.paper
    };
    painter
        .canvas
        .fill(paper, 0.0, 0.0, look.page_width, look.page_height);
    // The fold is in the paper, under the print.
    if let Some(spine) = art.spine {
        painter.spine(spine);
    }
    if let Some(page) = art.page {
        painter.page(page, art.marks);
        for note in art.notes {
            painter.note_mark(note);
        }
    }
    if art.ribbon {
        painter.ribbon();
    }
    if let Some(head) = art.head {
        painter.folio(head, look.head_top, look.head_height);
    }
    if let Some(number) = art.number {
        painter.folio(&number.to_string(), look.number_top, look.number_height);
    }
    Bitmap {
        width,
        height,
        bytes: painter.canvas.into_bytes(),
    }
}

#[cfg(test)]
#[path = "snapshot_tests.rs"]
mod tests;
