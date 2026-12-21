//! Draws the spine titles and the plain covers with Core Text (docs/engine/render3d.md, "The
//! spine-title atlas"). The atlas worker thread calls these functions; they never run on
//! the thread that encodes the frames. `src/spine_layout.rs` gives the layout.

use std::sync::Arc;

use core_foundation::{
    attributed_string::CFMutableAttributedString,
    base::{CFRange, TCFType},
    boolean::CFBoolean,
    number::CFNumber,
    string::CFString,
};
use core_graphics::{
    base::{kCGBitmapByteOrder32Big, kCGImageAlphaNone, kCGImageAlphaPremultipliedLast},
    color_space::{CGColorSpace, kCGColorSpaceSRGB},
    context::CGContext,
    geometry::{CGPoint, CGRect, CGSize},
};
use core_text::{
    font::{self as ct_font, CTFont},
    line::CTLine,
    string_attributes::{
        kCTFontAttributeName, kCTForegroundColorFromContextAttributeName, kCTKernAttributeName,
    },
};

use crate::spine_layout::{
    FaceTable, MarkKind, MarkShape, PAGE_INK, PageSurface, SpineSurface, TextEngine, TextLine,
    cover_text, run_line, spine_text, title_page_text,
};
use crate::text::{SpineFonts, TextRun};
use crate::{SpineDirection, SpineStyle, SpineText};

/// The faces of macOS that the spines take besides the fonts of the app, by kind: serif
/// semibold, serif bold, sans, and serif regular (as [`Typeface`]). About half of the
/// spines take the fonts of the app, and the others a face of the system of the same kind,
/// chosen by the seed (`spine_title` in `spine_layout.rs`). Real publishers set
/// their spines in many faces; one face for every spine looked printed by one machine. A
/// face that the Mac does not have is left out.
const SYSTEM_FACES: [&[&str]; 4] = [
    &[
        "Baskerville-SemiBold",
        "Palatino-Bold",
        "IowanOldStyle-Bold",
        "Charter-Bold",
        "Didot-Bold",
        "BigCaslon-Medium",
    ],
    &[
        "Baskerville-Bold",
        "HoeflerText-Black",
        "Cochin-Bold",
        "BodoniSvtyTwoITCTT-Bold",
        "Georgia-Bold",
    ],
    &[
        "Futura-Medium",
        "Futura-CondensedMedium",
        "GillSans-SemiBold",
        "AvenirNextCondensed-DemiBold",
        "AvenirNext-DemiBold",
        "Optima-Bold",
        "DINCondensed-Bold",
    ],
    &[
        "Baskerville",
        "Palatino-Roman",
        "IowanOldStyle-Roman",
        "Didot",
        "Baskerville-Italic",
        "HoeflerText-Italic",
        "Athelas-Regular",
    ],
];

/// The Core Text fonts of one thread. A `CTFont` is immutable; the worker makes its own.
pub(crate) type FontSet = FaceTable<CTFont>;

impl FontSet {
    pub(crate) fn new(fonts: &SpineFonts) -> FontSet {
        let load = |data: &Option<Arc<[u8]>>, fallback: &str| {
            data.as_ref()
                .and_then(|d| ct_font::new_from_buffer(d).ok())
                .unwrap_or_else(|| {
                    ct_font::new_from_name(fallback, 12.0)
                        .expect("Core Text gives a substitute for a name that it lacks")
                })
        };
        let system = SYSTEM_FACES.map(|names| {
            names
                .iter()
                .filter_map(|n| {
                    ct_font::new_from_name(n, 12.0)
                        .ok()
                        .filter(|f| f.postscript_name() == *n)
                })
                .collect()
        });
        FontSet {
            serif: load(&fonts.serif, "Georgia-Bold"),
            serif_bold: load(&fonts.serif_bold, "Georgia-Bold"),
            serif_regular: load(&fonts.serif_regular, "Georgia"),
            sans: load(&fonts.sans, "HelveticaNeue-Medium"),
            system,
        }
    }
}

