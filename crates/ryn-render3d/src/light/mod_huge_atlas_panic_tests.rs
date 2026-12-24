use super::*;

fn cache_file(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = MAGIC.to_vec();
    for v in [BAKE_VERSION, width, height, 0, 1, 1, 1] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0.0f32, 0.0, 0.0, 0.5, 1.0] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    for _ in 0..4 {
        bytes.extend_from_slice(&0u32.to_le_bytes());
    }
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes
}

#[test]
fn a_cache_file_whose_atlas_size_overflows_does_not_load() {
    let dir = std::env::temp_dir().join(format!("ryn-light-huge-atlas-{}", std::process::id()));
    let path = cache_path(&dir, 7);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&path, cache_file(0x8000_0000, 0x8000_0000)).unwrap();
    let loaded = BakedData::load(&path);
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!(loaded, None);
}

#[test]
fn a_cache_file_of_an_empty_atlas_loads() {
    let dir = std::env::temp_dir().join(format!("ryn-light-empty-atlas-{}", std::process::id()));
    let path = cache_path(&dir, 8);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&path, cache_file(0, 0)).unwrap();
    let loaded = BakedData::load(&path);
    let _ = std::fs::remove_dir_all(dir);
    assert!(loaded.is_some_and(|d| d.atlas.is_empty()));
}

#[cfg(target_os = "linux")]
const DAMAGED_FILE: &str = "RYN_RENDER3D_DAMAGED_LIGHT_FILE";

#[cfg(target_os = "linux")]
#[test]
fn load_in_a_child() {
    if let Some(path) = std::env::var_os(DAMAGED_FILE) {
        assert_eq!(BakedData::load(Path::new(&path)), None);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_cache_file_with_a_damaged_count_of_rooms_does_not_load_and_does_not_end_the_app() {
    let dir = std::env::temp_dir().join(format!("ryn-light-huge-rooms-{}", std::process::id()));
    let path = cache_path(&dir, 9);
    std::fs::create_dir_all(&dir).unwrap();
    let mut bytes = cache_file(0, 0);
    let count = bytes.len() - 4;
    bytes[count..].fill(0xff);
    std::fs::write(&path, bytes).unwrap();
    let output = std::process::Command::new("sh")
        .args(["-c", "ulimit -v 4194304 && exec \"$0\" \"$@\""])
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", "light::huge_atlas_panic_tests::load_in_a_child"])
        .env(DAMAGED_FILE, &path)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(dir);
    assert!(output.status.success(), "{output:?}");
}
