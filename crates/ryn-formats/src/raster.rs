//! The `image` crate inflates the colour profile (`iCCP`) of a PNG and keeps each text chunk, also
//! for the size alone: a PNG of 0.5 MB took 500 MB. So the header is read here, and a PNG decodes
//! with the `png` crate.

use std::io::Cursor;
use std::path::Path;

use image::imageops::FilterType;
use image::metadata::Orientation;
use image::{
    DynamicImage, GrayAlphaImage, GrayImage, ImageDecoder, ImageFormat, RgbImage, RgbaImage,
};

use ryn_parse::bytes::{be_u32, le_u32};

use crate::MAX_COVER_PIXELS;
use crate::comic::{DecodeCost, decode_cost, image_size, is_animated, png_bytes_per_pixel};
use crate::image_end::{ImageEnd, image_end};
use crate::meta::MAX_DECODED_IMAGE_BYTES;

/// A progressive JPEG keeps 2 bytes for each pixel of each component until its last scan, also in a
/// scaled decode. A colour cover of 6 megapixels takes 36 MiB.
pub const MAX_JPEG_COEFFICIENT_BYTES: u64 = 256 * 1024 * 1024;

/// For [`decode_within`]. A PNG of this size inflates in about one second, and only the scaled
/// picture is in memory.
pub const MAX_SCALED_PIXELS: u64 = 256 * 1024 * 1024;

/// The textures of the window on macOS and Windows, and of many graphics cards on Linux, have no
/// larger side.
pub const MAX_WINDOW_SIDE: u32 = if cfg!(test) { 4_096 } else { 16_384 };

/// The smooth filter holds 16 bytes for each pixel between its two passes.
const MAX_SMOOTH_PIXELS: u64 = 24 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
}

impl Header {
    pub fn pixels(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

pub fn format_of(bytes: &[u8]) -> Option<ImageFormat> {
    let tiff: [&[u8]; 4] = [b"II*\0", b"MM\0*", b"II+\0", b"MM\0+"];
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(ImageFormat::Jpeg)
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(ImageFormat::Png)
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some(ImageFormat::Gif)
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        Some(ImageFormat::WebP)
    } else if bytes.starts_with(b"BM") {
        Some(ImageFormat::Bmp)
    } else if tiff.iter().any(|signature| bytes.starts_with(signature)) {
        Some(ImageFormat::Tiff)
    } else {
        None
    }
}

pub fn format_of_name(name: &str) -> Option<ImageFormat> {
    let file = name.rsplit(['/', '\\']).next()?;
    let (_, extension) = file.rsplit_once('.')?;
    match extension.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" | "jpe" | "jfif" => Some(ImageFormat::Jpeg),
        "png" => Some(ImageFormat::Png),
        "gif" => Some(ImageFormat::Gif),
        "webp" => Some(ImageFormat::WebP),
        "bmp" | "dib" => Some(ImageFormat::Bmp),
        "tif" | "tiff" => Some(ImageFormat::Tiff),
        _ => None,
    }
}

pub fn header(bytes: &[u8]) -> Option<Header> {
    let format = format_of(bytes)?;
    let (width, height) = image_size(bytes)?;
    Some(Header {
        format,
        width,
        height,
    })
}

pub fn orientation_and_size(bytes: &[u8]) -> Option<(Orientation, u32, u32)> {
    let header = header(bytes)?;
    let orientation = caught(|| {
        Some(match header.format {
            ImageFormat::Png => png_reader(bytes, MAX_DECODED_IMAGE_BYTES)?
                .info()
                .exif_metadata
                .as_deref()
                .and_then(Orientation::from_exif_chunk),
            // The `image` crate allocates the length that the chunk claims, up to 4 GiB.
            ImageFormat::WebP => webp_exif(bytes).and_then(Orientation::from_exif_chunk),
            format => image::ImageReader::with_format(Cursor::new(bytes), format)
                .into_decoder()
                .ok()?
                .orientation()
                .ok(),
        })
    })?
    .unwrap_or(Orientation::NoTransforms);
    let quarter = matches!(
        orientation,
        Orientation::Rotate90
            | Orientation::Rotate270
            | Orientation::Rotate90FlipH
            | Orientation::Rotate270FlipH
    );
    Some(if quarter {
        (orientation, header.height, header.width)
    } else {
        (orientation, header.width, header.height)
    })
}

