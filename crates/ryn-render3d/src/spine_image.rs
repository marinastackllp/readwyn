//! The CPU work of the spine image atlas and of the cover images (docs/engine/render3d.md, "The
//! spine image atlas" and "The book taken out"): the worker thread of the spines scales a
//! spine image to its slot, paints the panel behind the title, takes the mean colour, and
//! makes the mip levels, all in linear light. The Metal renderer and the renderer of Linux
//! share this code.

use crate::{
    SpineImage, SpineImageKind, Texture,
    tone_map::{srgb_decode, srgb_encode},
};

/// The mip levels of a slot stop at this width.
pub(crate) const SMALLEST_MIP: u32 = 4;
/// The offsets of the mip levels in an upload buffer are multiples of this.
pub(crate) const ALIGN: u64 = 256;

/// The byte offsets and sizes (offset, width, height) of the mip levels of one slot image of
/// `bytes` bytes per pixel, from `w` × `h` down to a width of [`SMALLEST_MIP`].
pub(crate) fn mip_layout(w: u32, h: u32, bytes: u32) -> Vec<(u64, u32, u32)> {
    let mut levels = Vec::new();
    let mut offset = 0u64;
    let (mut lw, mut lh) = (w, h);
    loop {
        levels.push((offset, lw, lh));
        offset += (lw as u64 * lh as u64 * bytes as u64).div_ceil(ALIGN) * ALIGN;
        if lw / 2 < SMALLEST_MIP || lh / 2 == 0 {
            break;
        }
        lw /= 2;
        lh /= 2;
    }
    levels
}

pub(crate) fn layout_size(levels: &[(u64, u32, u32)], bytes: u32) -> u64 {
    let (o, w, h) = *levels.last().expect("mip_layout gives at least one level");
    o + (w as u64 * h as u64 * bytes as u64).div_ceil(ALIGN) * ALIGN
}

/// The panel behind the title reaches this far beyond the ink at the head and the tail, in
/// millimetres of the spine.
const PANEL_MARGIN_MM: f32 = 3.0;
/// Blocks of text closer than this along the spine share one panel, in millimetres.
const PANEL_GAP_MM: f32 = 8.0;

pub(crate) struct SlotImage {
    pub kind: SpineImageKind,
    /// The mean colour of the image in the slot, linear RGB: the far colour of the book
    /// (beyond the slots of the atlas). The renderer sets it when the image comes, so the
    /// spine does not change colour when it loses its slot.
    pub mean: [f32; 3],
    pub ink: [f32; 3],
}

/// Makes the image of a slot of `w` × `h` from a spine image: the image scaled to the slot,
/// and over a ground with a panel, the panel behind the title (`coverage`: the title in the
/// slot of the title atlas, `cw` × `ch` bytes; `height_mm`: the height of the spine).
/// Writes level 0 and its mip levels (a box filter in linear light) into `out` at the
/// offsets of `levels` (RGBA8 sRGB). `None`: the image has no pixels.
pub(crate) fn write_slot_image(
    image: &SpineImage,
    coverage: Option<(&[u8], usize, usize)>,
    height_mm: f32,
    levels: &[(u64, u32, u32)],
    out: &mut [u8],
) -> Option<SlotImage> {
    let (w, h) = (levels[0].1 as usize, levels[0].2 as usize);
    let mut pixels = scaled_linear(&image.image, w, h)?;
    if let (SpineImageKind::Ground, Some(panel), Some((cov, cw, ch))) =
        (image.kind, image.panel, coverage)
    {
        // A panel across the spine behind each block of text (the title, the surname),
        // with a margin at the head and the tail of the block.
        let per_mm = ch as f32 / height_mm.max(1.0);
        let scale = h as f32 / ch as f32;
        let margin = PANEL_MARGIN_MM * per_mm * scale;
        for (r0, r1) in ink_blocks(cov, cw, ch, (PANEL_GAP_MM * per_mm) as usize) {
            let y0 = ((r0 as f32 * scale - margin).floor().max(0.0)) as usize;
            let y1 = (((r1 + 1) as f32 * scale + margin).ceil() as usize).min(h);
            for p in &mut pixels[y0 * w..y1 * w] {
                *p = [panel[0], panel[1], panel[2]];
            }
        }
    }
    let n = pixels.len() as f32;
    let sum = pixels
        .iter()
        .fold([0.0f32; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]);
    write_mips_linear(pixels, w, h, levels, out);
    Some(SlotImage {
        kind: image.kind,
        mean: sum.map(|s| s / n),
        ink: image.ink,
    })
}

/// The blocks of rows with ink of a title coverage (first and last row of each): rows of
/// ink less than `gap` rows apart are one block.
fn ink_blocks(coverage: &[u8], w: usize, h: usize, gap: usize) -> Vec<(usize, usize)> {
    let mut blocks: Vec<(usize, usize)> = Vec::new();
    for y in 0..h {
        if !coverage[y * w..(y + 1) * w].iter().any(|&c| c > 32) {
            continue;
        }
        match blocks.last_mut() {
            Some(b) if y - b.1 <= gap.max(1) => b.1 = y,
            _ => blocks.push((y, y)),
        }
    }
    blocks
}

fn srgb_table() -> &'static [f32; 256] {
    static TABLE: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| std::array::from_fn(|i| srgb_decode(i as f32 / 255.0)))
}

