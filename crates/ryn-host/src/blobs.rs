//! The reads of a blob of a library folder: a book file or a cover. A library folder that
//! another device wrote can hold a symbolic link (to `/dev/zero`, `/dev/urandom`, or a
//! file outside the library), a named pipe, or a device under the name of a blob. A read
//! of it would never end, wait for ever, or read another file (`docs/security.md`, "Local
//! storage"). The rule has its home in `ryn_store::blob`; these functions give its error
//! to the user.

use std::io;
use std::path::Path;

use ryn_api::{ApiError, ApiResult};
use ryn_store::blob::{is_not_regular, read_regular};
use ryn_text::text;

/// The error of a blob that is a link, a pipe, or a device.
pub(crate) fn not_a_file() -> ApiError {
    ApiError::invalid(text!("core-blob-not-a-file"))
}

/// Fails with the error of `not_a_file` if the blob at `path` is a link, a pipe, or a device. The
/// check does not follow a link. A missing blob passes: the read that follows reports it.
pub fn check(path: &Path) -> ApiResult<()> {
    if is_not_regular(path) {
        Err(not_a_file())
    } else {
        Ok(())
    }
}

/// The bytes of the blob at `path`, if it is a regular file. The open does not wait for
/// the writer of a pipe, and the type is checked again on the open file, so an entry that
/// changes after [`check`] does not read either.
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
