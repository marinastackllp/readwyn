#![cfg(unix)]

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::{ApiResult, FolderUse};
use ryn_core::access::{Bookmarks, FolderAccess, Opened};

struct PathBookmarks;

impl Bookmarks for PathBookmarks {
    fn create(&self, folder: &Path, _with: FolderUse) -> ApiResult<Vec<u8>> {
        Ok(folder.to_string_lossy().as_bytes().to_vec())
    }

    fn open(&self, bookmark: &[u8]) -> Option<Opened> {
        Some(Opened {
            folder: PathBuf::from(String::from_utf8(bookmark.to_vec()).ok()?),
            stale: false,
        })
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-hardening-{}-{}-{}",
        name,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn saved_paths(bytes: &[u8]) -> HashSet<String> {
    let value: serde_json::Value = serde_json::from_slice(bytes).expect("access.json parses");
    value["folders"]
        .as_array()
        .expect("access.json has folders")
        .iter()
        .map(|entry| entry["path"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn sec_access_file_is_replaced_by_a_rename_not_written_in_place() {
    let dir = scratch("sec_s18_0");
    let file = dir.join("access.json");
    let access = FolderAccess::new(file.clone(), Arc::new(PathBookmarks));

    let library = Path::new("/Users/sid/Calibre Library");
    let kobo = Path::new("/Volumes/KOBOeReader");
    access.remember(library, FolderUse::Read).unwrap();
    access.remember(kobo, FolderUse::ReadWrite).unwrap();
    let before = fs::read(&file).unwrap();

    let link = dir.join("access.old-inode.json");
    fs::hard_link(&file, &link).unwrap();

    access
        .remember(Path::new("/Volumes/Kindle"), FolderUse::ReadWrite)
        .unwrap();

    let after = fs::read(&file).unwrap();
    assert_eq!(
        saved_paths(&after).len(),
        3,
        "the new access.json has all folders"
    );

    let old_inode = fs::read(&link).unwrap();
    assert_eq!(
        old_inode, before,
        "access.json was truncated and written in place, not replaced by a rename"
    );
}
