//! A disk fault leaves other bytes at the name of a face file. The list leaves the font out,
//! so the user adds its file again.

use super::*;

#[test]
fn an_add_replaces_a_damaged_face_file() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    fs::create_dir_all(&paths.app_support).unwrap();
    let file = dir.path().join("Booker.ttf");
    fs::write(&file, super::tests::renamed("Booker")).unwrap();
    let added = add(&paths, &file).unwrap();
    let [face] = &face_files(&paths).unwrap()[..] else {
        panic!("one face gives one file");
    };
    let whole = fs::read(face).unwrap();
    fs::write(face, &whole[..whole.len() / 2]).unwrap();
    assert!(list(&paths).unwrap().is_empty(), "the face is damaged");

    let again = add(&paths, &file).unwrap();
    assert_eq!(again.id, added.id);
    assert!(fs::read(face).unwrap() == whole);
}
