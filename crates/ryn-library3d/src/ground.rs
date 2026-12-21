//! The spine made from the cover (`docs/library/3d.md`, "Real covers and spines"): the
//! ground of the spine image, the ink of the title, and the panel behind the title. The
//! rules read pixels only; the backend reads and writes the files. The result is an image
//! of 64 × 512 pixels with the head at the top (`SPINE_IMAGE_WIDTH` × `SPINE_IMAGE_HEIGHT`):
//! the ground, the ink of the title, and the panel behind the title, if any.

use ryn_api::{Rgb, SPINE_IMAGE_HEIGHT, SPINE_IMAGE_WIDTH};

use crate::spine::{GROUPS, color_groups, cover_color};

/// The version of the rules of this module. The cache of the spine images keys each image
/// by it: a change of the rules makes every ground again, so a change of the rules must
/// raise it (`a_change_of_the_rules_raises_their_version` pins the result of eight sample
/// covers to the version).
pub const RULES_VERSION: u32 = 2;

/// The left strip of the cover, the part next to the spine on a real book: from the left
/// edge to this fraction of the width.
pub const STRIP: f64 = 0.06;
/// The part of the cover that gives the column of colours: from the left edge to this
/// fraction of the width.
pub const QUARTER: f64 = 0.25;
pub const COLUMN_ROWS: usize = 32;
/// A row of the column takes the colour of a group of the left quarter only if the group
/// fills at least this share of the row (after the smoothing of the shares); else it
/// takes the main colour of the whole left quarter.
pub const ROW_DOMINANCE: f32 = 0.5;
/// The rules scale the strip to this height before they measure its detail, so that
/// the thresholds hold for a cover of any size: the height of a grid thumbnail.
pub const MEASURE_HEIGHT: usize = 480;
/// A plain strip has a mean step between neighbouring pixels of at most this many levels
/// of 255 (the step of a pair is the largest step of its three channels).
pub const PLAIN_MEAN_STEP: f32 = 6.0;
/// A step between two neighbouring columns of the strip of more than this many levels is
/// sharp.
pub const SHARP_STEP: f32 = 40.0;
/// A plain strip has a sharp step across it in at most this fraction of its rows.
pub const PLAIN_SHARP_ROWS: f32 = 0.05;
/// The ground under the title: from this fraction of the height of the spine to the
/// next. The renderer places the title and the author between the bands, nearly from the
/// head to the tail; the ground does not know their exact place.
pub const TITLE_ZONE: (f64, f64) = (0.10, 0.90);
/// The ground under the title is busy, and gets a panel, if the relative luminance of
/// its blocks of 8 × 8 pixels varies by more than this (without the [`OUTLIERS`] at each
/// end).
pub const PANEL_VARIATION: f32 = 0.4;
/// The least contrast ratio of the ink to the ground under the title (WCAG).
pub const MIN_CONTRAST: f32 = 4.5;
/// The ground under the title gets a panel if no ink reaches this contrast ratio on every
/// part of it: the least contrast of large text (WCAG). A title on a spine is large text.
pub const LEGIBLE_CONTRAST: f32 = 3.0;
/// The measures of the ground under the title leave out this share of its blocks at each
/// end, so that a thin line (a crack, a rule) does not count.
pub const OUTLIERS: f32 = 0.05;
/// A colour group of the cover can be the ink if it has this share of the pixels: the
/// size of a title on a cover.
pub const INK_SHARE: (f64, f64) = (0.02, 0.20);
/// The ink if no colour of the cover has enough contrast: the off-white and the near
/// black of the inks of the renderer (`Ink::Light`, `Ink::Dark`).
pub const OFF_WHITE: Rgb = Rgb(239, 234, 221);
pub const NEAR_BLACK: Rgb = Rgb(36, 34, 31);
/// The grain of a column of colours: each pixel is lighter or darker by up to this many
/// levels of 255.
const GRAIN: f32 = 2.5;

