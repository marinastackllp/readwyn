#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::WalkEvent;

fuzz_target!(|data: &[u8]| {
    let html = String::from_utf8_lossy(data);
    let mut last = 0usize;
    ryn_formats::walk(&html, &mut |event| match event {
        WalkEvent::Open { position, .. }
        | WalkEvent::Close { position, .. }
        | WalkEvent::Char { position, .. } => last = last.max(position),
        WalkEvent::Style(style) => last = last.max(style.len()),
    });
    let _ = last;
});
