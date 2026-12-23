use std::fs;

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

#[test]
fn a_kept_spine_image_in_a_cache_root_that_is_gone_makes_no_folder() {
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(dir.path());
    super::keep(&paths.spine_images().join("abc.jpg"), b"an image");
    assert!(!paths.cache_root.exists());
}
