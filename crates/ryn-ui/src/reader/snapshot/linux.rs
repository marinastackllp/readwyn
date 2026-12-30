use std::collections::HashSet;
use std::sync::{Arc, LazyLock};

use cosmic_text::{
    Attrs, Family, FontSystem, ShapeBuffer, Stretch, Style, SwashCache, SwashContent, SwashImage,
    Weight, Wrap, fontdb,
};
use gpui::Hsla;
use parking_lot::Mutex;
use swash::scale::Source;
use tiny_skia::{
    Color, FillRule, FilterQuality, IntSize, LineCap, LineJoin, Paint, PathBuilder, Pixmap,
    PixmapPaint, Rect, Stroke, Transform,
};

use ryn_view::reader::layout::{FragmentFont, Spacing};

use crate::languages;

use super::{Canvas, LineBounds, PathStep, Picture, Side};

pub type Image = Pixmap;

const MONOSPACE: &str = crate::reader::canvas::MONOSPACE;
/// The same families in the same order as in `TextSystem::resolve_font` of GPUI.
const GPUI_FALLBACKS: [&str; 10] = [
    "Lilex",         // Not UI text: a font family.
    "IBM Plex Sans", // Not UI text: a font family.
    "Helvetica",     // Not UI text: a font family.
    "Segoe UI",      // Not UI text: a font family.
    "Ubuntu",        // Not UI text: a font family.
    "Adwaita Sans",  // Not UI text: a font family.
    "Cantarell",     // Not UI text: a font family.
    "Noto Sans",     // Not UI text: a font family.
    "DejaVu Sans",   // Not UI text: a font family.
    "Arial",         // Not UI text: a font family.
];
const LAST_RESORT: &str = "Literata"; // Not UI text: a font family.

struct Fonts {
    system: FontSystem,
    glyphs: SwashCache,
    scratch: ShapeBuffer,
    added: HashSet<usize>,
    fallbacks: &'static [&'static str],
    generation: u64,
}

static FONTS: LazyLock<Mutex<Fonts>> = LazyLock::new(|| {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    Mutex::new(Fonts::new(db))
});

pub struct Face {
    family: String,
    weight: Weight,
    style: Style,
    stretch: Stretch,
    size: f32,
}

impl Fonts {
    fn new(mut db: fontdb::Database) -> Fonts {
        let shadowed: Vec<fontdb::ID> = db
            .faces()
            .filter(|face| {
                face.families
                    .iter()
                    .any(|(family, _)| crate::fonts::FAMILIES.contains(&family.as_str()))
            })
            .map(|face| face.id)
            .collect();
        for id in shadowed {
            db.remove_face(id);
        }
        for data in crate::fonts::FONTS
            .iter()
            .chain(&crate::fonts::SCRIPT_NAMES)
        {
            db.load_font_source(fontdb::Source::Binary(Arc::new(*data)));
        }
        Fonts {
            system: FontSystem::new_with_locale_and_db("en-US".into(), db),
            glyphs: SwashCache::new(),
            scratch: ShapeBuffer::default(),
            added: HashSet::new(),
            fallbacks: &[],
            generation: 0,
        }
    }

    fn update(&mut self) {
        let mut changed = false;
        let faces = languages::fonts::script_faces();
        for face in crate::fonts::added_faces().into_iter().chain(faces) {
            if self.added.insert(Arc::as_ptr(&face) as usize) {
                self.system
                    .db_mut()
                    .load_font_source(fontdb::Source::Binary(face));
                changed = true;
            }
        }
        let generation = languages::fonts::generation();
        if self.generation != generation
            && let Some((families, locale)) = languages::fonts::common_fallbacks()
        {
            self.fallbacks = gpui::set_font_fallbacks(&mut self.system, &families, locale);
            self.generation = generation;
            changed = true;
        }
        if changed {
            gpui::fill_fallback_faces(self.system.db_mut(), self.fallbacks);
        }
    }

    fn resolve(&self, family: &str, font: FragmentFont, size: f32) -> Option<Face> {
        let db = self.system.db();
        let query = |name: &str, weight: Weight, style: Style| {
            db.query(&fontdb::Query {
                families: &[Family::Name(name)],
                weight,
                stretch: Stretch::Normal,
                style,
            })
        };
        let wanted = if font.monospace { MONOSPACE } else { family };
        let weight = if font.bold {
            Weight::BOLD
        } else if font.medium {
            Weight::MEDIUM
        } else {
            Weight::NORMAL
        };
        let style = if font.italic {
            Style::Italic
        } else {
            Style::Normal
        };
        let id = query(wanted, weight, style)
            .or_else(|| {
                let fallback =
                    crate::reader::canvas::MONOSPACE_FALLBACK.filter(|_| font.monospace)?;
                query(fallback, weight, style)
            })
            .or_else(|| {
                GPUI_FALLBACKS
                    .into_iter()
                    .chain([LAST_RESORT])
                    .find_map(|name| query(name, Weight::NORMAL, Style::Normal))
            })?;
        let face = db.face(id)?;
        Some(Face {
            family: face.families.first()?.0.clone(),
            weight: face.weight,
            style: face.style,
            stretch: face.stretch,
            size,
        })
    }

