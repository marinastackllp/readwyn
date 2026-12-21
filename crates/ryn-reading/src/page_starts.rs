//! The pages of the last layout of the reader for each book (`ryn_api::PageStarts`): one
//! JSON file for each book in the cache of its library, not backed up. The Highlights tab
//! of a book gives the page of a highlight from them in a later session. The folder can
//! be deleted at any time: the reader keeps the pages again the next time that it counts
//! the book.

use std::path::{Path, PathBuf};

use ryn_api::{ApiError, ApiResult, BookId, LibraryId, PageStarts};

/// The most bytes of a kept file: a larger file is not read. The JSON of
/// [`ryn_api::MAX_PAGE_STARTS`] starts of 10 digits each is about 2.2 MB.
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

/// The file of the pages of `book` of `library` under the cache root.
pub fn file(cache_root: &Path, library: &LibraryId, book: BookId) -> PathBuf {
    cache_root
        .join(&library.0)
        .join("page-starts")
        .join(format!("{}.json", book.0))
}

/// The pages kept in `path`. `None` for a missing file, a file that is not a regular file
/// or is larger than `MAX_FILE_BYTES`, a file that does not read, and pages that do not
/// fit [`PageStarts::is_valid`].
pub fn read(path: &Path) -> Option<PageStarts> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let starts: PageStarts = serde_json::from_slice(&bytes).ok()?;
    starts.is_valid().then_some(starts)
}

/// Keeps `starts` in `path`, in place of the pages kept before. Pages that do not fit
/// [`PageStarts::is_valid`] are refused.
pub fn write(path: &Path, starts: &PageStarts) -> ApiResult<()> {
    if !starts.is_valid() {
        // Not UI text: an error for developers.
        return Err(ApiError::invalid("the page starts do not fit their limits"));
    }
    let json = serde_json::to_vec(starts).map_err(|e| ApiError::other(e.to_string()))?;
    ryn_host::config::write_cache_if_changed(path, &json).map(|_| ())
}

#[cfg(test)]
#[path = "page_starts_tests.rs"]
mod tests;