#[derive(Debug, Clone, PartialEq)]
pub struct Ground {
    /// RGBA8, [`SPINE_IMAGE_WIDTH`] × [`SPINE_IMAGE_HEIGHT`] pixels, the head at the top.
    pub rgba: Vec<u8>,
    pub ink: Rgb,
    /// The colour of the panel behind the title, if the ground under the title is busy.
    pub panel: Option<Rgb>,
    /// True if the left strip of the cover is plain and the ground is that strip; false if
    /// the ground is a column of the main colours of the left quarter.
    pub plain: bool,
}

/// The detail of the left strip of a cover, at [`MEASURE_HEIGHT`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Detail {
    /// The mean step between neighbouring pixels (across and along the strip), in levels
    /// of 255.
    pub mean_step: f32,
    /// The fraction of the rows with a step of more than [`SHARP_STEP`] across the strip.
    /// The step between the first two columns does not count: the edge of a scan or of
    /// a scaled image often has a line of one pixel.
    pub sharp_rows: f32,
}

impl Detail {
    pub fn plain(&self) -> bool {
        self.mean_step <= PLAIN_MEAN_STEP && self.sharp_rows <= PLAIN_SHARP_ROWS
    }
}

/// A pixel in sRGB, 0 to 255 for each channel.
type Px = [f32; 3];

/// The rows of the spine image under the title: from the first to the row before the
/// second ([`TITLE_ZONE`]).
pub fn title_rows() -> (u32, u32) {
    let h = f64::from(SPINE_IMAGE_HEIGHT);
    (
        (TITLE_ZONE.0 * h).round() as u32,
        (TITLE_ZONE.1 * h).round() as u32,
    )
}

/// The relative luminance of a colour (WCAG): 0 for black, 1 for white.
pub fn luminance(c: Rgb) -> f32 {
    0.2126 * linear(c.0) + 0.7152 * linear(c.1) + 0.0722 * linear(c.2)
}

/// The contrast ratio of two colours (WCAG): 1 to 21.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Off-white or near black, whichever has more contrast to `c`.
pub fn plain_ink(c: Rgb) -> Rgb {
    if contrast(OFF_WHITE, c) >= contrast(NEAR_BLACK, c) {
        OFF_WHITE
    } else {
        NEAR_BLACK
    }
}

