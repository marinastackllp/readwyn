use std::os::unix::fs::symlink;

use super::*;

const SECRET: &[u8] = b"-----BEGIN OPENSSH PRIVATE KEY----- the key of this Mac";

/// A place of a Kobo that links to a file of this Mac, or to a folder with the file `secret`.
enum Link {
    File(&'static str),
    Folder(&'static str),
}

#[test]
fn sec_the_device_copy_takes_no_file_of_this_mac_through_a_link() {
    for link in [
        Link::File("metadata.calibre"),
        Link::File(".kobo/version"),
        Link::File(".readwyn/device-id"),
        Link::File(".readwyn/notes"),
        Link::Folder(".readwyn"),
        Link::File(".kobo/dict/dicthtml-fr.zip"),
        Link::Folder(".kobo/dict"),
        Link::File("Books/Linked.epub"),
        Link::Folder("Books/elsewhere"),
    ] {
        let base = tempfile::tempdir().unwrap();
        let home = base.path().join("home");
        fs::create_dir(&home).unwrap();
        let mount = base.path().join("KOBOeReader");
        fs::create_dir_all(mount.join("Books")).unwrap();
        fs::write(mount.join("Books/Own.epub"), b"a book").unwrap();
        let (relative, target, behind) = match link {
            Link::File(file) => {
                fs::write(home.join("secret"), SECRET).unwrap();
                (file, home.join("secret"), vec![file.to_owned()])
            }
            Link::Folder(folder) => {
                let names = ["device-id", "dicthtml-fr.zip", "Tax return.epub"];
                for name in names {
                    fs::write(home.join(name), SECRET).unwrap();
                }
                let behind = names.map(|name| format!("{folder}/{name}"));
                (folder, home.clone(), behind.to_vec())
            }
        };
        let place = mount.join(relative);
        fs::create_dir_all(place.parent().unwrap()).unwrap();
        symlink(&target, &place).unwrap();

        let copies = base.path().join("copies");
        let mut copy = DeviceCopy::make(&mount, &copies, &base.path().join("backups")).unwrap();
        for path in &behind {
            copy.copy_file(path).unwrap();
            assert!(!copy.hashes.contains_key(path), "{path}");
        }

        assert!(copy.root().join("Books/Own.epub").is_file(), "{relative}");
        for path in behind.iter().map(String::as_str).chain([relative]) {
            let copied = copy.root().join(path);
            assert!(
                fs::symlink_metadata(&copied).is_err(),
                "the copy of the device, which goes to the other Mac, has {path} of this Mac"
            );
        }
    }
}

#[test]
fn a_folder_of_the_device_that_links_to_its_parent_is_not_walked() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("KOBOeReader");
    fs::create_dir_all(mount.join("Books")).unwrap();
    fs::write(mount.join("Books/a.epub"), b"a book").unwrap();
    symlink("..", mount.join("Books/loop")).unwrap();
    let copies = base.path().join("copies");
    let copy = DeviceCopy::make(&mount, &copies, &base.path().join("backups")).unwrap();
    assert!(copy.root().join("Books/a.epub").exists());
    assert!(fs::symlink_metadata(copy.root().join("Books/loop")).is_err());
}
