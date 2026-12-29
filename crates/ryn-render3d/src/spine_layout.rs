//! A spine is drawn in millimetres and scaled to the pixels of the slot, so that the glyphs keep
//! their proportions. Row 0 of the image is the head of the spine, column 0 the side of the back
//! cover (-x).

use crate::text::{TextRun, upright_cells};
use crate::{Bands, Ink, SpineDirection, SpineStyle, SpineText, Typeface, tone_map::srgb_encode};

/// In the units of the size: millimetres on a spine, pixels on a cover.
pub(crate) trait TextLine {
    fn width(&self) -> f64;
}

pub(crate) trait TextEngine {
    type Face;
    type Line: TextLine;

    fn line(&mut self, face: &Self::Face, size: f64, text: &str, tracking: f64) -> Self::Line;

    fn cap_ratio(&self, face: &Self::Face) -> f64;
}

pub(crate) trait SpineSurface: TextEngine {
    /// The baseline runs from the head to the tail, with the tops of the letters toward +x. `along`
    /// is the distance in mm from the head, `across` the offset of the centre line from the middle.
    /// Bottom to top, the same drawing makes a half turn: `along` counts from the tail.
    fn vertical(&mut self, line: &Self::Line, along: f64, across: f64);

    /// `y` is in mm from the head to the middle of the capitals.
    fn horizontal(&mut self, line: &Self::Line, y: f64);

    /// In pixels from the left and from the head.
    fn mark(&mut self, shape: MarkShape, x: f64, y: f64);
}

/// In pixels.
pub(crate) trait PageSurface: TextEngine {
    fn background(&mut self, color: [f64; 3]);

    /// In sRGB.
    fn ink(&mut self, color: [f64; 3]);

    fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64, width: f64);

    /// The top of the capitals is `y` pixels from the top.
    fn text_under(&mut self, line: &Self::Line, x: f64, y: f64);

    /// The baseline is `y` pixels over the foot.
    fn text_over_foot(&mut self, line: &Self::Line, x: f64, y: f64);

    fn rule(&mut self, length: f64, y: f64, thickness: f64);

    /// `y` is in pixels over the foot.
    fn mark(&mut self, shape: MarkShape, y: f64);
}

pub(crate) struct FaceTable<F> {
    pub(crate) serif: F,
    pub(crate) serif_bold: F,
    pub(crate) serif_regular: F,
    pub(crate) sans: F,
    /// By [`Typeface`]. Real publishers set their spines in many faces: one face for every spine
    /// looks printed by one machine.
    pub(crate) system: [Vec<F>; 4],
}

impl<F> FaceTable<F> {
    pub(crate) fn title(&self, face: Typeface) -> &F {
        match face {
            Typeface::Serif => &self.serif,
            Typeface::SerifBold => &self.serif_bold,
            Typeface::Sans => &self.sans,
            Typeface::SerifLight => &self.serif_regular,
        }
    }

    pub(crate) fn author(&self, face: Typeface) -> &F {
        match face {
            Typeface::Sans => &self.sans,
            _ => &self.serif_regular,
        }
    }

    pub(crate) fn spine_title(&self, face: Typeface, seed: u8) -> &F {
        let list = &self.system[face as usize];
        if list.is_empty() || rand(seed, 21) < 0.45 {
            return self.title(face);
        }
        &list[(rand(seed, 22) * list.len() as f64) as usize % list.len()]
    }

    pub(crate) fn spine_author(&self, face: Typeface, seed: u8) -> &F {
        let list = &self.system[3];
        if face == Typeface::Sans || list.is_empty() || rand(seed, 21) < 0.45 {
            return self.author(face);
        }
        &list[(rand(seed, 24) * list.len() as f64) as usize % list.len()]
    }

    pub(crate) fn run_face(&self, run: &TextRun) -> &F {
        if run.sans {
            &self.sans
        } else {
            &self.serif_regular
        }
    }
}

fn fit<E: TextEngine>(
    engine: &mut E,
    face: &E::Face,
    text: &str,
    tracking: f64,
    length: f64,
    min: f64,
    max: f64,
) -> f64 {
    let max = max.max(min);
    let w = engine.line(face, 100.0, text, tracking).width();
    if w <= 0.0 {
        return max;
    }
    (length / w * 100.0).clamp(min, max)
}

