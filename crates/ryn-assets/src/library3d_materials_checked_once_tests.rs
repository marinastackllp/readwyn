use super::*;

fn present(folder: &Path, file: &MaterialFile) -> bool {
    checked(folder, file).unwrap_or(false)
}

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const ABD: &str = "a52d159f262b2c6ddb724a61840befc36eb30c88877a4030b65cbe86298449c9";

fn file(sha256: &'static str) -> MaterialFile {
    MaterialFile {
        path: "textures/wood.ktx2",
        size: 3,
        sha256,
        tiers: 1,
    }
}

fn put(folder: &Path, bytes: &[u8]) -> PathBuf {
    let path = folder.join("textures/wood.ktx2");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn sec_a_material_file_of_the_pinned_size_with_other_bytes_is_not_present() {
    let folder = tempfile::tempdir().unwrap();
    let path = put(folder.path(), b"abd");
    assert!(!present(folder.path(), &file(ABC)));
    assert!(!note_of(&path).exists());
}

#[test]
fn a_material_file_with_the_pinned_bytes_is_present_and_gets_its_note() {
    let folder = tempfile::tempdir().unwrap();
    let path = put(folder.path(), b"abc");
    assert!(present(folder.path(), &file(ABC)));
    assert_eq!(std::fs::read_to_string(note_of(&path)).unwrap(), ABC);
}

#[test]
fn sec_a_note_of_an_earlier_hash_does_not_make_a_file_present() {
    let folder = tempfile::tempdir().unwrap();
    let path = put(folder.path(), b"abd");
    std::fs::write(note_of(&path), ABD).unwrap();
    assert!(!present(folder.path(), &file(ABC)));
}

#[test]
fn a_note_of_the_pinned_hash_counts_without_a_new_check() {
    let folder = tempfile::tempdir().unwrap();
    let path = put(folder.path(), b"abd");
    std::fs::write(note_of(&path), ABC).unwrap();
    assert!(present(folder.path(), &file(ABC)));
}

#[test]
fn a_material_file_of_another_size_is_not_present() {
    let folder = tempfile::tempdir().unwrap();
    let path = put(folder.path(), b"abcd");
    std::fs::write(note_of(&path), ABC).unwrap();
    assert!(!present(folder.path(), &file(ABC)));
}
