#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_api::LinkTarget;
use ryn_reader::fuzz_api::{ImageInfo, Resolver, tree_build_chapter};

fuzz_target!(|data: &[u8]| {
    let html = String::from_utf8_lossy(data);
    // The chapter is also its own style sheet, so the CSS parser gets the bytes too.
    let style_sheet = |_: &str| Some(html.to_string());
    // Every link resolves: a link with a scheme leaves the book, another one goes to an
    // offset from its length.
    let link = |href: &str| {
        Some(LinkTarget {
            chapter: (href.len() % 3) as u32,
            offset: href.len() as u32,
            footnote: None,
            web: href.contains(':').then(|| href.to_owned()),
        })
    };
    let footnote = |href: &str, id: Option<&str>| Some(format!("{href} {}", id.unwrap_or("")));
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