    fn line(&mut self, text: &str, face: &Face) -> cosmic_text::LayoutLine {
        let attrs = Attrs::new()
            .family(Family::Name(&face.family))
            .weight(face.weight)
            .style(face.style)
            .stretch(face.stretch);
        let shaped = ryn_render3d::shape_line(&mut self.system, &attrs, text);
        let mut lines = Vec::with_capacity(1);
        shaped.layout_to_buffer(
            &mut self.scratch,
            face.size,
            None,
            Wrap::None,
            None,
            &mut lines,
            None,
        );
        lines.swap_remove(0)
    }
}

fn components(color: Hsla) -> [f32; 4] {
    let c = color.to_rgb();
    [c.r, c.g, c.b, c.a].map(|v| v.clamp(0.0, 1.0))
}

fn paint_of(color: Hsla) -> Paint<'static> {
    let [r, g, b, a] = components(color);
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba(r, g, b, a).unwrap_or(Color::BLACK));
    paint.anti_alias = true;
    paint
}

pub fn image(picture: &Picture) -> Pixmap {
    let mut pixels = picture.pixels.to_vec();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let a = pixel[3] as u32;
        for c in &mut pixel[..3] {
            *c = ((*c as u32 * a + 127) / 255) as u8;
        }
    }
    IntSize::from_wh(picture.width as u32, picture.height as u32)
        .and_then(|size| Pixmap::from_vec(pixels, size))
        .unwrap_or_else(|| Pixmap::new(1, 1).expect("tiny-skia accepts a size of 1 x 1"))
}

fn blend(
    data: &mut [u8],
    width: i32,
    height: i32,
    image: &SwashImage,
    x: i32,
    y: i32,
    color: Hsla,
) {
    let [r, g, b, a] = components(color);
    let placement = image.placement;
    let (pw, ph) = (placement.width as i32, placement.height as i32);
    for row in 0..ph {
        let ty = y - placement.top + row;
        if !(0..height).contains(&ty) {
            continue;
        }
        for col in 0..pw {
            let tx = x + placement.left + col;
            if !(0..width).contains(&tx) {
                continue;
            }
            let at = (row * pw + col) as usize;
            let (inks, coverage) = match image.content {
                SwashContent::Mask => ([r, g, b], image.data[at] as f32 / 255.0),
                SwashContent::SubpixelMask => {
                    let p = &image.data[at * 4..at * 4 + 3];
                    let sum = p[0] as f32 + p[1] as f32 + p[2] as f32;
                    ([r, g, b], sum / (3.0 * 255.0))
                }
                SwashContent::Color => {
                    let p = &image.data[at * 4..at * 4 + 4];
                    // swash gives an outline premultiplied, and a bitmap with straight alpha.
                    let white = match image.source {
                        Source::ColorOutline(_) => p[3].max(1),
                        _ => 255,
                    };
                    let inks = [p[0], p[1], p[2]].map(|c| c as f32 / white as f32);
                    (inks, p[3] as f32 / 255.0)
                }
            };
            let alpha = a * coverage;
            if alpha <= 0.0 {
                continue;
            }
            let i = ((ty * width + tx) * 4) as usize;
            let over = |ink: f32, under: u8| {
                (ink * alpha * 255.0 + under as f32 * (1.0 - alpha)).round() as u8
            };
            let [r, g, b] = inks;
            let under = [data[i], data[i + 1], data[i + 2], data[i + 3]];
            data[i] = over(r, under[0]);
            data[i + 1] = over(g, under[1]);
            data[i + 2] = over(b, under[2]);
            data[i + 3] = over(1.0, under[3]);
        }
    }
}

pub struct Surface {
    pixmap: Pixmap,
    scale: f32,
    side: Side,
}

impl Surface {
    fn transform(&self) -> Transform {
        Transform::from_scale(self.scale, self.scale)
    }
}

impl Canvas for Surface {
    type Font = Face;

