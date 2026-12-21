//! Runs the rules of the spine made from the cover (`ryn_library3d::ground`) on covers, to
//! check the thresholds and to measure the time (`docs/library/3d.md`, "Real covers and
//! spines").
//!
//! ```text
//! cargo run --release -p ryn-library3d --example ground -- [--out DIR] COVER.ppm...
//! ```
//!
//! Each cover is a binary PPM file (P6, 8 bits), for example the grid thumbnail
//! (`magick cover.jpg -resize 320x480 -depth 8 -type TrueColor cover.ppm`). The example
//! prints, for each cover, the detail of the left strip, the kind of the ground, the ink,
//! the panel, and the time of `ground()` (the median of 20 runs). With `--out DIR`, it
//! writes each spine image to `DIR/<name>.ppm`, with the ink as a bar at the head. Keep the
//! images of the owner's covers in `.design-cache/`, never in the repository.

use std::path::{Path, PathBuf};
use std::time::Instant;

use ryn_api::{SPINE_IMAGE_HEIGHT, SPINE_IMAGE_WIDTH};
use ryn_library3d::ground::{Ground, OUTLIERS, ground, luminance, strip_detail, title_rows};

/// The range of the relative luminance of the blocks of 8 × 8 pixels of the ground under
/// the title, without the outliers at each end.
fn variation(g: &Ground) -> f32 {
    let (top, bottom) = title_rows();
    let w = SPINE_IMAGE_WIDTH;
    let mut lum = Vec::new();
    for y0 in (top..bottom).step_by(8) {
        for x0 in (0..w).step_by(8) {
            let mut sum = [0u32; 3];
            let mut n = 0;
            for y in y0..(y0 + 8).min(bottom) {
                for x in x0..x0 + 8 {
                    let i = ((y * w + x) * 4) as usize;
                    for (s, v) in sum.iter_mut().zip(&g.rgba[i..i + 3]) {
                        *s += u32::from(*v);
                    }
                    n += 1;
                }
            }
            let c = sum.map(|s| (s / n) as u8);
            lum.push(luminance(ryn_api::Rgb(c[0], c[1], c[2])));
        }
    }
    lum.sort_by(f32::total_cmp);
    let at = |p: f32| lum[((lum.len() - 1) as f32 * p).round() as usize];
    at(1.0 - OUTLIERS) - at(OUTLIERS)
}

fn read_ppm(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut fields = Vec::new();
    let mut i = 0;
    while fields.len() < 4 {
        while i < data.len() && data[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < data.len() && data[i] == b'#' {
            while i < data.len() && data[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let start = i;
        while i < data.len() && !data[i].is_ascii_whitespace() {
            i += 1;
        }
        if start == i {
            return Err(format!("{}: not a PPM file", path.display()));
        }
        fields.push(String::from_utf8_lossy(&data[start..i]).into_owned());
    }
    i += 1;
    let number = |s: &str| {
        s.parse::<u32>()
            .map_err(|_| format!("{}: bad header", path.display()))
    };
    if fields[0] != "P6" || number(&fields[3])? != 255 {
        return Err(format!("{}: not an 8-bit P6 file", path.display()));
    }
    let (w, h) = (number(&fields[1])?, number(&fields[2])?);
    let len = (w * h * 3) as usize;
    let pixels = data
        .get(i..i + len)
        .ok_or_else(|| format!("{}: short file", path.display()))?;
    Ok((w, h, pixels.to_vec()))
}

fn main() {
    let mut out: Option<PathBuf> = None;
    let mut covers = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--out" {
            out = args.next().map(PathBuf::from);
        } else {
            covers.push(PathBuf::from(arg));
        }
    }
    let (mut plain, mut column) = (0, 0);
    for path in &covers {
        let (w, h, rgb) = match read_ppm(path) {
            Ok(image) => image,
            Err(e) => {
                eprintln!("{e}");
                continue;
            }
        };
        let mut times: Vec<f64> = (0..20)
            .map(|_| {
                let start = Instant::now();
                std::hint::black_box(ground(w, h, std::hint::black_box(&rgb)));
                start.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        times.sort_by(f64::total_cmp);
        let (Some(detail), Some(g)) = (strip_detail(w, h, &rgb), ground(w, h, &rgb)) else {
            eprintln!("{}: empty image", path.display());
            continue;
        };
        if g.plain {
            plain += 1;
        } else {
            column += 1;
        }
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        println!(
            "{name:52} {w:4}x{h:<4} step {:5.2} sharp {:4.2} {:6} ink #{:06x} panel {:7} var {:.2} {:.2} ms",
            detail.mean_step,
            detail.sharp_rows,
            if g.plain { "strip" } else { "column" },
            g.ink.to_u32(),
            g.panel
                .map_or("-".into(), |p| format!("#{:06x}", p.to_u32())),
            variation(&g),
            times[times.len() / 2],
        );
        if let Some(dir) = &out {
            let (sw, sh) = (SPINE_IMAGE_WIDTH as usize, SPINE_IMAGE_HEIGHT as usize);
            let mut ppm = format!("P6\n{sw} {sh}\n255\n").into_bytes();
            for (i, p) in g.rgba.chunks_exact(4).enumerate() {
                let (x, y) = (i % sw, i / sw);
                let ink_bar = y < 12 && (16..48).contains(&x);
                if ink_bar {
                    ppm.extend_from_slice(&[g.ink.0, g.ink.1, g.ink.2]);
                } else {
                    ppm.extend_from_slice(&p[..3]);
                }
            }
            let file = dir.join(format!("{name}.ppm"));
            if let Err(e) = std::fs::write(&file, ppm) {
                eprintln!("{}: {e}", file.display());
            }
        }
    }
    println!("{plain} strips, {column} columns");
}
