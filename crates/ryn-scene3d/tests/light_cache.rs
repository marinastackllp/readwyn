//! The folder of the light cache of the 3D library and its pruning
//! (`docs/storage.md`, "3D library").

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use ryn_scene3d::Light;
use ryn_scene3d::light_cache::{KEEP, folder, prune};

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-scene3d-{name}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn each_library_and_light_has_its_own_folder() {
    let root = PathBuf::from("/c/3D light");
    assert_eq!(
        folder(&root, "lib-1", Light::Day),
        root.join("lib-1").join("day")
    );
    assert_eq!(
        folder(&root, "lib-1", Light::Dusk),
        root.join("lib-1").join("dusk")
    );
    assert_ne!(
        folder(&root, "lib-2", Light::Day),
        folder(&root, "lib-1", Light::Day)
    );
}

#[test]
fn pruning_keeps_the_newest_cache_files_only() {
    let dir = temp("prune");
    let now = SystemTime::now();
    for i in 0..5u64 {
        let path = dir.join(format!("light-{i:032x}.bin"));
        fs::write(&path, b"x").unwrap();
        let f = fs::File::options().write(true).open(&path).unwrap();
        f.set_modified(now - Duration::from_secs(100 - i * 10))
            .unwrap();
    }
    // A file of another kind (a bake that writes its next file) stays.
    fs::write(dir.join("light-0.tmp4242"), b"x").unwrap();
    fs::write(dir.join("notes.txt"), b"x").unwrap();
    prune(&dir, KEEP);
    let mut left: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    assert_eq!(
        left,
        vec![
            "light-0.tmp4242".to_string(),
            format!("light-{:032x}.bin", 3),
            format!("light-{:032x}.bin", 4),
            "notes.txt".to_string(),
        ]
    );
    assert_eq!(KEEP, 2);
    prune(&dir.join("missing"), KEEP);
    fs::remove_dir_all(&dir).unwrap();
}
