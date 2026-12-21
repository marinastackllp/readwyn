//! The colour groups of a cover, the spine colour of a book with a cover, and the direction
//! of the spine title (`docs/library/3d.md`, "Real covers and spines").

use ryn_api::{Library3dBook, Rgb};

use crate::physical::DEFAULT_PAGES;
use crate::rng::Rng;

pub const GROUPS: usize = 5;
/// The rounds of the grouping. The groups of a small cover settle in fewer.
const ROUNDS: usize = 10;
/// The squared distance under which two start points of the groups are the same colour.
const SAME: f32 = 16.0 * 16.0;

fn luma(p: [u8; 3]) -> u32 {
    299 * u32::from(p[0]) + 587 * u32::from(p[1]) + 114 * u32::from(p[2])
}

fn distance(a: [u8; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (f32::from(a[i]) - b[i]).powi(2)).sum()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorGroup {
    /// The mean colour of the pixels of the group.
    pub color: Rgb,
    pub pixels: usize,
}

/// The colour groups of a cover: the pixels fall into 5 groups of near colours
/// (k-means). The groups start at the pixels at 10 %, 30 %, 50 %, 70 %, and 90 % of the
/// brightness order, so the same cover always gives the same groups. A start point that
/// lies within 16 levels of an earlier one (a cover of one flat colour has many) moves to
/// the pixel farthest from the start points before it, so that a small colour, for example
/// the title, gets a group of its own. A group can be empty. Empty without pixels.
pub fn color_groups(pixels: &[[u8; 3]]) -> Vec<ColorGroup> {
    if pixels.is_empty() {
        return Vec::new();
    }
    let mut by_luma: Vec<[u8; 3]> = pixels.to_vec();
    by_luma.sort_by_key(|p| (luma(*p), *p));
    let mut centres: Vec<[f32; 3]> = (0..GROUPS)
        .map(|g| {
            let p = by_luma[(by_luma.len() * (2 * g + 1)) / (2 * GROUPS)];
            [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])]
        })
        .collect();
    for g in 1..GROUPS {
        let near =
            |c: [f32; 3], d: [f32; 3]| (0..3).map(|i| (c[i] - d[i]).powi(2)).sum::<f32>() < SAME;
        if (0..g).any(|e| near(centres[g], centres[e])) {
            let farthest = pixels
                .iter()
                .map(|p| {
                    (0..g)
                        .map(|e| distance(*p, centres[e]))
                        .fold(f32::MAX, f32::min)
                })
                .enumerate()
                .fold(
                    (0, -1.0),
                    |best, (i, d)| if d > best.1 { (i, d) } else { best },
                );
            let p = pixels[farthest.0];
            centres[g] = [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])];
        }
    }
    let mut group = vec![0usize; pixels.len()];
    let mut sizes = [0usize; GROUPS];
    for _ in 0..ROUNDS {
        for (i, p) in pixels.iter().enumerate() {
            group[i] = (0..GROUPS)
                .min_by(|&a, &b| distance(*p, centres[a]).total_cmp(&distance(*p, centres[b])))
                .unwrap_or(0);
        }
        let mut sums = [[0f64; 3]; GROUPS];
        sizes = [0; GROUPS];
        for (i, p) in pixels.iter().enumerate() {
            for c in 0..3 {
                sums[group[i]][c] += f64::from(p[c]);
            }
            sizes[group[i]] += 1;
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

/// The spine colour of a cover: the main colour of its pixels, the mean colour of the
/// largest of its [`color_groups`]. A cover of a few hundred pixels is enough, for
/// example 36 x 54. `None` without pixels.
pub fn cover_color(pixels: &[[u8; 3]]) -> Option<Rgb> {
    let groups = color_groups(pixels);
    // The largest group; of two of the same size, the first.
    (0..groups.len())
        .max_by(|&a, &b| groups[a].pixels.cmp(&groups[b].pixels).then(b.cmp(&a)))
        .map(|g| groups[g].color)
}

/// How the text of a spine runs (`docs/library/3d.md`, "Real covers and spines").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpineDirection {
    /// From the head to the tail, with the tops of the letters toward the front cover.
    TopToBottom,
    /// From the tail to the head, with the tops of the letters toward the back cover.
    BottomToTop,
    /// Vertical, from the head to the tail, with upright letters.
    Upright,
    Blank,
}

/// A book of fewer pages has no text on its spine: printers of print-on-demand books
/// allow spine text from about 80 pages on (KDP help, "Spine text"). The plain cover and
/// the made-up title page still show the title.
pub const MIN_TEXT_PAGES: u32 = 80;

/// The share of the books in a language of [`BOTH_WAYS`] whose title runs from the tail
/// to the head.
pub const BOTTOM_TO_TOP_SHARE: f64 = 0.6;

/// The languages whose printers set the spine title both ways, as ISO 639-1 and ISO
/// 639-2 codes: German, French, Dutch, the Scandinavian languages (Danish, Norwegian,
/// Swedish), Spanish, Italian, and Portuguese.
pub const BOTH_WAYS: &[&str] = &[
    "de", "ger", "deu", "fr", "fre", "fra", "nl", "dut", "nld", "da", "dan", "no", "nor", "nb",
    "nob", "nn", "nno", "sv", "swe", "es", "spa", "it", "ita", "pt", "por",
];

/// The languages whose spine title runs vertically from the head to the tail, with upright
/// letters: Japanese and Chinese.
pub const UPRIGHT: &[&str] = &["ja", "jpn", "zh", "chi", "zho"];

/// The direction of the spine title of `book`, from its language and its page count:
///
/// - A book of fewer than [`MIN_TEXT_PAGES`] pages (a book without a page count has
///   [`DEFAULT_PAGES`]) has no text on its spine.
/// - Japanese and Chinese run upright.
/// - The languages of [`BOTH_WAYS`] run from the tail to the head for
///   [`BOTTOM_TO_TOP_SHARE`] of the books, chosen by the book ID.
/// - Every other language, and a book without a language, runs from the head to the tail.
///
/// The language is the code as stored (ISO 639-2, for example `ger`), or an ISO 639-1
/// code, with or without a region (`de-AT`, `pt_BR`), in any case.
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
