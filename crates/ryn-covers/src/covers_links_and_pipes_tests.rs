//! A cover blob of a library folder that another device wrote can be a link, a named pipe,
//! or a device: the core makes no thumbnail of it and
//! decodes nothing, and the UI gets no picture (`docs/security.md`, "Local storage").

use super::*;

/// A small PNG at `path`: a cover that is its own thumbnail.
fn small_png(path: &Path) {
    image::RgbImage::from_pixel(20, 30, image::Rgb([200, 40, 40]))
        .save(path)
        .unwrap();
}

#[test]
fn a_small_regular_cover_is_its_own_thumbnail() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("0123456789abcdef.png");
    small_png(&cover);
    let thumbs = dir.path().join("thumbs");
    assert_eq!(
        checked_thumbnail(&thumbs, &cover, GRID),
        Some(cover.clone())
    );
    assert!(decode_cover(&cover, 20, 30).is_some());
}

#[cfg(unix)]
#[test]
fn a_cover_that_links_to_a_picture_outside_the_library_has_no_thumbnail() {
    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("outside.png");
    small_png(&outside);
    let cover = dir.path().join("0123456789abcdef.png");
    std::os::unix::fs::symlink(&outside, &cover).unwrap();
    let thumbs = dir.path().join("thumbs");
    assert_eq!(checked_thumbnail(&thumbs, &cover, GRID), None);
    assert_eq!(checked_thumbnail(&thumbs, &cover, BOOK), None);
    assert!(decode_cover(&cover, 20, 30).is_none());
}

#[cfg(unix)]
#[test]
fn a_cover_that_links_to_an_endless_device_has_no_thumbnail() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("0123456789abcdef.jpg");
    std::os::unix::fs::symlink("/dev/zero", &cover).unwrap();
    let thumbs = dir.path().join("thumbs");
    assert_eq!(checked_thumbnail(&thumbs, &cover, GRID), None);
    assert!(decode_cover(&cover, GRID.width, GRID.height).is_none());
}

#[cfg(unix)]
#[test]
fn a_cover_that_is_a_named_pipe_has_no_thumbnail_and_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("0123456789abcdef.jpg");
    let status = std::process::Command::new("mkfifo")
        .arg(&cover)
        .status()
        .unwrap();
    assert!(status.success());
    let thumbs = dir.path().join("thumbs");
    assert_eq!(checked_thumbnail(&thumbs, &cover, GRID), None);
    assert!(decode_cover(&cover, GRID.width, GRID.height).is_none());
}
