use image::{ImageBuffer, Rgba, RgbaImage};
use resvg::{tiny_skia, usvg};

use crate::svg::CANVAS;

/// The drop shadow of the macOS icon grid under the body: its opacity, its offset down,
/// and its blur (the standard deviation), on the 1024 grid.
pub const SHADOW_OPACITY: f64 = 0.3;
pub const SHADOW_OFFSET: f64 = 10.0;
pub const SHADOW_BLUR: f64 = 10.0;

pub fn render_size(svg: &str, width: u32, height: u32) -> Result<RgbaImage, String> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).map_err(|e| e.to_string())?;
    let size = tree.size();
    let mut pixmap = tiny_skia::Pixmap::new(width, height).ok_or("an empty image")?;
    let transform = tiny_skia::Transform::from_scale(
        width as f32 / size.width(),
        height as f32 / size.height(),
    );
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    let mut image = RgbaImage::new(width, height);
    for (pixel, out) in pixmap.pixels().iter().zip(image.pixels_mut()) {
        let c = pixel.demultiply();
        *out = Rgba([c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Ok(image)
}

pub fn render(svg: &str, size: u32) -> Result<RgbaImage, String> {
    render_size(svg, size, size)
}

pub fn render_width(svg: &str, width: u32) -> Result<RgbaImage, String> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).map_err(|e| e.to_string())?;
    let size = tree.size();
    let height = (f64::from(width) * f64::from(size.height()) / f64::from(size.width())).round();
    render_size(svg, width, height as u32)
}

/// A Gaussian blur of one channel, with the standard deviation `sigma` in pixels.
pub fn blur(values: &[f64], width: usize, height: usize, sigma: f64) -> Vec<f64> {
    if sigma <= 0.0 {
        return values.to_vec();
    }
    let radius = (3.0 * sigma).ceil() as isize;
    let kernel: Vec<f64> = (-radius..=radius)
        .map(|i| (-(i * i) as f64 / (2.0 * sigma * sigma)).exp())
        .collect();
    let total: f64 = kernel.iter().sum();
    let kernel: Vec<f64> = kernel.iter().map(|k| k / total).collect();
    let pass = |src: &[f64], horizontal: bool| -> Vec<f64> {
        let mut out = vec![0.0; src.len()];
        for y in 0..height {
            for x in 0..width {
                let mut sum = 0.0;
                for (k, w) in kernel.iter().enumerate() {
                    let d = k as isize - radius;
                    let (sx, sy) = if horizontal {
                        (x as isize + d, y as isize)
                    } else {
                        (x as isize, y as isize + d)
                    };
                    if sx >= 0 && sy >= 0 && (sx as usize) < width && (sy as usize) < height {
                        sum += w * src[sy as usize * width + sx as usize];
                    }
                }
                out[y * width + x] = sum;
            }
        }
        out
    };
    pass(&pass(values, true), false)
}

/// `image` over the macOS drop shadow: the alpha of the body at `SHADOW_OPACITY`,
/// blurred, in black, moved down.
pub fn with_shadow(image: &RgbaImage) -> RgbaImage {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let k = image.width() as f64 / f64::from(CANVAS);
    let mask: Vec<f64> = image
        .pixels()
        .map(|p| (f64::from(p[3]) * SHADOW_OPACITY).floor())
        .collect();
    let blurred = blur(&mask, w, h, SHADOW_BLUR * k);
    let offset = (SHADOW_OFFSET * k).round() as usize;
    ImageBuffer::from_fn(image.width(), image.height(), |x, y| {
        let (x, y) = (x as usize, y as usize);
        let shadow = if y >= offset {
            blurred[(y - offset) * w + x].round().clamp(0.0, 255.0) / 255.0
        } else {
            0.0
        };
        let top = image.get_pixel(x as u32, y as u32);
        over(top, shadow)
    })
}

fn over(top: &Rgba<u8>, shadow: f64) -> Rgba<u8> {
    let a = f64::from(top[3]) / 255.0;
    let out_a = a + shadow * (1.0 - a);
    if out_a <= 0.0 {
        return Rgba([0, 0, 0, 0]);
    }
    let channel = |c: u8| -> u8 { ((f64::from(c) * a) / out_a).round().clamp(0.0, 255.0) as u8 };
    Rgba([
        channel(top[0]),
        channel(top[1]),
        channel(top[2]),
        (out_a * 255.0).round() as u8,
    ])
}

pub fn png(image: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// `image` as a JPEG of `quality` (1 to 100), without its alpha channel.
pub fn jpeg(image: &RgbaImage, quality: u8) -> Result<Vec<u8>, String> {
    let rgb = image::DynamicImage::ImageRgba8(image.clone()).into_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality)
        .write_image(
            rgb.as_raw(),
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// `image` in the middle of a transparent image of `width` × `height`.
pub fn padded(image: &RgbaImage, width: u32, height: u32) -> RgbaImage {
    let mut out = RgbaImage::new(width, height);
    let x = i64::from(width.saturating_sub(image.width()) / 2);
    let y = i64::from(height.saturating_sub(image.height()) / 2);
    image::imageops::overlay(&mut out, image, x, y);
    out
}

/// An `.ico` with one PNG image of `image` for each of `sizes`, each resized from it.
pub fn ico(image: &RgbaImage, sizes: &[u32]) -> Result<Vec<u8>, String> {
    let pngs: Vec<(u32, Vec<u8>)> = sizes
        .iter()
        .map(|&s| {
            let small = image::imageops::resize(image, s, s, image::imageops::FilterType::Lanczos3);
            png(&small).map(|p| (s, p))
        })
        .collect::<Result<_, _>>()?;
    let frames: Vec<image::codecs::ico::IcoFrame> = pngs
        .iter()
        .map(|(s, p)| {
            image::codecs::ico::IcoFrame::with_encoded(p, *s, *s, image::ExtendedColorType::Rgba8)
        })
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    image::codecs::ico::IcoEncoder::new(&mut out)
        .encode_images(&frames)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

use image::ImageEncoder;

#[cfg(test)]
#[path = "raster_tests.rs"]
mod tests;
