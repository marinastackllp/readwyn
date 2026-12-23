use std::path::{Path, PathBuf};

use ryn_api::{ApiError, ErrorKind};

use crate::CliError;

pub(crate) fn open(path: &Path) {
    if let Some(home) = std::env::home_dir() {
        let paths = ryn_core::config::Paths::for_home(&home);
        ryn_core::access::open_in_this_process(&paths, path);
    }
}

pub(crate) fn refused(path: &Path, error: &std::io::Error) -> Option<String> {
    ryn_core::access::refused_by_the_sandbox(error)
        .then(|| ryn_core::access::no_access_message(folder_of(path)))
}

pub(crate) fn error(path: &Path, error: &std::io::Error, other: CliError) -> CliError {
    match refused(path, error) {
        Some(message) => ApiError::new(ErrorKind::Io, message).into(),
        None => other,
    }
}

pub(crate) fn readable(files: Vec<PathBuf>) -> (Vec<PathBuf>, Vec<(PathBuf, String)>) {
    let mut kept = Vec::new();
    let mut refused_files = Vec::new();
    for file in files {
        open(&file);
        let message = std::fs::File::open(&file)
            .err()
            .and_then(|error| refused(&file, &error));
        match message {
            Some(message) => refused_files.push((file, message)),
            None => kept.push(file),
        }
    }
    (kept, refused_files)
}

fn folder_of(path: &Path) -> &Path {
    if path.is_dir() {
        path
    } else {
        path.parent().unwrap_or(path)
    }
}

#[cfg(test)]
#[path = "user_files_tests.rs"]
mod tests;
