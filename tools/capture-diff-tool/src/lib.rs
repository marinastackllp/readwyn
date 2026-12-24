//! Compares the captures of the screens with the last approved captures.
//! The default limits let a small shift of the antialiasing pass; a change of one glyph changes
//! more than 8 pixels.

use image::{Rgb, RgbImage, Rgba, RgbaImage};
use std::path::{Path, PathBuf};

pub const DEFAULT_THRESHOLD: u8 = 16;
pub const DEFAULT_MIN_PIXELS: u64 = 8;

/// Two surfaces of the dark theme (`panel` and `ctrl`) differ by only 3.
pub const SOLID_THRESHOLD: u8 = 2;
/// In pixels. The antialiasing of a glyph or a line never fills a square of this side.
pub const SOLID_SIDE: u8 = 8;

const RED: Rgb<u8> = Rgb([255, 0, 0]);
const MARGIN: u32 = 2;
const FRAME: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub threshold: u8,
    pub min_pixels: u64,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            threshold: DEFAULT_THRESHOLD,
            min_pixels: DEFAULT_MIN_PIXELS,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Same,
    New,
    Size {
        approved: (u32, u32),
        new: (u32, u32),
    },
    Changed {
        pixels: u64,
        area: Area,
        diff: PathBuf,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub name: String,
    pub path: PathBuf,
    pub verdict: Verdict,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub pixels: u64,
    pub area: Option<Area>,
    pub mask: Vec<bool>,
}

fn differs(a: &Rgba<u8>, b: &Rgba<u8>, threshold: u8) -> bool {
    a.0.iter()
        .zip(b.0.iter())
        .any(|(a, b)| a.abs_diff(*b) > threshold)
}

fn solid_squares(approved: &RgbaImage, new: &RgbaImage) -> Vec<bool> {
    let width = new.width() as usize;
    let mut square_that_ends_at: Vec<u8> = approved
        .pixels()
        .zip(new.pixels())
        .map(|(a, b)| u8::from(differs(a, b, SOLID_THRESHOLD)))
        .collect();
    for i in width..square_that_ends_at.len() {
        if square_that_ends_at[i] > 0 && i % width > 0 {
            let smallest = square_that_ends_at[i - 1]
                .min(square_that_ends_at[i - width])
                .min(square_that_ends_at[i - width - 1]);
            square_that_ends_at[i] = (smallest + 1).min(SOLID_SIDE);
        }
    }
    let mut steps_from_corner = vec![SOLID_SIDE; square_that_ends_at.len()];
    for i in (0..square_that_ends_at.len()).rev() {
        if square_that_ends_at[i] == SOLID_SIDE {
            steps_from_corner[i] = 0;
            continue;
        }
        let right = (i % width + 1 < width).then_some(i + 1);
        let below = (i + width < steps_from_corner.len()).then_some(i + width);
        let nearest = [right, below, right.and(below).map(|b| b + 1)]
            .into_iter()
            .flatten()
            .map(|n| steps_from_corner[n])
            .min()
            .unwrap_or(SOLID_SIDE);
        steps_from_corner[i] = (nearest + 1).min(SOLID_SIDE);
    }
    steps_from_corner
        .into_iter()
        .map(|steps| steps < SOLID_SIDE)
        .collect()
}

pub fn changes(approved: &RgbaImage, new: &RgbaImage, threshold: u8) -> Change {
    let mut mask = Vec::with_capacity(new.as_raw().len() / 4);
    let mut pixels = 0;
    let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
    let pairs = approved.pixels().zip(new.enumerate_pixels());
    for ((a, (x, y, b)), solid) in pairs.zip(solid_squares(approved, new)) {
        let changed = solid || differs(a, b, threshold);
        mask.push(changed);
        if changed {
            pixels += 1;
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
        }
    }
    let area = (pixels > 0).then(|| Area {
        x: left,
        y: top,
        width: right - left + 1,
        height: bottom - top + 1,
    });
    Change { pixels, area, mask }
}

