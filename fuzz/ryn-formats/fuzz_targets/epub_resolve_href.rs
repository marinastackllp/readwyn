#![no_main]

use libfuzzer_sys::fuzz_target;

// Input: the base, a newline, then the href. Without a newline, the base is empty.
fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let (base, href) = text.split_once('\n').unwrap_or(("", &text));
    let resolved = ryn_formats::resolve_href(base, href);
    // The reader splits after percent decoding, so a resolved href never has an empty,
    // a `.`, or a `..` segment.
    assert!(
        resolved.is_empty()
            || resolved
                .split('/')
                .all(|segment| !segment.is_empty() && segment != "." && segment != ".."),
        "resolve_href({base:?}, {href:?}) gave {resolved:?}"
    );
});
