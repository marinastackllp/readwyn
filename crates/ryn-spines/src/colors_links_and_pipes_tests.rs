use super::*;

#[test]
fn a_cover_that_links_to_a_picture_outside_the_library_has_no_spine_colour() {
    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("outside.png");
    image::RgbImage::from_pixel(20, 30, image::Rgb([200, 40, 40]))
        .save(&outside)
        .unwrap();
    let cover = dir.path().join("0123456789abcdef.png");
    std::os::unix::fs::symlink(&outside, &cover).unwrap();
    let thumbs = dir.path().join("thumbs");
    assert!(spine_color(&thumbs, &cover).unwrap().is_none());
}

#[test]
fn a_cover_that_is_a_named_pipe_has_no_spine_colour_and_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("0123456789abcdef.jpg");
    let status = std::process::Command::new("mkfifo")
        .arg(&cover)
        .status()
        .unwrap();
    assert!(status.success());
    let thumbs = dir.path().join("thumbs");
    assert!(spine_color(&thumbs, &cover).unwrap().is_none());
}
