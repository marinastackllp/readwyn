use ryn_text::text;
use std::sync::Arc;

use ryn_api::ApiError;
use ryn_host::network::web_fault_error;
use ryn_metadata::{Merged, MetadataError, MetadataSource, SourceError};

pub(crate) fn failure_line(error: &SourceError) -> String {
    let source = error.name;
    match (&error.error, error.cover) {
        (MetadataError::Status(429), _) => text!("core-source-busy", source = source),
        (MetadataError::Network(_) | MetadataError::Net { .. }, _) => {
            text!("core-source-unreachable", source = source)
        }
        (MetadataError::Status(_), _) => text!("core-source-failed", source = source),
        (MetadataError::Parse(_), false) => text!("core-source-unreadable", source = source),
        (MetadataError::Parse(_), true) => text!("core-source-cover-unreadable", source = source),
    }
}

fn push_failures<'a>(lines: &mut Vec<String>, errors: impl Iterator<Item = &'a SourceError>) {
    for error in errors {
        let line = failure_line(error);
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
}

pub(crate) fn failures(errors: &[SourceError]) -> String {
    let mut lines = Vec::new();
    push_failures(&mut lines, errors.iter());
    lines.join(" ")
}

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

pub fn fetch_error(
    sources: &[Arc<dyn MetadataSource>],
    merged: &Merged,
    errors: &[SourceError],
) -> ApiError {
    let message = message(sources, merged, errors);
    match errors.is_empty() {
        true => ApiError::not_found(message),
        false => ApiError::other(message),
    }
}

/// Not `ErrorKind::Network`: a client would take the server for unreachable.
pub fn metadata_error(error: &MetadataError) -> ApiError {
    match error.net_fault() {
        Some(fault) => web_fault_error(fault),
        None => ApiError::other(error.to_string()),
    }
}

#[cfg(test)]
#[path = "fetch_errors_tests.rs"]
mod tests;
