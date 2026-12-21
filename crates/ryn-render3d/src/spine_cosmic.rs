//! Draws the spine titles, the plain covers, the title pages, and the engraved text on the
//! systems other than macOS (docs/engine/render3d.md, "The spine-title atlas"). cosmic-text shapes
//! the text and gives the outlines of the glyphs, and tiny-skia fills the outlines and the
//! rules and marks, as `crates/ryn-ui/src/reader/snapshot/linux.rs` paints the pages.
//!
//! The module gives the same items as `src/spine.rs`, which draws with Core Text on macOS,
//! with the same output. `src/spine_layout.rs` gives the sizes, the layout rules, and the
//! random choices of both. The tests on macOS draw with both and compare the images.
//!

//! The glyphs are filled as outlines through the full transform of the line (the scale of
//! millimetres to pixels and the quarter turn of the spine), as Core Graphics fills them.
//! A bitmap of an upright glyph does not do: the pixels of a slot are not square in
//! millimetres.
//!
//! The covers, the title pages, and the engraved text also copy what Core Graphics does to
//! upright text in a bitmap context: it snaps the origin of each glyph to a few positions
//! in each pixel ([`SNAP_SIZE`]), and on the covers and the title pages its font smoothing
//! makes the glyphs heavier ([`smoothing_outset`]).

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use cosmic_text::{
    Attrs, AttrsList, CacheKey, CacheKeyFlags, Command, Family, FontSystem, ShapeBuffer, ShapeLine,
    Shaping, Stretch, Style, SwashCache, Weight, Wrap, fontdb, ttf_parser,
};
use parking_lot::{Mutex, MutexGuard};
use tiny_skia::{
    Color, FillRule, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

use crate::spine_layout::{
    FaceTable, MarkKind, MarkShape, PAGE_INK, PageSurface, SpineSurface, TextEngine, TextLine,
    cover_text, run_line, spine_text, title_page_text,
};
use crate::text::{SpineFonts, TextRun};
use crate::{SpineDirection, SpineStyle, SpineText, tone_map::srgb_decode};

struct FaceSpec {
    family: &'static str,
    weight: u16,
    italic: bool,
    condensed: bool,
}

const fn face(family: &'static str, weight: u16) -> FaceSpec {
    FaceSpec {
        family,
        weight,
        italic: false,
        condensed: false,
    }
}

const fn italic(family: &'static str, weight: u16) -> FaceSpec {
    FaceSpec {
        italic: true,
        ..face(family, weight)
    }
}

const fn condensed(family: &'static str, weight: u16) -> FaceSpec {
    FaceSpec {
        condensed: true,
        ..face(family, weight)
    }
}

/// The free faces of Linux that the spines take besides the fonts of the app, by kind:
/// serif semibold, serif bold, sans, and serif regular (as [`Typeface`]). They stand for
/// the faces of the Mac of `src/spine.rs`: P052 for Palatino, C059 for Century Schoolbook,
/// URW Bookman for Bookman, Nimbus Roman for Times, URW Gothic for Avant Garde, and the
/// faces of DejaVu, Liberation, Noto, and Ubuntu. A face that the system does not have is
/// left out.
const SYSTEM_FACES: [&[FaceSpec]; 4] = [
    &[
        face("P052", 700),
        face("URW Bookman", 600),
        face("C059", 700),
        face("Noto Serif", 600),
        face("DejaVu Serif", 700),
        face("Liberation Serif", 700),
    ],
    &[
        face("C059", 700),
        face("Nimbus Roman", 700),
        face("Noto Serif", 800),
        face("DejaVu Serif", 700),
        face("Liberation Serif", 700),
    ],
    &[
        face("URW Gothic", 600),
        face("Nimbus Sans Narrow", 700),
        face("Nimbus Sans", 700),
        face("DejaVu Sans Condensed", 700),
        condensed("DejaVu Sans", 700),
        face("Liberation Sans Narrow", 700),
        face("Noto Sans", 600),
        face("Ubuntu", 500),
    ],
    &[
        face("P052", 400),
        face("C059", 400),
        face("URW Bookman", 300),
        face("Nimbus Roman", 400),
        italic("P052", 400),
        italic("C059", 400),
        face("Liberation Serif", 400),
        face("Noto Serif", 400),
    ],
];

/// The families that stand in for a face of the app without data, as `src/spine.rs` takes
/// Georgia and Helvetica Neue: the first that the system has.
const SERIF_FALLBACKS: [&str; 6] = [
    "Georgia",
    "DejaVu Serif",
    "Liberation Serif",
    "Noto Serif",
    "Nimbus Roman",
    "Times New Roman",
];
const SANS_FALLBACKS: [&str; 7] = [
    "Helvetica Neue",
    "DejaVu Sans",
    "Liberation Sans",
    "Noto Sans",
    "Nimbus Sans",
    "Helvetica",
    "Arial",
];

/// The fonts of the system, read once. Each [`FontSet`] takes a copy.
static SYSTEM_FONTS: LazyLock<fontdb::Database> = LazyLock::new(|| {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    db
});

/// The size in font units of the outlines in the cache: the outlines of one glyph serve
/// every size.
const OUTLINE_SIZE: f32 = 1000.0;

#[derive(Clone, Debug)]
pub(crate) struct Face {
    family: String,
    weight: Weight,
    style: Style,
    stretch: Stretch,
    /// The cap height as a share of the size.
    cap: f64,
    /// The PostScript name, for the tests.
    #[cfg_attr(not(test), allow(dead_code))]
    name: String,
}

impl Face {
    fn of(db: &fontdb::Database, id: fontdb::ID) -> Option<Face> {
        let info = db.face(id)?;
        let cap = db
            .with_face_data(id, |data, index| {
                let face = ttf_parser::Face::parse(data, index).ok()?;
                let cap = face.capital_height().filter(|&c| c > 0)?;
                Some(cap as f64 / face.units_per_em() as f64)
            })
            .flatten()
            .unwrap_or(0.7);
        Some(Face {
            family: info.families.first()?.0.clone(),
            weight: info.weight,
            style: info.style,
            stretch: info.stretch,
            cap,
            name: info.post_script_name.clone(),
        })
    }

    /// The face of the first family of `families` that the system has, at the weight
    /// nearest to `weight`.
    fn first_of(db: &fontdb::Database, families: &[&str], weight: u16) -> Option<Face> {
        families.iter().find_map(|name| {
            let id = db.query(&fontdb::Query {
                families: &[Family::Name(name)],
                weight: Weight(weight),
                stretch: Stretch::Normal,
                style: Style::Normal,
            })?;
            Face::of(db, id)
        })
    }

    /// The face of `spec`, if the system has it: the family, a weight within 100 of the
    /// weight, the style, and a narrow width for a condensed face.
    fn find(db: &fontdb::Database, spec: &FaceSpec) -> Option<(fontdb::ID, Face)> {
        let style = if spec.italic {
            Style::Italic
        } else {
            Style::Normal
        };
        let id = db.query(&fontdb::Query {
            families: &[Family::Name(spec.family)],
            weight: Weight(spec.weight),
            stretch: if spec.condensed {
                Stretch::SemiCondensed
            } else {
                Stretch::Normal
            },
            style,
        })?;
        let face = Face::of(db, id)?;
        let italic = face.style != Style::Normal;
        let narrow = face.stretch < Stretch::Normal;
        (face.weight.0.abs_diff(spec.weight) <= 100
            && italic == spec.italic
            && (!spec.condensed || narrow))
            .then_some((id, face))
    }

    fn attrs(&self) -> Attrs<'_> {
        Attrs::new()
            .family(Family::Name(&self.family))
            .weight(self.weight)
            .style(self.style)
            .stretch(self.stretch)
    }
}

