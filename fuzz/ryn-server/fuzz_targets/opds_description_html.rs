#![no_main]

use libfuzzer_sys::fuzz_target;

// Only the tags of plain formatting may stay: every "<" of the result starts one of them.
fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let html = ryn_server::fuzz_api::opds_description_html(&text);
    const KEPT: [&str; 11] = [
        "<p>",
        "</p>",
        "<br/>",
        "<i>",
        "</i>",
        "<b>",
        "</b>",
        "<em>",
        "</em>",
        "<strong>",
        "</strong>",
    ];
    for (at, _) in html.match_indices('<') {
        let rest = &html[at..];
        assert!(
            KEPT.iter().any(|tag| rest.starts_with(tag)),
            "a tag that is not plain formatting stays: {html:?}"
        );
    }
});
