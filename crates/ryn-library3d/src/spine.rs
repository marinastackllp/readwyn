use ryn_api::{Library3dBook, Rgb};

use crate::physical::DEFAULT_PAGES;
use crate::rng::Rng;

pub const GROUPS: usize = 5;
const ROUNDS: usize = 10;
const SAME: f32 = 16.0 * 16.0;

fn luma(p: [u8; 3]) -> u32 {
    299 * u32::from(p[0]) + 587 * u32::from(p[1]) + 114 * u32::from(p[2])
}

fn distance(a: [u8; 3], b: [f32; 3]) -> f32 {
    let [x, y, z] = [0, 1, 2].map(|i| f32::from(a[i]) - b[i]);
    x * x + y * y + z * z
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorGroup {
    pub color: Rgb,
    pub pixels: usize,
}

/// The first of the nearest centres, or 0 without a centre.
pub(crate) fn nearest(p: [u8; 3], centres: &[[f32; 3]]) -> usize {
    let mut best = (0, f32::INFINITY);
    for (g, centre) in centres.iter().enumerate() {
        let d = distance(p, *centre);
        if d < best.1 {
            best = (g, d);
        }
    }
    best.0
}

/// Of two colours at the same distance, the one that comes first in the cover.
fn farthest(pixels: &[[u8; 3]], colours: &[([u8; 3], usize)], centres: &[[f32; 3]]) -> [u8; 3] {
    let far = |p: [u8; 3]| distance(p, centres[nearest(p, centres)]);
    let most = colours.iter().map(|c| far(c.0)).fold(0.0, f32::max);
    let mut of_most = colours.iter().map(|c| c.0).filter(|p| far(*p) == most);
    match (of_most.next(), of_most.next()) {
        (Some(only), None) => only,
        _ => *pixels
            .iter()
            .find(|p| far(**p) == most)
            .expect("the farthest colour is a colour of a pixel"),
    }
}

/// The start points are fixed, so that the same cover always gives the same groups. A start point
/// near an earlier one moves to the farthest pixel, so that a small colour, for example the title,
/// gets a group of its own.
pub fn color_groups(pixels: &[[u8; 3]]) -> Vec<ColorGroup> {
    if pixels.is_empty() {
        return Vec::new();
    }
    let mut by_luma: Vec<(u32, [u8; 3])> = pixels.iter().map(|p| (luma(*p), *p)).collect();
    by_luma.sort_unstable();
    let mut centres: Vec<[f32; 3]> = (0..GROUPS)
        .map(|g| {
            let p = by_luma[(by_luma.len() * (2 * g + 1)) / (2 * GROUPS)].1;
            [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])]
        })
        .collect();
    // Many pixels can have one colour, so the rounds measure each colour once, not each pixel.
    let colours: Vec<([u8; 3], usize)> = by_luma
        .chunk_by(|a, b| a == b)
        .map(|same| (same[0].1, same.len()))
        .collect();
    for g in 1..GROUPS {
        let near =
            |c: [f32; 3], d: [f32; 3]| (0..3).map(|i| (c[i] - d[i]).powi(2)).sum::<f32>() < SAME;
        if (0..g).any(|e| near(centres[g], centres[e])) {
            let p = farthest(pixels, &colours, &centres[..g]);
            centres[g] = [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])];
        }
    }
    let mut group = vec![GROUPS; colours.len()];
    let mut sizes = [0usize; GROUPS];
    for _ in 0..ROUNDS {
        let mut moved = false;
        let mut sums = [[0f64; 3]; GROUPS];
        sizes = [0; GROUPS];
        for (&(p, count), group) in colours.iter().zip(&mut group) {
            let nearest = nearest(p, &centres);
            moved |= *group != nearest;
            *group = nearest;
            for c in 0..3 {
                sums[nearest][c] += f64::from(p[c]) * count as f64;
            }
            sizes[nearest] += count;
        }
        if !moved {
            break;
        }
        for g in 0..GROUPS {
            if sizes[g] > 0 {
                let n = sizes[g] as f64;
                centres[g] = [
                    (sums[g][0] / n) as f32,
                    (sums[g][1] / n) as f32,
                    (sums[g][2] / n) as f32,
                ];
            }
        }
    }
    let channel = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    (0..GROUPS)
        .map(|g| ColorGroup {
            color: Rgb(
                channel(centres[g][0]),
                channel(centres[g][1]),
                channel(centres[g][2]),
            ),
            pixels: sizes[g],
        })
        .collect()
}

pub fn cover_color(pixels: &[[u8; 3]]) -> Option<Rgb> {
    let groups = color_groups(pixels);
    (0..groups.len())
        .max_by(|&a, &b| groups[a].pixels.cmp(&groups[b].pixels).then(b.cmp(&a)))
        .map(|g| groups[g].color)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpineDirection {
    TopToBottom,
    BottomToTop,
    Upright,
    Blank,
}

/// Printers of print-on-demand books allow spine text from about 80 pages on (KDP help, "Spine
/// text").
pub const MIN_TEXT_PAGES: u32 = 80;

pub const BOTTOM_TO_TOP_SHARE: f64 = 0.6;

pub const BOTH_WAYS: &[&str] = &[
    "de", "ger", "deu", "fr", "fre", "fra", "nl", "dut", "nld", "da", "dan", "no", "nor", "nb",
    "nob", "nn", "nno", "sv", "swe", "es", "spa", "it", "ita", "pt", "por",
];

pub const UPRIGHT: &[&str] = &["ja", "jpn", "zh", "chi", "zho"];

pub fn spine_direction(book: &Library3dBook) -> SpineDirection {
    if book.pages.unwrap_or(DEFAULT_PAGES) < MIN_TEXT_PAGES {
        return SpineDirection::Blank;
    }
    let language = book
        .language
        .as_deref()
        .unwrap_or("")
        .split(['-', '_'])
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if UPRIGHT.contains(&language.as_str()) {
        SpineDirection::Upright
    } else if BOTH_WAYS.contains(&language.as_str())
        // Not UI text: the seed of a random choice.
        && Rng::for_book(book.id, "spine direction").chance(BOTTOM_TO_TOP_SHARE)
    {
        SpineDirection::BottomToTop
    } else {
        SpineDirection::TopToBottom
    }
}

#[cfg(test)]
#[path = "spine_tests.rs"]
mod tests;
