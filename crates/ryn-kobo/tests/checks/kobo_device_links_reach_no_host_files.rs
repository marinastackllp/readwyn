#![cfg(unix)]

use std::fs;

use ryn_fixtures::kobo::write_device;

#[test]
fn sec_device_symlink_does_not_reach_host_files() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    write_device(&mount, &[]);
    let host = root.path().join("home");
    fs::create_dir_all(host.join("Documents")).unwrap();
    let settings = host.join(".zshrc");
    fs::write(&settings, b"export SECRET=1").unwrap();
    let thesis = host.join("Documents/Thesis.pdf");
    fs::write(&thesis, b"the thesis of the user").unwrap();
    fs::create_dir_all(mount.join("Books")).unwrap();
    for link in ["h", "Books/h"] {
        std::os::unix::fs::symlink(&host, mount.join(link)).unwrap();
    }
    let source = root.path().join("library-book.epub");
    fs::write(&source, b"the library book").unwrap();
    let device = ryn_kobo::detect(root.path()).remove(0);

    let check = |call: &str, path: &str| {
        let files = [&settings, &thesis].map(|file| fs::read(file).unwrap_or_default());
        assert_eq!(files[0], b"export SECRET=1", "{call} {path}");
        assert_eq!(files[1], b"the thesis of the user", "{call} {path}");
        let documents = fs::read_dir(host.join("Documents")).unwrap().count();
        assert_eq!(documents, 1, "{call} {path} made a file of the host");
    };
    for path in [
        "h/.zshrc",
        "h/Documents/Thesis.pdf",
        "h/Documents/New.epub",
        "Books/h/Documents/Thesis.pdf",
        "Books/h/Documents/New.epub",
    ] {
        let _ = device.copy_book(&source, path);
        check("copy", path);
        let _ = device.write_book(b"the library book", path);
        check("write", path);
        let _ = device.remove_book(path);
        check("remove", path);
    }
}