/// The image in linear RGB, scaled to `w` × `h`: an area average where it shrinks, a linear
/// interpolation where it grows. `None`: the image has no pixels or the wrong length.
fn scaled_linear(t: &Texture, w: usize, h: usize) -> Option<Vec<[f32; 3]>> {
    let (sw, sh) = (t.width as usize, t.height as usize);
    if sw == 0 || sh == 0 || t.rgba.len() != sw * sh * 4 || w == 0 || h == 0 {
        return None;
    }
    let table = srgb_table();
    let srgb = t.color_space == crate::ColorSpace::Srgb;
    let src: Vec<[f32; 3]> = t
        .rgba
        .chunks_exact(4)
        .map(|p| {
            if srgb {
                [
                    table[p[0] as usize],
                    table[p[1] as usize],
                    table[p[2] as usize],
                ]
            } else {
                [p[0], p[1], p[2]].map(|v| v as f32 / 255.0)
            }
        })
        .collect();
    let wx = weights(sw, w);
    let wy = weights(sh, h);
    let mut rows = vec![[0.0f32; 3]; w * sh];
    for y in 0..sh {
        for (x, ws) in wx.iter().enumerate() {
            let mut c = [0.0f32; 3];
            for &(i, k) in ws {
                let p = src[y * sw + i];
                c = [c[0] + p[0] * k, c[1] + p[1] * k, c[2] + p[2] * k];
            }
            rows[y * w + x] = c;
        }
    }
    let mut out = vec![[0.0f32; 3]; w * h];
    for (y, ws) in wy.iter().enumerate() {
        for x in 0..w {
            let mut c = [0.0f32; 3];
            for &(i, k) in ws {
                let p = rows[i * w + x];
                c = [c[0] + p[0] * k, c[1] + p[1] * k, c[2] + p[2] * k];
            }
            out[y * w + x] = c;
        }
    }
    Some(out)
}

/// The source pixels and their weights for each of `dst` pixels from `src` pixels.
fn weights(src: usize, dst: usize) -> Vec<Vec<(usize, f32)>> {
    let s = src as f32 / dst as f32;
    (0..dst)
        .map(|i| {
            if s > 1.0 {
                let (a, b) = (i as f32 * s, (i + 1) as f32 * s);
                let mut ws = Vec::new();
                let mut j = a.floor() as usize;
                while (j as f32) < b && j < src {
                    let k = (b.min(j as f32 + 1.0) - a.max(j as f32)) / s;
                    if k > 0.0 {
                        ws.push((j, k));
                    }
                    j += 1;
                }
                ws
            } else {
                let x = ((i as f32 + 0.5) * s - 0.5).clamp(0.0, (src - 1) as f32);
                let j = x.floor() as usize;
                let f = x - j as f32;
                if j + 1 < src && f > 0.0 {
                    vec![(j, 1.0 - f), (j + 1, f)]
                } else {
                    vec![(j, 1.0)]
                }
            }
        })
        .collect()
}

fn write_mips_linear(
    mut current: Vec<[f32; 3]>,
    w: usize,
    h: usize,
    levels: &[(u64, u32, u32)],
    out: &mut [u8],
) {
    let (mut cw, mut ch) = (w, h);
    for (k, &(offset, lw, lh)) in levels.iter().enumerate() {
        let (lw, lh) = (lw as usize, lh as usize);
        if k > 0 {
            let mut next = vec![[0.0f32; 3]; lw * lh];
            for y in 0..lh {
                for x in 0..lw {
                    let mut c = [0.0f32; 3];
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let p = current[(2 * y + dy).min(ch - 1) * cw + (2 * x + dx).min(cw - 1)];
                        c = [c[0] + p[0], c[1] + p[1], c[2] + p[2]];
                    }
                    next[y * lw + x] = c.map(|v| v * 0.25);
                }
            }
            current = next;
            (cw, ch) = (lw, lh);
        }
        let dst = &mut out[offset as usize..][..lw * lh * 4];
        for (d, p) in dst.chunks_exact_mut(4).zip(&current) {
            for c in 0..3 {
                d[c] = (srgb_encode(p[c].clamp(0.0, 1.0)) * 255.0 + 0.5) as u8;
            }
            d[3] = 255;
        }
    }
}

/// The part of a cover image at its centre with the aspect ratio `aspect` (width / height)
/// of the front board: the cover fills the board and is never stretched. An image with
/// another layout stays as it is.
pub(crate) fn crop_to_aspect(t: Texture, aspect: f32) -> Texture {
    let (w, h) = (t.width as usize, t.height as usize);
    if w == 0 || h == 0 || t.rgba.len() != w * h * 4 || aspect.is_nan() || aspect <= 0.0 {
        return t;
    }
    let own = w as f32 / h as f32;
    let (cw, ch) = if own > aspect {
        (((h as f32 * aspect).round() as usize).clamp(1, w), h)
    } else {
        (w, ((w as f32 / aspect).round() as usize).clamp(1, h))
    };
    if (cw, ch) == (w, h) {
        return t;
    }
    let (x0, y0) = ((w - cw) / 2, (h - ch) / 2);
    let mut rgba = Vec::with_capacity(cw * ch * 4);
    for y in y0..y0 + ch {
        rgba.extend_from_slice(&t.rgba[(y * w + x0) * 4..(y * w + x0 + cw) * 4]);
    }
    Texture {
        width: cw as u32,
        height: ch as u32,
        rgba,
        ..t
    }
}

#[cfg(test)]
#[path = "spine_image_tests.rs"]
mod tests;