struct Context {
    system: FontSystem,
    swash: SwashCache,
    scratch: ShapeBuffer,
    /// The outline of each glyph at [`OUTLINE_SIZE`], y up; `None` for a glyph without one.
    outlines: HashMap<(fontdb::ID, u16), Option<Path>>,
}

impl Context {
    fn outline(&mut self, font: fontdb::ID, glyph: u16) -> Option<&Path> {
        let Context {
            system,
            swash,
            outlines,
            ..
        } = self;
        outlines
            .entry((font, glyph))
            .or_insert_with(|| {
                let (key, _, _) = CacheKey::new(
                    font,
                    glyph,
                    OUTLINE_SIZE,
                    (0.0, 0.0),
                    CacheKeyFlags::empty(),
                );
                let commands = swash.get_outline_commands_uncached(system, key)?;
                let mut path = PathBuilder::new();
                for command in commands.iter() {
                    match *command {
                        Command::MoveTo(p) => path.move_to(p.x, p.y),
                        Command::LineTo(p) => path.line_to(p.x, p.y),
                        Command::QuadTo(c, p) => path.quad_to(c.x, c.y, p.x, p.y),
                        Command::CurveTo(a, b, p) => path.cubic_to(a.x, a.y, b.x, b.y, p.x, p.y),
                        Command::Close => path.close(),
                    }
                }
                path.finish()
            })
            .as_ref()
    }
}

