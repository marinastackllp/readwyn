//! Raster images: JPEG, PNG, GIF, WebP, BMP, and TIFF. The header of an image
//! gives its format and its size, and the decodes here are the decodes of the core and of
//! the converter.
//!
//! - The size and the decoded bytes come from the header alone ([`header`],
//!   [`decoded_bytes`]). The `image` crate reads more than the header of a PNG: it inflates
//!   the colour profile (`iCCP`) and keeps each text chunk. A PNG of 0.5 MB took 500 MB for
//!   its size, and a PNG of 1,000,000 text chunks 150 MB.
//! - A PNG decodes with the `png` crate without its colour profile and its text chunks.
//! - A GIF decodes its first frame row by row, clipped to its logical screen
//!   ([`decode`]): a frame outside the screen never takes the memory of its own size.
//! - A JPEG with more than [`crate::image_end::MAX_JPEG_SCANS`] scans, or a progressive JPEG
//!   whose coefficients take more than [`MAX_JPEG_COEFFICIENT_BYTES`], does not decode. A
//!   JPEG decodes at a scale where a smaller picture is enough ([`decode_scaled`]), also a
//!   JPEG of CMYK.
//! - A picture larger than the caller keeps decodes scaled down while it decodes
//!   ([`decode_within`]): a PNG row by row, a JPEG at a scale.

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

/// The most memory that the coefficients of a progressive JPEG can take: 256 MiB. A
/// progressive JPEG keeps 2 bytes for each pixel of each component at full resolution
/// until its last scan, also in a scaled decode. A colour cover of 6 megapixels takes
/// 36 MiB.
pub const MAX_JPEG_COEFFICIENT_BYTES: u64 = 256 * 1024 * 1024;

/// The most pixels of a picture that [`decode_within`] scales down while it decodes:
/// 256 Mi pixels, for example 16,384 x 16,384. A PNG of this size inflates in about one
/// second, and only the scaled picture is in memory.
pub const MAX_SCALED_PIXELS: u64 = 256 * 1024 * 1024;

/// The format and the size of an image, from its header.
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

/// The format of a raster image by its signature: JPEG, PNG, GIF, WebP, BMP, or TIFF.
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

/// The format of a raster image that the file name `name` gives by its extension, in any
/// ASCII case. `None` for another extension, or a name without one.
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

/// The format and the size of a raster image, from its signature and its header only.
/// `None` if the bytes are no such image, if the header does not read as the image of its
/// signature (a PNG signature before a JPEG has no `IHDR` chunk), or if a side is 0.
pub fn header(bytes: &[u8]) -> Option<Header> {
    let format = format_of(bytes)?;
    let (width, height) = image_size(bytes)?;
    Some(Header {
        format,
        width,
        height,
    })
}

/// The orientation that the image asks for (EXIF), and its size as it shows: a quarter
/// turn swaps the sides. The decodes here do not apply it.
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

/// The data of the `EXIF` chunk of a WebP.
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
        // A chunk of an odd length has a byte of padding.
        at = end.checked_add(length & 1)?;
    }
}

/// The size of the raster image in the file at `path`, from the start of the file only.
/// The open does not wait for the writer of a pipe, and only a regular file reads.
/// `Ok(None)` if the file is no regular file or gives no size. A file that does not open or
/// read gives the error of the system: a disk error is no fact of the image.
pub fn file_size(path: &Path) -> std::io::Result<Option<(u32, u32)>> {
    let mut file = crate::open_no_wait(path)?;
    if !file.metadata()?.is_file() {
        return Ok(None);
    }
    crate::comic::read_size(&mut file)
}

/// The extension of a file of the format: `jpg`, `png`, `gif`, `webp`, `bmp`, or `tiff`.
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

/// The bytes that the first frame of the image takes when it decodes, from its header: a
/// PNG by the bit depth and the colour type of its `IHDR` chunk (1 to 8 bytes for each
/// pixel), a TIFF at 8 bytes for each pixel (it can have 16 bits for each channel), and the
/// other formats at 4. A GIF with a frame outside its logical screen gives `u64::MAX`:
/// its header does not bound its decode. `None` if the header does not read.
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

