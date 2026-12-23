//! The files of the user that the program reads or writes itself, in the App Sandbox.
//! The program opens the folder that the user allowed in Settings › Libraries › Command line
//! before it reads or writes a file in it. A file that the sandbox refuses gets a message that
//! names its folder.

use std::path::{Path, PathBuf};

use ryn_api::{ApiError, ErrorKind};

use crate::{CliError, CliResult};

/// Opens, for this process, each remembered bookmark that holds `path`: a folder allowed
/// for the command line (read-write), and a folder of a task of the app
/// (`ryn_core::access::open_in_this_process`). Outside the App Sandbox, it does nothing.
pub(crate) fn open(path: &Path) {
    if let Some(home) = std::env::home_dir() {
        let paths = ryn_core::config::Paths::for_home(&home);
        ryn_core::access::open_in_this_process(&paths, path);
    }
}

/// The message of `error` of `path` if the App Sandbox refused it.
pub(crate) fn refused(path: &Path, error: &std::io::Error) -> Option<String> {
    ryn_core::access::refused_by_the_sandbox(error)
        .then(|| ryn_core::access::no_access_message(folder_of(path)))
}

/// The error of a command for `error` of `path`: the message of a refused folder, else
/// `other`.
pub(crate) fn error(path: &Path, error: &std::io::Error, other: CliError) -> CliError {
    match refused(path, error) {
        Some(message) => ApiError::new(ErrorKind::Io, message).into(),
        None => other,
    }
}

/// The text of `file` of the command line.
pub(crate) fn text(file: &str) -> CliResult<String> {
    text_after(file, open)
}

fn text_after(file: &str, open: impl FnOnce(&Path)) -> CliResult<String> {
    let path = crate::books::absolute(file);
    open(&path);
    std::fs::read_to_string(&path).map_err(|e| {
        let other = CliError::not_found(format!("cannot read {file}: {e}"));
        error(&path, &e, other)
    })
}

/// The files of `book add` that this process can read, and each file that the App Sandbox
/// refuses with its message. The process that holds the libraries has the same sandbox
/// and the same allowed folders, so a refused file goes to no process.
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

/// The folder of `path` that a message names: `path` if it is a folder, else the folder
/// that holds it.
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
