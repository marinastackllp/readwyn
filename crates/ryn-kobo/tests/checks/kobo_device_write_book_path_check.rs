use std::fs;

use ryn_fixtures::kobo::write_device;

#[test]
fn sec_write_book_refuses_a_path_outside_the_device() {
    let root = tempfile::tempdir().unwrap();
    write_device(&root.path().join("KOBOeReader"), &[]);
    let kobo = ryn_kobo::detect(root.path()).remove(0);
    let victim = root.path().join("Documents/notes.kepub.epub");
    fs::create_dir_all(victim.parent().unwrap()).unwrap();
    fs::write(&victim, b"the user's own file").unwrap();
    let new_file = root.path().join("Documents/new.kepub.epub");
    let text = |path: &std::path::Path| path.to_str().unwrap().to_owned();
    for path in [
        text(&victim),
        text(&new_file),
        "../Documents/notes.kepub.epub".to_owned(),
        "../Documents/new.kepub.epub".to_owned(),
        "../escaped.kepub.epub".to_owned(),
        "Books/../../escaped.kepub.epub".to_owned(),
        "../made/by/log/x.kepub.epub".to_owned(),
    ] {
        let result = kobo.write_book(b"converted book", &path);
        assert!(result.is_err(), "{path}: {result:?}");
        assert_eq!(
            fs::read(&victim).unwrap(),
            b"the user's own file",
            "{path} replaced a file outside the device"
        );
        let mut names: Vec<_> = [root.path(), victim.parent().unwrap()]
            .into_iter()
            .flat_map(|folder| fs::read_dir(folder).unwrap())
            .map(|entry| entry.unwrap().file_name())
            .collect();
        names.sort();
        assert_eq!(
            names,
            ["Documents", "KOBOeReader", "notes.kepub.epub"],
            "{path} made a file outside the device"
        );
    }
}