fn webp_exif(bytes: &[u8]) -> Option<&[u8]> {
    let mut at = 12usize;
    loop {
        let kind = bytes.get(at..at.checked_add(4)?)?;
        let length = usize::try_from(le_u32(bytes, at + 4)?).ok()?;
        let start = at + 8;
        let end = start.checked_add(length)?;
        if kind == b"EXIF" {
            return bytes.get(start..end);
        }
        at = end.checked_add(length & 1)?;
    }
}

pub fn file_size(path: &Path) -> std::io::Result<Option<(u32, u32)>> {
    let mut file = crate::open_no_wait(path)?;
    if !file.metadata()?.is_file() {
        return Ok(None);
    }
    crate::comic::read_size(&mut file)
}

pub fn extension(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Gif => "gif",
        ImageFormat::WebP => "webp",
        ImageFormat::Bmp => "bmp",
        ImageFormat::Tiff => "tiff",
        _ => "png",
    }
}

/// A TIFF can have 16 bits for each channel. The header of a GIF with a frame outside its logical
/// screen does not bound its decode.
pub fn decoded_bytes(bytes: &[u8]) -> Option<u64> {
    let header = header(bytes)?;
    let per_pixel = match header.format {
        ImageFormat::Png => png_bytes_per_pixel(bytes)?,
        ImageFormat::Tiff => 8,
        ImageFormat::Gif => {
            if decode_cost(bytes) == Some(DecodeCost::FrameOutsideScreen) {
                return Some(u64::MAX);
            }
            4
        }
        _ => 4,
    };
    Some(header.pixels().saturating_mul(per_pixel))
}

/// A BMP of 64 megapixels named `.png` decodes from half a megabyte, and a check of a PNG does not
/// see it. An SVG image has its own check.
pub fn name_fits(name: &str, bytes: &[u8]) -> bool {
    match (format_of(bytes), format_of_name(name)) {
        (Some(format), Some(named)) => format == named,
        _ => true,
    }
}

pub fn book_image_shows(name: &str, bytes: &[u8]) -> bool {
    if !name_fits(name, bytes) {
        return false;
    }
    match decode_cost(bytes) {
        Some(DecodeCost::Bytes(size)) => size <= MAX_DECODED_IMAGE_BYTES,
        Some(DecodeCost::FrameOutsideScreen) => false,
        // An SVG image has its own check.
        None => format_of(bytes).is_none(),
    }
}

/// Text and Exif chunks. The window keeps each one with the image, at about 150 bytes on top of its
/// data.
pub const MAX_KEPT_PNG_CHUNKS: usize = 64;

/// The data of the text and Exif chunks of a PNG, in all.
pub const MAX_KEPT_PNG_BYTES: u64 = 64 * 1024;

/// GPUI's loader decodes with the `image` crate without the limits of the core, and keeps each
/// frame of an animation.
pub fn window_decodes_as_is(bytes: &[u8]) -> bool {
    match format_of(bytes) {
        Some(ImageFormat::Png) => png_keeps_little(bytes),
        Some(ImageFormat::Gif | ImageFormat::WebP) => !is_animated(bytes),
        Some(_) => true,
        None => false,
    }
}

fn png_keeps_little(bytes: &[u8]) -> bool {
    let mut at = 8usize;
    let mut chunks = 0usize;
    let mut kept = 0u64;
    loop {
        let kind = bytes.get(at..).and_then(|rest| rest.get(4..8));
        let (Some(length), Some(kind)) = (be_u32(bytes, at), kind) else {
            break;
        };
        match kind {
            b"iCCP" => return false,
            b"tEXt" | b"zTXt" | b"iTXt" | b"eXIf" => {
                chunks += 1;
                kept = kept.saturating_add(u64::from(length));
                if chunks > MAX_KEPT_PNG_CHUNKS || kept > MAX_KEPT_PNG_BYTES {
                    return false;
                }
            }
            b"IEND" => break,
            _ => {}
        }
        let next = usize::try_from(length)
            .ok()
            .and_then(|length| at.checked_add(12)?.checked_add(length));
        let Some(next) = next else {
            break;
        };
        at = next;
    }
    true
}

