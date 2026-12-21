//! The engraved brass plates: the labels of the sections, the signs of the runs and the
//! rooms, and the directory boards. Their text is engraved, drawn once with the fonts of the
//! spines into one atlas (Core Text, by `ryn_render3d::draw_text`); each plate shows its own
//! rectangle of it. The bake does not see a plate on a wall: a plate is 8 mm thin, and in
//! the light map of the wall behind it, it made a warm glow around its edges. The
//! irradiance probes light the plate itself.

use std::sync::OnceLock;

use ryn_library3d::layout::{self, BoardLineKind};
use ryn_render3d::{ColorSpace, SpineFonts, TextRun, Texture};

/// The fonts of the plates. The app gives its own (`set_fonts`); else the font files of the
/// checkout, else the system fonts.
static FONTS: OnceLock<SpineFonts> = OnceLock::new();

/// Sets the fonts of the plates (the faces of the spine titles). Call it once, before the
/// first scene.
pub fn set_fonts(fonts: SpineFonts) {
    let _ = FONTS.set(fonts);
}

fn fonts() -> &'static SpineFonts {
    FONTS.get_or_init(|| {
        SpineFonts::from_dir(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-ui/assets/fonts"),
        )
    })
}

/// A plate to draw: its size in metres and its text, in metres from its top-left corner.
pub struct Plate {
    pub width: f32,
    pub height: f32,
    pub runs: Vec<TextRun>,
}

/// The atlas of all plates, and the texture rectangle (u0, v0, u1, v1) of each.
pub struct Atlas {
    pub texture: Texture,
    pub rects: Vec<[f32; 4]>,
}

fn run(text: &str, rect: [f32; 4], size: f32, align: f32, sans: bool) -> TextRun {
    TextRun {
        text: text.to_string(),
        rect,
        size,
        align,
        sans,
        tracking: if sans { 0.04 } else { 0.0 },
    }
}

pub fn label(l: &layout::Label) -> Plate {
    let (w, h) = (l.width as f32, l.height as f32);
    Plate {
        width: w,
        height: h,
        runs: vec![run(
            &l.text.to_uppercase(),
            [w * 0.08, h * 0.15, w * 0.92, h * 0.78],
            h * 0.34,
            0.5,
            true,
        )],
    }
}

pub fn sign(s: &layout::Sign) -> Plate {
    let (w, h) = (s.width as f32, s.height as f32);
    let n = s.lines.len().max(1) as f32;
    let pitch = h * 0.8 / n;
    let runs = s
        .lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let top = h * 0.1 + pitch * i as f32;
            run(
                line,
                [w * 0.06, top, w * 0.94, top + pitch],
                pitch * 0.42,
                0.5,
                false,
            )
        })
        .collect();
    Plate {
        width: w,
        height: h,
        runs,
    }
}

pub fn board(b: &layout::DirectoryBoard) -> Plate {
    let (w, h) = (b.width as f32, b.height as f32);
    let mut runs = vec![
        run(
            &b.title,
            [w * 0.06, h * 0.03, w * 0.94, h * 0.11],
            h * 0.04,
            0.5,
            false,
        ),
        run(
            &b.subtitle.to_uppercase(),
            [w * 0.06, h * 0.11, w * 0.94, h * 0.16],
            h * 0.018,
            0.5,
            true,
        ),
    ];
    for line in &b.lines {
        let r = line.rect.map(|v| v as f32);
        let lh = r[3] - r[1];
        let heading = line.kind == BoardLineKind::Heading;
        let size = lh * if heading { 0.42 } else { 0.36 };
        let num = r[0] + (r[2] - r[0]) * 0.2;
        runs.push(run(
            &line.rooms,
            [r[0], r[1], num - 0.01, r[3]],
            size,
            0.0,
            true,
        ));
        let text_end = if line.range.is_some() {
            r[0] + (r[2] - r[0]) * 0.78
        } else {
            r[2]
        };
        let text = if heading {
            line.text.to_uppercase()
        } else {
            line.text.clone()
        };
        runs.push(run(&text, [num, r[1], text_end, r[3]], size, 0.0, heading));
        if let Some(range) = &line.range {
            runs.push(run(
                range,
                [text_end + 0.01, r[1], r[2], r[3]],
                size * 0.85,
                1.0,
                false,
            ));
        }
    }
    Plate {
        width: w,
        height: h,
        runs,
    }
}

