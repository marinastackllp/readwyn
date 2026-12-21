use super::*;

/// A tone of `seconds` at 24 kHz, like a voice in level.
fn tone(seconds: f32) -> Vec<f32> {
    let n = (seconds * RATE as f32) as usize;
    (0..n)
        .map(|i| 0.3 * (i as f32 * 2.0 * std::f32::consts::PI * 220.0 / RATE as f32).sin())
        .collect()
}

fn mark() -> Mark {
    Mark {
        voice: "natural-heart".to_owned(),
        model: "kokoro 1939ad2a".to_owned(),
    }
}

#[test]
fn an_encoded_clip_decodes_to_the_same_length() {
    let pcm = tone(1.3);
    let bytes = encode(&pcm, &mark()).expect("encode");
    let back = decode(&bytes, RATE).expect("decode");
    assert_eq!(back.len(), pcm.len());
    // Speech at about 32 kb/s: 1.3 s is about 5 kB.
    assert!(bytes.len() < 9_000, "{}", bytes.len());
    // The level stays.
    let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
    assert!((rms(&back) - rms(&pcm)).abs() < 0.05);
}

#[test]
fn a_clip_decodes_at_another_rate() {
    let pcm = tone(0.5);
    let bytes = encode(&pcm, &mark()).expect("encode");
    let back = decode(&bytes, 48_000).expect("decode");
    assert_eq!(back.len(), pcm.len() * 2);
}

#[test]
fn every_file_carries_the_machine_readable_ai_mark() {
    let bytes = encode(&tone(0.2), &mark()).expect("encode");
    let tags = tags(&bytes).expect("tags");
    assert_eq!(tags.get("AI_GENERATED"), Some("true"));
    assert_eq!(tags.get("DIGITAL_SOURCE_TYPE"), Some(DIGITAL_SOURCE_TYPE));
    assert_eq!(tags.get("VOICE"), Some("natural-heart"));
    assert_eq!(tags.get("MODEL"), Some("kokoro 1939ad2a"));
    assert!(is_marked(&bytes));
}

#[test]
fn an_empty_clip_encodes() {
    let bytes = encode(&[], &mark()).expect("encode");
    assert_eq!(decode(&bytes, RATE).expect("decode").len(), 0);
}

#[test]
fn bytes_that_are_not_opus_do_not_decode() {
    assert!(decode(b"not an ogg file", RATE).is_err());
    assert!(!is_marked(b"not an ogg file"));
}

#[test]
fn resampling_keeps_the_duration_and_the_tone() {
    let rate = 22_050;
    let pcm: Vec<f32> = (0..rate)
        .map(|i| (i as f32 * 2.0 * std::f32::consts::PI * 300.0 / rate as f32).sin())
        .collect();
    let out = resample(&pcm, rate, RATE);
    assert_eq!(out.len(), RATE as usize);
    // Compare with the exact tone at the new rate.
    let worst = out
        .iter()
        .enumerate()
        .skip(4)
        .take(RATE as usize - 8)
        .map(|(i, x)| {
            (x - (i as f32 * 2.0 * std::f32::consts::PI * 300.0 / RATE as f32).sin()).abs()
        })
        .fold(0.0f32, f32::max);
    assert!(worst < 0.01, "{worst}");
    assert_eq!(resample(&pcm, rate, rate), pcm);
}

#[test]
fn resampling_to_a_lower_rate_keeps_speech_and_drops_what_would_fold_down() {
    // 24 kHz to the 16 kHz of Whisper: a tone of 1 kHz stays, and a hiss of 10 kHz
    // (above the 8 kHz that 16 kHz can hold) goes and does not come back at 6 kHz.
    let tone = |hz: f32, rate: u32, len: usize| -> Vec<f32> {
        (0..len)
            .map(|i| (i as f32 * 2.0 * std::f32::consts::PI * hz / rate as f32).sin())
            .collect()
    };
    let speech = resample(&tone(1_000.0, RATE, RATE as usize), RATE, 16_000);
    assert_eq!(speech.len(), 16_000);
    let worst = speech
        .iter()
        .zip(tone(1_000.0, 16_000, 16_000))
        .skip(64)
        .take(16_000 - 128)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 0.01, "{worst}");
    let hiss = resample(&tone(10_000.0, RATE, RATE as usize), RATE, 16_000);
    assert!(rms(&hiss[64..16_000 - 64]) < 0.01, "{}", rms(&hiss));
}

#[test]
fn silence_has_the_length_of_its_duration() {
    assert_eq!(silence(RATE, 0.5).len(), (RATE / 2) as usize);
}

fn rms(pcm: &[f32]) -> f32 {
    (pcm.iter().map(|s| s * s).sum::<f32>() / pcm.len().max(1) as f32).sqrt()
}

#[test]
fn tidy_cuts_long_silence_at_both_ends() {
    let mut pcm = silence(RATE, 3.0);
    pcm.extend(tone(1.0));
    pcm.extend(silence(RATE, 2.0));
    let out = tidy(&pcm);
    let seconds = out.len() as f32 / RATE as f32;
    // The tone, 0.08 s before it, and 0.15 s after it.
    assert!((seconds - 1.23).abs() < 0.03, "{seconds}");
    // Silence inside the speech stays.
    let mut inside = tone(0.5);
    inside.extend(silence(RATE, 1.0));
    inside.extend(tone(0.5));
    assert!(tidy(&inside).len() as f32 / RATE as f32 > 1.9);
}

#[test]
fn tidy_brings_each_unit_to_one_loudness() {
    let quiet: Vec<f32> = tone(1.0).iter().map(|s| s * 0.1).collect();
    let loud = tone(1.0);
    let (a, b) = (rms(&tidy(&quiet)), rms(&tidy(&loud)));
    assert!((a / b - 1.0).abs() < 0.05, "{a} {b}");
    assert!((b - TARGET_RMS).abs() < 0.01, "{b}");
    // A peak never passes the limit.
    let mut spiky = tone(1.0);
    spiky[100] = 1.0;
    assert!(tidy(&spiky).iter().all(|s| s.abs() <= PEAK + 1e-6));
    // Silence alone stays silence.
    assert!(tidy(&silence(RATE, 1.0)).iter().all(|s| *s == 0.0));
}
