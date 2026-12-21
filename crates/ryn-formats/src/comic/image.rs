//! The size of an image from its header: JPEG, PNG, GIF, WebP, BMP, and TIFF. The reader
//! does not decode the image.

use std::io::Read;

use ryn_parse::bytes::{be_u16, be_u32, be_u64, le_u16, le_u24, le_u32, le_u64};

/// The most bytes of one entry that [`size_from_reader`] reads. A JPEG can have large
/// APPn segments (Exif, ICC profiles) before its frame header.
pub(crate) const HEAD_LIMIT: usize = 256 * 1024;

#[derive(Debug, PartialEq, Eq)]
enum Probe {
    Size(u32, u32),
    /// The header needs at least this many bytes.
    Need(usize),
    /// The bytes are not a known image, or the header is broken.
    Invalid,
}

/// The size in pixels (width, height) of a JPEG, PNG, GIF, WebP, BMP, or TIFF image, from
/// its header: the SOF marker of a JPEG (also a progressive JPEG), the IHDR chunk of a PNG,
/// the logical screen of a GIF, and the VP8, VP8L, or VP8X chunk of a WebP. `None` if the
/// bytes are not one of these images, the header is cut, or a side is 0.
pub fn image_size(bytes: &[u8]) -> Option<(u32, u32)> {
    match probe(bytes) {
        Probe::Size(width, height) => Some((width, height)),
        Probe::Need(_) | Probe::Invalid => None,
    }
}

/// What the decode of a page image costs, as the page reader decodes it: every frame of
/// an animated image, each as RGBA (`crates/ryn-ui/src/comic`, with GPUI's image loader).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeCost {
    /// The bytes of the decoded frames: each frame on the canvas that the header gives, at
    /// the larger of 4 bytes and the bytes of the decoded form for each pixel (8 for a PNG
    /// of 16 bits for each channel of RGBA).
    Bytes(u64),
    /// A frame of a GIF lies outside the logical screen that the header gives: the size in
    /// the header does not bound the decode, and the image is damaged.
    FrameOutsideScreen,
}

/// The cost of the decode of a JPEG, PNG, GIF, WebP, BMP, or TIFF image, from its headers
/// ([`DecodeCost`]). The frames of a GIF and of an animated WebP count from their headers,
/// without a decode. `None` if the bytes are not one of these images, or [`image_size`]
/// gives no size.
pub fn decode_cost(bytes: &[u8]) -> Option<DecodeCost> {
    let (width, height) = image_size(bytes)?;
    let pixels = u64::from(width) * u64::from(height);
    if bytes.starts_with(b"\x89PNG") {
        let bytes_per_pixel = png_bytes_per_pixel(bytes).unwrap_or(4).max(4);
        return Some(DecodeCost::Bytes(pixels.saturating_mul(bytes_per_pixel)));
    }
    if bytes.starts_with(b"GIF8") {
        return Some(match gif_frames(bytes, width, height) {
            Some(frames) => DecodeCost::Bytes(pixels.saturating_mul(4).saturating_mul(frames)),
            None => DecodeCost::FrameOutsideScreen,
        });
    }
    if bytes.starts_with(b"RIFF") {
        let frames = webp_frames(bytes).max(1);
        return Some(DecodeCost::Bytes(
            pixels.saturating_mul(4).saturating_mul(frames),
        ));
    }
    Some(DecodeCost::Bytes(pixels.saturating_mul(4)))
}

/// The bytes of one pixel of a PNG in the form that its decode gives, by the bit depth
/// and the colour type of its IHDR chunk: 1 to 8 bytes. A palette image decodes to RGBA.
pub(crate) fn png_bytes_per_pixel(b: &[u8]) -> Option<u64> {
    let depth = *b.get(24)?;
    let channels = match *b.get(25)? {
        0 => 1,
        2 => 3,
        3 => return Some(4),
        4 => 2,
        6 => 4,
        _ => return None,
    };
    Some(if depth == 16 { channels * 2 } else { channels })
}

