//! The page painter of macOS: Core Text and Core Graphics, the engines that GPUI draws
//! with on macOS.

use std::cell::RefCell;
use std::collections::HashMap;

use core_foundation::attributed_string::CFMutableAttributedString;
use core_foundation::base::{CFRange, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use core_graphics::base::{kCGBitmapByteOrder32Little, kCGImageAlphaPremultipliedFirst};
use core_graphics::color_space::CGColorSpace;
use core_graphics::context::{CGContext, CGLineCap, CGLineJoin};
use core_graphics::data_provider::CGDataProvider;
use core_graphics::geometry::{CGAffineTransform, CGPoint, CGRect, CGSize};
use core_graphics::image::CGImage;
use core_text::font::CTFont;
use core_text::font_descriptor::{kCTFontBoldTrait, kCTFontItalicTrait};
use core_text::line::CTLine;
use core_text::string_attributes::{
    kCTFontAttributeName, kCTForegroundColorFromContextAttributeName, kCTKernAttributeName,
    kCTLigatureAttributeName,
};
use gpui::Hsla;
use ryn_view::reader::layout::FragmentFont;

use super::{Canvas, LineBounds, PathStep, Picture};

pub type Image = CGImage;

fn rgba(color: Hsla) -> (f64, f64, f64, f64) {
    let c = color.to_rgb();
    (c.r as f64, c.g as f64, c.b as f64, c.a as f64)
}

type FontKey = (FragmentFont, u32);

thread_local! {
    static FONTS: RefCell<HashMap<(String, FontKey), CTFont>> = RefCell::new(HashMap::new());
}

fn ct_font(family: &str, font: FragmentFont, size: f32) -> Option<CTFont> {
    let key = (family.to_owned(), (font, size.to_bits()));
    FONTS.with(|fonts| {
        if let Some(found) = fonts.borrow().get(&key) {
            return Some(found.clone());
        }
        let name = if font.monospace { "Menlo" } else { family }; // Not UI text: a font family.
        let base = core_text::font::new_from_name(name, size as f64).ok()?;
        // Core Text has no symbolic trait for the weight 500: a medium run takes the face
        // `<family>-Medium` where the family has one (`Literata-Medium`), else the regular
        // face. A name that Core Text does not know gives a face of another family.
        let base = if font.medium {
            let medium = format!("{name}-Medium"); // Not UI text: a font name.
            core_text::font::new_from_name(&medium, size as f64)
                .ok()
                .filter(|face| face.family_name() == base.family_name())
                .unwrap_or(base)
        } else {
            base
        };
        let mut traits = 0;
        if font.bold {
            traits |= kCTFontBoldTrait;
        }
        if font.italic {
            traits |= kCTFontItalicTrait;
        }
        let made = if traits == 0 {
            base
        } else {
            base.clone_with_symbolic_traits(traits, traits)
                .unwrap_or(base)
        };
        fonts.borrow_mut().insert(key, made.clone());
        Some(made)
    })
}

/// A `CGImage` of the pixels of a picture. The image shares the pixels.
pub fn image(picture: &Picture) -> CGImage {
    let provider = CGDataProvider::from_buffer(picture.pixels.clone());
    CGImage::new(
        picture.width,
        picture.height,
        8,
        32,
        picture.width * 4,
        &CGColorSpace::create_device_rgb(),
        core_graphics::base::kCGImageAlphaLast,
        &provider,
        true,
        core_graphics::base::kCGRenderingIntentDefault,
    )
}

/// A line of text in one font, ready to draw. Each of `gaps` puts its extra space after
/// the last UTF-16 unit of a letter, and the line then has no ligatures.
fn ct_line(text: &str, font: &CTFont, gaps: &[(usize, f32)]) -> CTLine {
    let mut string = CFMutableAttributedString::new();
    string.replace_str(&CFString::new(text), CFRange::init(0, 0));
    let range = CFRange::init(0, string.char_len());
    unsafe {
        string.set_attribute(range, kCTFontAttributeName, font);
        string.set_attribute(
            range,
            kCTForegroundColorFromContextAttributeName,
            &CFBoolean::true_value(),
        );
        if !gaps.is_empty() {
            string.set_attribute(range, kCTLigatureAttributeName, &CFNumber::from(0i32));
        }
        for (end, gap) in gaps {
            let units = text[..*end].encode_utf16().count() as isize;
            let last = CFRange::init(units - 1, 1);
            string.set_attribute(last, kCTKernAttributeName, &CFNumber::from(*gap as f64));
        }
    }
    CTLine::new_with_attributed_string(string.as_concrete_TypeRef())
}

/// A bitmap context in GPUI's byte order, in logical pixels with y down.
pub struct Surface(CGContext);

impl Canvas for Surface {
    type Font = CTFont;

    fn new(scale: f32, mirror: Option<f32>, width: usize, height: usize) -> Self {
        let ctx = CGContext::create_bitmap_context(
            None,
            width,
            height,
            8,
            width * 4,
            &CGColorSpace::create_device_rgb(),
            kCGImageAlphaPremultipliedFirst | kCGBitmapByteOrder32Little,
        );
        ctx.set_allows_antialiasing(true);
        ctx.set_should_antialias(true);
        ctx.set_allows_font_subpixel_positioning(true);
        ctx.set_should_subpixel_position_fonts(true);
        ctx.set_allows_font_subpixel_quantization(false);
        ctx.set_should_subpixel_quantize_fonts(false);
        ctx.set_should_smooth_fonts(false);
        // Logical pixels, with y down from the top of the page.
        ctx.translate(0.0, height as f64);
        ctx.scale(scale as f64, -(scale as f64));
        if let Some(page_width) = mirror {
            ctx.translate(page_width as f64, 0.0);
            ctx.scale(-1.0, 1.0);
        }
        // Text draws upright in a y-down space.
        ctx.set_text_matrix(&CGAffineTransform {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: -1.0,
            tx: 0.0,
            ty: 0.0,
        });
        Surface(ctx)
    }

    fn font(&mut self, family: &str, font: FragmentFont, size: f32) -> Option<CTFont> {
        ct_font(family, font, size)
    }

    fn fill(&mut self, color: Hsla, x: f32, y: f32, w: f32, h: f32) {
        let (r, g, b, a) = rgba(color);
        self.0.set_rgb_fill_color(r, g, b, a);
        self.0.fill_rect(CGRect::new(
            &CGPoint::new(x as f64, y as f64),
            &CGSize::new(w as f64, h as f64),
        ));
    }

    fn stroke(&mut self, color: Hsla, width: f64, path: &[PathStep]) {
        let ctx = &self.0;
        let (r, g, b, a) = rgba(color);
        ctx.set_rgb_stroke_color(r, g, b, a);
        ctx.set_line_width(width);
        ctx.set_line_cap(CGLineCap::CGLineCapRound);
        ctx.set_line_join(CGLineJoin::CGLineJoinRound);
        ctx.begin_path();
        for step in path {
            match *step {
                PathStep::Move(x, y) => ctx.move_to_point(x, y),
                PathStep::Line(x, y) => ctx.add_line_to_point(x, y),
                PathStep::Quad(cx, cy, x, y) => ctx.add_quad_curve_to_point(cx, cy, x, y),
                PathStep::Cubic(ax, ay, bx, by, x, y) => {
                    ctx.add_curve_to_point(ax, ay, bx, by, x, y)
                }
                PathStep::Close => ctx.close_path(),
            }
        }
        ctx.stroke_path();
    }

    fn fill_path(&mut self, color: Hsla, path: &[PathStep]) {
        let ctx = &self.0;
        let (r, g, b, a) = rgba(color);
        ctx.set_rgb_fill_color(r, g, b, a);
        ctx.begin_path();
        for step in path {
            match *step {
                PathStep::Move(x, y) => ctx.move_to_point(x, y),
                PathStep::Line(x, y) => ctx.add_line_to_point(x, y),
                PathStep::Quad(cx, cy, x, y) => ctx.add_quad_curve_to_point(cx, cy, x, y),
                PathStep::Cubic(ax, ay, bx, by, x, y) => {
                    ctx.add_curve_to_point(ax, ay, bx, by, x, y)
                }
                PathStep::Close => ctx.close_path(),
            }
        }
        ctx.close_path();
        ctx.fill_path();
    }

    fn text(
        &mut self,
        text: &str,
        font: &CTFont,
        color: Hsla,
        (x, y): (f32, f32),
        gaps: &[(usize, f32)],
    ) {
        let (r, g, b, a) = rgba(color);
        self.0.set_rgb_fill_color(r, g, b, a);
        self.0.set_text_position(x as f64, y as f64);
        ct_line(text, font, gaps).draw(&self.0);
    }

    fn bounds(&mut self, text: &str, font: &CTFont) -> LineBounds {
        let bounds = ct_line(text, font, &[]).get_typographic_bounds();
        LineBounds {
            width: bounds.width as f32,
            ascent: bounds.ascent as f32,
            descent: bounds.descent as f32,
        }
    }

    fn image(&mut self, image: &CGImage, x: f32, y: f32, w: f32, h: f32, alpha: Option<f32>) {
        let ctx = &self.0;
        ctx.save();
        if let Some(alpha) = alpha {
            ctx.set_alpha(alpha as f64);
        }
        // Images draw upright in a y-up space.
        ctx.translate(x as f64, (y + h) as f64);
        ctx.scale(1.0, -1.0);
        ctx.draw_image(
            CGRect::new(&CGPoint::new(0.0, 0.0), &CGSize::new(w as f64, h as f64)),
            image,
        );
        ctx.restore();
    }

    fn into_bytes(mut self) -> Vec<u8> {
        self.0.data().to_vec()
    }
}
