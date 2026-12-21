//! The copies of a book file from the desktop under faults of the computer: a copy that
//! stops, and a copy whose write a kill stopped (`docs/storage.md`, "A book file from the
//! desktop" and "Faults of the computer"). The tests of the opens and the closes over a core
//! are in `crates/ryn-core/src/hosts/reading_open_file_faults_tests.rs`.

use super::*;

use std::fs;
use std::io;

/// The names in `folder`, sorted. A missing folder has none.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// A reader that gives `good` bytes, then an error of the disk.
struct Broken {
    good: usize,
}

impl io::Read for Broken {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.good == 0 {
            return Err(io::Error::other("the disk stopped"));
        }
        let n = buf.len().min(self.good);
        buf[..n].fill(7);
        self.good -= n;
        Ok(n)
    }
}

// A kill, a torn write, or an error during the copy: the copy is whole or missing.

#[test]
fn a_copy_that_stops_leaves_no_part_of_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("outside.epub");
    assert!(copy_whole(Broken { good: 100_000 }, &copy).is_err());
    assert_eq!(names(dir.path()), Vec::<String>::new());
}

#[test]
fn a_copy_that_stops_keeps_the_whole_file_that_was_there() {
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("outside.epub");
    fs::write(&copy, b"the whole file before").unwrap();
    assert!(copy_whole(Broken { good: 10 }, &copy).is_err());
    assert_eq!(fs::read(&copy).unwrap(), b"the whole file before");
    assert_eq!(names(dir.path()), vec!["outside.epub".to_owned()]);
}

#[test]
fn a_copy_replaces_a_part_of_a_file_that_is_there() {
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("outside.epub");
    fs::write(&copy, b"a part").unwrap();
    let (_, length) = copy_whole(&b"the whole file"[..], &copy).unwrap();
    assert_eq!(length, 14);
    assert_eq!(fs::read(&copy).unwrap(), b"the whole file");
    assert_eq!(names(dir.path()), vec!["outside.epub".to_owned()]);
}

// A copy whose write a kill stopped leaves a temporary file: the next start removes it.

#[test]
fn the_sweep_removes_a_temporary_copy_of_a_stopped_process() {
    let dir = tempfile::tempdir().unwrap();
    let cache_root = dir.path().join("cache");
    let folder = cache_root.join(FOLDER).join("99999999-1");
    fs::create_dir_all(&folder).unwrap();
    let stopped = ".copy.99999999-1a.tmp";
    let running = ryn_api::fs_temp::temporary_name(COPY_STEM);
    for name in [stopped, running.as_str(), "outside.epub"] {
        fs::write(folder.join(name), b"x").unwrap();
    }
    sweep_opened_files(&cache_root);
    let mut expected = vec![running, "outside.epub".to_owned()];
    expected.sort();
    assert_eq!(names(&folder), expected);
}