/// Whether the image `bytes` of the entry `name` of a book is the format that the
/// extension of the name gives, if it gives one. An image of a book decodes only as the
/// format of its name: a BMP of 64 megapixels named `.png` decodes from half a megabyte,
/// and a check of a PNG does not see it. Bytes that are no raster image are not judged
/// here (an SVG image has its own check).
pub fn name_fits(name: &str, bytes: &[u8]) -> bool {
    match (format_of(bytes), format_of_name(name)) {
        (Some(format), Some(named)) => format == named,
        _ => true,
    }
}

/// Whether the window may decode the image `bytes` of the entry `name` of a book. Bytes
/// that are no raster image are not judged here (an SVG image has its own check). A
/// raster image shows only if:
///
/// - its bytes are the format of its name ([`name_fits`]);
/// - all the frames that the window decodes take at most [`MAX_DECODED_IMAGE_BYTES`]
///   ([`decode_cost`]): a GIF of 100,000 frames of a large screen would take terabytes,
///   and a GIF with a frame outside its logical screen is damaged.
pub fn book_image_shows(name: &str, bytes: &[u8]) -> bool {
    if !name_fits(name, bytes) {
        return false;
    }
    match decode_cost(bytes) {
        Some(DecodeCost::Bytes(size)) => size <= MAX_DECODED_IMAGE_BYTES,
        Some(DecodeCost::FrameOutsideScreen) => false,
        // A header that does not read: no decoder reads more of the image either.
        None => true,
    }
}

/// The most text and Exif chunks (`tEXt`, `zTXt`, `iTXt`, and `eXIf`) of a PNG that the
/// window decodes as it is ([`window_decodes_as_is`]): 64. The window keeps each of these
/// chunks with the image, at about 150 bytes for each chunk on top of its data.
pub const MAX_KEPT_PNG_CHUNKS: usize = 64;

/// The most bytes of the data of the text and Exif chunks of a PNG that the window decodes
/// as it is ([`window_decodes_as_is`]): 64 KiB in all.
pub const MAX_KEPT_PNG_BYTES: u64 = 64 * 1024;

/// Whether the window may decode the raster image `bytes` as it is. The window decodes a
/// picture in full with GPUI's loader, the `image` crate, without the limits of the core:
/// it inflates the colour profile of a PNG and keeps each text chunk, and it decodes and
/// keeps each frame of an animation. A cover of 0.5 MB with a colour profile of 500 MB took
/// 500 MB, and a cover of 1,000,000 text chunks 150 MB. An image shows as it is
/// only if:
///
/// - it is a PNG without a colour profile (`iCCP`), and with at most
///   [`MAX_KEPT_PNG_CHUNKS`] text and Exif chunks of at most [`MAX_KEPT_PNG_BYTES`] in all;
/// - or it is a GIF or a WebP of one frame;
/// - or it is a JPEG, a BMP, or a TIFF.
///
/// Bytes that are no raster image give `false`. The caller re-encodes another image from
/// its checked decode ([`decode`], [`decode_scaled`]), which leaves out these chunks and
/// gives the first frame.
pub fn window_decodes_as_is(bytes: &[u8]) -> bool {
    match format_of(bytes) {
        Some(ImageFormat::Png) => png_keeps_little(bytes),
        Some(ImageFormat::Gif | ImageFormat::WebP) => !is_animated(bytes),
        Some(_) => true,
        None => false,
    }
}

/// Whether the window keeps little of the chunks of the PNG `bytes` beside its pixels: no
/// colour profile, and text and Exif chunks within [`MAX_KEPT_PNG_CHUNKS`] and
/// [`MAX_KEPT_PNG_BYTES`]. The walk reads the length and the type of each chunk up to
/// `IEND`, and counts a chunk by the length that it gives, also if its data is cut.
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
        // The length, the type, the data, and the CRC.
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

/// Whether the PNG chunk of the type `kind` is one that the window keeps beside the
/// pixels: the colour profile, a text chunk, or the Exif chunk.
fn kept_by_window(kind: &[u8]) -> bool {
    matches!(kind, b"iCCP" | b"tEXt" | b"zTXt" | b"iTXt" | b"eXIf")
}