fn linear(v: u8) -> f32 {
    let v = f32::from(v) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn to_rgb(p: Px) -> Rgb {
    let c = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    Rgb(c(p[0]), c(p[1]), c(p[2]))
}

/// The largest step of the three channels between two pixels.
fn step(a: Px, b: Px) -> f32 {
    (0..3).map(|c| (a[c] - b[c]).abs()).fold(0.0, f32::max)
}

/// The source pixels that each of `n` target pixels covers, of `len` source pixels, with
/// their weights: the share of the target pixel that each covers. The weights of a target
/// pixel sum to 1.
fn box_weights(len: usize, n: usize) -> Vec<Vec<(usize, f32)>> {
    let span = len as f64 / n as f64;
    (0..n)
        .map(|i| {
            let (a, b) = (i as f64 * span, (i + 1) as f64 * span);
            (a.floor() as usize..(b.ceil() as usize).min(len))
                .filter_map(|s| {
                    let overlap = b.min(s as f64 + 1.0) - a.max(s as f64);
                    (overlap > 1e-9).then_some((s, (overlap / span) as f32))
                })
                .collect()
        })
        .collect()
}

/// The columns `x0..x1` of an RGB8 image of `width` × `height` pixels, scaled to `w` × `h`
/// pixels with a box filter: each pixel is the mean of the area of the source that it
/// covers.
fn scale(
    rgb: &[u8],
    width: usize,
    height: usize,
    x0: usize,
    x1: usize,
    w: usize,
    h: usize,
) -> Vec<Px> {
    let columns = box_weights(x1 - x0, w);
    let mut rows_scaled = vec![[0.0f32; 3]; w * height];
    for y in 0..height {
        let row = &rgb[(y * width + x0) * 3..(y * width + x1) * 3];
        for (i, ws) in columns.iter().enumerate() {
            let mut p = [0.0f32; 3];
            for &(s, wt) in ws {
                for c in 0..3 {
                    p[c] += f32::from(row[s * 3 + c]) * wt;
                }
            }
            rows_scaled[y * w + i] = p;
        }
    }
    let mut out = vec![[0.0f32; 3]; w * h];
    for (j, ws) in box_weights(height, h).iter().enumerate() {
        for &(s, wt) in ws {
            for i in 0..w {
                for c in 0..3 {
                    out[j * w + i][c] += rows_scaled[s * w + i][c] * wt;
                }
            }
        }
    }
    out
}

/// The pixels of the columns `x0..x1` and the rows `y0..y1`, about `across` × `down` of
/// them at even steps: the colours as they are, not mixed.
fn sample(
    rgb: &[u8],
    width: usize,
    (x0, x1): (usize, usize),
    (y0, y1): (usize, usize),
    across: usize,
    down: usize,
) -> Vec<[u8; 3]> {
    let sx = (x1 - x0).div_ceil(across).max(1);
    let sy = (y1 - y0).div_ceil(down).max(1);
    let mut pixels = Vec::new();
    for y in (y0..y1).step_by(sy) {
        for x in (x0..x1).step_by(sx) {
            let i = (y * width + x) * 3;
            pixels.push([rgb[i], rgb[i + 1], rgb[i + 2]]);
        }
    }
    pixels
}

fn strip_columns(width: usize) -> usize {
    ((width as f64 * STRIP).round() as usize).clamp(1, width)
}

/// The detail of the left strip of a cover of `width` × `height` pixels, RGB8, rows from
/// the top. `None` for an empty image.
pub fn strip_detail(width: u32, height: u32, rgb: &[u8]) -> Option<Detail> {
    let (width, height) = (width as usize, height as usize);
    if width == 0 || height == 0 || rgb.len() < width * height * 3 {
        return None;
    }
    let columns = strip_columns(width);
    let h = MEASURE_HEIGHT;
    let w = ((columns * h) as f64 / height as f64).round().max(2.0) as usize;
    let strip = scale(rgb, width, height, 0, columns, w, h);
    let at = |x: usize, y: usize| strip[y * w + x];
    let (mut sum, mut pairs, mut sharp) = (0.0f64, 0usize, 0usize);
    for y in 0..h {
        let mut largest = 0.0f32;
        for x in 0..w {
            if x + 1 < w {
                let s = step(at(x, y), at(x + 1, y));
                sum += f64::from(s);
                pairs += 1;
                if x >= 1 || w == 2 {
                    largest = largest.max(s);
                }
            }
            if y + 1 < h {
                sum += f64::from(step(at(x, y), at(x, y + 1)));
                pairs += 1;
            }
        }
        if largest > SHARP_STEP {
            sharp += 1;
        }
    }
    Some(Detail {
        mean_step: (sum / pairs.max(1) as f64) as f32,
        sharp_rows: sharp as f32 / h as f32,
    })
}

/// A random value from -1 to 1 for the pixel (`x`, `y`), the same on every run.
fn grain(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x7feb_352d) ^ 0x5bd1_e995;
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    (h & 0xffff) as f32 / 32767.5 - 1.0
}

/// Smooths `values` over their order: a binomial filter of 5 taps, with the ends held.
fn smooth<const N: usize>(values: &mut [[f32; N]]) {
    let before = values.to_vec();
    let last = before.len() as isize - 1;
    for (i, v) in values.iter_mut().enumerate() {
        let at = |d: isize| before[(i as isize + d).clamp(0, last) as usize];
        *v = std::array::from_fn(|c| {
            (at(-2)[c] + 4.0 * at(-1)[c] + 6.0 * at(0)[c] + 4.0 * at(1)[c] + at(2)[c]) / 16.0
        });
    }
}

