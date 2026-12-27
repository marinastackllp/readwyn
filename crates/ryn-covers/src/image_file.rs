use std::fs;
use std::io::Read;
use std::path::Path;

use ryn_api::file_name::name_of;
use ryn_api::{ApiError, ApiResult};
use ryn_text::text;

use crate::MAX_COVER_FILE;

/// `what` is `cover` or `spine`, for the message.
pub fn read_image_file(path: &Path, what: &str) -> ApiResult<Vec<u8>> {
    let not_a_file = || ApiError::invalid(text!("core-image-not-image", what = what));
    if !fs::metadata(path)
        .map_err(|e| image_file_error(path, e))?
        .is_file()
    {
        return Err(not_a_file());
    }
    // The path can become a pipe after the check, and the open of a pipe waits for a writer.
    let file = ryn_api::fs_open::read_no_wait(path).map_err(|e| image_file_error(path, e))?;
    let metadata = file.metadata().map_err(|e| image_file_error(path, e))?;
    if !metadata.is_file() {
        return Err(not_a_file());
    }
    let too_large = || {
        ApiError::invalid(text!(
            "core-image-too-large",
            what = what,
            size = MAX_COVER_FILE >> 20
        ))
    };
    if metadata.len() > MAX_COVER_FILE {
        return Err(too_large());
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    // The file can grow after the check.
    file.take(MAX_COVER_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| image_file_error(path, e))?;
    if bytes.len() as u64 > MAX_COVER_FILE {
        return Err(too_large());
    }
    Ok(bytes)
}

fn image_file_error(path: &Path, error: std::io::Error) -> ApiError {
    let name = name_of(path);
    match error.kind() {
        std::io::ErrorKind::NotFound => {
            ApiError::not_found(text!("core-open-gone", name = name.as_str()))
        }
        std::io::ErrorKind::PermissionDenied => {
            ApiError::invalid(text!("core-open-no-access", name = name.as_str()))
        }
        _ => match ryn_api::fault::Fault::of_io(path, &error) {
            Some(fault) => fault.error(),
            None => {
                log::warn!("a file does not read: {}: {error}", path.display());
                ApiError::invalid(text!("core-open-cannot-read", name = name.as_str()))
            }
        },
    }
}

#[cfg(test)]
#[path = "image_file_tests.rs"]
mod tests;