fn ellipsize<E: TextEngine>(
    engine: &mut E,
    face: &E::Face,
    size: f64,
    text: &str,
    tracking: f64,
    length: f64,
) -> E::Line {
    let line = engine.line(face, size, text, tracking);
    if line.width() <= length {
        return line;
    }
    let mut chars: Vec<char> = text.chars().collect();
    while chars.len() > 1 {
        chars.pop();
        let s: String = chars.iter().collect::<String>().trim_end().to_string() + "…";
        let line = engine.line(face, size, &s, tracking);
        if line.width() <= length {
            return line;
        }
    }
    line
}

fn wrap<E: TextEngine>(
    engine: &mut E,
    face: &E::Face,
    size: f64,
    text: &str,
    tracking: f64,
    max: f64,
) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for (spaced, word) in ryn_text::line_break::unbreakable_parts(text) {
        let candidate = if line.is_empty() {
            word.to_string()
        } else if spaced {
            format!("{line} {word}")
        } else {
            format!("{line}{word}")
        };
        if !line.is_empty() && engine.line(face, size, &candidate, tracking).width() > max {
            lines.push(std::mem::replace(&mut line, word.to_string()));
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn joined(parts: &[(bool, &str)]) -> String {
    let mut text = String::new();
    for (i, (spaced, part)) in parts.iter().enumerate() {
        if i > 0 && *spaced {
            text.push(' ');
        }
        text.push_str(part);
    }
    text
}

fn two_lines(text: &str) -> Option<(String, String)> {
    let parts = ryn_text::line_break::unbreakable_parts(text);
    if parts.len() < 2 {
        return None;
    }
    (1..parts.len())
        .map(|i| (joined(&parts[..i]), joined(&parts[i..])))
        .min_by_key(|(a, b)| a.chars().count().max(b.chars().count()))
}

/// In mm. `spine_bands` in `shaders/scene.metal` draws the same bands.
pub(crate) fn band_margins(bands: Bands, height_mm: f64) -> (f64, f64) {
    match bands {
        Bands::None => (9.0, 9.0),
        Bands::Lines => (17.0, 17.0),
        Bands::Head => ((height_mm * 0.15).min(34.0) + 4.0, 9.0),
        Bands::HeadTail => {
            let b = (height_mm * 0.11).min(24.0) + 4.0;
            (b, b)
        }
        Bands::Raised => (height_mm * 0.2 + 3.0, height_mm * 0.16),
        Bands::Tail => (9.0, (height_mm * 0.14).min(30.0) + 4.0),
    }
}

pub(crate) fn rand(seed: u8, salt: u32) -> f64 {
    let mut x = (seed as u32 + 1).wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f64 / 65536.0
}

/// A paperback of fewer than about 200 pages.
pub(crate) const THIN_SPINE_MM: f64 = 13.0;

pub(crate) fn cased(text: &str, caps: bool) -> String {
    if caps {
        text.to_uppercase()
    } else {
        text.to_string()
    }
}

pub(crate) fn spine_text<S: SpineSurface>(
    surface: &mut S,
    faces: &FaceTable<S::Face>,
    text: &SpineText,
    style: SpineStyle,
    (w_mm, h_mm): (f64, f64),
    (sx, sy): (f64, f64),
) {
    let caps = style.caps;
    let tracking = if caps { 0.06 } else { 0.0 };
    let face = style.typeface;
    let seed = style.seed;
    let title_font = faces.spine_title(face, seed);
    let author_font = faces.spine_author(face, seed);
    let title = cased(text.title.trim(), caps);
    let surname = if text.surname.trim().is_empty() {
        text.author.trim()
    } else {
        text.surname.trim()
    };
    let surname = cased(surname, caps);
    let up = text.direction == SpineDirection::BottomToTop;

    let (margin_top, margin_bottom) = band_margins(style.bands, h_mm);
    let mut top = margin_top;
    let mut bottom = h_mm - margin_bottom;

    if let Some(n) = &text.series_number
        && w_mm >= 14.0
        && rand(seed, 1) < 0.7
    {
        let size = (w_mm * 0.5).min(8.0);
        let line = surface.line(title_font, size, n, 0.0);
        surface.horizontal(&line, top + size * 0.45);
        top += size * 1.5;
    }
    // On about a third of the books: a shelf of one publisher's marks looks printed by one machine.
    if w_mm >= 9.0 && bottom - top > 80.0 && rand(seed, 9) < 0.35 {
        let s = (w_mm * 0.38).min(6.0);
        let y = bottom - s * 0.8;
        surface.mark(MarkShape::of(seed, s * sx, s * sy), w_mm / 2.0 * sx, y * sy);
        bottom -= s * 2.1;
    }
    let length = bottom - top;
    if length <= 4.0 || title.is_empty() {
        return;
    }

    if text.direction == SpineDirection::Upright {
        let title: Vec<String> = title
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(String::from)
            .collect();
        let name: Vec<String> = surname
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(String::from)
            .collect();
        let ((size, fit), name_size) = upright_cells(w_mm, length, title.len(), name.len());
        for (i, c) in title.iter().take(fit).enumerate() {
            let line = surface.line(title_font, size, c, 0.0);
            surface.horizontal(&line, top + size * (i as f64 + 0.5));
        }
        for (i, c) in name.iter().enumerate() {
            let line = surface.line(author_font, name_size, c, 0.0);
            surface.horizontal(&line, bottom - name_size * ((name.len() - i) as f64 - 0.5));
        }
        return;
    }
    let head = top;
    if up {
        // Bottom to top, the layout reads from the tail: its start is the end of the room.
        (top, bottom) = (h_mm - bottom, h_mm - top);
    }

    if w_mm < THIN_SPINE_MM {
        let line = if surname.is_empty() {
            title.clone()
        } else {
            format!("{title}  ·  {surname}")
        };
        let size = fit(
            surface,
            title_font,
            &line,
            tracking,
            length * 0.94,
            w_mm * 0.42,
            w_mm * 0.62,
        );
        let line = ellipsize(surface, title_font, size, &line, tracking, length * 0.94);
        surface.vertical(&line, top + (length - line.width()).max(0.0) * 0.12, 0.0);
        return;
    }

    let layout = spine_layout(style, w_mm);
    match layout {
        SpineLayout::Stacked => {
            let max_w = w_mm * 0.84;
            let mut size = (w_mm * 0.24).min(9.0);
            let mut lines = wrap(surface, title_font, size, &title, tracking, max_w);
            while (lines.len() > 4
                || lines
                    .iter()
                    .any(|l| surface.line(title_font, size, l, tracking).width() > max_w))
                && size > 3.0
            {
                size *= 0.9;
                lines = wrap(surface, title_font, size, &title, tracking, max_w);
            }
            let mut y = head + size * 0.9;
            for l in lines.iter().take(4) {
                let line = ellipsize(surface, title_font, size, l, tracking, max_w);
                surface.horizontal(&line, y);
                y += size * 1.25;
            }
            if !surname.is_empty() {
                let a_size = (size * 0.62).max(2.6);
                let line = ellipsize(surface, author_font, a_size, &surname, 0.08, max_w);
                surface.horizontal(&line, y + a_size * 0.9);
            }
            return;
        }
        SpineLayout::BigAuthor => {
            let name = surname.to_uppercase();
            let max_size = (w_mm * 0.5).min(if h_mm > 220.0 { 12.0 } else { 10.0 });
            let a_len = length * 0.48;
            let a_size = fit(surface, title_font, &name, 0.06, a_len, 3.5, max_size);
            let a_line = ellipsize(surface, title_font, a_size, &name, 0.06, a_len);
            surface.vertical(&a_line, top, 0.0);
            let gap = (length * 0.05).max(5.0);
            let t_len = length - a_line.width() - gap;
            if t_len > 10.0 {
                let t_size = fit(
                    surface,
                    author_font,
                    &title,
                    tracking,
                    t_len,
                    3.0,
                    a_size * 0.62,
                );
                let t_line = ellipsize(surface, author_font, t_size, &title, tracking, t_len);
                surface.vertical(&t_line, top + a_line.width() + gap, 0.0);
            }
            return;
        }
        SpineLayout::Literary => {
            let line_text = if surname.is_empty() {
                title.to_uppercase()
            } else {
                format!("{}     {}", title.to_uppercase(), surname.to_uppercase())
            };
            let size = fit(
                surface,
                title_font,
                &line_text,
                0.14,
                length * 0.8,
                w_mm * 0.22,
                w_mm * 0.34,
            );
            let line = ellipsize(surface, title_font, size, &line_text, 0.14, length * 0.9);
            surface.vertical(&line, top + (length - line.width()).max(0.0) * 0.5, 0.0);
            return;
        }
        SpineLayout::Classic | SpineLayout::AuthorFirst => {}
    }

    let author_first = layout == SpineLayout::AuthorFirst;
    let author_size = (w_mm * 0.3).min(5.4);
    let author_line = (!surname.is_empty()).then(|| {
        ellipsize(
            surface,
            author_font,
            author_size,
            &surname,
            tracking.max(0.03),
            length * 0.36,
        )
    });
    let author_len = author_line.as_ref().map_or(0.0, |l| l.width());
    let gap = if author_line.is_some() {
        (length * 0.06).max(6.0)
    } else {
        0.0
    };
    let title_len = length - author_len - gap;
    let max_size =
        (w_mm * 0.52).min(if h_mm > 220.0 { 13.0 } else { 10.5 }) * (0.72 + 0.28 * rand(seed, 25));
    let mut size = fit(
        surface, title_font, &title, tracking, title_len, 4.0, max_size,
    );
    let mut lines = vec![title.clone()];
    let one = surface.line(title_font, size, &title, tracking);
    if (one.width() > title_len && w_mm >= 22.0
        || size < max_size * 0.55 && w_mm >= 26.0 && title.contains(' '))
        && let Some((a, b)) = two_lines(&title)
    {
        let longer = if a.chars().count() > b.chars().count() {
            &a
        } else {
            &b
        };
        size = fit(
            surface,
            title_font,
            longer,
            tracking,
            title_len,
            4.0,
            (w_mm * 0.3).min(max_size),
        );
        lines = vec![a, b];
    }
    let shaped: Vec<S::Line> = lines
        .iter()
        .map(|l| ellipsize(surface, title_font, size, l, tracking, title_len))
        .collect();
    let text_len = shaped.iter().map(|l| l.width()).fold(0.0, f64::max);
    let title_start = if author_first {
        top + author_len + gap
    } else {
        top + (title_len - text_len).max(0.0) * (0.1 + 0.3 * rand(seed, 26))
    };
    let line_height = size * 1.1;
    let n = shaped.len() as f64;
    for (i, line) in shaped.iter().enumerate() {
        let across = ((n - 1.0) / 2.0 - i as f64) * line_height;
        surface.vertical(line, title_start, across);
    }
    if let Some(line) = &author_line {
        let start = if author_first {
            top
        } else {
            bottom - author_len
        };
        surface.vertical(line, start, 0.0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpineLayout {
    Classic,
    AuthorFirst,
    BigAuthor,
    Literary,
    Stacked,
}

pub(crate) fn spine_layout(style: SpineStyle, w_mm: f64) -> SpineLayout {
    if w_mm >= 28.0 && rand(style.seed, 20) < 0.4 {
        return SpineLayout::Stacked;
    }
    let r = rand(style.seed, 2);
    if r < 0.18 {
        SpineLayout::AuthorFirst
    } else if r < 0.34 {
        SpineLayout::BigAuthor
    } else if r < 0.48 {
        SpineLayout::Literary
    } else {
        SpineLayout::Classic
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MarkShape {
    pub(crate) kind: MarkKind,
    pub(crate) w: f64,
    pub(crate) h: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MarkKind {
    Circle,
    Diamond,
    Square,
    Triangle,
}

impl MarkShape {
    pub(crate) fn of(seed: u8, w: f64, h: f64) -> MarkShape {
        let kind = match (rand(seed, 3) * 4.0) as u32 {
            0 => MarkKind::Circle,
            1 => MarkKind::Diamond,
            2 => MarkKind::Square,
            _ => MarkKind::Triangle,
        };
        MarkShape { kind, w, h }
    }

    pub(crate) fn line_width(&self) -> f64 {
        (self.w.min(self.h) * 0.12).max(0.8)
    }

    pub(crate) fn rect(&self, x: f64, y: f64) -> (f64, f64, f64, f64) {
        let (rx, ry) = (self.w / 2.0, self.h / 2.0);
        match self.kind {
            MarkKind::Square => (x - rx * 0.8, y - ry * 0.8, self.w * 0.8, self.h * 0.8),
            _ => (x - rx, y - ry, self.w, self.h),
        }
    }

    /// `up` is 1 if y grows toward the head, and -1 if it grows toward the tail.
    pub(crate) fn corners(&self, x: f64, y: f64, up: f64) -> Vec<(f64, f64)> {
        let (rx, ry) = (self.w / 2.0, self.h / 2.0);
        match self.kind {
            MarkKind::Triangle => vec![
                (x - rx, y - up * (ry * 0.7)),
                (x, y + up * (ry * 0.8)),
                (x + rx, y - up * (ry * 0.7)),
            ],
            _ => vec![(x, y + up * ry), (x + rx, y), (x, y - up * ry), (x - rx, y)],
        }
    }
}

pub(crate) fn ink_color(ink: Ink, band: [f32; 3]) -> [f32; 3] {
    match ink {
        Ink::Band => band,
        Ink::Light => [0.86, 0.82, 0.72],
        Ink::Dark => [0.018, 0.016, 0.014],
        Ink::Gold => [0.80, 0.58, 0.24],
    }
}

pub(crate) fn to_srgb(c: [f32; 3]) -> [f64; 3] {
    c.map(|v| srgb_encode(v.clamp(0.0, 1.0)) as f64)
}

pub(crate) fn cover_text<P: PageSurface>(
    page: &mut P,
    faces: &FaceTable<P::Face>,
    text: &SpineText,
    style: SpineStyle,
    (color, band): ([f32; 3], [f32; 3]),
    (w, h): (f64, f64),
) {
    page.background(to_srgb(color));

    page.ink(to_srgb(band));
    let inset = w * 0.07;
    page.stroke_rect(inset, inset, w - 2.0 * inset, h - 2.0 * inset, w * 0.008);
    let inner = inset + w * 0.018;
    page.stroke_rect(inner, inner, w - 2.0 * inner, h - 2.0 * inner, w * 0.003);

    page.ink(to_srgb(ink_color(style.ink, band)));
    let caps = style.caps;
    let tracking = if caps { 0.05 } else { 0.0 };
    let font = faces.title(style.typeface);
    let title = cased(text.title.trim(), caps);
    let max_w = w * 0.7;
    let mut size = w * 0.11;
    let mut lines = wrap(page, font, size, &title, tracking, max_w);
    while lines.len() > 4 && size > w * 0.05 {
        size *= 0.9;
        lines = wrap(page, font, size, &title, tracking, max_w);
    }
    let mut y = h * 0.24;
    for text in lines.iter().take(4) {
        let line = page.line(font, size, text, tracking);
        page.text_under(&line, (w - line.width()) / 2.0, y);
        y += size * 1.2;
    }
    let author = book_author(text);
    if !author.is_empty() {
        let line = ellipsize(
            page,
            faces.author(style.typeface),
            w * 0.045,
            &author.to_uppercase(),
            0.12,
            max_w,
        );
        page.text_over_foot(&line, (w - line.width()) / 2.0, h * 0.13);
    }
}

fn book_author(text: &SpineText) -> &str {
    if text.author.trim().is_empty() {
        text.surname.trim()
    } else {
        text.author.trim()
    }
}

pub(crate) const PAGE_INK: f64 = 0.13;

pub(crate) fn title_page_text<P: PageSurface>(
    page: &mut P,
    faces: &FaceTable<P::Face>,
    text: &SpineText,
    style: SpineStyle,
    (w, h): (f64, f64),
) {
    let title = cased(text.title.trim(), style.caps);
    let seed = style.seed;
    let half_title = rand(seed, 41) < 0.3;
    let font = faces.spine_title(style.typeface, seed);
    let tracking = if style.caps { 0.06 } else { 0.0 };
    let max_w = w * 0.66;
    let (mut size, lines_max) = if half_title {
        (w * 0.042, 2)
    } else {
        (w * (0.062 + 0.016 * rand(seed, 42)), 4)
    };
    let mut lines = wrap(page, font, size, &title, tracking, max_w);
    while lines.len() > lines_max && size > w * 0.03 {
        size *= 0.9;
        lines = wrap(page, font, size, &title, tracking, max_w);
    }
    let mut y = h * if half_title {
        0.3
    } else {
        0.24 + 0.04 * rand(seed, 43)
    };
    for line in lines.iter().take(lines_max) {
        let line = ellipsize(page, font, size, line, tracking, max_w);
        page.text_under(&line, (w - line.width()) / 2.0, y);
        y += size * 1.25;
    }
    if !half_title {
        y += size * 0.6;
        page.rule(w * 0.09, y, (w * 0.0025).max(1.0));
        let author = book_author(text);
        if !author.is_empty() {
            y += h * 0.06;
            let a = ellipsize(
                page,
                faces.spine_author(style.typeface, seed),
                w * 0.03,
                &author.to_uppercase(),
                0.14,
                max_w,
            );
            page.text_under(&a, (w - a.width()) / 2.0, y);
        }
        let m = w * 0.035;
        page.mark(MarkShape::of(seed, m, m), h * 0.12);
    }
}

pub(crate) fn run_line<E: TextEngine>(
    engine: &mut E,
    face: &E::Face,
    text: &str,
    run: &TextRun,
) -> (E::Line, f64) {
    let mut size = run.size as f64 / engine.cap_ratio(face).max(0.3);
    let tracking = run.tracking as f64;
    let room = (run.rect[2] - run.rect[0]) as f64;
    let mut line = engine.line(face, size, text, tracking);
    if line.width() > room && line.width() > 0.0 {
        size *= room / line.width();
        line = engine.line(face, size, text, tracking);
    }
    let x = run.rect[0] as f64 + (room - line.width()) * run.align as f64;
    (line, x)
}

#[cfg(test)]
#[path = "spine_layout_tests.rs"]
mod tests;
