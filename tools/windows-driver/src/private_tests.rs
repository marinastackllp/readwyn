use super::*;

/// The archive holds each file of the folder below `.`, so that the container unpacks the
/// files to the folder of their commit.
#[test]
fn the_archive_holds_each_file_of_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let files = dir.path().join("files");
    std::fs::create_dir_all(files.join("corpus/comics")).unwrap();
    std::fs::write(files.join("AGENTS.md"), "rules").unwrap();
    std::fs::write(files.join("corpus/comics/a b.cbz"), "pages").unwrap();
    let archive = dir.path().join("private.tar");
    pack(&files, &archive).unwrap();
    let mut names: Vec<String> = tar::Archive::new(std::fs::File::open(&archive).unwrap())
        .entries()
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.header().entry_type().is_file())
        .map(|entry| entry.path().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["AGENTS.md", "corpus/comics/a b.cbz"]);
}

/// The container unpacks to a folder beside the folder of the commit, and the folder gets
/// its name last: a broken copy leaves no folder that looks whole.
#[test]
fn the_container_unpacks_the_archive_and_names_the_folder_last() {
    let script = unpack_script("/work/readwyn-private/0123");
    assert!(script.starts_with("set -e; "), "{script}");
    let unpack = script
        .find("tar -xf /work/readwyn-private.tar -C /work/readwyn-private/0123.partial")
        .unwrap();
    let name = script
        .find("mv -T /work/readwyn-private/0123.partial /work/readwyn-private/0123")
        .unwrap();
    assert!(unpack < name, "{script}");
    assert_eq!(root(), "/work/readwyn-private/");
}
