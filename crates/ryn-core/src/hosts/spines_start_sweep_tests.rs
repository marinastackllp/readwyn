use std::fs;

use crate::test_support::core;

#[test]
fn the_start_removes_a_temporary_spine_image_of_a_stopped_process() {
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(dir.path());
    let folder = paths.spine_images();
    fs::create_dir_all(&folder).unwrap();
    let stopped = folder.join(".abc.jpg.999999999-1.tmp");
    fs::write(&stopped, b"part of an image").unwrap();
    let running = folder.join(ryn_api::fs_temp::temporary_name("def.jpg"));
    fs::write(&running, b"an image that this process writes").unwrap();
    let _core = core(dir.path());
    assert!(
        !stopped.exists(),
        "the start kept the file of a stopped process"
    );
    assert!(
        running.exists(),
        "the start removed the file of a process that runs"
    );
}
