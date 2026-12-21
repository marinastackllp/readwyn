//! The facts that Library health reads from the files: the text fingerprint, the file
//! checks of an EPUB, and the size of a cover. The cache keeps them by blob
//! (`docs/storage.md`, "Clean up"); they are not in the log.

use ryn_text::text;
use std::path::Path;

use ryn_api::{ApiResult, Format};
use ryn_formats::epub_check;
use ryn_store::{BlobRef, Store, UncheckedFile};

use crate::print;
use ryn_host::store::store_error;

/// The facts of the file checks of one EPUB (`epub_check::check`): the reasons that it is
/// broken, one per line, and DRM.
fn check_facts(
    result: Result<epub_check::EpubHealth, ryn_formats::FormatError>,
) -> (Option<String>, bool) {
    match result {
        Ok(health) => (
            (!health.broken.is_empty()).then(|| health.broken.join("\n")),
            health.drm,
        ),
        Err(error) => {
            log::warn!("a check of an EPUB: {error}");
            (Some(text!("core-health-epub-not-open").to_owned()), false)
        }
    }
}

pub enum Read {
    Print(BlobRef, Option<String>),
    Check(BlobRef, Option<String>, bool),
    Cover(BlobRef, Option<(u32, u32)>),
    /// The file did not read (an error of the system: a read error, a file that is gone).
    /// That is no fact of the file: the cache keeps nothing, and the panel reads the file
    /// again later.
    Unread,
}

/// Reads one file. It runs without the library lock. A read that fails with an error of the
/// system (a read error, a file that is gone) gives `Read::Unread`: the cache keeps nothing
/// for that file, and the next check reads it again. A file that reads but is broken (an
/// EPUB that does not open as an EPUB, a cover that is no image) gives its result.
pub fn read(file: UncheckedFile, path: &Path) -> Read {
    // A blob that is a link, a pipe, or a device is not read: the read would never end,
    // wait for ever, or read a file outside the library (`docs/security.md`, "Local
    // storage").
    if ryn_store::blob::is_not_regular(path) {
        return match file {
            UncheckedFile::Text { blob, .. } => Read::Print(blob, None),
            UncheckedFile::Epub { blob } => {
                let reason = text!("core-blob-not-a-file").to_owned();
                Read::Check(blob, Some(reason), false)
            }
            UncheckedFile::Cover { blob } => Read::Cover(blob, None),
        };
    }
    match file {
        UncheckedFile::Text { blob, format, .. } => {
            let format = if format == Format::Oeb {
                Format::Epub
            } else {
                format
            };
            match ryn_formats::extract_text(path, format) {
                Err(ryn_formats::FormatError::Io(_)) => Read::Unread,
                text => Read::Print(blob, text.ok().and_then(|t| print::fingerprint(&t))),
            }
        }
        UncheckedFile::Epub { blob } => match epub_check::check(path) {
            Err(ryn_formats::FormatError::Io(_)) => Read::Unread,
            result => {
                let (broken, drm) = check_facts(result);
                Read::Check(blob, broken, drm)
            }
        },
        // The size reads from the start of the file only, and only from a regular file. A
        // file that does not open or read is an error of the system, not a fact of the file:
        // the panel reads it again later.
        UncheckedFile::Cover { blob } => match ryn_formats::raster::file_size(path) {
            Ok(size) => Read::Cover(blob, size),
            Err(_) => Read::Unread,
        },
    }
}

pub fn keep(store: &Store, reads: Vec<Read>) -> ApiResult<()> {
    let mut prints = Vec::new();
    let mut checks = Vec::new();
    let mut covers = Vec::new();
    for read in reads {
        match read {
            Read::Print(blob, print) => prints.push((blob, print)),
            Read::Check(blob, broken, drm) => checks.push((blob, broken, drm)),
            Read::Cover(blob, size) => covers.push((blob, size)),
            Read::Unread => {}
        }
    }
    let cache = store.cache();
    cache
        .set_text_prints(print::PRINT_RULES, &prints)
        .map_err(store_error)?;
    cache
        .set_file_checks(epub_check::CHECK_RULES, &checks)
        .map_err(store_error)?;
    cache.set_cover_sizes(&covers).map_err(store_error)
}

#[cfg(test)]
#[path = "files_read_error_tests.rs"]
mod read_error_tests;