/// The fonts of one thread: the faces of the app, the faces of the system, and the text
/// system that shapes and outlines them. The atlas worker makes its own.
pub(crate) struct FontSet {
    faces: FaceTable<Face>,
    context: Mutex<Context>,
}

impl std::ops::Deref for FontSet {
    type Target = FaceTable<Face>;

    fn deref(&self) -> &FaceTable<Face> {
        &self.faces
    }
}

impl std::ops::DerefMut for FontSet {
    fn deref_mut(&mut self) -> &mut FaceTable<Face> {
        &mut self.faces
    }
}

impl FontSet {
    pub(crate) fn new(fonts: &SpineFonts) -> FontSet {
        let mut db = SYSTEM_FONTS.clone();
        // The faces of the app. A system copy of one of their families goes, so that a
        // family name finds the face of the app.
        let mut app = |data: &Option<Arc<[u8]>>| {
            let data = data.as_ref()?;
            let ids = db.load_font_source(fontdb::Source::Binary(Arc::new(data.clone())));
            ids.first().copied()
        };
        let ids = [
            app(&fonts.serif),
            app(&fonts.serif_bold),
            app(&fonts.serif_regular),
            app(&fonts.sans),
        ];
        let families: Vec<String> = ids
            .iter()
            .flatten()
            .filter_map(|&id| Some(db.face(id)?.families.first()?.0.clone()))
            .collect();
        let shadowed: Vec<fontdb::ID> = db
            .faces()
            .filter(|f| !ids.contains(&Some(f.id)))
            .filter(|f| f.families.iter().any(|(name, _)| families.contains(name)))
            .map(|f| f.id)
            .collect();
        for id in shadowed {
            db.remove_face(id);
        }
        let load = |id: Option<fontdb::ID>, fallbacks: &[&str], weight: u16| {
            id.and_then(|id| Face::of(&db, id))
                .or_else(|| Face::first_of(&db, fallbacks, weight))
                .unwrap_or(Face {
                    family: fallbacks[0].to_string(),
                    weight: Weight(weight),
                    style: Style::Normal,
                    stretch: Stretch::Normal,
                    cap: 0.7,
                    name: String::new(),
                })
        };
        let serif = load(ids[0], &SERIF_FALLBACKS, 700);
        let serif_bold = load(ids[1], &SERIF_FALLBACKS, 700);
        let serif_regular = load(ids[2], &SERIF_FALLBACKS, 400);
        let sans = load(ids[3], &SANS_FALLBACKS, 500);
        let system = SYSTEM_FACES.map(|specs| {
            let mut seen = Vec::new();
            specs
                .iter()
                .filter_map(|spec| Face::find(&db, spec))
                .filter(|(id, _)| {
                    let new = !seen.contains(id);
                    seen.push(*id);
                    new
                })
                .map(|(_, face)| face)
                .collect()
        });
        FontSet {
            faces: FaceTable {
                serif,
                serif_bold,
                serif_regular,
                sans,
                system,
            },
            context: Mutex::new(Context {
                system: FontSystem::new_with_locale_and_db("en-US".into(), db),
                swash: SwashCache::new(),
                scratch: ShapeBuffer::default(),
                outlines: HashMap::new(),
            }),
        }
    }

    fn context(&self) -> MutexGuard<'_, Context> {
        self.context.lock()
    }
}

/// One glyph of a [`Line`]: its font, its index, and its origin in the units of the size,
/// y down from the baseline.
struct Glyph {
    font: fontdb::ID,
    id: u16,
    x: f32,
    y: f32,
}

/// A line of text in one face and size, shaped once. The units are those of the size:
/// millimetres on a spine, pixels on a cover.
struct Line {
    glyphs: Vec<Glyph>,
    size: f64,
    width: f64,
    cap: f64,
}

