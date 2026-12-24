use std::io::Read;

use ryn_parse::bytes::{be_u16, be_u32, be_u64, le_u16, le_u24, le_u32, le_u64};

pub(crate) const HEAD_LIMIT: usize = 256 * 1024;

/// An ICC profile alone can fill 255 segments of 64 KB before the frame header of a JPEG.
const MAX_SKIPPED_JPEG_BYTES: usize = 32 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
enum Probe {
    Size(u32, u32),
    Need(usize),
    /// Of the bytes before this offset, only the first two of the file are still needed.
    Skip(usize),
    Invalid,
}

pub fn image_size(bytes: &[u8]) -> Option<(u32, u32)> {
    match probe(bytes) {
        Probe::Size(width, height) => Some((width, height)),
        Probe::Need(_) | Probe::Skip(_) | Probe::Invalid => None,
    }
}

/// The page reader (GPUI's image loader) decodes and keeps every frame of an animation, each as
/// RGBA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeCost {
    Bytes(u64),
    FrameOutsideScreen,
}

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

/// A palette image decodes to RGBA.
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
            Some(0x21) => match skip_blocks(at + 2) {
                Some(next) => at = next,
                None => break,
            },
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

fn webp_frames(b: &[u8]) -> u64 {
    let mut frames = 0u64;
    let mut at = 12usize;
    while let (Some(id), Some(len)) = (b.get(at..at + 4), le_u32(b, at + 4)) {
        if id == b"ANMF" {
            frames += 1;
        }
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

pub fn is_animated(bytes: &[u8]) -> bool {
    let Some((width, height)) = image_size(bytes) else {
        return false;
    };
    if bytes.starts_with(b"GIF8") {
        return gif_frames(bytes, width, height).is_some_and(|frames| frames > 1);
    }
    bytes.starts_with(b"RIFF") && webp_frames(bytes) > 1
}

/// The caller checks the size of the image first ([`image_size`]).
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

pub(crate) fn read_size(reader: &mut dyn Read) -> std::io::Result<Option<(u32, u32)>> {
    let mut buf = Vec::new();
    let mut want = 64;
    let mut eof = false;
    let mut skipped = 0;
    loop {
        if buf.len() < want && !eof {
            let missing = (want - buf.len()) as u64;
            (&mut *reader).take(missing).read_to_end(&mut buf)?;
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
            Probe::Skip(n) => {
                skipped += n;
                if skipped > MAX_SKIPPED_JPEG_BYTES {
                    return Ok(None);
                }
                let unread = n.saturating_sub(buf.len()) as u64;
                buf.drain(2..n.min(buf.len()));
                std::io::copy(&mut (&mut *reader).take(unread), &mut std::io::sink())?;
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

fn jpeg(b: &[u8]) -> Probe {
    let mut i = 2;
    let more = |i, n| {
        if i > 2 {
            Probe::Skip(i)
        } else {
            Probe::Need(n)
        }
    };
    loop {
        // zune-jpeg, the decoder of the window, passes over each byte before a marker, and over
        // each FF and 00 between the FF of the marker and its code.
        while b.get(i).is_some_and(|&byte| byte != 0xFF) {
            i += 1;
        }
        let mut at = i + 1;
        while matches!(b.get(at), Some(0x00 | 0xFF)) {
            at += 1;
        }
        let Some(&marker) = b.get(at) else {
            return more(i, at + 1);
        };
        match marker {
            0x01 | 0xD8 | 0xD0..=0xD7 => {
                i = at + 1;
                continue;
            }
            0xD9 | 0xDA => return Probe::Invalid,
            _ => {}
        }
        let Some(len) = be_u16(b, at + 1).map(usize::from) else {
            return more(i, at + 3);
        };
        if len < 2 {
            return Probe::Invalid;
        }
        if matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
            let (Some(height), Some(width)) = (be_u16(b, at + 4), be_u16(b, at + 6)) else {
                return more(i, at + 8);
            };
            return sized(width.into(), height.into());
        }
        i = at + 1 + len;
    }
}

fn png(b: &[u8]) -> Probe {
    let (Some(width), Some(height)) = (be_u32(b, 16), be_u32(b, 20)) else {
        return Probe::Need(24);
    };
    if &b[..8] != b"\x89PNG\r\n\x1a\n" || &b[12..16] != b"IHDR" {
        return Probe::Invalid;
    }
    sized(width, height)
}

fn gif(b: &[u8]) -> Probe {
    let (Some(width), Some(height)) = (le_u16(b, 6), le_u16(b, 8)) else {
        return Probe::Need(10);
    };
    if &b[..6] != b"GIF87a" && &b[..6] != b"GIF89a" {
        return Probe::Invalid;
    }
    sized(width.into(), height.into())
}

fn webp(b: &[u8]) -> Probe {
    // A lossless image of one colour can have 28 bytes.
    let needed = if b.get(12..16) == Some(b"VP8L") {
        25
    } else {
        30
    };
    if b.len() < needed {
        return Probe::Need(needed);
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

/// A negative height is a bitmap stored from the top down.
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
