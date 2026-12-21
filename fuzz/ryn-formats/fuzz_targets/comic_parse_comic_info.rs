#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_api::{Format, ReadingDirection};
use ryn_formats::comic::{self, ComicScan};

fuzz_target!(|data: &[u8]| {
    let Some(info) = comic::parse_comic_info(data) else {
        return;
    };
    for i in 0..4 {
        if let Some(page) = info.page(i) {
            let _ = page.is("FrontCover");
        }
    }
    let scan = ComicScan {
        format: Format::Cbz,
        pages: Vec::new(),
        direction: ReadingDirection::LeftToRight,
        info: Some(info),
        cover_index: 0,
        cover: None,
    };
    let _ = comic::metadata(&scan);
});