impl Line {
    /// `text` in `face` at `size`, with `tracking` × `size` of space after each glyph, as
    /// the kern attribute of Core Text adds it: after every glyph, the last one too, and
    /// after a ligature once. The pair kerning of the font stays, as in Core Text.
    fn new(cx: &mut Context, face: &Face, size: f64, text: &str, tracking: f64) -> Line {
        let attrs = face.attrs();
        let shaped = ShapeLine::new(
            &mut cx.system,
            text,
            &AttrsList::new(&attrs),
            Shaping::Advanced,
            4,
        );
        // Shaped at a size of 1: the positions scale with the size.
        let mut lines = Vec::with_capacity(1);
        shaped.layout_to_buffer(
            &mut cx.scratch,
            1.0,
            None,
            Wrap::None,
            None,
            &mut lines,
            None,
        );
        let space = tracking * size;
        let (mut glyphs, mut width) = (Vec::new(), 0.0);
        if let Some(line) = lines.first() {
            glyphs.reserve(line.glyphs.len());
            for (i, g) in line.glyphs.iter().enumerate() {
                glyphs.push(Glyph {
                    font: g.font_id,
                    id: g.glyph_id,
                    x: ((g.x + g.x_offset) as f64 * size + i as f64 * space) as f32,
                    y: ((g.y - g.y_offset) as f64 * size) as f32,
                });
            }
            width = line.w as f64 * size + line.glyphs.len() as f64 * space;
        }
        Line {
            glyphs,
            size,
            width,
            cap: face.cap * size,
        }
    }
}

impl TextLine for Line {
    fn width(&self) -> f64 {
        self.width
    }
}

trait Surface {
    fn fill(&mut self, path: &Path, transform: Transform);
}

impl Surface for Mask {
    fn fill(&mut self, path: &Path, transform: Transform) {
        self.fill_path(path, FillRule::Winding, true, transform);
    }
}

struct Painted {
    pixmap: Pixmap,
    paint: Paint<'static>,
    /// The ink in sRGB.
    ink: [f64; 3],
}

/// The font smoothing of Core Graphics, which a bitmap context of `src/spine.rs` applies to
/// the covers and the title pages: it moves each edge of a glyph out by `size` ×
/// (`SMOOTHING_BASE` + `SMOOTHING_PER_LUMINANCE` × the linear luminance of the ink) pixels,
/// at most `SMOOTHING_MAX` pixels. The outset is the same in x and in y. Measured on macOS 26
/// with Literata at 10 to 200 px: black ink 0.0057 per pixel of size, white ink about 0.0153,
/// 0.3 px from about 52 px (black) and 20 px (white). The spines and the engraved text draw
/// without it, as `src/spine.rs` turns it off there.
const SMOOTHING_BASE: f64 = 0.0057;
const SMOOTHING_PER_LUMINANCE: f64 = 0.0097;
const SMOOTHING_MAX: f64 = 0.3;

/// The outset of the edges of the glyphs of a line of `size` pixels in the ink `ink`
/// (sRGB) that the font smoothing of Core Graphics gives, in pixels.
fn smoothing_outset(size: f64, ink: [f64; 3]) -> f32 {
    let [r, g, b] = ink.map(|v| srgb_decode(v.clamp(0.0, 1.0) as f32) as f64);
    let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    (size * (SMOOTHING_BASE + SMOOTHING_PER_LUMINANCE * luminance)).min(SMOOTHING_MAX) as f32
}

/// The glyph cache of Core Graphics puts the origin of a glyph of an upright line on one of
/// `n` positions in each pixel in x and on a whole pixel in y. `n` is ⌈33.3 / size⌉, at most
/// 5: 1 from 33.3 px, 2 from 16.7 px, 3 from 11.1 px, 4 from 8.3 px. Each position rounds
/// down, in the y-up space of Core Graphics: a baseline at row 40.6 from the top draws at
/// row 41. Measured on macOS 26 with Literata.
const SNAP_SIZE: f64 = 100.0 / 3.0;
const SNAP_POSITIONS_MAX: f64 = 5.0;