/// The PNG `bytes` without the chunks that the window keeps beside the pixels (the colour
/// profile, the text chunks, and the Exif chunk), if the window cannot decode it as it is
/// ([`window_decodes_as_is`]). Each other chunk keeps its bytes, up to the end of `IEND`;
/// the pixels do not change, and no decode runs. A chunk of those types that is cut ends
/// the copy, and bytes that are no chunk are copied as they are. `None` for bytes that are
/// no PNG, and for a PNG that the window decodes as it is. The page of a comic and an image
/// of a chapter go to the window this way: a decode and an encode of each page would slow
/// each turn of a page.
pub fn png_for_window(bytes: &[u8]) -> Option<Vec<u8>> {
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

/// Runs a decode with its panics contained: a decoder can panic on a crafted file.
fn caught<T>(decode: impl FnOnce() -> Option<T>) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(decode))
        .ok()
        .flatten()
}

/// Decodes the first frame of the image in full, if it has at most [`MAX_COVER_PIXELS`]
/// and takes at most `max_bytes` by its header ([`decoded_bytes`]). A PNG decodes to 8 bits
/// for each channel. `None` if the image does not decode, or if its decoder panics.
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

/// Decodes the image of `header` in full, after the checks of its size.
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

/// Decodes the image for a picture of at least `width` x `height`: a JPEG at 1/2, 1/4, or
/// 1/8 scale where that is enough, any other image in full ([`decode`] within
/// [`MAX_DECODED_IMAGE_BYTES`]). The full image of a baseline JPEG is never in memory.
pub fn decode_scaled(bytes: &[u8], width: u32, height: u32) -> Option<DynamicImage> {
    caught(
        || match jpeg_scaled(bytes, width, height, MAX_COVER_PIXELS) {
            Scaled::Image(image) => Some(image),
            Scaled::Refused => None,
            Scaled::Other => decode_full(bytes, MAX_DECODED_IMAGE_BYTES),
        },
    )
}

/// Whether the image decodes: the first frame of a GIF, a JPEG at 1/8 scale (each scan
/// decodes, and the picture is small), any other image in full within
/// [`MAX_DECODED_IMAGE_BYTES`]. An image whose data is cut, or whose bytes are another
/// format than its signature says, does not decode.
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

/// Whether the first frame of a GIF decodes ([`decode`]): a GIF header can stand before
/// any bytes, for example an HTML page, so only its frame shows that it is an image.
pub fn first_frame_decodes(bytes: &[u8]) -> bool {
    caught(|| gif_first_frame(bytes)).is_some()
}

/// Decodes the image to a picture of at most `max_pixels`. An image of more pixels is
/// scaled down while it decodes: a PNG that is not interlaced row by row, a JPEG at a
/// scale, so the image in full is never in memory. Another format is scaled down after a
/// decode in full, if it has at most [`MAX_COVER_PIXELS`]. A GIF gives its first frame on
/// its logical screen. `None` if the image has more than [`MAX_SCALED_PIXELS`], if it does
/// not decode, or if its decoder panics.
pub fn decode_within(bytes: &[u8], max_pixels: u64) -> Option<DynamicImage> {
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
                    Scaled::Refused | Scaled::Other => return None,
                }
            }
            _ if pixels <= MAX_COVER_PIXELS => decode_checked(bytes, header, limit)?,
            _ => return None,
        };
        fit(picture, max_pixels)
    })
}

/// The picture scaled down to at most `max_pixels`, with its aspect ratio. `None` if no
/// such picture of at least one pixel in each side exists.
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

/// A decode with the `image` crate, which allocates at most `max_bytes`.
fn with_image(bytes: &[u8], format: ImageFormat, max_bytes: u64) -> Option<DynamicImage> {
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(max_bytes);
    reader.limits(limits);
    reader.decode().ok()
}

/// A reader of a PNG that skips the colour profile and the text chunks, and gives 8 bits
/// for each channel. The decoder allocates at most `max_bytes` for its chunks.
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

/// The channels of a pixel of a PNG of the colour type that [`png_reader`] gives.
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

/// Decodes a PNG in full, at 8 bits for each channel. A PNG whose image data is cut does
/// not decode.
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

