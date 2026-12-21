use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder};

use crate::svg::{MARK_H, MARK_PATH, MARK_W, MARK_X, MARK_Y, num, svg};

pub const WORD: &str = "readwyn";
pub const TRACKING_EM: f64 = -0.045;
/// The lockup: the gap between the mark and the word, and the drop of the mark's tails
/// below the baseline. Both are in ems of the wordmark.
pub const GAP_EM: f64 = 0.18;
pub const DROP_EM: f64 = 0.22;
/// The size of the wordmark: 100 units to the em.
pub const EM: f64 = 100.0;

/// A box: x0, y0, x1, y1, with y down.
pub type Bounds = (f64, f64, f64, f64);

/// The outlines of the word, with the baseline at y = 0 and y down.
pub struct Wordmark {
    pub path: String,
    /// The tight box of the curves.
    pub bounds: Bounds,
    /// The cap height, in ems.
    pub cap: f64,
}

/// Writes the outline of one glyph as SVG path commands, through the transform
/// (scale `s`, y flipped, moved by `dx`, `dy`), and grows the tight box of the curves.
/// A line along an axis is `H` or `V`; the line that closes a contour is left to `Z`.
struct Pen<'a> {
    out: &'a mut String,
    bounds: &'a mut Option<Bounds>,
    s: f64,
    dx: f64,
    dy: f64,
    start: (f64, f64),
    current: (f64, f64),
    pending: Option<(f64, f64)>,
    /// Whether the last command was a move or a line straight after it: a line then needs
    /// no letter (SVG repeats the move as a line).
    after_move: bool,
}

impl Pen<'_> {
    fn map(&self, x: f32, y: f32) -> (f64, f64) {
        (
            f64::from(x) * self.s + self.dx,
            -f64::from(y) * self.s + self.dy,
        )
    }

    fn grow(&mut self, p: (f64, f64)) {
        let b = self.bounds.get_or_insert((p.0, p.1, p.0, p.1));
        b.0 = b.0.min(p.0);
        b.1 = b.1.min(p.1);
        b.2 = b.2.max(p.0);
        b.3 = b.3.max(p.1);
    }

    /// Writes the line that waits: it may be the closing line, which `Z` draws.
    fn flush(&mut self) {
        if let Some(p) = self.pending.take() {
            self.write_line(p);
        }
    }

    fn write_line(&mut self, p: (f64, f64)) {
        let (x, y) = (num(p.0), num(p.1));
        if y == num(self.current.1) {
            self.out.push_str(&format!("H{x}"));
            self.after_move = false;
        } else if x == num(self.current.0) {
            self.out.push_str(&format!("V{y}"));
            self.after_move = false;
        } else if self.after_move {
            self.out.push_str(&format!(" {x} {y}"));
        } else {
            self.out.push_str(&format!("L{x} {y}"));
        }
        self.current = p;
    }
}

impl OutlineBuilder for Pen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = self.map(x, y);
        self.out.push_str(&format!("M{} {}", num(p.0), num(p.1)));
        self.after_move = true;
        self.start = p;
        self.current = p;
        self.grow(p);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.flush();
        let p = self.map(x, y);
        self.pending = Some(p);
        self.grow(p);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.flush();
        let (c, p) = (self.map(x1, y1), self.map(x, y));
        self.out.push_str(&format!(
            "Q{} {} {} {}",
            num(c.0),
            num(c.1),
            num(p.0),
            num(p.1)
        ));
        self.after_move = false;
        for t in [
            quad_extremum(self.current.0, c.0, p.0),
            quad_extremum(self.current.1, c.1, p.1),
        ]
        .into_iter()
        .flatten()
        {
            self.grow(quad_at(self.current, c, p, t));
        }
        self.grow(p);
        self.current = p;
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        // The fonts of this tool are TrueType fonts; their glyphs have no cubic curves. Draw
        // one as two lines to the end point through the box of its control points.
        self.flush();
        for p in [self.map(x1, y1), self.map(x2, y2)] {
            self.grow(p);
        }
        let p = self.map(x, y);
        self.pending = Some(p);
        self.grow(p);
    }

    fn close(&mut self) {
        if let Some(p) = self.pending.take()
            && (num(p.0) != num(self.start.0) || num(p.1) != num(self.start.1))
        {
            self.write_line(p);
        }
        self.out.push('Z');
        self.current = self.start;
    }
}