fn kept_by_window(kind: &[u8]) -> bool {
    matches!(kind, b"iCCP" | b"tEXt" | b"zTXt" | b"iTXt" | b"eXIf")
}

/// Copies the chunks: a decode and an encode of each page of a comic would slow each turn of a
/// page.
fn png_for_window(bytes: &[u8]) -> Option<Vec<u8>> {
    if format_of(bytes) != Some(ImageFormat::Png) || png_keeps_little(bytes) {
        return None;
    }
    let mut out = bytes.get(..8)?.to_vec();
    let mut at = 8usize;
    loop {
        let rest = bytes.get(at..).unwrap_or_default();
        let (Some(length), Some(kind)) = (be_u32(bytes, at), rest.get(4..8)) else {
            out.extend_from_slice(rest);
            break;
        };
        let whole = usize::try_from(length)
            .ok()
            .and_then(|length| rest.get(..length.checked_add(12)?));
        match whole {
            Some(chunk) if !kept_by_window(kind) => out.extend_from_slice(chunk),
            Some(_) => {}
            None if kept_by_window(kind) => break,
            None => {
                out.extend_from_slice(rest);
                break;
            }
        }
        if kind == b"IEND" {
            break;
        }
        at += whole.map_or(rest.len(), <[u8]>::len);
    }
    Some(out)
}

/// `None`: a picture over [`MAX_WINDOW_SIDE`] that does not decode within `max_pixels`.
pub fn picture_for_window(bytes: Vec<u8>, max_pixels: u64) -> Option<Vec<u8>> {
    match header(&bytes) {
        Some(header) if header.width.max(header.height) > MAX_WINDOW_SIDE => {
            caught(|| scaled_for_window(&bytes, header, max_pixels))
        }
        _ => Some(png_for_window(&bytes).unwrap_or(bytes)),
    }
}

fn scaled_for_window(bytes: &[u8], header: Header, max_pixels: u64) -> Option<Vec<u8>> {
    if header.pixels() > max_pixels {
        return None;
    }
    let scale = f64::from(MAX_WINDOW_SIDE) / f64::from(header.width.max(header.height));
    let side = |side: u32| ((f64::from(side) * scale).round() as u32).clamp(1, MAX_WINDOW_SIDE);
    let (width, height) = (side(header.width), side(header.height));
    let max_bytes = max_pixels.saturating_mul(4);
    let picture = match header.format {
        ImageFormat::Jpeg => match jpeg_scaled(bytes, width, height, max_pixels) {
            Scaled::Image(image) => image,
            Scaled::Refused => return None,
            Scaled::Other => with_image(bytes, ImageFormat::Jpeg, max_bytes)?,
        },
        _ => decode_checked(bytes, header, max_bytes)?,
    };
    let between = u64::from(picture.width()) * u64::from(height);
    let small = if between <= MAX_SMOOTH_PIXELS {
        picture.resize_exact(width, height, FilterType::Triangle)
    } else {
        picture.thumbnail_exact(width, height)
    };
    drop(picture);
    let mut png = Cursor::new(Vec::new());
    small.write_to(&mut png, ImageFormat::Png).ok()?;
    Some(png.into_inner())
}

/// A decoder can panic on a crafted file.
fn caught<T>(decode: impl FnOnce() -> Option<T>) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(decode))
        .ok()
        .flatten()
}

pub fn decode(bytes: &[u8], max_bytes: u64) -> Option<DynamicImage> {
    caught(|| decode_full(bytes, max_bytes))
}

fn decode_full(bytes: &[u8], max_bytes: u64) -> Option<DynamicImage> {
    let header = header(bytes)?;
    if header.pixels() > MAX_COVER_PIXELS || decoded_bytes(bytes)? > max_bytes {
        return None;
    }
    decode_checked(bytes, header, max_bytes)
}

