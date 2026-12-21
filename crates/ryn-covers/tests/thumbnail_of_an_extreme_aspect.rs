use std::fs;
use std::path::PathBuf;

use ryn_covers::{GRID, thumbnail};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-core-hardening-{}-{}",
        std::process::id(),
        name
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn sec_thumbnail_of_extreme_aspect_cover_is_bounded() {
    let dir = temp_dir("sec_thumbnail_of_extreme_aspect_cover_is_bounded");
    let covers = dir.join("covers");
    let thumbs = dir.join("thumbs");
    fs::create_dir_all(&covers).unwrap();
    fs::create_dir_all(&thumbs).unwrap();

    let cover = covers.join("0123456789abcdef.png");
    let image = image::RgbImage::from_pixel(3000, 720, image::Rgb([200, 40, 40]));
    image.save(&cover).unwrap();

    let thumb = thumbnail(&thumbs, &cover, GRID);
    let (w, h) = image::image_dimensions(&thumb).unwrap();

    let max_w = GRID.width * 4;
    let max_h = GRID.height * 4;
    assert!(
        w <= max_w && h <= max_h,
        "the grid thumbnail {} is {w} x {h}, more than {max_w} x {max_h} for a {} x {} box",
        thumb.display(),
        GRID.width,
        GRID.height
    );
}
