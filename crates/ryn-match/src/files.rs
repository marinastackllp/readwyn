use ryn_text::text;
use std::path::Path;

use ryn_api::{ApiResult, Format};
use ryn_formats::epub_check;
use ryn_store::{BlobRef, Store, UncheckedFile};

use crate::print;
use ryn_host::store::store_error;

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
    Unread,
}

pub fn read(file: UncheckedFile, path: &Path) -> Read {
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