fn decode_checked(bytes: &[u8], header: Header, max_bytes: u64) -> Option<DynamicImage> {
    match header.format {
        ImageFormat::Png => png_full(bytes, max_bytes),
        ImageFormat::Gif => gif_first_frame(bytes).map(DynamicImage::ImageRgba8),
        ImageFormat::Jpeg => {
            let scaled = jpeg_scaled(bytes, header.width, header.height, MAX_COVER_PIXELS);
            match scaled {
                Scaled::Image(image) => Some(image),
                Scaled::Refused => None,
                Scaled::Other => with_image(bytes, ImageFormat::Jpeg, max_bytes),
            }
        }
        format => with_image(bytes, format, max_bytes),
    }
}

pub fn decode_scaled(bytes: &[u8], width: u32, height: u32) -> Option<DynamicImage> {
    caught(
        || match jpeg_scaled(bytes, width, height, MAX_COVER_PIXELS) {
            Scaled::Image(image) => Some(image),
            Scaled::Refused => None,
            Scaled::Other => decode_full(bytes, MAX_DECODED_IMAGE_BYTES),
        },
    )
}

pub fn decodes(bytes: &[u8]) -> bool {
    caught(|| {
        let header = header(bytes)?;
        if header.pixels() > MAX_COVER_PIXELS {
            return None;
        }
        match header.format {
            ImageFormat::Gif => gif_first_frame(bytes).map(|_| ()),
            ImageFormat::Jpeg => match jpeg_scaled(bytes, 1, 1, MAX_COVER_PIXELS) {
                Scaled::Image(_) => Some(()),
                Scaled::Refused => None,
                Scaled::Other => decode_full(bytes, MAX_DECODED_IMAGE_BYTES).map(|_| ()),
            },
            _ => decode_full(bytes, MAX_DECODED_IMAGE_BYTES).map(|_| ()),
        }
    })
    .is_some()
}

pub fn first_frame_decodes(bytes: &[u8]) -> bool {
    caught(|| gif_first_frame(bytes)).is_some()
}

/// `full_bytes` is the limit of the full decode of a JPEG that has no scaled decode.
pub fn decode_within(bytes: &[u8], max_pixels: u64, full_bytes: u64) -> Option<DynamicImage> {
    caught(|| {
        let header = header(bytes)?;
        let pixels = header.pixels();
        if pixels > MAX_SCALED_PIXELS || max_pixels == 0 {
            return None;
        }
        let limit = MAX_DECODED_IMAGE_BYTES;
        let fits = pixels <= max_pixels.min(MAX_COVER_PIXELS) && decoded_bytes(bytes)? <= limit;
        let picture = match header.format {
            ImageFormat::Gif => DynamicImage::ImageRgba8(gif_first_frame(bytes)?),
            _ if fits => decode_checked(bytes, header, limit)?,
            // An interlaced PNG gives its rows in seven passes: it decodes in full.
            ImageFormat::Png => match png_scaled(bytes, max_pixels) {
                Some(picture) => picture,
                None if pixels <= MAX_COVER_PIXELS => decode_checked(bytes, header, limit)?,
                None => return None,
            },
            ImageFormat::Jpeg => {
                let scale = (max_pixels as f64 / pixels as f64).sqrt().min(1.0);
                let width = ((f64::from(header.width) * scale) as u32).max(1);
                let height = ((f64::from(header.height) * scale) as u32).max(1);
                match jpeg_scaled(bytes, width, height, MAX_SCALED_PIXELS) {
                    Scaled::Image(image) => image,
                    Scaled::Other if pixels <= MAX_COVER_PIXELS => {
                        with_image(bytes, ImageFormat::Jpeg, full_bytes)?
                    }
                    Scaled::Refused | Scaled::Other => return None,
                }
            }
            _ if pixels <= MAX_COVER_PIXELS => decode_checked(bytes, header, limit)?,
            _ => return None,
        };
        fit(picture, max_pixels)
    })
}

fn fit(picture: DynamicImage, max_pixels: u64) -> Option<DynamicImage> {
    let (width, height) = (picture.width(), picture.height());
    let pixels = u64::from(width) * u64::from(height);
    if pixels <= max_pixels {
        return Some(picture);
    }
    let scale = (max_pixels as f64 / pixels as f64).sqrt();
    let w = ((f64::from(width) * scale) as u32).max(1);
    let h = ((f64::from(height) * scale) as u32).max(1);
    if u64::from(w) * u64::from(h) > max_pixels {
        return None;
    }
    Some(picture.resize_exact(w, h, FilterType::Triangle))
}

