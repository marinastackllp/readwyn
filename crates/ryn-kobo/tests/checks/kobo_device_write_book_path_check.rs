use std::fs;

use ryn_kobo::KoboDevice;

#[test]
fn sec_write_book_refuses_a_path_outside_the_device() {
    let root = std::env::temp_dir().join(format!(
        "ryn-kobo-sec-s29-0-{}-write-book",
        std::process::id()
    ));
    let mount = root.join("KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    let kobo = KoboDevice {
        mount,
        name: "Kobo".to_owned(),
        card: None,
    };

    let parent_target = root.join("outside").join("escaped.kepub.epub");
    let _ = fs::remove_file(&parent_target);
    let parent_result = kobo.write_book(b"converted book", "../outside/escaped.kepub.epub");

    // An absolute path: `Path::join` drops the mount.
    let absolute_target = root.join("absolute-target").join("escaped.kepub.epub");
    let _ = fs::remove_file(&absolute_target);
    let absolute = absolute_target.to_str().unwrap().to_owned();
    assert!(std::path::Path::new(&absolute).is_absolute());
    let absolute_result = kobo.write_book(b"converted book", &absolute);

    assert!(
        !parent_target.exists(),
        "write_book wrote outside the device: {}",
        parent_target.display()
    );
    assert!(
        !absolute_target.exists(),
        "write_book wrote at an absolute path outside the device: {}",
        absolute_target.display()
    );
    assert!(
        parent_result.is_err(),
        "write_book accepted a device path with `..`: {parent_result:?}"
    );
    assert!(
        absolute_result.is_err(),
        "write_book accepted an absolute device path: {absolute_result:?}"
    );
}
