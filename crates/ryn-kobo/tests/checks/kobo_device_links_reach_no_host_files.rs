#![cfg(unix)]

use std::fs;
use std::path::PathBuf;

use ryn_fixtures::kobo::write_device;
use ryn_kobo::KoboDevice;

fn root(test: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("ryn-kobo-sec-s29-1-{}-{test}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn sec_device_symlink_does_not_reach_host_files() {
    let root = root("symlink");
    let mount = root.join("KOBOeReader");
    let host = root.join("host-home");
    fs::create_dir_all(host.join("Documents")).unwrap();
    write_device(&mount, &[]);

    let rc = host.join(".zshrc");
    let rc_text = b"export SECRET=1\n".to_vec();
    fs::write(&rc, &rc_text).unwrap();
    let thesis = host.join("Documents/Thesis.pdf");
    let thesis_text = b"%PDF-1.4 the thesis of the victim".to_vec();
    fs::write(&thesis, &thesis_text).unwrap();

    let link = mount.join("h");
    if fs::symlink_metadata(&link).is_err() {
        std::os::unix::fs::symlink(&host, &link).unwrap();
    }

    let source = root.join("library-book.epub");
    fs::write(&source, b"PK the library book").unwrap();

    let device = KoboDevice {
        mount: mount.clone(),
        name: "KOBOeReader".to_owned(),
        card: None,
    };

    let _ = device.copy_book(&source, "h/.zshrc");
    assert_eq!(
        fs::read(&rc).ok(),
        Some(rc_text),
        "copy_book wrote through the device symbolic link `h` and replaced the host file {}",
        rc.display()
    );

    let _ = device.remove_book("h/Documents/Thesis.pdf");
    assert_eq!(
        fs::read(&thesis).ok(),
        Some(thesis_text),
        "remove_book followed the device symbolic link `h` and deleted the host file {}",
        thesis.display()
    );
}
