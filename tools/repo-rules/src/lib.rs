//! The rules of the repository as tests (`tests/`). This library gives the tests the tree
//! of the repository: its root, the members of the workspace, their manifests, and the
//! files that git tracks. [`map`] makes the text of `docs/map.md`, and [`crates`] reads the
//! table of the crates of `docs/information/architecture.md`.
//!
//! A test of this crate reads the source tree of the run, also with a `target/` that a
//! worktree cloned from another checkout ([`ryn_test_rules::tree`]). If the tree or its git
//! checkout is not there (the work container of `tools/readwyn-linux box` gets the tree
//! without `.git`), [`root`] skips with [`ryn_test_rules::skip`] and gives `None`, and the
//! test returns. A run that sets `RYN_REQUIRE_ALL` then fails.

use std::path::{Path, PathBuf};
use std::process::Command;

pub mod crates;
pub mod daily;
pub mod functions;
pub mod map;

/// The root of the repository of the run, if the source tree and its git checkout are
/// there. Else the call skips ([`ryn_test_rules::skip`]) and gives `None`.
pub fn root() -> Option<PathBuf> {
    let root = ryn_test_rules::tree::source_tree()?;
    if root.join(".git").exists() {
        Some(root)
    } else {
        ryn_test_rules::skip(&format!(
            "no git checkout at {}: the rules list the files with `git ls-files`, and the test \
             does not run",
            root.display()
        ));
        None
    }
}

/// The text of a file of the repository. Panics with the path if the file cannot be read.
pub fn read(root: &Path, path: &str) -> String {
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The parsed TOML of a file of the repository.
pub fn toml_of(root: &Path, path: &str) -> toml::Table {
    read(root, path)
        .parse::<toml::Table>()
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The folders of the workspace members, relative to the root (`crates/ryn-parse`,
/// `tools/perf-table`), in name order. A member `crates/*` names each folder of `crates/`
/// with a `Cargo.toml`.
pub fn members(root: &Path) -> Vec<String> {
    let manifest = toml_of(root, "Cargo.toml");
    let listed = manifest
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(|m| m.as_array())
        .expect("the root Cargo.toml lists the members of the workspace");
    let mut members = Vec::new();
    for entry in listed.iter().filter_map(|e| e.as_str()) {
        if let Some(folder) = entry.strip_suffix("/*") {
            let dir = root.join(folder);
            let mut names: Vec<String> = std::fs::read_dir(&dir)
                .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
                .filter_map(|d| d.ok())
                .filter(|d| d.path().join("Cargo.toml").is_file())
                .map(|d| format!("{folder}/{}", d.file_name().to_string_lossy()))
                .collect();
            names.sort();
            members.extend(names);
        } else {
            members.push(entry.to_owned());
        }
    }
    members
}

/// The files that git tracks, relative to the root. Panics if git cannot list them, or lists
/// none.
pub fn tracked_files(root: &Path) -> Vec<String> {
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git ls-files failed");
    let files: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect();
    assert!(
        !files.is_empty(),
        "git lists no file at {}: a rule that reads no file checks nothing",
        root.display()
    );
    files
}

/// Each dependency table of a member manifest, with its name: `dependencies`,
/// `dev-dependencies`, `build-dependencies`, and the same tables under each `target.*`.
pub fn dependency_tables(manifest: &toml::Table) -> Vec<(String, &toml::Table)> {
    const KINDS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];
    let mut tables = Vec::new();
    for kind in KINDS {
        if let Some(t) = manifest.get(kind).and_then(|v| v.as_table()) {
            tables.push((kind.to_owned(), t));
        }
    }
    if let Some(targets) = manifest.get("target").and_then(|v| v.as_table()) {
        for (cfg, target) in targets {
            for kind in KINDS {
                if let Some(t) = target.get(kind).and_then(|v| v.as_table()) {
                    tables.push((format!("target.{cfg}.{kind}"), t));
                }
            }
        }
    }
    tables
}

/// The value of the integer constant `name` in `source`, if a line declares it with a
/// literal of digits (`const BATCH: usize = 64;`, `pub const MAX: i64 = 1_000;`).
pub fn const_value(source: &str, name: &str) -> Option<i64> {
    source.lines().find_map(|line| {
        let (_, after) = line.split_once(&format!("const {name}:"))?;
        let (_, value) = after.split_once('=')?;
        value
            .trim()
            .trim_end_matches(';')
            .replace('_', "")
            .parse()
            .ok()
    })
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
