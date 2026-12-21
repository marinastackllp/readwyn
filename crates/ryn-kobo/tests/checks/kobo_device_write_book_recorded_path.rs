use std::fs;

use ryn_kobo::KoboDevice;

#[test]
fn sec_write_book_refuses_a_recorded_path_outside_the_mount() {
    let root = std::env::temp_dir().join(format!(
        "ryn-kobo-sec-s44-0-{}-recorded-path",
        std::process::id()
    ));
    let mount = root.join("KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    let kobo = KoboDevice {
        mount,
        name: "Kobo".to_owned(),
        card: None,
    };

    let victim = root.join("Documents").join("notes.kepub.epub");
    fs::create_dir_all(victim.parent().unwrap()).unwrap();
    fs::write(&victim, b"the user's own file").unwrap();
    let absolute = victim.to_str().unwrap().to_owned();
    assert!(std::path::Path::new(&absolute).is_absolute());
    let absolute_result = kobo.write_book(b"attacker content", &absolute);

    let climbed = root
        .join("made")
        .join("by")
        .join("log")
        .join("x.kepub.epub");
    let _ = fs::remove_file(&climbed);
    let climbed_result = kobo.write_book(b"attacker content", "../made/by/log/x.kepub.epub");

    assert_eq!(
        fs::read(&victim).unwrap(),
        b"the user's own file",
        "write_book overwrote a file outside the device at {}",
        victim.display()
    );
    assert!(
        !climbed.exists(),
        "write_book wrote outside the device at {}",
        climbed.display()
    );
    assert!(
        absolute_result.is_err(),
        "write_book accepted an absolute device path: {absolute_result:?}"
    );
    assert!(
        climbed_result.is_err(),
        "write_book accepted a device path with `..`: {climbed_result:?}"
    );
}
