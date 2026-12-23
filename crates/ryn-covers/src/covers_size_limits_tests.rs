use super::*;

#[core::prelude::v1::test]
fn a_thumbnail_of_an_extreme_cover_is_bounded() {
    let (max_w, max_h) = (
        GRID.width * MAX_THUMB_FACTOR,
        GRID.height * MAX_THUMB_FACTOR,
    );
    assert_eq!(thumbnail_size(170_000, 720, GRID), Some((max_w, 5)));
    assert_eq!(thumbnail_size(3000, 720, GRID), Some((max_w, 307)));
    assert_eq!(thumbnail_size(480, 100_000, GRID), Some((9, max_h)));
    assert_eq!(thumbnail_size(479, 2000, GRID), Some((460, max_h)));
    assert_eq!(thumbnail_size(479, 100_000, GRID), Some((9, max_h)));
    assert_eq!(thumbnail_size(400, 167_000, GRID), Some((5, max_h)));
    assert_eq!(thumbnail_size(479, 1920, GRID), None);
    assert_eq!(
        thumbnail_size(60_000, 2000, BOOK),
        Some((BOOK.width * MAX_THUMB_FACTOR, 77))
    );
    assert_eq!(thumbnail_size(0, 0, GRID), None);
}

#[core::prelude::v1::test]
fn a_thumbnail_below_the_limit_is_unchanged() {
    assert_eq!(thumbnail_size(2400, 900, GRID), Some((1280, 480)));
    assert_eq!(thumbnail_size(600, 3600, GRID), Some((320, 1920)));
}

#[core::prelude::v1::test]
fn a_wide_cover_makes_a_bounded_thumbnail_with_its_aspect_ratio() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("0123456789abcdef.png");
    image::RgbImage::from_pixel(6000, 720, image::Rgb([20, 120, 220]))
        .save(&cover)
        .unwrap();
    let thumbs = dir.path().join("thumbs");
    let thumb = thumbnail(&thumbs, &cover, GRID);
    assert_ne!(thumb, cover);
    assert_eq!(
        image::image_dimensions(&thumb).unwrap(),
        (GRID.width * MAX_THUMB_FACTOR, 154)
    );
}

#[core::prelude::v1::test]
fn a_cover_over_the_pixel_limit_is_not_decoded() {
    let info = jpeg_decoder::ImageInfo {
        width: u16::MAX,
        height: u16::MAX,
        pixel_format: jpeg_decoder::PixelFormat::RGB24,
        coding_process: jpeg_decoder::CodingProcess::DctSequential,
    };
    assert!(!ryn_formats::raster::jpeg_within_limits(
        &info,
        MAX_COVER_PIXELS
    ));
    // 288 MB of coefficients.
    let progressive = jpeg_decoder::ImageInfo {
        width: 8000,
        height: 6000,
        pixel_format: jpeg_decoder::PixelFormat::RGB24,
        coding_process: jpeg_decoder::CodingProcess::DctProgressive,
    };
    assert!(!ryn_formats::raster::jpeg_within_limits(
        &progressive,
        MAX_COVER_PIXELS
    ));
    for coding_process in [
        jpeg_decoder::CodingProcess::DctSequential,
        jpeg_decoder::CodingProcess::DctProgressive,
    ] {
        let real = jpeg_decoder::ImageInfo {
            width: 2325,
            height: 2560,
            pixel_format: jpeg_decoder::PixelFormat::RGB24,
            coding_process,
        };
        assert!(ryn_formats::raster::jpeg_within_limits(
            &real,
            MAX_COVER_PIXELS
        ));
    }
}
