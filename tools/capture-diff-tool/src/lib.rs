//! Compares the captures of the screens with the last approved captures
//! (`docs/platforms/vm-linux.md`, "The comparison with the approved captures").
//!
//! A capture is a PNG file `<theme>-<screen>.png` of a folder that a capture command writes,
//! for example `target/linux-box-captures/`. The approved captures are the files of the
//! same names in another folder, by default `target/approved-captures/`. `compare` gives
//! one [`Report`] for each capture, and writes a diff PNG for each changed screen, so an
//! agent reads only the captures of the screens that changed.
//!
//! The approved captures stay out of git (`/target` of `.gitignore`): each holder of a
//! checkout keeps its own. The defaults [`DEFAULT_THRESHOLD`] (16 of 255) and
//! [`DEFAULT_MIN_PIXELS`] (8) let a small shift of the antialiasing pass; a change of one
//! glyph changes more than 8 pixels. The diff PNG is the new capture with each changed pixel
//! tinted red, and a red frame around the changed area.

use image::{Rgb, RgbImage, RgbaImage};
use std::path::{Path, PathBuf};

/// The default threshold: a pixel changed only if a channel differs by more than this.
pub const DEFAULT_THRESHOLD: u8 = 16;
/// The default count: a screen changed only if more than this number of pixels changed.
pub const DEFAULT_MIN_PIXELS: u64 = 8;

/// The red of the frame around the changed area.
const RED: Rgb<u8> = Rgb([255, 0, 0]);
/// The frame keeps this distance in pixels from the changed area.
const MARGIN: u32 = 2;
/// The width of the frame in pixels.
const FRAME: u32 = 2;

/// The limits of the noise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// A pixel changed only if a channel (red, green, blue, or alpha) differs by more than
    /// this value.
    pub threshold: u8,
    /// A screen changed only if more than this number of pixels changed.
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

/// The bounding box of the changed pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// The result for one screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// No more than the allowed number of pixels changed.
    Same,
    /// The approved folder has no capture of this name.
    New,
    /// The two captures have other dimensions: (width, height) of each.
    Size {
        approved: (u32, u32),
        new: (u32, u32),
    },
    /// The screen changed: the count of changed pixels, their bounding box, and the diff PNG.
    Changed {
        pixels: u64,
        area: Area,
        diff: PathBuf,
    },
}

/// The report of one capture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// The file name without `.png`, for example `dark-library`.
    pub name: String,
    /// The new capture.
    pub path: PathBuf,
    pub verdict: Verdict,
}

/// The changed pixels of two captures of the same dimensions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub pixels: u64,
    /// The bounding box of the changed pixels, or `None` if no pixel changed.
    pub area: Option<Area>,
    /// One entry for each pixel, row by row: `true` if the pixel changed.
    pub mask: Vec<bool>,
}

/// Finds the pixels where a channel of `new` differs from `approved` by more than
/// `threshold`. The two images have the same dimensions.
pub fn changes(approved: &RgbaImage, new: &RgbaImage, threshold: u8) -> Change {
    let mut mask = Vec::with_capacity(new.as_raw().len() / 4);
    let mut pixels = 0;
    let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
    for (a, (x, y, b)) in approved.pixels().zip(new.enumerate_pixels()) {
        let changed =
            a.0.iter()
                .zip(b.0.iter())
                .any(|(a, b)| a.abs_diff(*b) > threshold);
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

/// The new capture with the changed pixels tinted red and a red frame around the area.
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

/// The PNG files directly in `folder`, by name without `.png`, sorted.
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

/// Compares each capture of `new` with the capture of the same name in `approved`. Writes
/// a diff PNG of each changed screen into `out`, and removes the old diff PNG of each
/// screen that did not change. Returns one report for each capture, sorted by name.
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

/// The line of a report. The line of a screen that differs ends with the PNG to read.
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

/// Copies the captures of `new` into `approved`, so that they become the last approved
/// captures. `names` gives the captures, with or without `.png`; without names, every
/// capture of `new`. If a name is not a capture of `new`, copies nothing. Returns the names
/// of the copied captures.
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
