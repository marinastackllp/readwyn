use super::*;

use ryn_fixtures::calibre;

pub(crate) fn library() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    (dir, source)
}

pub(crate) fn library_with(sql: &str) -> (tempfile::TempDir, PathBuf) {
    let (dir, source) = library();
    change(&source, sql);
    (dir, source)
}

pub(crate) fn change(source: &Path, sql: &str) {
    ryn_fixtures::sqlite::execute(&source.join("metadata.db"), sql);
}

pub(crate) fn try_events_of(
    dir: &Path,
    library: &CalibreLibrary,
    id: i64,
) -> Result<(Vec<Event>, Vec<String>), ImportError> {
    let index = library.rows.iter().position(|row| row.id == id).unwrap();
    let blobs = BlobStore::new(dir.join("blobs"));
    let mut warnings = Vec::new();
    let events = library.book_events(index, &blobs, Timestamp(0), &mut warnings)?;
    Ok((events, warnings))
}

pub(crate) fn events_of(
    dir: &Path,
    library: &CalibreLibrary,
    id: i64,
) -> (Vec<Event>, Vec<String>) {
    try_events_of(dir, library, id).unwrap()
}

pub(crate) fn scanned(library: &CalibreLibrary, id: u64) -> &ScannedBook {
    let book = library.books().iter().find(|book| book.id == BookId(id));
    book.expect("the library has the book")
}

pub(crate) fn formats(events: &[Event]) -> Vec<Format> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::FormatAdded { format, .. } => Some(*format),
            _ => None,
        })
        .collect()
}
