//! The folder of the assets that the app chooses (`docs/library/3d.md`, "Assets"). A test
//! binary of its own: the choice holds for the whole process.

use ryn_scene3d::assets::{root, use_folder};

#[test]
fn the_folder_that_the_app_chooses_is_the_root_and_none_is_plain() {
    if ryn_knobs::LIBRARY3D_ASSETS.var_os().is_some() {
        ryn_test_rules::skip(
            "READWYN_LIBRARY3D_ASSETS is set and chooses the folder: the test does not run",
        );
        return;
    }
    let dir = tempfile::tempdir().expect("temp");
    use_folder(Some(dir.path().to_path_buf()));
    assert_eq!(root(), Some(dir.path().to_path_buf()));
    use_folder(None);
    assert_eq!(root(), None);
}
