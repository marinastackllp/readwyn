//! A comic blob of a library folder that another device wrote can be a link, a named pipe,
//! or a device: the core does not read it to make the
//! page list or the reading copy (`docs/security.md`, "Local storage").

use super::*;

fn scan(format: Format) -> ComicScan {
    ComicScan {
        format,
        pages: Vec::new(),
        direction: ReadingDirection::default(),
        info: None,
        cover_index: 0,
        cover: None,
    }
}

#[test]
fn a_comic_blob_that_is_a_named_pipe_gets_no_reading_copy_and_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("comic.cb7");
    let status = std::process::Command::new("mkfifo")
        .arg(&archive)
        .status()
        .unwrap();
    assert!(status.success());
    let folder = dir.path().join("comics");
    let error = keep_comic_in(&folder, "abc", &archive, &scan(Format::Cb7)).unwrap_err();
    assert_eq!(error.message, text!("core-blob-not-a-file"));
    assert!(!folder.join("abc.cbz").exists());
    assert!(!folder.join("abc.json").exists());
}

#[test]
fn a_comic_blob_that_links_to_an_endless_device_gets_no_reading_copy() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("comic.cbt");
    std::os::unix::fs::symlink("/dev/zero", &archive).unwrap();
    let folder = dir.path().join("comics");
    let error = keep_comic_in(&folder, "abc", &archive, &scan(Format::Cbt)).unwrap_err();
    assert_eq!(error.message, text!("core-blob-not-a-file"));
    assert!(!folder.join("abc.cbz").exists());
}
