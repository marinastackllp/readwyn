#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_api::LinkTarget;
use ryn_reader::fuzz_api::{ImageInfo, NoteText, Resolver, tree_build_chapter};

fuzz_target!(|data: &[u8]| {
    let html = String::from_utf8_lossy(data);
    // The chapter is also its own style sheet, so that the CSS parser gets the bytes too.
    let style_sheet = |_: &str| Some(html.to_string());
    let link = |href: &str| {
        Some(LinkTarget {
            chapter: (href.len() % 3) as u32,
            offset: href.len() as u32,
            web: href.contains(':').then(|| href.to_owned()),
            ..LinkTarget::default()
        })
    };
    let footnote = |href: &str, id: Option<&str>| {
        Some(NoteText {
            text: format!("{href} {}", id.unwrap_or("")),
            ..NoteText::default()
        })
    };
    let image = |src: &str| {
        Some(ImageInfo {
            path: src.into(),
            width: Some(src.len() as u32),
            height: None,
        })
    };
    let resolver = Resolver {
        style_sheet: &style_sheet,
        link: &link,
        footnote: &footnote,
        image: &image,
    };
    let _ = tree_build_chapter(&html, &resolver);
});
