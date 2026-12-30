use std::path::{Path, PathBuf};

use ryn_api::{ApiError, ApiResult, BookId, LibraryId, PageStarts};

/// A larger file is not read. The JSON of [`ryn_api::MAX_PAGE_STARTS`] starts of 10 digits each is
/// about 2.2 MB.
const MAX_FILE_BYTES: u64 = if cfg!(test) { 64 << 10 } else { 4 << 20 };

pub fn file(cache_root: &Path, library: &LibraryId, book: BookId) -> PathBuf {
    cache_root
        .join(&library.0)
        .join("page-starts")
        .join(format!("{}.json", book.0))
}

pub fn read(path: &Path) -> Option<PageStarts> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let starts: PageStarts = serde_json::from_slice(&bytes).ok()?;
    starts.is_valid().then_some(starts)
}

pub fn write(path: &Path, starts: &PageStarts) -> ApiResult<()> {
    // Not UI text: an error for developers.
    let over_the_limits = || ApiError::invalid("the page starts do not fit their limits");
    if !starts.is_valid() {
        return Err(over_the_limits());
    }
    let json = serde_json::to_vec(starts).map_err(|e| ApiError::other(e.to_string()))?;
    if json.len() as u64 > MAX_FILE_BYTES {
        return Err(over_the_limits());
    }
    ryn_host::config::write_cache_if_changed(path, &json).map(|_| ())
}

#[cfg(test)]
#[path = "page_starts_tests.rs"]
mod tests;
