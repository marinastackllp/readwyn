//! A cover image for each book: a gradient, a title band, a disc, and a fine grain, in
//! colours from the book's seed. The grain gives the JPEG the size of a real cover.

use crate::plan::{CoverPlan, Rng};

fn colour(rng: &mut Rng) -> [f32; 3] {
    [
        rng.below(256) as f32,
        rng.below(256) as f32,
        rng.below(256) as f32,
    ]
}

pub fn jpeg(plan: &CoverPlan) -> Vec<u8> {
    let mut rng = Rng::new(plan.seed);
    let (top, bottom, band, disc) = (
        colour(&mut rng),
        colour(&mut rng),
        colour(&mut rng),
        colour(&mut rng),
    );
    let (w, h) = (plan.width as usize, plan.height as usize);
    let band_top = h * (55 + rng.below(15) as usize) / 100;
    let band_bottom = band_top + h / 6;
    let (cx, cy) = (
        (w as f32) * (0.2 + 0.6 * rng.unit() as f32),
        (h as f32) * (0.15 + 0.3 * rng.unit() as f32),
    );
    let radius = w as f32 * (0.15 + 0.2 * rng.unit() as f32);
    let mut grain = rng.next_u64() | 1;
    let mut pixels = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        let t = y as f32 / h as f32;
        for x in 0..w {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let base = if (band_top..band_bottom).contains(&y) {
                band
            } else if dx * dx + dy * dy < radius * radius {
                disc
            } else {
                [
                    top[0] * (1. - t) + bottom[0] * t,
                    top[1] * (1. - t) + bottom[1] * t,
                    top[2] * (1. - t) + bottom[2] * t,
                ]
            };
            // xorshift64 grain of about ±8 levels.
            grain ^= grain << 13;
            grain ^= grain >> 7;
            grain ^= grain << 17;
            let noise = (grain % 17) as f32 - 8.;
            for value in base {
                pixels.push((value + noise).clamp(0., 255.) as u8);
            }
        }
    }
    let mut out = Vec::new();
    jpeg_encoder::Encoder::new(&mut out, 85)
        .encode(&pixels, w as u16, h as u16, jpeg_encoder::ColorType::Rgb)
        .expect("the cover encodes");
    out
}