struct Line {
    line: CTLine,
    width: f64,
    cap: f64,
}

impl Line {
    fn new(font: &CTFont, size: f64, text: &str, tracking: f64) -> Line {
        let sized = font.clone_with_font_size(size);
        let mut string = CFMutableAttributedString::new();
        string.replace_str(&CFString::new(text), CFRange::init(0, 0));
        let range = CFRange::init(0, string.char_len());
        unsafe {
            string.set_attribute(range, kCTFontAttributeName, &sized);
            string.set_attribute(
                range,
                kCTForegroundColorFromContextAttributeName,
                &CFBoolean::true_value(),
            );
            if tracking != 0.0 {
                string.set_attribute(
                    range,
                    kCTKernAttributeName,
                    &CFNumber::from(tracking * size),
                );
            }
        }
        let line = CTLine::new_with_attributed_string(string.as_concrete_TypeRef());
        let width = line.get_typographic_bounds().width;
        Line {
            line,
            width,
            cap: sized.cap_height(),
        }
    }
}

impl TextLine for Line {
    fn width(&self) -> f64 {
        self.width
    }
}

struct Canvas {
    cx: CGContext,
    height: f64,
    /// A spine: its size in millimetres, the pixels of one millimetre, and its text runs up.
    w_mm: f64,
    scale: (f64, f64),
    up: bool,
    /// A page: its width in pixels.
    width: f64,
    mark_ink: f64,
}

impl Canvas {
    fn polygon(&self, corners: &[(f64, f64)]) {
        self.cx.begin_path();
        self.cx.move_to_point(corners[0].0, corners[0].1);
        for &(x, y) in &corners[1..] {
            self.cx.add_line_to_point(x, y);
        }
        self.cx.close_path();
    }

    /// The mark of the imprint around (x, y) in the pixels of Core Graphics.
    fn draw_mark(&self, shape: MarkShape, x: f64, y: f64) {
        let cx = &self.cx;
        let ink = self.mark_ink;
        cx.set_line_width(shape.line_width());
        cx.set_rgb_stroke_color(ink, ink, ink, 1.0);
        let rect = || {
            let (x, y, w, h) = shape.rect(x, y);
            CGRect::new(&CGPoint::new(x, y), &CGSize::new(w, h))
        };
        match shape.kind {
            MarkKind::Circle => cx.stroke_ellipse_in_rect(rect()),
            MarkKind::Square => cx.stroke_rect(rect()),
            MarkKind::Diamond | MarkKind::Triangle => {
                self.polygon(&shape.corners(x, y, 1.0));
                cx.fill_path();
            }
        }
    }
}

impl TextEngine for Canvas {
    type Face = CTFont;
    type Line = Line;

    fn line(&mut self, face: &CTFont, size: f64, text: &str, tracking: f64) -> Line {
        Line::new(face, size, text, tracking)
    }

    fn cap_ratio(&self, face: &CTFont) -> f64 {
        face.cap_height() / face.pt_size()
    }
}

impl SpineSurface for Canvas {
    fn vertical(&mut self, line: &Line, along: f64, across: f64) {
        let (sx, sy) = self.scale;
        let cx = &self.cx;
        cx.save();
        if self.up {
            cx.translate((self.w_mm / 2.0 - across) * sx, 0.0);
            cx.scale(sx, sy);
            cx.rotate(std::f64::consts::FRAC_PI_2);
        } else {
            cx.translate((self.w_mm / 2.0 + across) * sx, self.height);
            cx.scale(sx, sy);
            cx.rotate(-std::f64::consts::FRAC_PI_2);
        }
        // In text space, x runs down the spine from y = 0 at the top of the image.
        cx.set_text_position(along, -line.cap / 2.0);
        line.line.draw(cx);
        cx.restore();
    }

