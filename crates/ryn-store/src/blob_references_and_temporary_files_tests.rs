use super::*;

const HELLO: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

fn hello() -> BlobRef {
    format!("{HELLO}.epub").parse().unwrap()
}

#[test]
fn mut_only_a_hash_and_an_extension_are_a_blob_reference() {
    assert_eq!(hello().file_name(), format!("{HELLO}.epub"));
    let short = &HELLO[1..];
    for name in [
        "abc123.epub".to_owned(),
        format!("{short}.epub"),
        format!("{short}g.jpg"),
        format!("{HELLO}0.epub"),
        format!("../{HELLO}.epub"),
        HELLO.to_owned(),
        format!("{HELLO}."),
        format!("{HELLO}.ep-ub"),
        format!("{HELLO}.epub/x"),
    ] {
        assert!(name.parse::<BlobRef>().is_err(), "{name}");
    }
}

#[test]
fn mut_deleting_a_missing_blob_is_not_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let store = BlobStore::new(root);
    let blob = hello();
    assert!(!store.delete(&blob).unwrap());
    assert_eq!(store.put_bytes(b"hello", "epub").unwrap(), blob);
    assert!(store.delete(&blob).unwrap());
    assert!(!store.contains(&blob));
    assert!(!store.delete(&blob).unwrap());
}

#[test]
fn mut_a_delete_that_fails_for_another_reason_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let store = BlobStore::new(root);
    let blob = hello();
    fs::create_dir_all(store.path(&blob)).unwrap();
    assert!(store.delete(&blob).is_err());
    assert!(store.path(&blob).is_dir());
}

fn temp_number(temp: &TempFile) -> u64 {
    temp.path
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.rsplit('-').next())
        .and_then(|n| n.parse().ok())
        .expect("a temporary file is named `.tmp-<pid>-<n>`")
}

#[test]
fn mut_a_temporary_file_skips_names_that_exist() {
    // No other test may take a number of the process in between.
    ryn_test_rules::own_process!();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let first = tempfile_in(root).unwrap();
    let n = temp_number(&first);
    drop(first);
    let name = |n: u64| root.join(format!(".tmp-{}-{n}", std::process::id()));
    for taken in [n + 1, n + 2] {
        fs::write(name(taken), "of another write").unwrap();
    }
    let second = tempfile_in(root).unwrap();
    assert_eq!(second.path, name(n + 3));
    for taken in [n + 1, n + 2] {
        assert_eq!(fs::read(name(taken)).unwrap(), b"of another write");
    }
}

#[test]
fn mut_a_temporary_file_in_a_folder_that_is_not_there_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert!(tempfile_in(&root.join("absent")).is_err());
    let file = root.join("file");
    fs::write(&file, b"x").unwrap();
    assert!(tempfile_in(&file).is_err());
}
