use super::*;

use std::fs;
use std::io;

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

#[test]
fn the_sweep_removes_a_temporary_copy_of_a_stopped_process() {
    let dir = tempfile::tempdir().unwrap();
    let cache_root = dir.path().join("cache");
    let folder = cache_root.join(FOLDER).join("99999999-1");
    let copies = folder.join(COPY_FOLDER);
    fs::create_dir_all(&copies).unwrap();
    let running = ryn_api::fs_temp::temporary_name(COPY_STEM);
    for folder in [&folder, &copies] {
        for name in [".copy.99999999-1a.tmp", running.as_str(), "outside.epub"] {
            fs::write(folder.join(name), b"x").unwrap();
        }
    }
    sweep_opened_files(&cache_root);
    let mut expected = vec![running, "outside.epub".to_owned()];
    expected.sort();
    assert_eq!(names(&copies), expected);
    expected.push(COPY_FOLDER.to_owned());
    expected.sort();
    assert_eq!(names(&folder), expected);
}

#[test]
fn a_converter_that_cannot_start_does_not_call_the_file_unreadable() {
    let copy = Path::new("/opened/book");
    let read = |format| {
        let refused = Err(ryn_api::fault::Fault::LowMemory.error());
        epub_to_read(refused, copy, format, Path::new("/opened"), "book")
    };
    assert_eq!(
        read(Format::Mobi).unwrap_err().message,
        ryn_api::fault::Fault::LowMemory.message()
    );
    assert_eq!(read(Format::Epub).unwrap(), copy);
}