pub fn diff_image(new: &RgbaImage, change: &Change, area: Area) -> RgbImage {
    let mut out = RgbImage::from_fn(new.width(), new.height(), |x, y| {
        let p = new.get_pixel(x, y).0;
        Rgb([p[0], p[1], p[2]])
    });
    for (pixel, changed) in out.pixels_mut().zip(change.mask.iter()) {
        if *changed {
            let [r, g, b] = pixel.0;
            *pixel = Rgb([
                ((u16::from(r) + 3 * 255) / 4) as u8,
                (u16::from(g) / 4) as u8,
                (u16::from(b) / 4) as u8,
            ]);
        }
    }
    let (width, height) = out.dimensions();
    let left = area.x.saturating_sub(MARGIN + FRAME);
    let top = area.y.saturating_sub(MARGIN + FRAME);
    let right = (area.x + area.width - 1 + MARGIN + FRAME).min(width - 1);
    let bottom = (area.y + area.height - 1 + MARGIN + FRAME).min(height - 1);
    for y in top..=bottom {
        for x in left..=right {
            let on_frame =
                x < left + FRAME || x + FRAME > right || y < top + FRAME || y + FRAME > bottom;
            if on_frame {
                out.put_pixel(x, y, RED);
            }
        }
    }
    out
}

fn captures(folder: &Path) -> Result<Vec<String>, String> {
    let entries = std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", folder.display()))?;
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("png") {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
            names.push(stem.to_string());
        }
    }
    names.sort();
    Ok(names)
}

fn open(path: &Path) -> Result<RgbaImage, String> {
    image::open(path)
        .map(|image| image.to_rgba8())
        .map_err(|e| format!("{}: {e}", path.display()))
}

pub fn compare(
    approved: &Path,
    new: &Path,
    out: &Path,
    options: &Options,
) -> Result<Vec<Report>, String> {
    let names = captures(new)?;
    if names.is_empty() {
        return Err(format!("{}: no captures (*.png)", new.display()));
    }
    let mut reports = Vec::new();
    for name in names {
        let file = format!("{name}.png");
        let path = new.join(&file);
        let diff = out.join(&file);
        let old = approved.join(&file);
        let verdict = if !old.is_file() {
            Verdict::New
        } else {
            let before = open(&old)?;
            let after = open(&path)?;
            if before.dimensions() != after.dimensions() {
                Verdict::Size {
                    approved: before.dimensions(),
                    new: after.dimensions(),
                }
            } else {
                let change = changes(&before, &after, options.threshold);
                match change.area {
                    Some(area) if change.pixels > options.min_pixels => {
                        std::fs::create_dir_all(out)
                            .map_err(|e| format!("{}: {e}", out.display()))?;
                        diff_image(&after, &change, area)
                            .save(&diff)
                            .map_err(|e| format!("{}: {e}", diff.display()))?;
                        Verdict::Changed {
                            pixels: change.pixels,
                            area,
                            diff: diff.clone(),
                        }
                    }
                    _ => Verdict::Same,
                }
            }
        };
        if !matches!(verdict, Verdict::Changed { .. }) && diff.is_file() {
            std::fs::remove_file(&diff).map_err(|e| format!("{}: {e}", diff.display()))?;
        }
        reports.push(Report {
            name,
            path,
            verdict,
        });
    }
    Ok(reports)
}

pub fn line(report: &Report) -> String {
    let name = &report.name;
    match &report.verdict {
        Verdict::Same => format!("{name} same"),
        Verdict::New => format!("{name} new {}", report.path.display()),
        Verdict::Size { approved, new } => format!(
            "{name} size {}x{} -> {}x{} {}",
            approved.0,
            approved.1,
            new.0,
            new.1,
            report.path.display()
        ),
        Verdict::Changed { pixels, area, diff } => format!(
            "{name} changed {pixels} pixels, area x={} y={} width={} height={}, diff {}",
            area.x,
            area.y,
            area.width,
            area.height,
            diff.display()
        ),
    }
}

pub fn approve(new: &Path, approved: &Path, names: &[String]) -> Result<Vec<String>, String> {
    let all = captures(new)?;
    let chosen: Vec<String> = if names.is_empty() {
        all
    } else {
        let mut chosen = Vec::new();
        for name in names {
            let name = name.strip_suffix(".png").unwrap_or(name);
            if !all.iter().any(|n| n == name) {
                return Err(format!("{}: no capture {name}.png", new.display()));
            }
            chosen.push(name.to_string());
        }
        chosen
    };
    std::fs::create_dir_all(approved).map_err(|e| format!("{}: {e}", approved.display()))?;
    for name in &chosen {
        let file = format!("{name}.png");
        let to = approved.join(&file);
        std::fs::copy(new.join(&file), &to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    Ok(chosen)
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