/// `line` with its baseline starting at (x, y) pixels from the top left and each glyph at
/// the position that Core Graphics gives it (see [`SNAP_SIZE`]), in pixels from the top left.
fn snapped(line: &Line, x: f64, y: f64) -> Line {
    let n = (SNAP_SIZE / line.size)
        .ceil()
        .clamp(1.0, SNAP_POSITIONS_MAX);
    Line {
        glyphs: line
            .glyphs
            .iter()
            .map(|g| Glyph {
                font: g.font,
                id: g.id,
                x: (((x + g.x as f64) * n).floor() / n) as f32,
                y: (y + g.y as f64).ceil() as f32,
            })
            .collect(),
        size: line.size,
        width: line.width,
        cap: line.cap,
    }
}

impl Painted {
    fn new(width: usize, height: usize) -> Option<Painted> {
        Some(Painted {
            pixmap: Pixmap::new(width as u32, height as u32)?,
            paint: Paint {
                anti_alias: true,
                ..Paint::default()
            },
            ink: [0.0; 3],
        })
    }

    /// Draws `line` with its baseline starting at (x, y) pixels from the top left, with the
    /// glyph positions and the font smoothing of Core Graphics (see [`snapped`] and
    /// [`smoothing_outset`]).
    fn text(&mut self, cx: &mut Context, line: &Line, x: f64, y: f64) {
        let Some(mut mask) = Mask::new(self.pixmap.width(), self.pixmap.height()) else {
            return;
        };
        let outset = smoothing_outset(line.size, self.ink);
        draw_line(
            cx,
            &mut mask,
            &snapped(line, x, y),
            Transform::identity(),
            outset,
        );
        let ink = self.ink;
        let dst = self.pixmap.data_mut();
        for (i, &a) in mask.data().iter().enumerate() {
            if a == 0 {
                continue;
            }
            let a = a as f64 / 255.0;
            for c in 0..3 {
                let under = dst[i * 4 + c] as f64 / 255.0;
                let v = (1.0 - a) * under + a * ink[c];
                dst[i * 4 + c] = (v * 255.0).round() as u8;
            }
        }
    }

    fn set_ink(&mut self, [r, g, b]: [f64; 3]) {
        self.ink = [r, g, b];
        self.paint
            .set_color(Color::from_rgba(r as f32, g as f32, b as f32, 1.0).unwrap_or(Color::BLACK));
    }
}

impl Surface for Painted {
    fn fill(&mut self, path: &Path, transform: Transform) {
        self.pixmap
            .fill_path(path, &self.paint, FillRule::Winding, transform, None);
    }
}

/// Fills the glyphs of `line`. `base` maps the space of the line (x along the baseline from
/// its start, y down from the baseline, in the units of the size) to pixels. If `outset` is
/// more than 0, each edge of a glyph moves out by `outset` pixels: a stroke of the outline
/// in pixels fills the band around it.
fn draw_line(
    cx: &mut Context,
    target: &mut impl Surface,
    line: &Line,
    base: Transform,
    outset: f32,
) {
    let k = (line.size / OUTLINE_SIZE as f64) as f32;
    let stroke = Stroke {
        width: 2.0 * outset,
        line_join: LineJoin::MiterClip,
        miter_limit: 2.0,
        ..Stroke::default()
    };
    for g in &line.glyphs {
        let Some(path) = cx.outline(g.font, g.id) else {
            continue;
        };
        // The outlines are y up.
        let transform = base.pre_translate(g.x, g.y).pre_scale(k, -k);
        target.fill(path, transform);
        if outset > 0.0 {
            // The band is a fill of its own: in one path with the outline, the winding of
            // the inner half of the band can cancel the winding of the glyph.
            let band = path
                .clone()
                .transform(transform)
                .and_then(|pixels| pixels.stroke(&stroke, 1.0));
            if let Some(band) = band {
                target.fill(&band, Transform::identity());
            }
        }
    }
}

/// Strokes `path` with a line `width` pixels wide, butt caps, and mitre joins, as Core
/// Graphics strokes by default.
fn stroke(target: &mut impl Surface, path: &Path, width: f64) {
    let stroke = Stroke {
        width: width as f32,
        miter_limit: 10.0,
        ..Stroke::default()
    };
    if let Some(outline) = path.stroke(&stroke, 1.0) {
        target.fill(&outline, Transform::identity());
    }
}

fn rect_path(x: f64, y: f64, w: f64, h: f64) -> Option<Path> {
    Rect::from_xywh(x as f32, y as f32, w as f32, h as f32).map(PathBuilder::from_rect)
}