/// The parameter of the extremum of a quadratic curve in one coordinate, if it lies
/// inside the curve.
fn quad_extremum(p0: f64, p1: f64, p2: f64) -> Option<f64> {
    let d = p0 - 2.0 * p1 + p2;
    if d == 0.0 {
        return None;
    }
    let t = (p0 - p1) / d;
    (t > 0.0 && t < 1.0).then_some(t)
}

fn quad_at(p0: (f64, f64), p1: (f64, f64), p2: (f64, f64), t: f64) -> (f64, f64) {
    let u = 1.0 - t;
    (
        u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0,
        u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1,
    )
}

/// Adds the outlines of `text` in `face` to `path`, with kerning and ligatures: `scale` units
/// to one font unit, the baseline at y = 0 with y down, the pen at `x`, and `tracking` units
/// after each glyph. Grows `bounds`, the tight box of the curves. Returns the pen after the
/// last glyph and its tracking.
pub fn outline(
    face: &rustybuzz::Face<'_>,
    text: &str,
    scale: f64,
    tracking: f64,
    mut x: f64,
    path: &mut String,
    bounds: &mut Option<Bounds>,
) -> f64 {
    let mut buffer = rustybuzz::UnicodeBuffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let features = [
        rustybuzz::Feature::new(rustybuzz::ttf_parser::Tag::from_bytes(b"kern"), 1, ..),
        rustybuzz::Feature::new(rustybuzz::ttf_parser::Tag::from_bytes(b"liga"), 1, ..),
    ];
    let glyphs = rustybuzz::shape(face, &features, buffer);
    for (info, pos) in glyphs.glyph_infos().iter().zip(glyphs.glyph_positions()) {
        let mut pen = Pen {
            out: path,
            bounds,
            s: scale,
            dx: x + f64::from(pos.x_offset) * scale,
            dy: -f64::from(pos.y_offset) * scale,
            start: (0.0, 0.0),
            current: (0.0, 0.0),
            pending: None,
            after_move: false,
        };
        face.outline_glyph(GlyphId(info.glyph_id as u16), &mut pen);
        x += f64::from(pos.x_advance) * scale + tracking;
    }
    x
}

/// The word "readwyn" as outlines of `font` (Manrope Bold), 100 units to the em, with
/// kerning and ligatures, and the letter spacing of `TRACKING_EM` after each glyph.
pub fn wordmark(font: &[u8]) -> Result<Wordmark, String> {
    let face = rustybuzz::Face::from_slice(font, 0).ok_or("the wordmark font does not load")?;
    let upm = f64::from(face.units_per_em());
    let cap = f64::from(
        face.capital_height()
            .ok_or("the wordmark font has no cap height")?,
    ) / upm;
    let mut path = String::new();
    let mut bounds = None;
    outline(
        &face,
        WORD,
        EM / upm,
        TRACKING_EM * EM,
        0.0,
        &mut path,
        &mut bounds,
    );
    Ok(Wordmark {
        path,
        bounds: bounds.ok_or("the wordmark has no outlines")?,
        cap,
    })
}

pub fn word_svg(word: &Wordmark, ink: &str) -> String {
    let (x0, y0, x1, y1) = word.bounds;
    let (w, h) = (x1 - x0, y1 - y0);
    svg(
        w,
        h,
        &format!("{} {} {} {}", num(x0), num(y0), num(w), num(h)),
        &format!("<path fill=\"{ink}\" d=\"{}\"/>", word.path),
    )
}

/// The lockup: the mark in `mark`, from the cap height to `DROP_EM` below the baseline,
/// then the gap, then the word in `ink`.
pub fn lockup_svg(word: &Wordmark, mark: &str, ink: &str) -> String {
    let (wx0, wy0, wx1, wy1) = word.bounds;
    let mark_h = (word.cap + DROP_EM) * EM;
    let ms = mark_h / MARK_H;
    let mark_w = MARK_W * ms;
    let top = -word.cap * EM;
    let shift = mark_w + GAP_EM * EM - wx0;
    let x1 = wx1 + shift;
    let y0 = top.min(wy0);
    let y1 = (DROP_EM * EM).max(wy1);
    let (w, h) = (x1, y1 - y0);
    let body = format!(
        "<path fill=\"{mark}\" transform=\"translate(0 {}) scale({}) translate({} {})\" d=\"{MARK_PATH}\"/><path fill=\"{ink}\" transform=\"translate({} 0)\" d=\"{}\"/>",
        num(top),
        num(ms),
        num(-MARK_X),
        num(-MARK_Y),
        num(shift),
        word.path
    );
    svg(w, h, &format!("0 {} {} {}", num(y0), num(w), num(h)), &body)
}

#[cfg(test)]
#[path = "wordmark_tests.rs"]
mod tests;
