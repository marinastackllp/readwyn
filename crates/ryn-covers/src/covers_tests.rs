use super::*;

#[test]
fn a_thumbnail_covers_the_box_and_keeps_the_aspect_ratio() {
    assert_eq!(thumbnail_size(1000, 1500, GRID), Some((320, 480)));
    assert_eq!(thumbnail_size(1500, 1000, GRID), Some((720, 480)));
    assert_eq!(thumbnail_size(1000, 2000, GRID), Some((320, 640)));
    assert_eq!(thumbnail_size(1563, 2400, GRID), Some((320, 491)));
    assert_eq!(thumbnail_size(480, 720, GRID), Some((320, 480)));
    assert_eq!(thumbnail_size(479, 2000, GRID), Some((460, 1920)));
    assert_eq!(thumbnail_size(402, 616, GRID), None);
    assert_eq!(thumbnail_size(120, 180, GRID), None);
}

#[test]
fn a_jpeg_decodes_at_the_smallest_scale_that_covers_the_box() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("cover.jpg");
    let bytes = ryn_fixtures::books::cover_jpeg_sized([200, 30, 30], [60, 10, 10], 1400, 2100);
    fs::write(&cover, bytes).unwrap();
    // 1/4 gives 350 x 525, which covers 320 x 480; 1/8 would not.
    let image = decode_jpeg_scaled(&cover, 320, 480).unwrap();
    assert_eq!((image.width(), image.height()), (350, 525));
    // A file that is not a JPEG decodes in full.
    let png = dir.path().join("cover.png");
    image.save(&png).unwrap();
    assert!(decode_jpeg_scaled(&png, 320, 480).is_none());
}
