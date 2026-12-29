use super::*;
use crate::test_files::grey_png;

#[test]
fn a_chosen_png_with_a_colour_profile_or_many_text_chunks_becomes_a_png_without_them() {
    let texts = ryn_formats::raster::MAX_KEPT_PNG_CHUNKS + 1;
    for (extra, png) in [
        (
            "a colour profile",
            grey_png(60, 90, Some(vec![0; 4 << 10]), 0),
        ),
        ("many text chunks", grey_png(60, 90, None, texts)),
    ] {
        let cover = checked_image(&png).unwrap();
        assert_eq!(cover.extension, "png", "{extra}");
        assert!(
            ryn_formats::raster::window_decodes_as_is(&cover.bytes),
            "{extra}"
        );
        assert_eq!((cover.width, cover.height), (60, 90), "{extra}");
    }
}

#[test]
fn a_chosen_png_that_the_window_decodes_as_it_is_keeps_its_bytes() {
    let png = grey_png(60, 90, None, 1);
    let cover = checked_image(&png).unwrap();
    assert_eq!(cover.extension, "png");
    assert_eq!(cover.bytes, png);
}
