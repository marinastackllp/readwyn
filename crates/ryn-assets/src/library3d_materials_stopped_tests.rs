use super::*;

use ryn_host::TestHost;

#[test]
fn the_state_says_that_the_user_stopped_the_download_until_the_next_start() {
    let host = TestHost::new();
    let materials = Materials::default();
    let library = host.paths.library3d_folder();
    std::fs::create_dir_all(library.parent().unwrap()).unwrap();
    let _held = downloads::hold(&downloads::beside(&library), &AtomicBool::new(false))
        .unwrap()
        .unwrap();
    let state = || {
        materials
            .library_3d_materials_state(&host, Some("nook"))
            .unwrap()
    };
    materials.stop_library_3d_materials();
    assert!(!state().stopped, "no download ran");

    materials.start_library_3d_materials(&host, "nook").unwrap();
    assert!(matches!(
        state().download,
        DictionaryState::Downloading { .. }
    ));
    assert!(!state().stopped);

    materials.stop_library_3d_materials();
    assert_eq!(state().download, DictionaryState::NotDownloaded);
    assert!(state().stopped);

    materials.start_library_3d_materials(&host, "nook").unwrap();
    assert!(!state().stopped);
    materials.stop_library_3d_materials();
}