fn with_image(bytes: &[u8], format: ImageFormat, max_bytes: u64) -> Option<DynamicImage> {
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(max_bytes);
    reader.limits(limits);
    reader.decode().ok()
}

fn png_reader(bytes: &[u8], max_bytes: u64) -> Option<png::Reader<Cursor<&[u8]>>> {
    let limits = png::Limits {
        bytes: usize::try_from(max_bytes).unwrap_or(usize::MAX),
    };
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(bytes), limits);
    decoder.set_ignore_iccp_chunk(true);
    decoder.set_ignore_text_chunk(true);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    decoder.read_info().ok()
}

fn png_channels(color: png::ColorType) -> Option<usize> {
    match color {
        png::ColorType::Grayscale => Some(1),
        png::ColorType::GrayscaleAlpha => Some(2),
        png::ColorType::Rgb => Some(3),
        png::ColorType::Rgba => Some(4),
        png::ColorType::Indexed => None,
    }
}

fn png_picture(
    color: png::ColorType,
    width: u32,
    height: u32,
    pixels: Vec<u8>,
) -> Option<DynamicImage> {
    match color {
        png::ColorType::Grayscale => {
            GrayImage::from_raw(width, height, pixels).map(DynamicImage::ImageLuma8)
        }
        png::ColorType::GrayscaleAlpha => {
            GrayAlphaImage::from_raw(width, height, pixels).map(DynamicImage::ImageLumaA8)
        }
        png::ColorType::Rgb => {
            RgbImage::from_raw(width, height, pixels).map(DynamicImage::ImageRgb8)
        }
        png::ColorType::Rgba => {
            RgbaImage::from_raw(width, height, pixels).map(DynamicImage::ImageRgba8)
        }
        png::ColorType::Indexed => None,
    }
}

fn png_full(bytes: &[u8], max_bytes: u64) -> Option<DynamicImage> {
    let mut reader = png_reader(bytes, max_bytes)?;
    let size = reader.output_buffer_size()?;
    if size as u64 > max_bytes {
        return None;
    }
    let mut pixels = vec![0u8; size];
    let info = reader.next_frame(&mut pixels).ok()?;
    pixels.truncate(info.buffer_size());
    png_picture(info.color_type, info.width, info.height, pixels)
}

fn scale_step(width: u32, height: u32, max_pixels: u64) -> Option<u32> {
    let pixels = u64::from(width) * u64::from(height);
    let mut step = ((pixels as f64 / max_pixels.max(1) as f64).sqrt().ceil() as u32).max(1);
    while u64::from(width.div_ceil(step)) * u64::from(height.div_ceil(step)) > max_pixels {
        step = step.checked_add(1)?;
    }
    Some(step)
}

fn png_scaled(bytes: &[u8], max_pixels: u64) -> Option<DynamicImage> {
    let mut reader = png_reader(bytes, MAX_DECODED_IMAGE_BYTES)?;
    let info = reader.info();
    if info.interlaced {
        return None;
    }
    let (width, height) = info.size();
    let color = reader.output_color_type().0;
    let channels = png_channels(color)?;
    let step = scale_step(width, height, max_pixels)?;
    let (out_width, out_height) = (width.div_ceil(step), height.div_ceil(step));
    let row_pixels = usize::try_from(width).ok()?;
    let block = usize::try_from(step).ok()?;
    let out_row = usize::try_from(out_width).ok()?.checked_mul(channels)?;
    let mut sums = vec![0u64; out_row];
    let mut out = Vec::with_capacity(out_row.checked_mul(usize::try_from(out_height).ok()?)?);
    let mut rows = 0u64;
    for y in 0..height {
        let row = reader.next_row().ok()??;
        let pixels = row.data().chunks_exact(channels).take(row_pixels);
        for (x, pixel) in pixels.enumerate() {
            let at = (x / block) * channels;
            for (sum, &value) in sums[at..at + channels].iter_mut().zip(pixel) {
                *sum += u64::from(value);
            }
        }
        rows += 1;
        if rows == u64::from(step) || y + 1 == height {
            for (column, block_sums) in sums.chunks_exact_mut(channels).enumerate() {
                let columns = (row_pixels - column * block).min(block) as u64;
                let count = columns * rows;
                for sum in block_sums.iter_mut() {
                    out.push(((*sum + count / 2) / count) as u8);
                    *sum = 0;
                }
            }
            rows = 0;
        }
    }
    png_picture(color, out_width, out_height, out)
}