struct Canvas<'a, T> {
    cx: &'a mut Context,
    target: T,
}

impl<T> TextEngine for Canvas<'_, T> {
    type Face = Face;
    type Line = Line;

    fn line(&mut self, face: &Face, size: f64, text: &str, tracking: f64) -> Line {
        Line::new(self.cx, face, size, text, tracking)
    }

    fn cap_ratio(&self, face: &Face) -> f64 {
        face.cap
    }
}

struct SpineMask<'a> {
    mask: &'a mut Mask,
    w_mm: f64,
    h_mm: f64,
    sx: f64,
    sy: f64,
    /// The text runs from the tail to the head.
    up: bool,
}

impl SpineSurface for Canvas<'_, SpineMask<'_>> {
    fn vertical(&mut self, line: &Line, along: f64, across: f64) {
        let t = &mut self.target;
        let (sx, sy) = (t.sx, t.sy);
        let base = if t.up {
            Transform::from_row(
                0.0,
                -sy as f32,
                sx as f32,
                0.0,
                ((t.w_mm / 2.0 - across + line.cap / 2.0) * sx) as f32,
                ((t.h_mm - along) * sy) as f32,
            )
        } else {
            Transform::from_row(
                0.0,
                sy as f32,
                -sx as f32,
                0.0,
                ((t.w_mm / 2.0 + across - line.cap / 2.0) * sx) as f32,
                (along * sy) as f32,
            )
        };
        draw_line(self.cx, t.mask, line, base, 0.0);
    }

    fn horizontal(&mut self, line: &Line, y: f64) {
        let t = &mut self.target;
        let base = Transform::from_row(
            t.sx as f32,
            0.0,
            0.0,
            t.sy as f32,
            ((t.w_mm - line.width) / 2.0 * t.sx) as f32,
            ((y + line.cap / 2.0) * t.sy) as f32,
        );
        draw_line(self.cx, t.mask, line, base, 0.0);
    }

    fn mark(&mut self, shape: MarkShape, x: f64, y: f64) {
        draw_mark(self.target.mask, shape, x, y);
    }
}

impl PageSurface for Canvas<'_, Painted> {
    fn background(&mut self, [r, g, b]: [f64; 3]) {
        self.target
            .pixmap
            .fill(Color::from_rgba(r as f32, g as f32, b as f32, 1.0).unwrap_or(Color::BLACK));
    }

    fn ink(&mut self, color: [f64; 3]) {
        self.target.set_ink(color);
    }

    fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64, width: f64) {
        if let Some(path) = rect_path(x, y, w, h) {
            stroke(&mut self.target, &path, width);
        }
    }

    fn text_under(&mut self, line: &Line, x: f64, y: f64) {
        self.target.text(self.cx, line, x, y + line.cap);
    }

    fn text_over_foot(&mut self, line: &Line, x: f64, y: f64) {
        let height = self.target.pixmap.height() as f64;
        self.target.text(self.cx, line, x, height - y);
    }

    fn rule(&mut self, length: f64, y: f64, thickness: f64) {
        let w = self.target.pixmap.width() as f64;
        if let Some(path) = rect_path((w - length) / 2.0, y - thickness / 2.0, length, thickness) {
            self.target.fill(&path, Transform::identity());
        }
    }

    fn mark(&mut self, shape: MarkShape, y: f64) {
        let (w, h) = (
            self.target.pixmap.width() as f64,
            self.target.pixmap.height() as f64,
        );
        draw_mark(&mut self.target, shape, w / 2.0, h - y);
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
    let Some(mut mask) = Mask::new(width as u32, height as u32) else {
        return;
    };
    draw_spine_mask(fonts, text, style, size, &mut mask);
    for (row, src) in out.chunks_mut(stride).zip(mask.data().chunks_exact(width)) {
        row[..width].copy_from_slice(src);
    }
}

fn draw_spine_mask(
    fonts: &FontSet,
    text: &SpineText,
    style: SpineStyle,
    size: [f32; 3],
    mask: &mut Mask,
) {
    let mut guard = fonts.context();
    let cx = &mut *guard;
    let (width, height) = (mask.width() as f64, mask.height() as f64);
    let w_mm = size[0] as f64 * 1000.0;
    let h_mm = size[1] as f64 * 1000.0;
    let sx = width / w_mm;
    let sy = height / h_mm;
    let mut canvas = Canvas {
        cx,
        target: SpineMask {
            mask,
            w_mm,
            h_mm,
            sx,
            sy,
            up: text.direction == SpineDirection::BottomToTop,
        },
    };
    spine_text(&mut canvas, fonts, text, style, (w_mm, h_mm), (sx, sy));
}

