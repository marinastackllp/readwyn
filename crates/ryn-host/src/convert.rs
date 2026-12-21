//! The conversion of a book file in an older format (PalmDOC, MOBI, AZW3, combo files, OEB
//! 1.x, EPUB 2) or in PDF to EPUB 3, without the store: the outcome of the converter for one
//! file. `ryn-core` stores the outcome (`docs/storage.md`, "File groups"), and the open of a
//! file outside the libraries reads it.

use std::path::Path;

use ryn_api::ApiResult;
use ryn_api::conversion::{ConversionFailure, ConversionNote};
use ryn_text::text;

/// The outcome of the converter for one book file.
pub enum Outcome {
    /// The original needs no conversion (an EPUB 3).
    NotNeeded,
    /// The converted EPUB 3, ready to be stored, and the notes of the converter: what it
    /// could not keep (`ryn_convert::Conversion::notes`). Notes make a conversion in part,
    /// which Library health shows.
    Converted {
        epub: Vec<u8>,
        notes: Vec<ConversionNote>,
    },
    /// The defined fallback for a file that does not convert: the book keeps the original
    /// only, and the reason is recorded as a code.
    Failed(ConversionFailure),
    /// A file that the converter finds damaged (`ryn_convert::ConvertError::Corrupt`), for
    /// example a text that decompresses past its limits. It records as
    /// [`Outcome::Failed`]; an import of a book that the reader reads only through its
    /// conversion (a MOBI book) refuses it (`docs/security.md`).
    Damaged(ConversionFailure),
}

/// The outcome of an error of the converter: [`Outcome::Damaged`] for a damaged file,
/// else [`Outcome::Failed`].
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

/// The reason of an error of a converter that read an EPUB, for the user. DRM of an EPUB is
/// an encrypted file that is not a font, as the health check says (`core-health-drm`).
pub fn epub_error_message(error: &ryn_convert::ConvertError) -> String {
    match error {
        ryn_convert::ConvertError::Drm => text!("core-health-drm").to_owned(),
        _ => error.to_string(),
    }
}

/// Converts the original file at `path`. This runs without the library lock. A blob that
/// is a link, a pipe, or a device does not read: a library folder that another device
/// wrote can hold a link to `/dev/urandom` under the name of a blob, and a read of it
/// would fill the memory (`docs/security.md`, "Local storage").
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

/// Converts the original file at `path`, as [`convert`] does, without the library lock. A
/// file that does not read is a fault of the computer (a disk error, a folder that is gone),
/// not a file that does not convert: the error gives the message of the fault, and the
/// caller records nothing, so that a retry converts the file (`docs/storage.md`, "Faults of
/// the computer"). A blob that is not a regular file (a link to a device, a pipe) is not a
/// fault: it fails as [`convert`] fails it.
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

/// Converts `bytes`, with `classify` as the classifier: [`ryn_convert::classify`], or in
/// a test a classifier that panics.
fn convert_bytes(
    bytes: &[u8],
    classify: impl FnOnce(&[u8]) -> Result<ryn_convert::SourceKind, ryn_convert::ConvertError>,
) -> Outcome {
    // A panic of the classifier on a bad file fails that file only: the failure is
    // recorded, so the file is not converted again at each selection of the library, and
    // the caller's thread goes on (`docs/security.md`). `ryn_convert::convert` contains
    // its own panics.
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
