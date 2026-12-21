//! A minimal PNG encoder for the decoded images of a PDF.

use std::collections::HashMap;
use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    // The PDF decoder limits an image to 256 MiB of samples, so a chunk fits in a `u32`.
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = flate2::Crc::new();
    crc.update(data);
    crc.sum()
}

/// Encodes 8-bit pixels with 1 (gray), 2 (gray and alpha), 3 (RGB), or 4 (RGBA)
/// channels. An image of at most 256 colors gets a palette, with as few bits a pixel
/// as its colors need: a scanned page of two colors takes one bit a pixel.
pub fn encode(width: u32, height: u32, channels: u8, pixels: &[u8]) -> Vec<u8> {
    if let Some((palette, indices)) = palette(width, height, channels, pixels) {
        return encode_palette(width, height, &palette, &indices);
    }
    let color_type = match channels {
        1 => 0u8,
        2 => 4,
        3 => 2,
        _ => 6,
    };
    let row = width as usize * usize::from(channels);
    let mut raw = Vec::with_capacity((row + 1) * height as usize);
    let mut previous = vec![0u8; row];
    for y in 0..height as usize {
        let source = pixels.get(y * row..(y + 1) * row).unwrap_or(&[]);
        let mut line = vec![0u8; row];
        line[..source.len()].copy_from_slice(source);
        if y > 0 && line == previous {
            // A row like the row above it (a plain area, or the padding of a short
            // stream): the Up filter makes zeros, and it wins unless every byte is 0 or
            // 255. The same choice as below, without a cost count over the row.
            if line.iter().any(|&a| a != 0 && a != 255) {
                raw.push(2);
                raw.resize(raw.len() + row, 0);
            } else {
                raw.push(0);
                raw.extend_from_slice(&line);
            }
            continue;
        }
        // The Up filter where it helps (a cheap choice per row).
        let up_cost: u64 = line
            .iter()
            .zip(&previous)
            .map(|(a, b)| u64::from(a.wrapping_sub(*b).min(b.wrapping_sub(*a))))
            .sum();
        let none_cost: u64 = line.iter().map(|&a| u64::from(a.min(255 - a))).sum();
        if y > 0 && up_cost < none_cost {
            raw.push(2);
            raw.extend(line.iter().zip(&previous).map(|(a, b)| a.wrapping_sub(*b)));
        } else {
            raw.push(0);
            raw.extend_from_slice(&line);
        }
        previous = line;
    }
    finish(width, height, 8, color_type, &[], &raw)
}

/// Encodes palette indices, packed `bits` bits a pixel with each row on a new byte as a
/// PDF stores them, and their palette (`channels` bytes a color: 1 gray, 3 RGB). The
/// rows go into the PNG as they are.
pub fn encode_indexed(
    width: u32,
    height: u32,
    bits: u8,
    channels: u8,
    palette: &[u8],
    data: &[u8],
) -> Vec<u8> {
    let row = (width as usize * usize::from(bits)).div_ceil(8);
    let mut raw = Vec::with_capacity((row + 1) * height as usize);
    for y in 0..height as usize {
        raw.push(0);
        let line = data.get(y * row..(y + 1) * row).unwrap_or(&[]);
        raw.extend_from_slice(line);
        raw.resize(raw.len() + row - line.len(), 0);
    }
    let colors: Vec<u8> = palette
        .chunks_exact(usize::from(channels).max(1))
        .flat_map(|c| match c {
            [g] => [*g, *g, *g],
            [r, g, b, ..] => [*r, *g, *b],
            _ => [0, 0, 0],
        })
        .collect();
    finish(width, height, bits, 3, &[(b"PLTE", colors)], &raw)
}

