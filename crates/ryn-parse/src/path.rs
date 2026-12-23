//! `Path::to_string_lossy` gives `\` on Windows.

use std::path::Path;

pub fn slash_path(relative: &Path) -> String {
    relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
#[path = "path_tests.rs"]
mod tests;
