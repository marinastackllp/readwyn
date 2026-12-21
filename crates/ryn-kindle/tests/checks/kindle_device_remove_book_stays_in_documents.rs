#![cfg(unix)]

use std::path::PathBuf;

use ryn_kindle::KindleDevice;

fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-kindle-hardening-{}-{test}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create the scratch folder");
    dir
}

#[test]
fn sec_remove_book_does_not_follow_symlinked_folder_out_of_documents() {
    let root = scratch("sec_remove_book_does_not_follow_symlinked_folder_out_of_documents");

    let mac = root.join("mac");
    let library = mac.join("Library");
    std::fs::create_dir_all(library.join("Dune.sdr")).expect("create the Mac folder");
    std::fs::write(library.join("Dune.pdf"), b"%PDF-1.4 a book of the Mac")
        .expect("write the Mac book");
    std::fs::write(library.join("Dune.sdr/state.txt"), b"state of the Mac")
        .expect("write the Mac state");

    let mount = root.join("Kindle");
    let documents = mount.join("documents");
    std::fs::create_dir_all(&documents).expect("create documents/");
    std::fs::create_dir_all(mount.join("system")).expect("create system/");
    let link = documents.join("u");
    if std::fs::symlink_metadata(&link).is_err() {
        std::os::unix::fs::symlink(&mac, &link).expect("create the link to the Mac folder");
    }

    let device = KindleDevice::at(&mount).expect("the volume is a Kindle");
    let listed: Vec<String> = device.list_books().into_iter().map(|b| b.path).collect();

    // The key that the sync records for the listed file, and that the user removes.
    let key = "documents/u/Library/Dune.pdf";
    let _ = device.remove_book(key);

    assert!(
        library.join("Dune.pdf").exists(),
        "remove_book({key:?}) deleted a file outside the volume through a symbolic link"
    );
    assert!(
        library.join("Dune.sdr").exists(),
        "remove_book({key:?}) deleted a .sdr folder outside the volume"
    );
    assert!(
        !listed.iter().any(|p| p.starts_with("documents/u/")),
        "list_books listed files outside the volume through a symbolic link: {listed:?}"
    );
}