/// The column of colours: for each of [`COLUMN_ROWS`] rows of the cover, the main colour
/// of the left quarter in that row, smoothed over the rows, as one colour for each row of
/// the spine image. The rows share the colour groups of the whole left quarter, and a
/// row takes its main group only if the group fills [`ROW_DOMINANCE`] of the row; else
/// the row takes the main colour of the whole left quarter. A busy quarter thus gives one
/// calm colour, and a band that fills the rows (a dark head) stays.
fn column(rgb: &[u8], width: usize, height: usize) -> Vec<Px> {
    let quarter = ((width as f64 * QUARTER).round() as usize).clamp(1, width);
    let rows: Vec<Vec<[u8; 3]>> = (0..COLUMN_ROWS)
        .map(|i| {
            let y0 = i * height / COLUMN_ROWS;
            let y1 = ((i + 1) * height / COLUMN_ROWS).max(y0 + 1).min(height);
            sample(rgb, width, (0, quarter), (y0, y1), 24, 12)
        })
        .collect();
    let all: Vec<[u8; 3]> = rows.concat();
    let groups = color_groups(&all);
    let main = cover_color(&all).unwrap_or(Rgb(0, 0, 0));
    let nearest = |p: [u8; 3]| {
        (0..groups.len())
            .min_by_key(|&g| {
                let c = groups[g].color;
                (0..3)
                    .map(|i| (i32::from(p[i]) - i32::from([c.0, c.1, c.2][i])).pow(2))
                    .sum::<i32>()
            })
            .unwrap_or(0)
    };
    let mut shares: Vec<[f32; GROUPS]> = rows
        .iter()
        .map(|row| {
            let mut share = [0.0; GROUPS];
            for &p in row {
                share[nearest(p)] += 1.0 / row.len() as f32;
            }
            share
        })
        .collect();
    smooth(&mut shares);
    let mut colours: Vec<Px> =
        shares
            .iter()
            .map(|share| {
                let (g, &s) = share.iter().enumerate().fold((0, &0.0), |best, (g, s)| {
                    if *s > *best.1 { (g, s) } else { best }
                });
                let c = if s >= ROW_DOMINANCE {
                    groups[g].color
                } else {
                    main
                };
                [f32::from(c.0), f32::from(c.1), f32::from(c.2)]
            })
            .collect();
    smooth(&mut colours);
    smooth(&mut colours);
    // Between the centres of the rows, a linear blend.
    let rows_per = SPINE_IMAGE_HEIGHT as f32 / COLUMN_ROWS as f32;
    (0..SPINE_IMAGE_HEIGHT)
        .map(|y| {
            let t = ((y as f32 + 0.5) / rows_per - 0.5).clamp(0.0, (COLUMN_ROWS - 1) as f32);
            let i = (t.floor() as usize).min(COLUMN_ROWS - 2);
            let f = t - i as f32;
            [0, 1, 2].map(|ch| colours[i][ch] * (1.0 - f) + colours[i + 1][ch] * f)
        })
        .collect()
}

/// The mean colour of each block of 8 × 8 pixels of the ground under the title.
fn title_blocks(ground: &[Px]) -> Vec<Rgb> {
    let (top, bottom) = title_rows();
    let w = SPINE_IMAGE_WIDTH;
    let mut blocks = Vec::new();
    for y0 in (top..bottom).step_by(8) {
        for x0 in (0..w).step_by(8) {
            let mut sum = [0.0f32; 3];
            let mut n = 0.0;
            for y in y0..(y0 + 8).min(bottom) {
                for x in x0..(x0 + 8).min(w) {
                    let p = ground[(y * w + x) as usize];
                    for c in 0..3 {
                        sum[c] += p[c].round().clamp(0.0, 255.0);
                    }
                    n += 1.0;
                }
            }
            blocks.push(to_rgb(sum.map(|s| s / n)));
        }
    }
    blocks
}

/// The value at the share `p` of the sorted `values` (0: the least). 0 without values.
fn percentile(mut values: Vec<f32>, p: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f32::total_cmp);
    values[((values.len() - 1) as f32 * p).round() as usize]
}

