//! The stack of covers of the row "Your 2026 in books" (`.yr .stk`, `LibraryYearRow.dc.html`): the
//! covers of the books finished last in the year, fanned, the latest in front
//! (`ReviewTeaser::covers`). `LibraryYearRowStates.dc.html` shows the stack of 3, 2, and 1 books, a
//! blank cover, and the gift mark of a year without a finished book.
//!
//! GPUI turns only SVG pictures. This module paints the turned covers and their shadows
//! (`--sh-cover`) into one picture in software, at the scale of the window, off the UI
//! thread (a GPUI asset, [`StackLoader`]), and GPUI draws that picture as it is. A book
//! without a cover image shows the blank cover (`--cover-blank`), without its title: the
//! title does not fit at this size.

use std::f32::consts::FRAC_1_SQRT_2;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{App, Asset, ImageCacheError, ImageSource, RenderImage, Window};
use image::RgbaImage;
use image::imageops::FilterType;

use crate::theme::{Rgba, Theme};

/// The side of the place of the stack, in pixels of the window.
pub const STACK: f32 = 40.0;
/// The room of the picture around the place of the stack, for the shadows and the corners
/// of the turned covers.
pub const PAD: f32 = 16.0;
/// The size of a cover in the stack.
pub const COVER_W: f32 = 24.0;
pub const COVER_H: f32 = 34.0;
/// The radius of the corners of a cover.
pub const COVER_RADIUS: f32 = 3.0;

/// The place of one cover: its left edge in the stack and its turn, clockwise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot {
    pub left: f32,
    pub degrees: f32,
}

/// The places of `count` covers from the back to the front. Three covers stand 8 px apart,
/// turned -10°, 0°, and 9°. Two covers take the two front places, moved 4 px to the left to
/// stay in the middle. One cover stands upright in the middle.
pub fn slots(count: usize) -> &'static [Slot] {
    const THREE: [Slot; 3] = [
        Slot {
            left: 0.0,
            degrees: -10.0,
        },
        Slot {
            left: 8.0,
            degrees: 0.0,
        },
        Slot {
            left: 16.0,
            degrees: 9.0,
        },
    ];
    const TWO: [Slot; 2] = [
        Slot {
            left: 4.0,
            degrees: 0.0,
        },
        Slot {
            left: 12.0,
            degrees: 9.0,
        },
    ];
    const ONE: [Slot; 1] = [Slot {
        left: 8.0,
        degrees: 0.0,
    }];
    match count {
        0 => &[],
        1 => &ONE,
        2 => &TWO,
        _ => &THREE,
    }
}

/// One layer of `--sh-cover`, in the frame of the cover: it turns with the cover, as a CSS
/// shadow turns with its element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StackShadow {
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Rgba,
}

impl Hash for StackShadow {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.y.to_bits().hash(state);
        self.blur.to_bits().hash(state);
        self.spread.to_bits().hash(state);
        self.color.hash(state);
    }
}

/// The colors of the stack: the blank cover (`--cover-blank`) and the shadow of a cover.
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct StackLook {
    pub blank: Rgba,
    pub shadows: Vec<StackShadow>,
}

impl StackLook {
    pub fn of(t: &Theme) -> StackLook {
        StackLook {
            blank: t.colors.cover_blank,
            shadows: t
                .shadow
                .cover
                .iter()
                .map(|s| StackShadow {
                    y: s.y,
                    blur: s.blur,
                    spread: s.spread,
                    color: s.color,
                })
                .collect(),
        }
    }
}

/// The side of the picture of the stack, in pixels of the window.
pub fn picture_side() -> f32 {
    STACK + 2.0 * PAD
}

