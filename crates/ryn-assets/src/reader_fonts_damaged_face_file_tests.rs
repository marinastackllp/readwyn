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
    assert!(
        list(&paths).unwrap().fonts.is_empty(),
        "the face is damaged"
    );

    let again = add(&paths, &file).unwrap();
    assert_eq!(again.font.id, added.font.id);
    assert_eq!(added.new_files, std::slice::from_ref(face));
    assert!(
        again.new_files.is_empty(),
        "the file was there before the add"
    );
    assert!(fs::read(face).unwrap() == whole);
}