    fn horizontal(&mut self, line: &Line, y: f64) {
        let (sx, sy) = self.scale;
        let cx = &self.cx;
        cx.save();
        cx.translate(0.0, self.height - y * sy);
        cx.scale(sx, sy);
        cx.set_text_position((self.w_mm - line.width) / 2.0, -line.cap / 2.0);
        line.line.draw(cx);
        cx.restore();
    }

    fn mark(&mut self, shape: MarkShape, x: f64, y: f64) {
        self.draw_mark(shape, x, self.height - y);
    }
}

impl PageSurface for Canvas {
    fn background(&mut self, [r, g, b]: [f64; 3]) {
        self.cx.set_rgb_fill_color(r, g, b, 1.0);
        self.cx.fill_rect(CGRect::new(
            &CGPoint::new(0.0, 0.0),
            &CGSize::new(self.width, self.height),
        ));
    }

    fn ink(&mut self, [r, g, b]: [f64; 3]) {
        self.cx.set_rgb_fill_color(r, g, b, 1.0);
        self.cx.set_rgb_stroke_color(r, g, b, 1.0);
    }

    fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64, width: f64) {
        self.cx.set_line_width(width);
        self.cx
            .stroke_rect(CGRect::new(&CGPoint::new(x, y), &CGSize::new(w, h)));
    }

    fn text_under(&mut self, line: &Line, x: f64, y: f64) {
        self.cx.set_text_position(x, self.height - y - line.cap);
        line.line.draw(&self.cx);
    }

    fn text_over_foot(&mut self, line: &Line, x: f64, y: f64) {
        self.cx.set_text_position(x, y);
        line.line.draw(&self.cx);
    }

    fn rule(&mut self, length: f64, y: f64, thickness: f64) {
        let (w, h) = (self.width, self.height);
        self.cx.set_line_width(thickness);
        self.cx.begin_path();
        self.cx.move_to_point((w - length) / 2.0, h - y);
        self.cx.add_line_to_point((w + length) / 2.0, h - y);
        self.cx.stroke_path();
    }

    fn mark(&mut self, shape: MarkShape, y: f64) {
        self.draw_mark(shape, self.width / 2.0, y);
    }
}

/// Draws the coverage of the spine text of a book: 255 where the ink is. `out` has `height`
/// rows of `stride` bytes; the drawing fills `width` × `height` pixels. `size` is the size
/// of the book in metres (thickness, height, depth).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_spine(
    fonts: &FontSet,
    text: &SpineText,
    style: SpineStyle,
    size: [f32; 3],
    out: &mut [u8],
    width: usize,
    height: usize,
    stride: usize,
) {
    out[..stride * height].fill(0);
    if text.direction == SpineDirection::Blank {
        return;
    }
    let space = CGColorSpace::create_device_gray();
    let cx = CGContext::create_bitmap_context(
        Some(out.as_mut_ptr() as *mut _),
        width,
        height,
        8,
        stride,
        &space,
        kCGImageAlphaNone,
    );
    cx.set_should_antialias(true);
    cx.set_allows_font_smoothing(false);
    cx.set_should_smooth_fonts(false);
    cx.set_should_subpixel_position_fonts(true);
    cx.set_should_subpixel_quantize_fonts(false);
    cx.set_gray_fill_color(1.0, 1.0);

    let w_mm = size[0] as f64 * 1000.0;
    let h_mm = size[1] as f64 * 1000.0;
    let sx = width as f64 / w_mm;
    let sy = height as f64 / h_mm;
    let mut canvas = Canvas {
        cx,
        height: height as f64,
        w_mm,
        scale: (sx, sy),
        up: text.direction == SpineDirection::BottomToTop,
        width: width as f64,
        mark_ink: 1.0,
    };
    spine_text(&mut canvas, fonts, text, style, (w_mm, h_mm), (sx, sy));
}

