//! The source tree of the repository, found at run time, for a test that reads it and for a
//! tool of `tools/` (`docs/build-and-test.md`, "Checks that ran nothing").
//!
//! `env!("CARGO_MANIFEST_DIR")` is the folder of the package when the binary was built. A
//! worktree that gets its `target/` as a clone of another checkout (`git cow add`) also
//! gets the binaries of that checkout, and cargo does not build them again: the sources
//! have the same times. Such a binary acts on the tree of the other checkout, or on no
//! tree if that checkout was removed. So [`root`] never takes the path of the build:
//!
//! 1. The first folder above the running binary with the files of the root: a binary of
//!    `<root>/target/` belongs to the tree of that `target/`.
//! 2. Two folders above `CARGO_MANIFEST_DIR` of the run, which cargo and nextest set (a
//!    test binary that runs from an archive outside the tree).
//!
//! The binary comes first: a tool that a `cargo run` of another tree starts inherits the
//! `CARGO_MANIFEST_DIR` of that tree.

use std::path::{Path, PathBuf};

/// The variable of the folder of the package. Cargo and nextest set it at run time.
pub const PACKAGE_VARIABLE: &str = "CARGO_MANIFEST_DIR";

/// The root of the repository of the run, canonical, or the reason why there is none.
pub fn root() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("the path of the binary: {e}"))?;
    let package = std::env::var_os(PACKAGE_VARIABLE).filter(|v| !v.is_empty());
    find(&exe, package.as_deref().map(Path::new))
}

/// [`root`] for a test: the root, or `None` after a skip ([`crate::skip`]). The caller
/// returns.
pub fn source_tree() -> Option<PathBuf> {
    match root() {
        Ok(root) => Some(root),
        Err(reason) => {
            crate::skip(&format!("{reason}: the test does not run"));
            None
        }
    }
}

/// [`root`] for a tool of `tools/`. Without a tree, the tool exits with the reason.
pub fn tool_root() -> PathBuf {
    root().unwrap_or_else(|reason| {
        eprintln!("the repository: {reason}");
        std::process::exit(2)
    })
}

/// The root of [`root`] for the binary `exe` and the folder `package` of the run.
pub fn find(exe: &Path, package: Option<&Path>) -> Result<PathBuf, String> {
    let above_package = package.map(|p| p.join("../.."));
    exe.ancestors()
        .skip(1)
        .map(Path::to_path_buf)
        .chain(above_package.clone())
        .find(|dir| is_root(dir))
        .map(|dir| dir.canonicalize().unwrap_or(dir))
        .ok_or_else(|| match above_package {
            Some(p) => format!(
                "no source tree above {} or at {}",
                exe.display(),
                p.display()
            ),
            None => format!("no source tree above {}", exe.display()),
        })
}

/// True if `dir` holds the files of the root of the repository.
fn is_root(dir: &Path) -> bool {
    dir.join("Cargo.toml").is_file() && dir.join("AGENTS.md").is_file()
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