/// The ink with the most contrast to the colours of `behind`: a colour group of the
/// cover with a share of [`INK_SHARE`], else off-white or near black, else white or black.
/// The contrast of an ink is its least contrast to `behind`, without the lowest
/// [`OUTLIERS`]. Gives the ink and its contrast.
fn ink(groups: &[(Rgb, f64)], behind: &[Rgb]) -> (Rgb, f32) {
    let least = |ink: Rgb| {
        let contrasts = behind.iter().map(|&b| contrast(ink, b)).collect();
        percentile(contrasts, OUTLIERS)
    };
    let best = |inks: &mut dyn Iterator<Item = Rgb>| {
        inks.map(|i| (i, least(i)))
            .fold(None, |best: Option<(Rgb, f32)>, (i, c)| match best {
                Some((_, b)) if b >= c => best,
                _ => Some((i, c)),
            })
    };
    let from_cover = best(
        &mut groups
            .iter()
            .filter(|(_, share)| (INK_SHARE.0..=INK_SHARE.1).contains(share))
            .map(|(c, _)| *c),
    );
    if let Some(found) = from_cover.filter(|(_, c)| *c >= MIN_CONTRAST) {
        return found;
    }
    let plain =
        best(&mut [OFF_WHITE, NEAR_BLACK].into_iter()).expect("a list of two inks has a best ink");
    if plain.1 >= MIN_CONTRAST {
        return plain;
    }
    best(&mut [Rgb(255, 255, 255), Rgb(0, 0, 0)].into_iter())
        .expect("a list of two inks has a best ink")
}

/// The spine of a cover of `width` × `height` pixels, RGB8, rows from the top. `None` for
/// an empty image.
///
/// - The ground: the left strip ([`STRIP`]) scaled to the spine image, if it is plain
///   ([`Detail::plain`]); else the column of the main colours of the left quarter, with a
///   faint grain.
/// - The ink: the colour group of the cover with a share of [`INK_SHARE`] and the most
///   contrast to the ground under the title; if its contrast is below [`MIN_CONTRAST`],
///   off-white or near black, whichever has more contrast; if that is below it too, white
///   or black.
/// - The panel: if the luminance of the ground under the title varies by more than
///   [`PANEL_VARIATION`], or if the ink does not reach [`LEGIBLE_CONTRAST`] on it, the
///   panel has the main colour of the ground under the title, and the ink is chosen again
///   for the panel.
pub fn ground(width: u32, height: u32, rgb: &[u8]) -> Option<Ground> {
    let detail = strip_detail(width, height, rgb)?;
    let (width, height) = (width as usize, height as usize);
    let (w, h) = (SPINE_IMAGE_WIDTH as usize, SPINE_IMAGE_HEIGHT as usize);
    let plain = detail.plain();
    let image: Vec<Px> = if plain {
        scale(rgb, width, height, 0, strip_columns(width), w, h)
    } else {
        let column = column(rgb, width, height);
        let mut image = Vec::with_capacity(w * h);
        for (y, c) in column.iter().enumerate() {
            for x in 0..w {
                let g = GRAIN * grain(x as u32, y as u32);
                image.push(c.map(|v| v + g));
            }
        }
        image
    };
    let cover = sample(rgb, width, (0, width), (0, height), 72, 108);
    let groups: Vec<(Rgb, f64)> = color_groups(&cover)
        .into_iter()
        .map(|g| (g.color, g.pixels as f64 / cover.len() as f64))
        .collect();
    let blocks = title_blocks(&image);
    let lum: Vec<f32> = blocks.iter().map(|&b| luminance(b)).collect();
    let variation = percentile(lum.clone(), 1.0 - OUTLIERS) - percentile(lum, OUTLIERS);
    let (mut ink_colour, least) = ink(&groups, &blocks);
    let mut panel = None;
    if variation > PANEL_VARIATION || least < LEGIBLE_CONTRAST {
        let pixels: Vec<[u8; 3]> = blocks.iter().map(|b| [b.0, b.1, b.2]).collect();
        let main = cover_color(&pixels)
            .expect("the title rows give blocks, and blocks give a colour group");
        ink_colour = ink(&groups, &[main]).0;
        panel = Some(main);
    }
    let mut rgba = Vec::with_capacity(w * h * 4);
    for p in image {
        let c = to_rgb(p);
        rgba.extend_from_slice(&[c.0, c.1, c.2, 255]);
    }
    Some(Ground {
        rgba,
        ink: ink_colour,
        panel,
        plain,
    })
}

#[cfg(test)]
#[path = "ground_tests.rs"]
mod tests;
