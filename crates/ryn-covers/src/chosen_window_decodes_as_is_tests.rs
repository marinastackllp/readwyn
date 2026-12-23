use std::borrow::Cow;

use super::*;

fn grey_png(profile: Option<Vec<u8>>, texts: usize) -> Vec<u8> {
    let (width, height) = (60u32, 90u32);
    let mut info = png::Info::with_size(width, height);
    info.icc_profile = profile.map(Cow::Owned);
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::with_info(&mut out, info).unwrap();
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        for _ in 0..texts {
            encoder
                .add_text_chunk("Comment".to_owned(), "zoo".to_owned())
                .unwrap();
        }
        let mut writer = encoder.write_header().unwrap();
        writer
            .write_image_data(&vec![0x80u8; (width * height) as usize])
            .unwrap();
    }
    out
}

fn assert_clean_png(bytes: &[u8]) {
    let cover = checked_image(bytes).unwrap();
    assert_eq!(cover.extension, "png");
    assert_ne!(cover.bytes, bytes);
    assert!(ryn_formats::raster::window_decodes_as_is(&cover.bytes));
    assert_eq!((cover.width, cover.height), (60, 90));
}

#[test]
fn a_chosen_png_with_a_colour_profile_becomes_a_png_without_it() {
    let png = grey_png(Some(vec![0u8; 4 << 20]), 0);
    assert!(!ryn_formats::raster::window_decodes_as_is(&png));
    assert_clean_png(&png);
}

#[test]
fn a_chosen_png_with_many_text_chunks_becomes_a_png_without_them() {
    let png = grey_png(None, ryn_formats::raster::MAX_KEPT_PNG_CHUNKS + 1);
    assert!(!ryn_formats::raster::window_decodes_as_is(&png));
    assert_clean_png(&png);
}

#[test]
fn a_chosen_png_that_the_window_decodes_as_it_is_keeps_its_bytes() {
    let png = grey_png(None, 1);
    let cover = checked_image(&png).unwrap();
    assert_eq!(cover.extension, "png");
    assert_eq!(cover.bytes, png);
}
