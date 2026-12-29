use super::*;

#[test]
fn a_thumbnail_covers_the_box_and_keeps_the_aspect_ratio() {
    assert_eq!(thumbnail_size(1000, 1500, GRID), Some((320, 480)));
    assert_eq!(thumbnail_size(1500, 1000, GRID), Some((720, 480)));
    assert_eq!(thumbnail_size(1000, 2000, GRID), Some((320, 640)));
    assert_eq!(thumbnail_size(1563, 2400, GRID), Some((320, 491)));
    assert_eq!(thumbnail_size(480, 720, GRID), Some((320, 480)));
    assert_eq!(thumbnail_size(2400, 900, GRID), Some((1280, 480)));
    assert_eq!(thumbnail_size(600, 3600, GRID), Some((320, 1920)));
    assert_eq!(thumbnail_size(402, 616, GRID), None);
    assert_eq!(thumbnail_size(120, 180, GRID), None);
}

#[test]
fn a_jpeg_decodes_at_the_smallest_scale_that_covers_the_box() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("cover.jpg");
    let bytes = ryn_fixtures::books::cover_jpeg_sized([200, 30, 30], [60, 10, 10], 140, 208);
    fs::write(&cover, bytes).unwrap();
    let size = |width, height| {
        let image = decode_cover(&cover, width, height).unwrap().unwrap();
        (image.width(), image.height())
    };
    assert_eq!(size(32, 48), (35, 52), "a quarter");
    assert_eq!(size(36, 54), (70, 104), "a half");
}
