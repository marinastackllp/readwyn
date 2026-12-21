//! The library file of a sync (`library_file`): a file of the library that the disk cannot
//! read is an error of the Mac, never a reason to take another file (`docs/devices/kobo.md`, "A
//! sync that stops").

use std::collections::BTreeMap;

use ryn_api::{BookDetail, BookId, BookRow, FileInfo, Format, Timestamp};

use super::*;

fn detail(files: Vec<FileInfo>) -> BookDetail {
    BookDetail {
        row: BookRow {
            id: BookId(1),
            title: "Book".into(),
            authors: vec![],
            series: None,
            status: None,
            shelves: vec![],
            rating: None,
            percent_read: None,
            last_read: None,
            date_added: Timestamp(0),
            languages: vec![],
            formats: vec![Format::Epub],
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 0,
            notes: 0,
            series_group: None,
        },
        description: None,
        publisher: None,
        pubdate: None,
        identifiers: BTreeMap::new(),
        genres: vec![],
        tags: vec![],
        page_count: None,
        page_count_estimated: false,
        word_count: None,
        time_spent_seconds: None,
        rest_of_book_estimate_seconds: None,
        review: None,
        reads: vec![],
        annotations: vec![],
        bookmarks: vec![],
        files,
        extra: BTreeMap::new(),
        voice: Default::default(),
        review_spoilers: false,
        service_reviews: vec![],
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: Default::default(),
        time_left_seconds: None,
        section: Default::default(),
        comic: None,
        spine: None,
        file_spine: false,
        narrated: false,
    }
}

fn file(path: &Path, converted_from: Option<&str>) -> FileInfo {
    FileInfo {
        format: Format::Epub,
        path: path.to_owned(),
        // The name of the file without its extension: a converted file names its original by
        // the content hash of the original (`BookDetail::reading_epub`).
        content_hash: path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default(),
        size: 0,
        original_name: None,
        converted_from: converted_from.map(str::to_owned),
        added: None,
    }
}

#[cfg(unix)]
#[test]
fn a_library_epub_that_the_disk_cannot_read_is_an_error_not_the_reading_epub() {
    let dir = tempfile::tempdir().unwrap();
    // A folder opens, but its read fails: it stands for a read error of the disk.
    let unreadable = dir.path().join("original.epub");
    std::fs::create_dir(&unreadable).unwrap();
    let detail = detail(vec![
        file(&unreadable, None),
        file(&dir.path().join("converted.epub"), Some("original")),
    ]);
    assert!(library_file(&detail, Some("2.0")).is_err());
}

#[test]
fn without_the_version_of_the_device_the_reading_epub_is_taken_without_a_read() {
    let dir = tempfile::tempdir().unwrap();
    let unreadable = dir.path().join("original.epub");
    std::fs::create_dir(&unreadable).unwrap();
    let converted = dir.path().join("converted.epub");
    let detail = detail(vec![
        file(&unreadable, None),
        file(&converted, Some("original")),
    ]);
    let taken = library_file(&detail, None).unwrap();
    assert_eq!(taken.map(|f| f.path.as_path()), Some(converted.as_path()));
}
