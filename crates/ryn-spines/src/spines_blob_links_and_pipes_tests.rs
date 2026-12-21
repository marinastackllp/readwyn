//! A blob of a library folder that another device wrote can be a link, a named pipe, or a
//! device: the spine of a book file, a printed spine, and
//! a ground do not read it (`docs/security.md`, "Local storage").

use super::*;

fn mkfifo(path: &Path) {
    let status = std::process::Command::new("mkfifo")
        .arg(path)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn a_book_blob_that_is_a_named_pipe_has_no_spine_and_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    mkfifo(&path);
    assert!(blob_file_spine(&path, Format::Epub).is_none());
}

#[test]
fn a_book_blob_that_links_to_an_endless_device_has_no_spine() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    std::os::unix::fs::symlink("/dev/zero", &path).unwrap();
    assert!(blob_file_spine(&path, Format::Epub).is_none());
}

#[test]
fn a_spine_or_a_cover_blob_that_is_a_link_or_a_pipe_gives_no_image() {
    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("outside.png");
    image::RgbImage::from_pixel(64, 512, image::Rgb([30, 60, 90]))
        .save(&outside)
        .unwrap();
    let linked = dir.path().join("linked.png");
    std::os::unix::fs::symlink(&outside, &linked).unwrap();
    let pipe = dir.path().join("pipe.jpg");
    mkfifo(&pipe);
    // The picture itself makes a spine; the link to it and the pipe do not.
    assert!(printed_image(&outside).is_some());
    for path in [&linked, &pipe] {
        assert!(printed_image(path).is_none());
        assert!(ground_image(path).is_none());
    }
}