/// Draws the plates into one atlas of at most 4096 pixels square: about 1,500 pixels a
/// metre, fewer if the plates need more room. The face is a pale brushed brass (the material
/// tints it) and the letters are dark, as engraved and filled.
pub fn atlas(plates: &[Plate]) -> Atlas {
    const MAX: usize = 4096;
    let area: f32 = plates.iter().map(|p| p.width * p.height).sum();
    let mut ppm = 1500.0f32;
    // Shelf packing loses some room: keep the area under 70 % of the atlas.
    let budget = (MAX * MAX) as f32 * 0.7;
    if area * ppm * ppm > budget {
        ppm = (budget / area.max(1e-6)).sqrt();
    }
    loop {
        if let Some(a) = pack(plates, ppm, MAX) {
            return a;
        }
        ppm *= 0.85;
    }
}

fn pack(plates: &[Plate], ppm: f32, max: usize) -> Option<Atlas> {
    let sizes: Vec<(usize, usize)> = plates
        .iter()
        .map(|p| {
            (
                ((p.width * ppm).ceil() as usize).clamp(4, max),
                ((p.height * ppm).ceil() as usize).clamp(4, max),
            )
        })
        .collect();
    let mut order: Vec<usize> = (0..plates.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(sizes[i].1));
    let mut places = vec![(0usize, 0usize); plates.len()];
    let (mut x, mut y, mut row) = (0usize, 0usize, 0usize);
    let mut width = 0usize;
    for &i in &order {
        let (w, h) = sizes[i];
        if x + w + 2 > max {
            x = 0;
            y += row + 2;
            row = 0;
        }
        if y + h > max {
            return None;
        }
        places[i] = (x, y);
        x += w + 2;
        width = width.max(x);
        row = row.max(h);
    }
    let height = (y + row).max(4).next_power_of_two();
    let width = width.max(4).next_power_of_two();
    let mut rgba = vec![0u8; width * height * 4];
    // The background between the plates: the face colour, so that the mipmaps do not darken
    // the edges.
    for p in rgba.chunks_exact_mut(4) {
        p.copy_from_slice(&[226, 226, 226, 255]);
    }
    let fonts = fonts();
    let mut rects = vec![[0.0f32; 4]; plates.len()];
    for (i, plate) in plates.iter().enumerate() {
        let (w, h) = sizes[i];
        let (px, py) = places[i];
        let runs: Vec<TextRun> = plate
            .runs
            .iter()
            .map(|r| TextRun {
                rect: r.rect.map(|v| v * ppm),
                size: r.size * ppm,
                ..r.clone()
            })
            .collect();
        let coverage = ryn_render3d::draw_text(fonts, &runs, w, h);
        for row in 0..h {
            for col in 0..w {
                let c = coverage[row * w + col] as f32 / 255.0;
                let brush = ((row as f32 * 12.9898 + (py + row) as f32 * 0.37).sin() * 43758.545)
                    .fract()
                    * 8.0;
                let face = 226.0 - brush;
                let v = (face * (1.0 - c) + 38.0 * c).round() as u8;
                let o = ((py + row) * width + px + col) * 4;
                rgba[o..o + 4].copy_from_slice(&[v, v, v, 255]);
            }
        }
        rects[i] = [
            px as f32 / width as f32,
            py as f32 / height as f32,
            (px + w) as f32 / width as f32,
            (py + h) as f32 / height as f32,
        ];
    }
    Some(Atlas {
        texture: Texture {
            compressed: None,
            width: width as u32,
            height: height as u32,
            rgba,
            color_space: ColorSpace::Srgb,
        },
        rects,
    })
}

#[cfg(test)]
#[path = "plates_tests.rs"]
mod tests;
