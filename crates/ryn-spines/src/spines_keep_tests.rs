//! A kept spine image goes through a temporary file, and makes no cache root that went away.
//! The test of the start of the core, which removes a temporary file that a stopped write left,
//! starts a `Core`: `crates/ryn-core/src/hosts/spines_start_sweep_tests.rs`.

use std::fs;

/// A kept spine image leaves only its file: the temporary file goes with the rename.
#[test]
fn a_kept_spine_image_leaves_only_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(dir.path());
    fs::create_dir_all(&paths.cache_root).unwrap();
    let file = paths.spine_images().join("abc.jpg");
    super::keep(&file, b"an image");
    assert_eq!(fs::read(&file).unwrap(), b"an image");
    let names: Vec<String> = fs::read_dir(paths.spine_images())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["abc.jpg"]);
}

/// The cache root went away: the kept spine image makes no folder, so the cache root is not
/// made again under its old name.
#[test]
fn a_kept_spine_image_in_a_cache_root_that_is_gone_makes_no_folder() {
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(dir.path());
    super::keep(&paths.spine_images().join("abc.jpg"), b"an image");
    assert!(!paths.cache_root.exists());
}
