//! Never `env!("CARGO_MANIFEST_DIR")`: `git cow add` clones the binaries of another checkout, and
//! cargo does not build them again.
//! The place of the binary comes before the variable of the run: a tool that a `cargo run` of
//! another tree starts inherits the `CARGO_MANIFEST_DIR` of that tree.
//! With `CARGO_TARGET_DIR`, the binary can be in another tree or in none: a script of `tools/` that
//! starts a tool names its own tree in [`TOOL_VARIABLE`].

use std::path::{Path, PathBuf};

pub const PACKAGE_VARIABLE: &str = "CARGO_MANIFEST_DIR";

pub const TOOL_VARIABLE: &str = "READWYN_TOOL_TREE";

/// cargo takes an empty folder of `crates/` as a member of the workspace too, and refuses to build.
/// The reverse order gives `rmdir` each folder before its parent.
pub const REMOVE_EMPTY_FOLDERS: &str = "find . \\( -path ./target -o -path ./.tools \\) -prune \
     -o -type d -print0 | LC_ALL=C sort -rz | xargs -0 rmdir 2>/dev/null || true";

pub fn root() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("the path of the binary: {e}"))?;
    let package = std::env::var_os(PACKAGE_VARIABLE).filter(|v| !v.is_empty());
    find(&exe, package.as_deref().map(Path::new))
}

pub fn source_tree() -> Option<PathBuf> {
    match root() {
        Ok(root) => Some(root),
        Err(reason) => {
            crate::skip(&format!("{reason}: the test does not run"));
            None
        }
    }
}

pub fn tool_root() -> PathBuf {
    let named = std::env::var_os(TOOL_VARIABLE).filter(|v| !v.is_empty());
    named
        .map_or_else(root, |dir| Ok(dir.into()))
        .unwrap_or_else(|reason| {
            eprintln!("the repository: {reason}");
            std::process::exit(2)
        })
}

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

fn is_root(dir: &Path) -> bool {
    dir.join("Cargo.toml").is_file() && dir.join("AGENTS.md").is_file()
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