/// The colors of an image (RGBA, in the order they first occur) and the index of each
/// pixel, if the image has at most 256 colors.
fn palette(
    width: u32,
    height: u32,
    channels: u8,
    pixels: &[u8],
) -> Option<(Vec<[u8; 4]>, Vec<u8>)> {
    let n = usize::from(channels);
    if n == 0 {
        return None;
    }
    let count = width as usize * height as usize;
    let pixels = pixels.get(..count * n)?;
    let row = width as usize * n;
    let rgba = |p: &[u8]| -> [u8; 4] {
        match p {
            [g] => [*g, *g, *g, 255],
            [g, a] => [*g, *g, *g, *a],
            [r, g, b] => [*r, *g, *b, 255],
            [r, g, b, a] => [*r, *g, *b, *a],
            _ => [0, 0, 0, 255],
        }
    };
    let mut colors: Vec<[u8; 4]> = Vec::new();
    // The index of each color, so that a pixel of an image of many colors costs one
    // lookup, not a pass over up to 256 colors.
    let mut index_of: HashMap<[u8; 4], u8> = HashMap::new();
    let mut indices = Vec::with_capacity(count);
    // The last pixel and its index: neighbors usually share a color.
    let mut last: Option<(&[u8], u8)> = None;
    // The row above: a row like it takes its indices.
    let mut previous: Option<&[u8]> = None;
    for line in pixels.chunks_exact(row.max(1)) {
        if previous == Some(line) {
            let start = indices.len() - width as usize;
            indices.extend_from_within(start..);
            continue;
        }
        for p in line.chunks_exact(n) {
            if let Some((q, index)) = last
                && q == p
            {
                indices.push(index);
                continue;
            }
            let color = rgba(p);
            // A few colors are faster to search than to hash.
            let found = if colors.len() <= 16 {
                colors.iter().position(|c| *c == color).map(|i| i as u8)
            } else {
                index_of.get(&color).copied()
            };
            let index = match found {
                Some(i) => i,
                None if colors.len() < 256 => {
                    let i = colors.len() as u8;
                    colors.push(color);
                    index_of.insert(color, i);
                    i
                }
                None => return None,
            };
            indices.push(index);
            last = Some((p, index));
        }
        previous = Some(line);
    }
    Some((colors, indices))
}

/// Encodes an image as indices into a palette, at 1, 2, 4, or 8 bits a pixel.
fn encode_palette(width: u32, height: u32, colors: &[[u8; 4]], indices: &[u8]) -> Vec<u8> {
    let bits: u8 = match colors.len() {
        0..=2 => 1,
        3..=4 => 2,
        5..=16 => 4,
        _ => 8,
    };
    let per_byte = 8 / usize::from(bits);
    let width = width as usize;
    let row = width.div_ceil(per_byte);
    let mut raw = Vec::with_capacity((row + 1) * height as usize);
    // The indices of the row above and the place of its packed bytes in `raw`.
    let mut previous: Option<(&[u8], usize, usize)> = None;
    for line in indices.chunks(width.max(1)) {
        // Filter type 0 (None), the usual choice for a palette image.
        raw.push(0);
        let start = raw.len();
        if let Some((above, at, len)) = previous
            && above == line
        {
            raw.extend_from_within(at..at + len);
            continue;
        }
        for group in line.chunks(per_byte) {
            let mut byte = 0u8;
            for (k, &index) in group.iter().enumerate() {
                byte |= index << (8 - usize::from(bits) * (k + 1));
            }
            raw.push(byte);
        }
        previous = Some((line, start, raw.len() - start));
    }
    let mut chunks: Vec<(&[u8; 4], Vec<u8>)> = vec![(
        b"PLTE",
        colors.iter().flat_map(|c| [c[0], c[1], c[2]]).collect(),
    )];
    if colors.iter().any(|c| c[3] != 255) {
        chunks.push((b"tRNS", colors.iter().map(|c| c[3]).collect()));
    }
    finish(width as u32, height, bits, 3, &chunks, &raw)
}

/// Compresses the filtered rows and writes the PNG file.
fn finish(
    width: u32,
    height: u32,
    bits: u8,
    color_type: u8,
    chunks: &[(&[u8; 4], Vec<u8>)],
    raw: &[u8],
) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(raw)
        .expect("a `ZlibEncoder` over a `Vec` has no I/O that can fail");
    let compressed = encoder
        .finish()
        .expect("a `ZlibEncoder` over a `Vec` has no I/O that can fail");
    let mut out = Vec::with_capacity(compressed.len() + 64);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[bits, color_type, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    for (kind, data) in chunks {
        chunk(&mut out, kind, data);
    }
    chunk(&mut out, b"IDAT", &compressed);
    chunk(&mut out, b"IEND", &[]);
    out
}

#[cfg(test)]
#[path = "png_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "png_row_and_palette_lookup_tests.rs"]
mod png_row_and_palette_lookup_tests;