/// The frames of a GIF of the logical screen `width` x `height`, by its image
/// descriptors: at least 1. `None` if a frame lies outside the logical screen. A walk that
/// meets a cut or unknown block stops there, with the frames that it found.
fn gif_frames(b: &[u8], width: u32, height: u32) -> Option<u64> {
    let table = |packed: u8| {
        if packed & 0x80 == 0 {
            0
        } else {
            3usize << ((packed & 0x07) + 1)
        }
    };
    let mut frames = 0u64;
    let Some(&packed) = b.get(10) else {
        return Some(1);
    };
    let mut at = 13 + table(packed);
    // Skips the data sub-blocks from `at`: each has a length byte, and a 0 ends them.
    let skip_blocks = |mut at: usize| -> Option<usize> {
        loop {
            let len = usize::from(*b.get(at)?);
            at += 1;
            if len == 0 {
                return Some(at);
            }
            at += len;
        }
    };
    loop {
        match b.get(at) {
            // An extension: its label, then its sub-blocks.
            Some(0x21) => match skip_blocks(at + 2) {
                Some(next) => at = next,
                None => break,
            },
            // An image descriptor: its place and size, a local colour table, the minimum
            // code size of LZW, then the sub-blocks of the image data.
            Some(0x2C) => {
                let (Some(left), Some(top), Some(w), Some(h), Some(&packed)) = (
                    le_u16(b, at + 1),
                    le_u16(b, at + 3),
                    le_u16(b, at + 5),
                    le_u16(b, at + 7),
                    b.get(at + 9),
                ) else {
                    break;
                };
                if u32::from(left) + u32::from(w) > width || u32::from(top) + u32::from(h) > height
                {
                    return None;
                }
                frames += 1;
                match skip_blocks(at + 10 + table(packed) + 1) {
                    Some(next) => at = next,
                    None => break,
                }
            }
            _ => break,
        }
    }
    Some(frames.max(1))
}

/// The `ANMF` chunks (the frames) of an animated WebP. 0 for a still WebP.
fn webp_frames(b: &[u8]) -> u64 {
    let mut frames = 0u64;
    let mut at = 12usize;
    while let (Some(id), Some(len)) = (b.get(at..at + 4), le_u32(b, at + 4)) {
        if id == b"ANMF" {
            frames += 1;
        }
        // A chunk of an odd length has a byte of padding.
        let Some(next) = usize::try_from(len)
            .ok()
            .and_then(|len| at.checked_add(8)?.checked_add(len)?.checked_add(len & 1))
        else {
            break;
        };
        at = next;
    }
    frames
}

/// Whether the bytes are a GIF or a WebP of more than one frame, by their headers. A GIF
/// with a frame outside its logical screen is no animation here: [`decode_cost`] finds
/// it damaged.
pub fn is_animated(bytes: &[u8]) -> bool {
    let Some((width, height)) = image_size(bytes) else {
        return false;
    };
    if bytes.starts_with(b"GIF8") {
        return gif_frames(bytes, width, height).is_some_and(|frames| frames > 1);
    }
    bytes.starts_with(b"RIFF") && webp_frames(bytes) > 1
}

/// The first frame of an animated GIF or WebP ([`is_animated`]) as a PNG: a still
/// picture. The window decodes each frame of an animation and keeps all of them, so a
/// page or a cover of 250 frames took 250 times the memory of one (`docs/security.md`).
/// `None` if the image is no animation, if its first frame does not decode, or if the
/// decoder panics. The caller checks the size of the image first (`check_page` of
/// `ryn-core`, [`decode_cost`]).
pub fn still_frame(bytes: &[u8]) -> Option<Vec<u8>> {
    if !is_animated(bytes) {
        return None;
    }
    std::panic::catch_unwind(|| {
        use ::image::AnimationDecoder;
        let cursor = std::io::Cursor::new(bytes);
        let frame = if bytes.starts_with(b"GIF8") {
            ::image::codecs::gif::GifDecoder::new(cursor)
                .ok()?
                .into_frames()
                .next()?
                .ok()?
        } else {
            ::image::codecs::webp::WebPDecoder::new(cursor)
                .ok()?
                .into_frames()
                .next()?
                .ok()?
        };
        let mut png = Vec::new();
        frame
            .into_buffer()
            .write_to(
                &mut std::io::Cursor::new(&mut png),
                ::image::ImageFormat::Png,
            )
            .ok()?;
        Some(png)
    })
    .ok()
    .flatten()
}

/// Reads the start of an image from `reader` until its header gives the size. Reads at
/// most [`HEAD_LIMIT`] bytes. `None` if the image gives no size in that part or the read
/// fails: an entry of an archive that does not read is a damaged entry.
pub(crate) fn size_from_reader(reader: &mut dyn Read) -> Option<(u32, u32)> {
    read_size(reader).ok().flatten()
}