fn page_canvas(out: &mut [u8], width: usize, height: usize, mark_ink: f64) -> Canvas {
    let space = CGColorSpace::create_with_name(unsafe { kCGColorSpaceSRGB })
        .unwrap_or_else(CGColorSpace::create_device_rgb);
    let cx = CGContext::create_bitmap_context(
        Some(out.as_mut_ptr() as *mut _),
        width,
        height,
        8,
        width * 4,
        &space,
        kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big,
    );
    cx.set_should_antialias(true);
    Canvas {
        cx,
        height: height as f64,
        w_mm: 0.0,
        scale: (1.0, 1.0),
        up: false,
        width: width as f64,
        mark_ink,
    }
}

/// Draws a plain cover for a book without a cover image (`cover_text`). RGBA8 in sRGB,
/// `width` × `height`, rows from the top.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_cover(
    fonts: &FontSet,
    text: &SpineText,
    style: SpineStyle,
    color: [f32; 3],
    band: [f32; 3],
    width: usize,
    height: usize,
) -> Vec<u8> {
    let mut out = vec![0u8; width * height * 4];
    let mut canvas = page_canvas(&mut out, width, height, 0.0);
    cover_text(
        &mut canvas,
        fonts,
        text,
        style,
        (color, band),
        (width as f64, height as f64),
    );
    drop(canvas);
    out
}

/// Draws the first printed page of an open book (`title_page_text`): white paper (the shader
/// tints it with the tone of the pages). RGBA8 in sRGB, `width` × `height`, rows from the top
/// (the head). Without a title: blank.
pub(crate) fn draw_title_page(
    fonts: &FontSet,
    text: &SpineText,
    style: SpineStyle,
    width: usize,
    height: usize,
) -> Vec<u8> {
    let mut out = vec![255u8; width * height * 4];
    if text.title.trim().is_empty() {
        return out;
    }
    let mut canvas = page_canvas(&mut out, width, height, PAGE_INK);
    canvas.ink([PAGE_INK; 3]);
    title_page_text(
        &mut canvas,
        fonts,
        text,
        style,
        (width as f64, height as f64),
    );
    drop(canvas);
    out
}

#[cfg(test)]
#[path = "spine_tests.rs"]
mod tests;

/// Draws `runs` into a grey image of `width` × `height` pixels (rows from the top) and gives
/// the coverage of the text, 0 to 255 for each pixel.
pub fn draw_text(fonts: &SpineFonts, runs: &[TextRun], width: usize, height: usize) -> Vec<u8> {
    let set = FontSet::new(fonts);
    let mut out = vec![0u8; width * height];
    if width == 0 || height == 0 {
        return out;
    }
    let space = CGColorSpace::create_device_gray();
    let cx = CGContext::create_bitmap_context(
        Some(out.as_mut_ptr() as *mut _),
        width,
        height,
        8,
        width,
        &space,
        kCGImageAlphaNone,
    );
    cx.set_should_antialias(true);
    cx.set_allows_font_smoothing(false);
    cx.set_should_smooth_fonts(false);
    cx.set_gray_fill_color(1.0, 1.0);
    let mut canvas = Canvas {
        cx,
        height: height as f64,
        w_mm: 0.0,
        scale: (1.0, 1.0),
        up: false,
        width: width as f64,
        mark_ink: 0.0,
    };
    for run in runs {
        let text = run.text.trim();
        if text.is_empty() {
            continue;
        }
        let (line, x) = run_line(&mut canvas, set.run_face(run), text, run);
        // The baseline: the bottom of the rectangle minus a little, in the coordinates of
        // Core Graphics (y up).
        let baseline =
            height as f64 - run.rect[3] as f64 + (run.rect[3] - run.rect[1]) as f64 * 0.18;
        canvas.cx.set_text_position(x, baseline);
        line.line.draw(&canvas.cx);
    }
    drop(canvas);
    out
}

#[cfg(test)]
#[path = "spine_text_tests.rs"]
mod text_tests;
