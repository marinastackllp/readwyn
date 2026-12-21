//! The copy of a comic says that it worked only when its rename reached the disk: an error
//! of the sync of the folder after the rename fails the copy, as
//! `ryn_api::fs_temp::replace` does.

use super::*;
use std::io::Cursor;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A CBZ with one page.
fn one_page_cbz(dir: &Path) -> PathBuf {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("p1.jpg", options).unwrap();
    zip.write_all(&image::tests::jpeg_header(10, 10, 0xC0, 0))
        .unwrap();
    let bytes = zip.finish().unwrap().into_inner();
    let path = dir.join("in.cbz");
    std::fs::write(&path, bytes).unwrap();
    path
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn failed_sync(_: &Path) -> std::io::Result<()> {
    Err(std::io::Error::other("a disk error"))
}

static SYNCS: AtomicUsize = AtomicUsize::new(0);

fn counted_sync(folder: &Path) -> std::io::Result<()> {
    SYNCS.fetch_add(1, Ordering::SeqCst);
    ryn_api::fs_temp::sync_folder_checked(folder)
}

#[test]
fn a_copy_whose_folder_does_not_sync_fails_with_the_io_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = one_page_cbz(dir.path());
    let out = dir.path().join("out.cbz");
    let result = write_cbz_synced(&path, Format::Cbz, &out, &Limits::DEFAULT, failed_sync);
    assert!(matches!(result, Err(FormatError::Io(_))), "{result:?}");
    // The copy is whole: only the rename can be lost. No temporary file stays.
    assert_eq!(names(dir.path()), ["in.cbz", "out.cbz"]);
}

#[test]
fn a_copy_syncs_its_folder_after_the_rename() {
    let dir = tempfile::tempdir().unwrap();
    let path = one_page_cbz(dir.path());
    let out = dir.path().join("out.cbz");
    let before = SYNCS.load(Ordering::SeqCst);
    write_cbz_synced(&path, Format::Cbz, &out, &Limits::DEFAULT, counted_sync).unwrap();
    assert_eq!(SYNCS.load(Ordering::SeqCst), before + 1);
    assert!(out.is_file());
}