/// [`size_from_reader`] that tells a failed read from an image without a size: `Ok(None)` if
/// the image gives no size, the error of the read if a read fails. A file of this computer
/// that does not read is a fault of the computer, not a fact of the image
/// (`raster::file_size`).
pub(crate) fn read_size(reader: &mut dyn Read) -> std::io::Result<Option<(u32, u32)>> {
    let mut buf = Vec::new();
    let mut want = 64;
    let mut eof = false;
    loop {
        if buf.len() < want && !eof {
            let missing = (want - buf.len()) as u64;
            (&mut *reader).take(missing).read_to_end(&mut buf)?;
            // `read_to_end` stops early only at the end of the entry.
            eof = buf.len() < want;
        }
        match probe(&buf) {
            Probe::Size(width, height) => return Ok(Some((width, height))),
            Probe::Invalid => return Ok(None),
            Probe::Need(n) => {
                if n > HEAD_LIMIT || (eof && buf.len() < n) || buf.len() >= HEAD_LIMIT {
                    return Ok(None);
                }
                want = n.max(buf.len() + 8192).min(HEAD_LIMIT);
            }
        }
    }
}

fn probe(bytes: &[u8]) -> Probe {
    if bytes.len() < 4 {
        return Probe::Need(4);
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        jpeg(bytes)
    } else if bytes.starts_with(b"\x89PNG") {
        png(bytes)
    } else if bytes.starts_with(b"GIF8") {
        gif(bytes)
    } else if bytes.starts_with(b"RIFF") {
        webp(bytes)
    } else if bytes.starts_with(b"BM") {
        bmp(bytes)
    } else if bytes.starts_with(b"II") || bytes.starts_with(b"MM") {
        tiff(bytes)
    } else {
        Probe::Invalid
    }
}

fn sized(width: u32, height: u32) -> Probe {
    if width == 0 || height == 0 {
        Probe::Invalid
    } else {
        Probe::Size(width, height)
    }
}

/// Walks the marker segments up to the first frame header (SOFn). The frame header
/// holds the height and then the width.
fn jpeg(b: &[u8]) -> Probe {
    let mut i = 2;
    loop {
        if i + 2 > b.len() {
            return Probe::Need(i + 2);
        }
        if b[i] != 0xFF {
            return Probe::Invalid;
        }
        let marker = b[i + 1];
        match marker {
            // A fill byte before a marker.
            0xFF => {
                i += 1;
                continue;
            }
            // Markers without a length: TEM, SOI, and RSTn.
            0x01 | 0xD8 | 0xD0..=0xD7 => {
                i += 2;
                continue;
            }
            // The end of the image or the scan before a frame header.
            0xD9 | 0xDA | 0x00 => return Probe::Invalid,
            _ => {}
        }
        let Some(len) = be_u16(b, i + 2).map(usize::from) else {
            return Probe::Need(i + 4);
        };
        if len < 2 {
            return Probe::Invalid;
        }
        // SOF0 to SOF15, without DHT (C4), JPG (C8), and DAC (CC).
        if matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
            let (Some(height), Some(width)) = (be_u16(b, i + 5), be_u16(b, i + 7)) else {
                return Probe::Need(i + 9);
            };
            return sized(width.into(), height.into());
        }
        i += 2 + len;
    }
}

/// The IHDR chunk follows the signature: the width and the height as 32-bit big-endian.
fn png(b: &[u8]) -> Probe {
    let (Some(width), Some(height)) = (be_u32(b, 16), be_u32(b, 20)) else {
        return Probe::Need(24);
    };
    if &b[..8] != b"\x89PNG\r\n\x1a\n" || &b[12..16] != b"IHDR" {
        return Probe::Invalid;
    }
    sized(width, height)
}

/// The logical screen of a GIF: the width and the height as 16-bit little-endian.
fn gif(b: &[u8]) -> Probe {
    let (Some(width), Some(height)) = (le_u16(b, 6), le_u16(b, 8)) else {
        return Probe::Need(10);
    };
    if &b[..6] != b"GIF87a" && &b[..6] != b"GIF89a" {
        return Probe::Invalid;
    }
    sized(width.into(), height.into())
}

