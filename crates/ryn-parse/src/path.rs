//! The `/` form of a relative path. A device, a server, and a cache name a file below a
//! root with `/` between the parts on every system; `Path::to_string_lossy` gives `\` on
//! Windows.

use std::path::Path;

/// The parts of `relative` joined with `/`.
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
