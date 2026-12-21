#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let src = String::from_utf8_lossy(data);
    let clips = ryn_formats::parse_smil(&src, "OPS/smil/ch1.smil");
    for clip in &clips {
        let _ = ryn_formats::overlay::clock_value(&clip.fragment);
    }
    let chapter = ryn_formats::ChapterText::parse_for_reading(&src);
    let _ = ryn_formats::place_clips(&clips, &chapter);
});