/// The first chunk of a WebP file: `VP8 ` (lossy), `VP8L` (lossless), or `VP8X`
/// (extended, with the canvas size).
fn webp(b: &[u8]) -> Probe {
    if b.len() < 30 {
        return Probe::Need(30);
    }
    if &b[8..12] != b"WEBP" {
        return Probe::Invalid;
    }
    match &b[12..16] {
        b"VP8 " => {
            if b[23..26] != [0x9D, 0x01, 0x2A] {
                return Probe::Invalid;
            }
            let side = |at| le_u16(b, at).map_or(0, |v| u32::from(v) & 0x3FFF);
            sized(side(26), side(28))
        }
        b"VP8L" => {
            if b[20] != 0x2F {
                return Probe::Invalid;
            }
            let bits = le_u32(b, 21).unwrap_or(0);
            sized((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1)
        }
        b"VP8X" => {
            let side = |at| le_u24(b, at).map_or(0, |v| v + 1);
            sized(side(24), side(27))
        }
        _ => Probe::Invalid,
    }
}

/// The info header of a BMP follows the file header of 14 bytes. The core header (12 bytes)
/// has 16-bit sides; the later headers (16 to 124 bytes) have signed 32-bit sides, and a
/// negative height is a bitmap stored from the top down.
fn bmp(b: &[u8]) -> Probe {
    let Some(header) = le_u32(b, 14) else {
        return Probe::Need(18);
    };
    match header {
        12 => {
            let (Some(width), Some(height)) = (le_u16(b, 18), le_u16(b, 20)) else {
                return Probe::Need(22);
            };
            sized(width.into(), height.into())
        }
        16..=124 => {
            let (Some(width), Some(height)) = (le_u32(b, 18), le_u32(b, 22)) else {
                return Probe::Need(26);
            };
            let (width, height) = (width.cast_signed(), height.cast_signed());
            if width < 0 {
                return Probe::Invalid;
            }
            sized(width.unsigned_abs(), height.unsigned_abs())
        }
        _ => Probe::Invalid,
    }
}

/// A TIFF gives its size in its first IFD: the tags ImageWidth (256) and ImageLength
/// (257), as SHORT (3) or LONG (4), and in a BigTIFF also as LONG8 (16). The IFD can be
/// anywhere in the file.
fn tiff(b: &[u8]) -> Probe {
    let big_endian = b.starts_with(b"MM");
    let u16_at = |at| {
        if big_endian {
            be_u16(b, at)
        } else {
            le_u16(b, at)
        }
    };
    let u32_at = |at| {
        if big_endian {
            be_u32(b, at)
        } else {
            le_u32(b, at)
        }
    };
    let u64_at = |at| {
        if big_endian {
            be_u64(b, at)
        } else {
            le_u64(b, at)
        }
    };
    let Some(version) = u16_at(2) else {
        return Probe::Need(4);
    };
    // (the offset of the first IFD, the size of its count, the size of an entry)
    let (ifd, count_size, entry_size) = match version {
        42 => match u32_at(4) {
            Some(offset) => (u64::from(offset), 2, 12),
            None => return Probe::Need(8),
        },
        43 => match (u16_at(4), u16_at(6), u64_at(8)) {
            (Some(8), Some(0), Some(offset)) => (offset, 8, 20),
            (Some(_), Some(_), Some(_)) => return Probe::Invalid,
            _ => return Probe::Need(16),
        },
        _ => return Probe::Invalid,
    };
    let Ok(ifd) = usize::try_from(ifd) else {
        return Probe::Invalid;
    };
    let Some(first) = ifd.checked_add(count_size) else {
        return Probe::Invalid;
    };
    let count = if count_size == 2 {
        u16_at(ifd).map(u64::from)
    } else {
        u64_at(ifd)
    };
    let Some(count) = count else {
        return Probe::Need(first);
    };
    let (mut width, mut height) = (None, None);
    for index in 0..count {
        let Some(at) = usize::try_from(index)
            .ok()
            .and_then(|i| i.checked_mul(entry_size))
            .and_then(|offset| first.checked_add(offset))
        else {
            return Probe::Invalid;
        };
        let Some(entry_end) = at.checked_add(entry_size) else {
            return Probe::Invalid;
        };
        let (Some(tag), Some(kind)) = (u16_at(at), u16_at(at + 2)) else {
            return Probe::Need(entry_end);
        };
        if tag != 256 && tag != 257 {
            continue;
        }
        let value = at + if entry_size == 12 { 8 } else { 12 };
        let side = match kind {
            3 => u16_at(value).map(u64::from),
            4 => u32_at(value).map(u64::from),
            16 if entry_size == 20 => u64_at(value),
            _ => return Probe::Invalid,
        };
        let Some(side) = side else {
            return Probe::Need(entry_end);
        };
        let Ok(side) = u32::try_from(side) else {
            return Probe::Invalid;
        };
        if tag == 256 {
            width = Some(side);
        } else {
            height = Some(side);
        }
        if let (Some(width), Some(height)) = (width, height) {
            return sized(width, height);
        }
    }
    Probe::Invalid
}

#[cfg(test)]
#[path = "image_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "image_decode_cost_tests.rs"]
mod decode_cost_tests;