/// The smallest step of whole pixels such that the picture of `width` x `height` in
/// blocks of `step` x `step` has at most `max_pixels`.
fn scale_step(width: u32, height: u32, max_pixels: u64) -> Option<u32> {
    let pixels = u64::from(width) * u64::from(height);
    let mut step = ((pixels as f64 / max_pixels.max(1) as f64).sqrt().ceil() as u32).max(1);
    while u64::from(width.div_ceil(step)) * u64::from(height.div_ceil(step)) > max_pixels {
        step = step.checked_add(1)?;
    }
    Some(step)
}

/// Decodes a PNG that is not interlaced row by row into a picture of at most
/// `max_pixels`: each pixel of the picture is the mean of a block of `step` x `step`
/// pixels of the image. Only one row of the image and the picture are in memory.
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

/// The row of the frame that the `index`th row of an interlaced GIF fills: the rows of
/// every 8th row from 0, every 8th from 4, every 4th from 2, then every 2nd from 1.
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

/// The first frame of a GIF on its logical screen, as RGBA: the part of the frame outside
/// the screen is left out, and is never in memory. The decode reads one row of the frame
/// at a time, and stops after the last row on the screen. `None` if the screen takes more
/// than [`MAX_DECODED_IMAGE_BYTES`], or if the frame does not decode.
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
        // The rows of a frame that is not interlaced come from the top down: no later row
        // is on the screen.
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
    /// Not a JPEG that the scaled decode reads: the caller decodes it in full.
    Other,
}

/// Whether a JPEG with the header `info` is within the limits: at most `max_pixels`, and
/// for a progressive JPEG, coefficients of at most [`MAX_JPEG_COEFFICIENT_BYTES`].
pub fn jpeg_within_limits(info: &jpeg_decoder::ImageInfo, max_pixels: u64) -> bool {
    let (width, height) = (u64::from(info.width), u64::from(info.height));
    if width * height > max_pixels {
        return false;
    }
    if info.coding_process == jpeg_decoder::CodingProcess::DctProgressive {
        // One component for each byte of a pixel (at most 4), each with 2 bytes for each
        // pixel of its blocks of 8 x 8.
        let components = info.pixel_format.pixel_bytes() as u64;
        let coefficients = width.div_ceil(8) * 8 * height.div_ceil(8) * 8 * components * 2;
        return coefficients <= MAX_JPEG_COEFFICIENT_BYTES;
    }
    true
}

/// The RGB picture of CMYK pixels. jpeg-decoder gives the CMYK of an Adobe JPEG with 0 for
/// no ink.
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

/// Decodes a JPEG at 1/2, 1/4, or 1/8 scale: the smallest one that is still at least
/// `width` x `height`. macOS malloc keeps the freed blocks of a full decode, and the app's
/// footprint counts them. A JPEG with more than [`crate::image_end::MAX_JPEG_SCANS`] scans,
/// or over the limits of [`jpeg_within_limits`], is refused before its decode: a decoder
/// visits each block in each scan. `Other` if the bytes are no JPEG, or a JPEG that
/// jpeg-decoder does not read (for example of 16 bits); the caller then decodes it in full.
fn jpeg_scaled(bytes: &[u8], width: u32, height: u32, max_pixels: u64) -> Scaled {
    if format_of(bytes) != Some(ImageFormat::Jpeg) {
        return Scaled::Other;
    }
    if image_end(bytes) == ImageEnd::TooManyScans {
        return Scaled::Refused;
    }
    let mut decoder = jpeg_decoder::Decoder::new(Cursor::new(bytes));
    if decoder.read_info().is_err() {
        return Scaled::Other;
    }
    let Some(info) = decoder.info() else {
        return Scaled::Other;
    };
    if !jpeg_within_limits(&info, max_pixels) {
        return Scaled::Refused;
    }
    let max = u32::from(u16::MAX);
    let (asked_width, asked_height) = (width.clamp(1, max) as u16, height.clamp(1, max) as u16);
    let Ok((w, h)) = decoder.scale(asked_width, asked_height) else {
        return Scaled::Other;
    };
    let (w, h) = (u32::from(w), u32::from(h));
    let Ok(pixels) = decoder.decode() else {
        return Scaled::Other;
    };
    let image = match decoder.info().map(|info| info.pixel_format) {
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
