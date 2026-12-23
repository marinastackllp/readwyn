//! An early library upgrades from a backup of its own only: another library can have a backup
//! with the name that its folder gives.

use std::fs;

use super::*;
use crate::library_file::write_library_file;

/// The log of an early build: a book, and its rating of 4 stars as 8 half stars.
const DRACULA: &str = r#"{"rec":{"seq":1,"ts":1796000000000,"v":1,"by":"5f0c7a3e9d2b4c1e8a6f1b2d3c4e5f60","event":{"type":"book_added","book":1,"title":"Dracula","authors":["Bram Stoker"],"added_at":1}},"sum":"31dfc41e"}
{"rec":{"seq":2,"ts":1796000000000,"v":1,"by":"5f0c7a3e9d2b4c1e8a6f1b2d3c4e5f60","event":{"type":"rating_set","book":1,"rating":8,"at":1}},"sum":"d76bfc42"}
"#;

/// The log of an early build: another book, and its rating of 2 stars as 4 half stars.
const CARMILLA: &str = r#"{"rec":{"seq":1,"ts":1796000000000,"v":1,"by":"5f0c7a3e9d2b4c1e8a6f1b2d3c4e5f60","event":{"type":"book_added","book":1,"title":"Carmilla","authors":["Bram Stoker"],"added_at":1}},"sum":"aa603ac6"}
{"rec":{"seq":2,"ts":1796000000000,"v":1,"by":"5f0c7a3e9d2b4c1e8a6f1b2d3c4e5f60","event":{"type":"rating_set","book":1,"rating":4,"at":1}},"sum":"cd571ccc"}
"#;

/// The log of a build of today: a third book, and its rating of 2 stars as 8 quarter stars.
const VARNEY: &str = r#"{"rec":{"seq":1,"ts":1798000000000,"v":1,"by":"5f0c7a3e9d2b4c1e8a6f1b2d3c4e5f60","event":{"type":"book_added","book":1,"title":"Varney","authors":["Bram Stoker"],"added_at":1}},"sum":"692e8baf"}
{"rec":{"seq":2,"ts":1798000000000,"v":1,"by":"5f0c7a3e9d2b4c1e8a6f1b2d3c4e5f60","event":{"type":"rating_set","book":1,"rating":8,"at":1}},"sum":"4ed356b1"}
"#;

struct Home {
    _root: tempfile::TempDir,
    paths: Paths,
}

impl Home {
    fn new() -> Home {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(root.path());
        fs::create_dir_all(&paths.app_support).unwrap();
        Home { _root: root, paths }
    }

    /// Makes the library `id` with the data folder `folder` and the log `log`.
    fn add(&self, id: &str, folder: &str, log: &str) {
        let data = self.paths.libraries_root.join(folder);
        fs::create_dir_all(data.join("log")).unwrap();
        write_library_file(&data, &LibraryId(id.into()), false).unwrap();
        fs::write(self.log_file(folder), log).unwrap();
    }

    fn upgrade(&self, id: &str, folder: &str) {
        let data = self.paths.libraries_root.join(folder);
        upgrade(&self.paths, &LibraryId(id.into()), &data).unwrap();
    }

    fn log_file(&self, folder: &str) -> std::path::PathBuf {
        let data = self.paths.libraries_root.join(folder);
        data.join("log").join("000001.jsonl")
    }

    fn log(&self, folder: &str) -> String {
        fs::read_to_string(self.log_file(folder)).unwrap()
    }

    /// The mark of an upgrade that did not end, in the backup `backup`.
    fn mark(&self, backup: &str) -> std::path::PathBuf {
        let backups = self.paths.upgrade_backups_folder();
        backups.join(backup).join("upgrade-running")
    }
}

#[test]
fn a_stopped_upgrade_of_novels_2_does_not_go_on_in_novels() {
    let home = Home::new();
    home.add("a", "Novels", DRACULA);
    home.add("b", "Novels 2", CARMILLA);
    home.upgrade("a", "Novels");
    home.upgrade("b", "Novels 2");
    let (novels, novels_2) = (home.log("Novels"), home.log("Novels 2"));
    assert!(novels.contains(r#""rating":16"#) && novels_2.contains(r#""rating":8"#));
    // The process stopped before the mark went.
    fs::write(home.mark("Novels 2"), b"").unwrap();

    home.upgrade("a", "Novels");
    assert_eq!(home.log("Novels"), novels);
    assert!(home.mark("Novels 2").exists());

    // The library of the backup goes on from it: its rating is not converted twice.
    home.upgrade("b", "Novels 2");
    assert_eq!(home.log("Novels 2"), novels_2);
    assert!(!home.mark("Novels 2").exists());
}

#[test]
fn a_new_library_with_the_name_of_a_deleted_one_keeps_its_books() {
    let home = Home::new();
    home.add("a", "Novels", DRACULA);
    home.upgrade("a", "Novels");
    fs::write(home.mark("Novels"), b"").unwrap();
    fs::remove_dir_all(home.paths.libraries_root.join("Novels")).unwrap();

    home.add("c", "Novels", VARNEY);
    home.upgrade("c", "Novels");
    assert_eq!(home.log("Novels"), VARNEY);
}

/// The finished backup of another library does not tell that this library is upgraded.
#[test]
fn an_early_library_upgrades_beside_the_backup_of_another_library() {
    let home = Home::new();
    home.add("a", "Novels", DRACULA);
    home.upgrade("a", "Novels");
    fs::remove_dir_all(home.paths.libraries_root.join("Novels")).unwrap();

    home.add("b", "Novels", CARMILLA);
    home.upgrade("b", "Novels");
    assert!(home.log("Novels").contains(r#""rating":8"#));
    let backup = home.paths.upgrade_backups_folder().join("Novels 2");
    let copy = fs::read_to_string(backup.join("log").join("000001.jsonl")).unwrap();
    assert_eq!(copy, CARMILLA);
    // It is upgraded now: the next open converts nothing.
    let upgraded = home.log("Novels");
    home.upgrade("b", "Novels");
    assert_eq!(home.log("Novels"), upgraded);
}