fn interlaced_row(index: u32, height: u32) -> u32 {
    let mut index = index;
    for (start, step) in [(0, 8), (4, 8), (2, 4), (1, 2)] {
        let count = height.saturating_sub(start).div_ceil(step);
        if index < count {
            return start + index * step;
        }
        index -= count;
    }
    u32::MAX
}

fn gif_first_frame(bytes: &[u8]) -> Option<RgbaImage> {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::Indexed);
    let mut decoder = options.read_info(Cursor::new(bytes)).ok()?;
    let (screen_width, screen_height) = (u32::from(decoder.width()), u32::from(decoder.height()));
    if screen_width == 0
        || screen_height == 0
        || u64::from(screen_width) * u64::from(screen_height) * 4 > MAX_DECODED_IMAGE_BYTES
    {
        return None;
    }
    let global = decoder.global_palette().map(<[u8]>::to_vec);
    let frame = decoder.next_frame_info().ok()??;
    let (left, top) = (u32::from(frame.left), u32::from(frame.top));
    let (width, height) = (frame.width, u32::from(frame.height));
    let (interlaced, transparent) = (frame.interlaced, frame.transparent);
    let palette = frame.palette.clone().or(global)?;
    let mut canvas = RgbaImage::new(screen_width, screen_height);
    let mut line = vec![0u8; usize::from(width)];
    if line.is_empty() {
        return Some(canvas);
    }
    for index in 0..height {
        let row = if interlaced {
            interlaced_row(index, height)
        } else {
            index
        };
        let y = top.saturating_add(row);
        if !interlaced && y >= screen_height {
            break;
        }
        if !decoder.fill_buffer(&mut line).ok()? {
            return None;
        }
        if y >= screen_height {
            continue;
        }
        for (x, &entry) in (left..screen_width).zip(line.iter()) {
            if Some(entry) == transparent {
                continue;
            }
            let at = usize::from(entry) * 3;
            if let Some(rgb) = palette.get(at..at + 3) {
                canvas.put_pixel(x, y, image::Rgba([rgb[0], rgb[1], rgb[2], 255]));
            }
        }
    }
    Some(canvas)
}

enum Scaled {
    Image(DynamicImage),
    /// A JPEG over the limits: no decoder reads it.
    Refused,
    /// Not a JPEG that the scaled decode reads: the caller decodes it in full, within its own
    /// limits.
    Other,
}

pub fn jpeg_within_limits(info: &jpeg_decoder::ImageInfo, max_pixels: u64) -> bool {
    let (width, height) = (u64::from(info.width), u64::from(info.height));
    if width * height > max_pixels {
        return false;
    }
    if info.coding_process == jpeg_decoder::CodingProcess::DctProgressive {
        let components = info.pixel_format.pixel_bytes() as u64;
        let coefficients = width.div_ceil(8) * 8 * height.div_ceil(8) * 8 * components * 2;
        return coefficients <= MAX_JPEG_COEFFICIENT_BYTES;
    }
    true
}

/// jpeg-decoder gives the CMYK of an Adobe JPEG with 0 for no ink.
fn cmyk_to_rgb(width: u32, height: u32, cmyk: &[u8]) -> Option<RgbImage> {
    let rgb: Vec<u8> = cmyk
        .chunks_exact(4)
        .flat_map(|p| {
            let k = 255 - u32::from(p[3]);
            [p[0], p[1], p[2]].map(|c| ((255 - u32::from(c)) * k / 255) as u8)
        })
        .collect();
    RgbImage::from_raw(width, height, rgb)
}

struct JpegPixels {
    width: u32,
    height: u32,
    format: Option<jpeg_decoder::PixelFormat>,
    data: Vec<u8>,
}

