//! The plan of `ryn-windows linux sync`: which files of the source tree go to the build
//! container, and which files the container removes.
//!
//! The container keeps the list of the SHA-256 sums of the files that it has
//! (`/work/readwyn.sums`). The driver reads it, compares it with the sums of the files of
//! the checkout, and sends only the files whose sum changed, in one tar file.

use std::collections::BTreeMap;
use std::path::Path;

/// The path of each file of the tree (with `/`), and the hex SHA-256 of its bytes.
pub type Sums = BTreeMap<String, String>;

/// What a sync does.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The files that are new or changed.
    pub send: Vec<String>,
    /// The files that the VM has and the tree no longer has.
    pub remove: Vec<String>,
}

/// Reads a list of sums: one line `<sha256> <path>` for each file. A line of another
/// form is left out, so a damaged list only makes the sync send more.
pub fn parse_sums(text: &str) -> Sums {
    let mut sums = Sums::new();
    for line in text.lines() {
        let Some((sum, path)) = line.split_once(' ') else {
            continue;
        };
        if sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit()) && !path.is_empty() {
            sums.insert(path.to_string(), sum.to_ascii_lowercase());
        }
    }
    sums
}

/// Writes a list of sums in the form that `parse_sums` reads.
pub fn render_sums(sums: &Sums) -> String {
    let mut out = String::new();
    for (path, sum) in sums {
        out.push_str(sum);
        out.push(' ');
        out.push_str(path);
        out.push('\n');
    }
    out
}

/// Compares the sums of the VM (`old`) with the sums of the tree (`new`).
pub fn plan(old: &Sums, new: &Sums) -> Plan {
    let send = new
        .iter()
        .filter(|(path, sum)| old.get(*path) != Some(*sum))
        .map(|(path, _)| path.clone())
        .collect();
    let remove = old
        .keys()
        .filter(|path| !new.contains_key(*path))
        .cloned()
        .collect();
    Plan { send, remove }
}

/// The SHA-256 of a file, in hex. A symbolic link gives the sum of its target, as the
/// tar file holds the target.
pub fn file_sum(path: &Path) -> std::io::Result<String> {
    ryn_hash::sha256_hex_of(std::fs::File::open(path)?)
}

/// The files of the tree, from the output of `git ls-files -z`: each path that is a
/// file. Git lists a removed file that is not yet staged: such a path is left out.
pub fn tree_files(root: &Path, ls_files: &[u8]) -> Vec<String> {
    ls_files
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .filter_map(|p| std::str::from_utf8(p).ok())
        .filter(|p| root.join(p).is_file())
        .map(str::to_string)
        .collect()
}

/// The cache of the conversion tests, outside git.
pub const CACHE: &str = "target/ryn-convert-cache";

/// The files of the cache that a VM needs: the outputs of the writers of MOBI files, their
/// versions, and the results of epubcheck. The conversion tests take them from the Mac
/// (`docs/platforms/linux.md`, "Tests of the business logic on Linux"), because the VMs do not have
/// these tools. The other files of the cache (about 600 MB of converted books) are
/// outputs that the tests write again.
const CACHE_PREFIXES: [&str; 2] = ["writer-", "epubcheck-"];

/// The files of [`CACHE`] that a VM needs, as paths relative to `root`.
pub fn cache_files(root: &Path) -> Vec<String> {
    folder_files(root, CACHE)
        .into_iter()
        .filter(|path| {
            path.strip_prefix(CACHE)
                .and_then(|rest| rest.strip_prefix('/'))
                .is_some_and(|name| CACHE_PREFIXES.iter().any(|p| name.starts_with(p)))
        })
        .collect()
}

/// The files below `folder` of `root`, as paths relative to `root` with `/`. A folder that
/// does not exist gives none.
pub fn folder_files(root: &Path, folder: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![root.join(folder)];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                stack.push(path);
            } else if kind.is_file()
                && let Ok(relative) = path.strip_prefix(root)
                && let Some(text) = relative.to_str()
            {
                out.push(text.replace('\\', "/"));
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
#[path = "sync_tests.rs"]
mod tests;
