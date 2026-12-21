//! The words of a fetch of the metadata sources that failed. Each line names the source and says
//! what to do. The errors of `ryn-metadata` and `ryn-http` are for developers (`docs/ui/text.md`,
//! "The messages of the backend"), so no line repeats them.

use ryn_text::text;
use std::sync::Arc;

use ryn_api::ApiError;
use ryn_host::network::web_fault_error;
use ryn_metadata::{Merged, MetadataError, MetadataSource, SourceError};

/// The sentence of one failure: the source, and what to do. A busy source (HTTP 429), a source that
/// Readwyn could not reach, and a source that could not answer now each have their words. An answer
/// that does not parse, and a cover that is not an image, have a sentence of their own.
pub(crate) fn failure_line(error: &SourceError) -> String {
    let source = error.name;
    match (&error.error, error.cover) {
        // Too many requests: Google Books answers it without a key when the shared quota
        // is used up.
        (MetadataError::Status(429), _) => text!("core-source-busy", source = source),
        (MetadataError::Network(_) | MetadataError::Net { .. }, _) => {
            text!("core-source-unreachable", source = source)
        }
        (MetadataError::Status(_), _) => text!("core-source-failed", source = source),
        (MetadataError::Parse(_), false) => text!("core-source-unreadable", source = source),
        (MetadataError::Parse(_), true) => text!("core-source-cover-unreadable", source = source),
    }
}

/// Adds the line of each failure to `lines`, in order. Two failures with the same words
/// give one line.
fn push_failures<'a>(lines: &mut Vec<String>, errors: impl Iterator<Item = &'a SourceError>) {
    for error in errors {
        let line = failure_line(error);
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
}

/// The lines of the failures of a fetch, for a book of a bulk run ("Fetch missing details",
/// "Find better covers"): the review names the reason that the book stays.
pub(crate) fn failures(errors: &[SourceError]) -> String {
    let mut lines = Vec::new();
    push_failures(&mut lines, errors.iter());
    lines.join(" ")
}

/// The message of a fetch of one book with failures: a line for each source that failed,
/// in the order of `sources`. If no source found the book, a source that answered and does
/// not know the book gets a line too.
pub(crate) fn message(
    sources: &[Arc<dyn MetadataSource>],
    merged: &Merged,
    errors: &[SourceError],
) -> String {
    let mut lines = Vec::new();
    for source in sources {
        let mut of_source = errors.iter().filter(|e| e.source == source.id()).peekable();
        if of_source.peek().is_none() && merged.sources_used.is_empty() {
            lines.push(text!("core-source-not-found", source = source.name()));
        }
        push_failures(&mut lines, of_source);
    }
    lines.join(" ")
}

/// The error of a fetch of one book in which a source failed: `message`.
pub fn fetch_error(
    sources: &[Arc<dyn MetadataSource>],
    merged: &Merged,
    errors: &[SourceError],
) -> ApiError {
    ApiError::other(message(sources, merged, errors))
}

/// The error of a metadata fetch that failed: the message of the fault for a fault of the
/// network ([`web_fault_error`]), else the error of the source, for developers. Both are
/// `ErrorKind::Other`: `ErrorKind::Network` is the loss of the server, and a client would
/// take the server for unreachable (`docs/engine/server.md`, "When the server cannot be reached").
pub fn metadata_error(error: &MetadataError) -> ApiError {
    match error.net_fault() {
        Some(fault) => web_fault_error(fault),
        None => ApiError::other(error.to_string()),
    }
}

#[cfg(test)]
#[path = "fetch_errors_tests.rs"]
mod tests;
