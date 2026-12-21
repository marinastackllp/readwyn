//! The speed of listening: speech made faster or slower without a change of pitch.
//!
//! WSOLA (waveform-similarity overlap-add): the output is frames of 30 ms that overlap by
//! half. Each frame comes from the input near `speed` times its place in the output, at
//! the offset (within 10 ms) where it best continues the frame before it.

/// The speeds of the speed menu.
pub const SPEEDS: [f32; 6] = [0.75, 1.0, 1.25, 1.5, 1.75, 2.0];

/// `pcm` at `rate`, played `speed` times as fast.
pub fn stretch(pcm: &[f32], rate: u32, speed: f32) -> Vec<f32> {
    if (speed - 1.0).abs() < 0.01 || pcm.is_empty() {
        return pcm.to_vec();
    }
    let frame = (rate as usize * 30 / 1000).max(8) & !1;
    let hop = frame / 2;
    let tolerance = rate as usize * 10 / 1000;
    let window: Vec<f32> = (0..frame)
        .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / frame as f32).cos())
        .collect();
    let out_len = (pcm.len() as f32 / speed).round() as usize;
    let mut out = vec![0.0f32; out_len + frame];
    let at = |i: isize| -> f32 {
        if i < 0 {
            0.0
        } else {
            pcm.get(i as usize).copied().unwrap_or(0.0)
        }
    };
    // The input place of the previous frame.
    let mut previous: isize = 0;
    let mut k = 0;
    while k * hop < out_len {
        let ideal = (k as f32 * hop as f32 * speed) as isize;
        let chosen = if k == 0 {
            0
        } else {
            // The natural continuation of the previous frame.
            let natural = previous + hop as isize;
            let mut best = ideal;
            let mut best_score = f32::MIN;
            let mut delta = -(tolerance as isize);
            while delta <= tolerance as isize {
                let candidate = ideal + delta;
                let mut score = 0.0;
                for i in (0..hop).step_by(2) {
                    score += at(candidate + i as isize) * at(natural + i as isize);
                }
                if score > best_score {
                    best_score = score;
                    best = candidate;
                }
                delta += 2;
            }
            best
        };
        let base = k * hop;
        for i in 0..frame {
            out[base + i] += at(chosen + i as isize) * window[i];
        }
        previous = chosen;
        k += 1;
    }
    out.truncate(out_len);
    out
}

#[cfg(test)]
#[path = "stretch_tests.rs"]
mod tests;