    fn new(scale: f32, mirror: Option<f32>, width: usize, height: usize) -> Self {
        Surface {
            pixmap: Pixmap::new(width as u32, height as u32)
                .expect("each painter gives at least 1 x 1 pixels, and a page fits a window"),
            scale,
            side: if mirror.is_some() {
                Side::Back
            } else {
                Side::Front
            },
        }
    }

    fn font(&mut self, family: &str, font: FragmentFont, size: f32) -> Option<Face> {
        let mut fonts = FONTS.lock();
        fonts.update();
        fonts.resolve(family, font, size)
    }

    fn fill(&mut self, color: Hsla, x: f32, y: f32, w: f32, h: f32) {
        let Some(rect) = Rect::from_xywh(x, y, w, h) else {
            return;
        };
        let transform = self.transform();
        self.pixmap
            .fill_rect(rect, &paint_of(color), transform, None);
    }

    fn stroke(&mut self, color: Hsla, width: f64, path: &[PathStep]) {
        let Some(path) = skia_path(path, false) else {
            return;
        };
        let stroke = Stroke {
            width: width as f32,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        let transform = self.transform();
        self.pixmap
            .stroke_path(&path, &paint_of(color), &stroke, transform, None);
    }

    fn fill_path(&mut self, color: Hsla, path: &[PathStep]) {
        let Some(path) = skia_path(path, true) else {
            return;
        };
        let transform = self.transform();
        self.pixmap
            .fill_path(&path, &paint_of(color), FillRule::Winding, transform, None);
    }

    fn text(
        &mut self,
        text: &str,
        font: &Face,
        color: Hsla,
        (x, y): (f32, f32),
        gaps: &[(usize, f32)],
    ) {
        let mut fonts = FONTS.lock();
        let line = fonts.line(text, font);
        let (width, height) = (self.pixmap.width() as i32, self.pixmap.height() as i32);
        let data = self.pixmap.data_mut();
        let Fonts { system, glyphs, .. } = &mut *fonts;
        for glyph in &line.glyphs {
            let x = x + Spacing::before(gaps, glyph.start);
            let physical = glyph.physical((x * self.scale, y * self.scale), self.scale);
            if let Some(image) = glyphs.get_image(system, physical.cache_key) {
                blend(data, width, height, image, physical.x, physical.y, color);
            }
        }
    }

    fn bounds(&mut self, text: &str, font: &Face) -> LineBounds {
        let line = FONTS.lock().line(text, font);
        LineBounds {
            width: line.w,
            ascent: line.max_ascent,
            descent: line.max_descent,
        }
    }

    fn image(&mut self, image: &Pixmap, x: f32, y: f32, w: f32, h: f32, alpha: Option<f32>) {
        let (iw, ih) = (image.width() as f32, image.height() as f32);
        let transform = self
            .transform()
            .pre_translate(x, y)
            .pre_scale(w / iw, h / ih);
        let paint = PixmapPaint {
            opacity: alpha.unwrap_or(1.0),
            quality: FilterQuality::Bilinear,
            ..PixmapPaint::default()
        };
        self.pixmap
            .draw_pixmap(0, 0, image.as_ref(), &paint, transform, None);
    }

    fn into_bytes(self) -> Vec<u8> {
        let mut bytes = self.into_rgba();
        for pixel in bytes.as_chunks_mut::<4>().0 {
            let [r, g, b, a] = *pixel;
            *pixel = [b, g, r, a];
        }
        bytes
    }

    fn into_rgba(self) -> Vec<u8> {
        let width = self.pixmap.width() as usize;
        let mirror = self.side == Side::Back;
        let mut bytes = self.pixmap.take();
        if mirror {
            for row in bytes.chunks_exact_mut(width * 4) {
                row.as_chunks_mut::<4>().0.reverse();
            }
        }
        bytes
    }
}

fn skia_path(steps: &[PathStep], close: bool) -> Option<tiny_skia::Path> {
    let mut builder = PathBuilder::new();
    for step in steps {
        match *step {
            PathStep::Move(x, y) => builder.move_to(x as f32, y as f32),
            PathStep::Line(x, y) => builder.line_to(x as f32, y as f32),
            PathStep::Quad(cx, cy, x, y) => {
                builder.quad_to(cx as f32, cy as f32, x as f32, y as f32)
            }
            PathStep::Cubic(ax, ay, bx, by, x, y) => builder.cubic_to(
                ax as f32, ay as f32, bx as f32, by as f32, x as f32, y as f32,
            ),
            PathStep::Close => builder.close(),
        }
    }
    if close {
        builder.close();
    }
    builder.finish()
}

#[cfg(test)]
#[path = "linux_tests.rs"]
mod tests;
