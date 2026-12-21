#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(wav) = ryn_parse::wav::Wav::parse(data) else {
        return;
    };
    // A clip never holds more frames than the file, and never more than the limit.
    let frames = wav.frames();
    let clip = wav.clip(0, None);
    assert!(clip.len() <= frames);
    let limit = ryn_parse::wav::MAX_CLIP_SECONDS as usize * wav.rate() as usize;
    assert!(clip.len() <= limit.max(1));
    assert!(clip.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    let _ = wav.clip(1_500, Some(2_250));
    let _ = wav.clip(u64::MAX - 1, Some(u64::MAX));
});