/// At a scale, because macOS malloc keeps the freed blocks of a full decode. The scans are counted
/// first: a decoder visits each block in each scan.
fn jpeg_pixels(
    bytes: &[u8],
    width: u32,
    height: u32,
    max_pixels: u64,
) -> Result<JpegPixels, Scaled> {
    if format_of(bytes) != Some(ImageFormat::Jpeg) {
        return Err(Scaled::Other);
    }
    if image_end(bytes) == ImageEnd::TooManyScans {
        return Err(Scaled::Refused);
    }
    let mut decoder = jpeg_decoder::Decoder::new(Cursor::new(bytes));
    decoder.read_info().map_err(|_| Scaled::Other)?;
    let info = decoder.info().ok_or(Scaled::Other)?;
    if !jpeg_within_limits(&info, max_pixels) {
        return Err(Scaled::Refused);
    }
    let max = u32::from(u16::MAX);
    let (asked_width, asked_height) = (width.clamp(1, max) as u16, height.clamp(1, max) as u16);
    let (w, h) = decoder
        .scale(asked_width, asked_height)
        .map_err(|_| Scaled::Other)?;
    let data = decoder.decode().map_err(|_| Scaled::Other)?;
    Ok(JpegPixels {
        width: u32::from(w),
        height: u32::from(h),
        format: decoder.info().map(|info| info.pixel_format),
        data,
    })
}

pub(crate) struct JpegSamples {
    pub width: usize,
    pub height: usize,
    pub components: usize,
    pub data: Vec<u8>,
}

/// The samples as the file stores them: 255 of a CMYK file stays 255.
pub(crate) fn jpeg_samples(bytes: &[u8], max_pixels: u64) -> Option<JpegSamples> {
    caught(|| {
        let header = header(bytes)?;
        let max_pixels = max_pixels.min(MAX_COVER_PIXELS);
        if header.pixels() > max_pixels {
            return None;
        }
        let (components, data) = match jpeg_pixels(bytes, header.width, header.height, max_pixels) {
            Ok(jpeg) => match jpeg.format? {
                jpeg_decoder::PixelFormat::L8 => (1, jpeg.data),
                jpeg_decoder::PixelFormat::RGB24 => (3, jpeg.data),
                jpeg_decoder::PixelFormat::CMYK32 => {
                    (4, jpeg.data.into_iter().map(|v| 255 - v).collect())
                }
                jpeg_decoder::PixelFormat::L16 => return None,
            },
            Err(Scaled::Other) => {
                match with_image(bytes, ImageFormat::Jpeg, MAX_DECODED_IMAGE_BYTES)? {
                    DynamicImage::ImageLuma8(image) => (1, image.into_raw()),
                    DynamicImage::ImageRgb8(image) => (3, image.into_raw()),
                    _ => return None,
                }
            }
            Err(_) => return None,
        };
        Some(JpegSamples {
            width: header.width as usize,
            height: header.height as usize,
            components,
            data,
        })
    })
}

fn jpeg_scaled(bytes: &[u8], width: u32, height: u32, max_pixels: u64) -> Scaled {
    let JpegPixels {
        width: w,
        height: h,
        format,
        data: pixels,
    } = match jpeg_pixels(bytes, width, height, max_pixels) {
        Ok(jpeg) => jpeg,
        Err(none) => return none,
    };
    let image = match format {
        Some(jpeg_decoder::PixelFormat::RGB24) => {
            RgbImage::from_raw(w, h, pixels).map(DynamicImage::ImageRgb8)
        }
        Some(jpeg_decoder::PixelFormat::L8) => {
            GrayImage::from_raw(w, h, pixels).map(DynamicImage::ImageLuma8)
        }
        Some(jpeg_decoder::PixelFormat::CMYK32) => {
            cmyk_to_rgb(w, h, &pixels).map(DynamicImage::ImageRgb8)
        }
        _ => None,
    };
    image.map_or(Scaled::Other, Scaled::Image)
}

#[cfg(test)]
#[path = "raster_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "raster_window_decodes_as_is_tests.rs"]
mod window_decodes_as_is_tests;
