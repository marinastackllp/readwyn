use super::*;

/// The SHA-256 hash of `hello`.
const HELLO: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

fn temp_root(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "ryn-store-mut-m02-blob-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn hello() -> BlobRef {
    format!("{HELLO}.epub").parse().unwrap()
}

#[test]
fn mut_display_is_the_file_name() {
    let blob = hello();
    assert_eq!(blob.to_string(), format!("{HELLO}.epub"));
    assert_eq!(format!("{blob}"), blob.file_name());
}

#[test]
fn mut_a_short_or_non_hex_hash_is_not_a_blob_reference() {
    // A hash of hex digits that is too short.
    assert!("abc123.epub".parse::<BlobRef>().is_err());
    // A hash of 64 characters that are not hex digits.
    assert!(
        format!("{}.epub", "g".repeat(64))
            .parse::<BlobRef>()
            .is_err()
    );
    // A hash of 63 hex digits.
    assert!(
        format!("{}.epub", "0".repeat(63))
            .parse::<BlobRef>()
            .is_err()
    );
}

#[test]
fn mut_an_extension_must_be_alphanumeric_and_not_empty() {
    assert!(format!("{HELLO}.ep-ub").parse::<BlobRef>().is_err());
    assert!(format!("{HELLO}.").parse::<BlobRef>().is_err());
    assert!(format!("{HELLO}.epub").parse::<BlobRef>().is_ok());
}

#[test]
fn mut_a_bad_hash_with_a_good_extension_is_not_a_blob_reference() {
    assert!("abc.epub".parse::<BlobRef>().is_err());
    assert!(
        format!("{}.jpg", "z".repeat(64))
            .parse::<BlobRef>()
            .is_err()
    );
}

#[test]
fn mut_deleting_a_missing_blob_is_not_an_error() {
    let root = temp_root("missing");
    let store = BlobStore::new(&root);
    let blob = hello();
    assert!(!store.delete(&blob).unwrap());
    assert_eq!(store.put_bytes(b"hello", "epub").unwrap(), blob);
    assert!(store.delete(&blob).unwrap());
    assert!(!store.contains(&blob));
    assert!(!store.delete(&blob).unwrap());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn mut_a_delete_that_fails_for_another_reason_is_an_error() {
    let root = temp_root("folder");
    let store = BlobStore::new(&root);
    let blob = hello();
    // A folder at the place of the blob: the removal fails, and not because the blob
    // is missing.
    fs::create_dir_all(store.path(&blob)).unwrap();
    assert!(store.delete(&blob).is_err());
    assert!(store.path(&blob).is_dir());
    let _ = fs::remove_dir_all(&root);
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
    let root = temp_root("taken");
    let first = tempfile_in(&root).unwrap();
    let n = temp_number(&first);
    drop(first);
    // Take the next names. Other tests of the binary can take numbers in between, but
    // not this many.
    let prefix = format!(".tmp-{}-", std::process::id());
    for k in n + 1..=n + 2000 {
        File::create(root.join(format!("{prefix}{k}"))).unwrap();
    }
    let second = tempfile_in(&root);
    assert!(
        second.is_ok(),
        "a name that exists stopped the temporary file"
    );
    let second = second.ok().unwrap();
    assert!(second.path.is_file());
    assert_eq!(fs::metadata(&second.path).unwrap().len(), 0);
    drop(second);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn mut_a_temporary_file_in_a_folder_that_is_not_there_is_an_error() {
    let root = temp_root("absent");
    assert!(tempfile_in(&root.join("absent")).is_err());
    let file = root.join("file");
    fs::write(&file, b"x").unwrap();
    assert!(tempfile_in(&file).is_err());
    let _ = fs::remove_dir_all(&root);
}