/// Paints the stack: `covers` from the back to the front, each a picture of the cover or
/// `None` for the blank cover. The picture is [`picture_side`] pixels of the window wide
/// and high at `scale` device pixels for each, with straight alpha. The place of the stack
/// starts [`PAD`] pixels from its top left corner.
pub fn paint(covers: &[Option<&RgbaImage>], look: &StackLook, scale: f32) -> RgbaImage {
    let scale = scale.max(0.5);
    let side = (picture_side() * scale).round().max(1.0) as u32;
    let slots = slots(covers.len());
    let tw = (COVER_W * scale).ceil().max(1.0) as u32;
    let th = (COVER_H * scale).ceil().max(1.0) as u32;
    let fitted: Vec<Option<RgbaImage>> = covers
        .iter()
        .take(slots.len())
        .map(|c| c.map(|p| fill(p, tw, th)))
        .collect();
    let blank = unpack(look.blank);
    // Premultiplied colors, 0 to 1.
    let mut canvas = vec![[0.0f32; 4]; (side * side) as usize];
    for (slot, picture) in slots.iter().zip(&fitted) {
        let (sin, cos) = slot.degrees.to_radians().sin_cos();
        let (cx, cy) = (slot.left + COVER_W / 2.0, STACK - COVER_H / 2.0);
        for py in 0..side {
            for px in 0..side {
                let x = (px as f32 + 0.5) / scale - PAD - cx;
                let y = (py as f32 + 0.5) / scale - PAD - cy;
                // The point in the frame of the cover: the turn undone.
                let u = x * cos + y * sin;
                let v = -x * sin + y * cos;
                let dst = &mut canvas[(py * side + px) as usize];
                for shadow in &look.shadows {
                    let a = shadow_alpha(shadow, u, v, scale);
                    if a > 0.0 {
                        let c = unpack(shadow.color);
                        over(dst, [c[0], c[1], c[2]], c[3] * a);
                    }
                }
                let coverage = cover_coverage(u, v, scale);
                if coverage > 0.0 {
                    let color = match picture {
                        Some(p) => {
                            sample(p, (u + COVER_W / 2.0) * scale, (v + COVER_H / 2.0) * scale)
                        }
                        None => blank,
                    };
                    over(dst, [color[0], color[1], color[2]], color[3] * coverage);
                }
            }
        }
    }
    let mut out = RgbaImage::new(side, side);
    for (pixel, c) in out.pixels_mut().zip(&canvas) {
        let a = c[3].clamp(0.0, 1.0);
        let straight = |v: f32| {
            if a > 0.0 {
                ((v / a).clamp(0.0, 1.0) * 255.0).round() as u8
            } else {
                0
            }
        };
        pixel.0 = [
            straight(c[0]),
            straight(c[1]),
            straight(c[2]),
            (a * 255.0).round() as u8,
        ];
    }
    out
}

/// A cover as `object-fit: cover`: the middle of the picture in the shape of a cover,
/// scaled to `w` x `h`.
fn fill(picture: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let (pw, ph) = picture.dimensions();
    if pw == 0 || ph == 0 {
        return RgbaImage::new(w, h);
    }
    let want = w as f32 / h as f32;
    let (cw, ch) = if pw as f32 / ph as f32 > want {
        (((ph as f32 * want).round() as u32).clamp(1, pw), ph)
    } else {
        (pw, ((pw as f32 / want).round() as u32).clamp(1, ph))
    };
    let crop = image::imageops::crop_imm(picture, (pw - cw) / 2, (ph - ch) / 2, cw, ch);
    image::imageops::resize(&*crop, w, h, FilterType::Triangle)
}

/// The share of a device pixel that the rounded cover covers, at the point `(u, v)` of the
/// frame of the cover.
fn cover_coverage(u: f32, v: f32, scale: f32) -> f32 {
    let r = COVER_RADIUS;
    let qx = u.abs() - (COVER_W / 2.0 - r);
    let qy = v.abs() - (COVER_H / 2.0 - r);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let distance = outside + qx.max(qy).min(0.0) - r;
    (0.5 - distance * scale).clamp(0.0, 1.0)
}

/// The alpha of one shadow layer at `(u, v)`: a box blurred with a Gaussian of half the
/// blur radius, as a browser draws `box-shadow`. The box is shadowed only outside the
/// cover, but the cover hides the inside anyway.
fn shadow_alpha(shadow: &StackShadow, u: f32, v: f32, scale: f32) -> f32 {
    let hw = COVER_W / 2.0 + shadow.spread;
    let hh = COVER_H / 2.0 + shadow.spread;
    if hw <= 0.0 || hh <= 0.0 {
        return 0.0;
    }
    let v = v - shadow.y;
    let sigma = shadow.blur / 2.0;
    if sigma <= 0.0 {
        let edge = (u.abs() - hw).max(v.abs() - hh);
        return (0.5 - edge * scale).clamp(0.0, 1.0);
    }
    let k = FRAC_1_SQRT_2 / sigma;
    let along = |p: f32, h: f32| 0.5 * (erf((p + h) * k) - erf((p - h) * k));
    along(u, hw) * along(v, hh)
}

