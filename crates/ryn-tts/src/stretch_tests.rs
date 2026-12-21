use super::*;

const RATE: u32 = 24_000;

fn tone(freq: f32, seconds: f32) -> Vec<f32> {
    (0..(RATE as f32 * seconds) as usize)
        .map(|i| 0.5 * (i as f32 * 2.0 * std::f32::consts::PI * freq / RATE as f32).sin())
        .collect()
}

/// The frequency of a tone from its zero crossings.
fn frequency(pcm: &[f32]) -> f32 {
    let inner = &pcm[pcm.len() / 10..pcm.len() * 9 / 10];
    let crossings = inner
        .windows(2)
        .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
        .count();
    crossings as f32 / (inner.len() as f32 / RATE as f32)
}

#[test]
fn a_faster_speed_shortens_the_speech_and_keeps_the_pitch() {
    let input = tone(200.0, 2.0);
    for speed in [0.75, 1.5, 2.0] {
        let out = stretch(&input, RATE, speed);
        let expected = (input.len() as f32 / speed).round() as usize;
        assert_eq!(out.len(), expected, "{speed}");
        let f = frequency(&out);
        assert!((f - 200.0).abs() < 8.0, "{speed}: {f} Hz");
    }
}

#[test]
fn speed_one_changes_nothing() {
    let input = tone(150.0, 0.3);
    assert_eq!(stretch(&input, RATE, 1.0), input);
    assert!(stretch(&[], RATE, 2.0).is_empty());
}

#[test]
fn the_level_stays() {
    let input = tone(220.0, 1.0);
    let out = stretch(&input, RATE, 1.5);
    let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
    let inner = &out[out.len() / 10..out.len() * 9 / 10];
    assert!((rms(inner) - rms(&input)).abs() < 0.05, "{}", rms(inner));
}
