use std::io;
use std::path::Path;

use ryn_api::{ApiError, ApiResult};
use ryn_store::blob::{is_not_regular, read_regular};
use ryn_text::text;

pub(crate) fn not_a_file() -> ApiError {
    ApiError::invalid(text!("core-blob-not-a-file"))
}

pub fn check(path: &Path) -> ApiResult<()> {
    if is_not_regular(path) {
        Err(not_a_file())
    } else {
        Ok(())
    }
}

pub fn read(path: &Path) -> ApiResult<Vec<u8>> {
    check(path)?;
    read_regular(path).map_err(|e| match e.kind() {
        io::ErrorKind::InvalidInput => not_a_file(),
        _ => crate::config::io_error(path, e),
    })
}

#[cfg(test)]
#[path = "blobs_links_and_pipes_tests.rs"]
mod tests;
