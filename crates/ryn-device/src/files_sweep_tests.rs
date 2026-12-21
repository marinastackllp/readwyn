//! The temporary files of a write to an e-reader hold the ID of the process, and a write
//! that stopped leaves no temporary file after the next start (`docs/storage.md`, "Faults
//! of the computer").

use super::*;

/// The name of a temporary file of a write of `name` by a process that does not run: a
/// process ID above the limit of Linux and macOS.
fn stopped(name: &str) -> String {
    format!(".{name}.99999999-1a.tmp")
}

#[test]
fn a_temporary_file_of_a_device_write_holds_the_process_and_stays_beside_its_file() {
    let target = Path::new("/media/Kobo/Books/A - B.kepub.epub");
    let temp = temp_file_of(target);
    assert_eq!(temp.parent(), target.parent());
    let name = temp.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with(".A - B.kepub.epub."), "{name}");
    assert_eq!(temp_process(&name), Some(std::process::id()));
    // Two writes of one file get two names.
    assert_ne!(temp_file_of(target), temp);
}

#[test]
fn a_sweep_of_a_device_removes_only_the_files_of_stopped_writes() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    for folder in [
        "Books/Author",
        ".readwyn",
        ".kobo",
        ".kobo-images",
        "documents/A.sdr",
    ] {
        fs::create_dir_all(mount.join(folder)).unwrap();
    }
    let gone = [
        format!("Books/{}", stopped("A - B.kepub.epub")),
        format!("Books/Author/{}", stopped("C.epub")),
        format!(".readwyn/{}", stopped("device-id")),
        format!("documents/A.sdr/{}", stopped("A.mbs")),
    ];
    let running = format!("Books/{}", ryn_api::fs_temp::temporary_name("D.kepub.epub"));
    let kept = [
        running.as_str(),
        "Books/A - B.kepub.epub",
        "Books/.A - B.kepub.epub.partial",
        "Books/.tmp-99999999-3",
        // A hidden folder of the e-reader's own: Readwyn enters it never.
        ".kobo-images/.x.99999999-1a.tmp",
    ];
    for path in gone.iter().map(String::as_str).chain(kept) {
        fs::write(mount.join(path), b"x").unwrap();
    }
    // A folder with the name of a temporary file is not one.
    let folder = format!("Books/{}", stopped("F.epub"));
    fs::create_dir(mount.join(&folder)).unwrap();

    assert_eq!(sweep_device(&mount), gone.len());
    for path in &gone {
        assert!(!mount.join(path).exists(), "{path} stays");
    }
    for path in kept {
        assert!(mount.join(path).exists(), "{path} went");
    }
    assert!(mount.join(&folder).is_dir());
}

#[cfg(unix)]
#[test]
fn a_sweep_of_a_device_follows_no_link() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    let outside = root.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    let victim = outside.join(stopped("taxes.pdf"));
    fs::write(&victim, b"keep").unwrap();
    std::os::unix::fs::symlink(&outside, mount.join("documents/linked")).unwrap();
    std::os::unix::fs::symlink(&victim, mount.join("documents").join(stopped("a.mobi"))).unwrap();
    assert_eq!(sweep_device(&mount), 0);
    assert_eq!(fs::read(&victim).unwrap(), b"keep");
}

#[test]
fn a_write_removes_the_temporary_files_of_stopped_writes_in_its_folder() {
    let root = tempfile::tempdir().unwrap();
    let books = root.path().join("Books");
    fs::create_dir_all(&books).unwrap();
    let left = books.join(stopped("A - B.kepub.epub"));
    fs::write(&left, b"part of a book").unwrap();
    let target = books.join("A - B.kepub.epub");
    write_through(&temp_file_of(&target), &target, |file| {
        std::io::Write::write_all(file, b"book")
    })
    .unwrap();
    assert!(!left.exists());
    assert_eq!(fs::read(&target).unwrap(), b"book");
    let mut names: Vec<String> = fs::read_dir(&books)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["A - B.kepub.epub"]);
}

/// The ID file of a device cannot take the place of a folder: the write fails, and it
/// leaves no temporary file.
#[test]
fn a_device_id_write_that_fails_leaves_no_temporary_file() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    fs::create_dir_all(mount.join(crate::identity::DEVICE_ID_FILE).join("stuck")).unwrap();
    let id = "6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d";
    assert!(crate::identity::write_device_id_at(&mount, id).is_err());
    let names: Vec<String> = fs::read_dir(mount.join(".readwyn"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["device-id"]);
}
