#![cfg(unix)]

use std::fs;
use std::path::PathBuf;

use ryn_kindle::{Generation, KindleDevice};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-kindle-sec-s26-0-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch folder");
    dir
}

#[test]
fn sec_write_book_does_not_follow_a_folder_symlink_out_of_the_volume() {
    let base = scratch("write-through-symlink");
    let mount = base.join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), b"Kindle 5.16.2").unwrap();

    let outside = base.join("Users/victim/Documents");
    fs::create_dir_all(&outside).unwrap();
    let victim = outside.join("taxes.pdf");
    fs::write(&victim, b"%PDF-1.7 the taxes of the user").unwrap();

    // The crafted volume: `documents/x` points out of the volume, relatively.
    std::os::unix::fs::symlink("../../Users", mount.join("documents/x")).unwrap();
    assert!(
        mount
            .join("documents/x/victim/Documents/taxes.pdf")
            .is_file(),
        "the symlink resolves to the file of the Mac"
    );

    let device = KindleDevice {
        mount: mount.clone(),
        name: "Kindle".to_owned(),
        generation: Generation::Modern,
    };
    let result = device.write_book(
        b"BOOKMOBI the bytes of Dune",
        "documents/x/victim/Documents/taxes.pdf",
    );

    let after = fs::read(&victim).expect("the file of the Mac is still there");
    assert_eq!(
        after,
        b"%PDF-1.7 the taxes of the user".to_vec(),
        "write_book replaced a file outside the volume through a folder symlink (result: {result:?})"
    );
    let temps: Vec<String> = fs::read_dir(&outside)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(".taxes.pdf"))
        .collect();
    assert!(
        temps.is_empty(),
        "write_book wrote a temporary file outside the volume: {temps:?}"
    );
}
