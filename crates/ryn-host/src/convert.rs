use std::path::Path;

use ryn_api::ApiResult;
use ryn_api::conversion::{ConversionFailure, ConversionNote};
use ryn_text::text;

pub enum Outcome {
    NotNeeded,
    Converted {
        epub: Vec<u8>,
        notes: Vec<ConversionNote>,
    },
    Failed(ConversionFailure),
    Damaged(ConversionFailure),
}

fn failed(error: ryn_convert::ConvertError) -> Outcome {
    // Not UI text: the error of the converter, for developers. The record keeps its code.
    log::warn!("a book file does not convert: {error}");
    match error {
        ryn_convert::ConvertError::Corrupt(_) => Outcome::Damaged(ConversionFailure::Damaged),
        ryn_convert::ConvertError::Io(_) => Outcome::Failed(ConversionFailure::Damaged),
        ryn_convert::ConvertError::Drm => Outcome::Failed(ConversionFailure::Drm),
        ryn_convert::ConvertError::Unsupported(_) => {
            Outcome::Failed(ConversionFailure::Unsupported)
        }
    }
}

pub fn epub_error_message(error: &ryn_convert::ConvertError) -> String {
    match error {
        ryn_convert::ConvertError::Drm => text!("core-health-drm").to_owned(),
        _ => error.to_string(),
    }
}

pub fn convert(path: &Path) -> Outcome {
    let bytes = match ryn_store::blob::read_regular(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            log::warn!("a book file does not read: {}: {e}", path.display());
            return Outcome::Failed(ConversionFailure::FileDoesNotRead);
        }
    };
    convert_bytes(&bytes, ryn_convert::classify)
}

/// A file that does not read is a fault of the computer, not of the file: the caller records
/// nothing, so that a retry converts it.
pub fn convert_stored(path: &Path) -> ApiResult<Outcome> {
    let bytes = match ryn_store::blob::read_regular(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => {
            log::warn!("a book file does not read: {}: {e}", path.display());
            return Ok(Outcome::Failed(ConversionFailure::FileDoesNotRead));
        }
        Err(e) => return Err(crate::config::io_error(path, e)),
    };
    Ok(convert_bytes(&bytes, ryn_convert::classify))
}

fn convert_bytes(
    bytes: &[u8],
    classify: impl FnOnce(&[u8]) -> Result<ryn_convert::SourceKind, ryn_convert::ConvertError>,
) -> Outcome {
    // `ryn_convert::convert` contains its own panics, `classify` does not.
    let kind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| classify(bytes)));
    match kind {
        Ok(Ok(kind)) if !kind.needs_conversion() => return Outcome::NotNeeded,
        Ok(Ok(_)) => {}
        Ok(Err(e)) => return failed(e),
        Err(_) => return Outcome::Failed(ConversionFailure::ConverterFailed),
    }
    match ryn_convert::convert(bytes) {
        Ok(conversion) => Outcome::Converted {
            epub: conversion.epub,
            notes: conversion.notes,
        },
        Err(e) => failed(e),
    }
}

#[cfg(test)]
#[path = "convert_tests.rs"]
mod tests;

#[cfg(all(test, unix))]
#[path = "convert_regular_files_tests.rs"]
mod regular_files_tests;