/// The error function (Abramowitz and Stegun 7.1.26, an error under 1.5e-7).
fn erf(x: f32) -> f32 {
    let sign = x.signum();
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let poly = t
        * (0.254_829_6
            + t * (-0.284_496_74 + t * (1.421_413_7 + t * (-1.453_152_1 + t * 1.061_405_4))));
    sign * (1.0 - poly * (-x * x).exp())
}

/// Bilinear sample at `(x, y)` in pixels of `p`, with straight alpha, 0 to 1.
fn sample(p: &RgbaImage, x: f32, y: f32) -> [f32; 4] {
    let (w, h) = p.dimensions();
    let fx = (x - 0.5).clamp(0.0, (w - 1) as f32);
    let fy = (y - 0.5).clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (fx.floor() as u32, fy.floor() as u32);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
    let at = |x: u32, y: u32| p.get_pixel(x, y).0;
    let mut out = [0.0; 4];
    for (i, o) in out.iter_mut().enumerate() {
        let top = at(x0, y0)[i] as f32 * (1.0 - tx) + at(x1, y0)[i] as f32 * tx;
        let bottom = at(x0, y1)[i] as f32 * (1.0 - tx) + at(x1, y1)[i] as f32 * tx;
        *o = (top * (1.0 - ty) + bottom * ty) / 255.0;
    }
    out
}

/// A color `0xRRGGBBAA` as straight RGBA, 0 to 1.
fn unpack(color: Rgba) -> [f32; 4] {
    let b = color.to_be_bytes();
    b.map(|v| v as f32 / 255.0)
}

/// Paints `color` with `alpha` over the premultiplied `dst`.
fn over(dst: &mut [f32; 4], color: [f32; 3], alpha: f32) {
    let a = alpha.clamp(0.0, 1.0);
    for i in 0..3 {
        dst[i] = color[i] * a + dst[i] * (1.0 - a);
    }
    dst[3] = a + dst[3] * (1.0 - a);
}

/// What GPUI loads for the picture of a stack: the covers from the back to the front, the
/// look of the theme, and the scale of the window in thousandths.
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct StackSource {
    pub covers: Vec<Option<PathBuf>>,
    pub look: StackLook,
    pub scale_milli: u32,
}

/// The loader of the picture of a stack. GPUI runs it off the UI thread and keeps the
/// picture: one picture for each set of covers, theme, and scale of a season.
pub enum StackLoader {}

impl Asset for StackLoader {
    type Source = StackSource;
    type Output = Arc<RenderImage>;

    fn load(
        source: Self::Source,
        _cx: &mut App,
    ) -> impl std::future::Future<Output = Self::Output> + Send + 'static {
        // The future owns its source: it outlives the borrow of `App`.
        let StackSource {
            covers,
            look,
            scale_milli,
        } = source;
        async move {
            // A cover that does not open shows as the blank cover.
            let pictures: Vec<Option<RgbaImage>> = covers
                .iter()
                .map(|path| {
                    // The format by the bytes, as GPUI reads the covers of the library.
                    let reader = image::ImageReader::open(path.as_ref()?).ok()?;
                    let picture = reader.with_guessed_format().ok()?.decode().ok()?;
                    Some(picture.into_rgba8())
                })
                .collect();
            let refs: Vec<Option<&RgbaImage>> = pictures.iter().map(Option::as_ref).collect();
            let mut picture = paint(&refs, &look, scale_milli as f32 / 1000.0);
            // GPUI draws BGRA.
            for pixel in picture.pixels_mut() {
                pixel.0.swap(0, 2);
            }
            Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(
                picture
            )]))
        }
    }
}

/// The source of the `img` of a stack: the picture at the scale of the window it draws in.
pub fn stack_image(covers: Vec<Option<PathBuf>>, look: StackLook) -> ImageSource {
    ImageSource::Custom(Arc::new(
        move |window: &mut Window,
              cx: &mut App|
              -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
            let source = StackSource {
                covers: covers.clone(),
                look: look.clone(),
                scale_milli: (window.scale_factor() * 1000.0).round() as u32,
            };
            window.use_asset::<StackLoader>(&source, cx).map(Ok)
        },
    ))
}

#[cfg(test)]
#[path = "cover_stack_tests.rs"]
mod tests;