/// The mark of the imprint: a small circle, diamond, square, or triangle around (x, y) in
/// pixels from the top left, of `w` × `h` pixels, in the ink of `target`.
fn draw_mark(target: &mut impl Surface, shape: MarkShape, x: f64, y: f64) {
    let polygon = |points: &[(f64, f64)]| {
        let mut path = PathBuilder::new();
        path.move_to(points[0].0 as f32, points[0].1 as f32);
        for &(px, py) in &points[1..] {
            path.line_to(px as f32, py as f32);
        }
        path.close();
        path.finish()
    };
    let (rx, ry, rw, rh) = shape.rect(x, y);
    match shape.kind {
        MarkKind::Circle => {
            if let Some(path) = Rect::from_xywh(rx as f32, ry as f32, rw as f32, rh as f32)
                .and_then(PathBuilder::from_oval)
            {
                stroke(target, &path, shape.line_width());
            }
        }
        MarkKind::Square => {
            if let Some(path) = rect_path(rx, ry, rw, rh) {
                stroke(target, &path, shape.line_width());
            }
        }
        // The apex of a triangle toward the head (up).
        MarkKind::Diamond | MarkKind::Triangle => {
            if let Some(path) = polygon(&shape.corners(x, y, -1.0)) {
                target.fill(&path, Transform::identity());
            }
        }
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
    let Some(target) = Painted::new(width, height) else {
        return vec![0u8; width * height * 4];
    };
    let mut guard = fonts.context();
    let cx = &mut *guard;
    let mut canvas = Canvas { cx, target };
    cover_text(
        &mut canvas,
        fonts,
        text,
        style,
        (color, band),
        (width as f64, height as f64),
    );
    canvas.target.pixmap.take()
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
    let Some(mut target) = Painted::new(width, height).filter(|_| !text.title.trim().is_empty())
    else {
        return vec![255u8; width * height * 4];
    };
    target.pixmap.fill(Color::WHITE);
    target.set_ink([PAGE_INK; 3]);
    let mut guard = fonts.context();
    let cx = &mut *guard;
    let mut canvas = Canvas { cx, target };
    title_page_text(
        &mut canvas,
        fonts,
        text,
        style,
        (width as f64, height as f64),
    );
    canvas.target.pixmap.take()
}

/// Draws `runs` into a grey image of `width` × `height` pixels (rows from the top) and gives
/// the coverage of the text, 0 to 255 for each pixel.
pub fn draw_text(fonts: &SpineFonts, runs: &[TextRun], width: usize, height: usize) -> Vec<u8> {
    let Some(mut mask) = Mask::new(width as u32, height as u32) else {
        return vec![0u8; width * height];
    };
    let set = FontSet::new(fonts);
    let mut guard = set.context();
    let cx = &mut *guard;
    let mut canvas = Canvas {
        cx,
        target: &mut mask,
    };
    for run in runs {
        let text = run.text.trim();
        if text.is_empty() {
            continue;
        }
        let (line, x) = run_line(&mut canvas, set.run_face(run), text, run);
        // The baseline: the bottom of the rectangle minus a little.
        let baseline = run.rect[3] as f64 - (run.rect[3] - run.rect[1]) as f64 * 0.18;
        // Core Graphics snaps the glyphs here too; the font smoothing is off.
        draw_line(
            canvas.cx,
            canvas.target,
            &snapped(&line, x, baseline),
            Transform::identity(),
            0.0,
        );
    }
    drop(guard);
    mask.data().to_vec()
}

#[cfg(test)]
#[path = "spine_cosmic_tests.rs"]
mod tests;

/// The drawing of this module beside the drawing of Core Text (`src/spine.rs`), with the
/// same font files: the seeds of the spines and title pages take the faces of the app on
/// both sides (`rand(seed, 21) < 0.45`). `RYN_SPINE_COMPARE=1` writes both images of each
/// case as PNG files into `target/spine-compare/`.
#[cfg(all(test, target_os = "macos"))]
#[path = "spine_cosmic_compare_tests.rs"]
mod compare;
