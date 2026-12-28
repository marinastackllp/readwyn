//! The rules of the repository as tests (`tests/`).

use std::path::{Path, PathBuf};
use std::process::Command;

pub mod crates;
pub mod daily;
pub mod functions;
pub mod map;
pub mod modules;
pub mod programs;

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

pub fn read(root: &Path, path: &str) -> String {
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub fn toml_of(root: &Path, path: &str) -> toml::Table {
    read(root, path)
        .parse::<toml::Table>()
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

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
