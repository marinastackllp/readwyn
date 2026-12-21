#![no_main]

use std::sync::Arc;

use libfuzzer_sys::fuzz_target;
use ryn_formats::audio::{MAX_RATE, check, clip};

fuzz_target!(|data: &[u8]| {
    let bytes: Arc<[u8]> = Arc::from(data);
    let _ = check(&bytes);
    // A clip from the start, a clip after a seek, and a clip at the end of the time.
    for (begin, end) in [
        (0, None),
        (1_500, Some(2_250)),
        (u64::MAX - 1, Some(u64::MAX)),
    ] {
        let Ok(pcm) = clip(&bytes, begin, end) else {
            continue;
        };
        // A clip is mono, within the limits, and never longer than the limit of a clip.
        assert!(pcm.rate > 0 && pcm.rate <= MAX_RATE);
        let limit = ryn_parse::wav::MAX_CLIP_SECONDS as usize * pcm.rate as usize;
        assert!(pcm.samples.len() <= limit.max(1));
        assert!(pcm.samples.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }
});
