use std::path::Path;

use ryn_api::ApiResult;
use ryn_api::conversion::{ConversionFailure, ConversionNote};
use ryn_api::fault::Fault;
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

fn failed(error: ryn_convert::ConvertError) -> ApiResult<Outcome> {
    // Not UI text: the error of the converter, for developers. The record keeps its code.
    log::warn!("a book file does not convert: {error}");
    match error {
        ryn_convert::ConvertError::Corrupt(_) => Ok(Outcome::Damaged(ConversionFailure::Damaged)),
        // The converter has the whole file in memory: only the start of its thread gives this
        // error. On Linux it is `WouldBlock` also if the memory is full.
        ryn_convert::ConvertError::Io(_) => Err(Fault::LowMemory.error()),
        ryn_convert::ConvertError::Drm => Ok(Outcome::Failed(ConversionFailure::Drm)),
        ryn_convert::ConvertError::Unsupported(_) => {
            Ok(Outcome::Failed(ConversionFailure::Unsupported))
        }
    }
}

pub fn epub_error_message(error: &ryn_convert::ConvertError) -> String {
    match error {
        ryn_convert::ConvertError::Drm => text!("core-health-drm").to_owned(),
        _ => error.to_string(),
    }
}

pub fn convert(path: &Path) -> ApiResult<Outcome> {
    let bytes = match ryn_store::blob::read_regular(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            log::warn!("a book file does not read: {}: {e}", path.display());
            return Ok(Outcome::Failed(ConversionFailure::FileDoesNotRead));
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
    convert_bytes(&bytes, ryn_convert::classify)
}

fn convert_bytes(
    bytes: &[u8],
    classify: impl FnOnce(&[u8]) -> Result<ryn_convert::SourceKind, ryn_convert::ConvertError>,
) -> ApiResult<Outcome> {
    // `ryn_convert::convert` contains its own panics, `classify` does not.
    let kind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| classify(bytes)));
    match kind {
        Ok(Ok(kind)) if !kind.needs_conversion() => return Ok(Outcome::NotNeeded),
        Ok(Ok(_)) => {}
        Ok(Err(e)) => return failed(e),
        Err(_) => return Ok(Outcome::Failed(ConversionFailure::ConverterFailed)),
    }
    match ryn_convert::convert(bytes) {
        Ok(conversion) => Ok(Outcome::Converted {
            epub: conversion.epub,
            notes: conversion.notes,
        }),
        Err(e) => failed(e),
    }
}

#[cfg(test)]
#[path = "convert_tests.rs"]
mod tests;

#[cfg(all(test, unix))]
#[path = "convert_regular_files_tests.rs"]
mod regular_files_tests;
