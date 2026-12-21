//! The open-source crates of the desktop app: `ryn-site crates [--check]`.
//!
//! `tools/site crates` runs it (`docs/website/site.md`, "Acknowledgements"). It writes two data
//! files of the page `/acknowledgements/`:
//!
//! - `site/data/crates.csv`: each crate from a registry or a git repository that the app
//!   links, or that only runs while the app is built,
//! - `site/data/vendored.csv`: each crate that the workspace builds from a folder of
//!   `vendor/` (`[patch.crates-io]` of the root `Cargo.toml`).
//!
//! Both files have one column for each system of `SYSTEMS`, which the switch of the page shows.
//! A system has the targets that Readwyn ships for it and the host that builds them in a
//! release (`docs/process.md`, "Before a release"). The value of a crate in the column of a
//! system is `app` if the app links it on a target of the system, `build` if it only runs
//! while the app is built (a build dependency or a proc macro, with all that they need), and
//! empty if the build does not use it. The dev dependencies are left out.
//!
//! The graph of each target comes from `resolve.rs`: the rules of the feature resolver of
//! Cargo over `cargo metadata`, for the target and for the host of its system. `cargo tree`
//! cannot do this: its build dependencies follow the host that runs it. So the files are the
//! same on each system that runs the command. The resolve graph of `cargo metadata` alone
//! unifies the features of the whole workspace and listed 42 crates more on 2026-11-08 (for
//! example `git2` and `quinn`), which the app does not link: `resolve.rs` takes only the
//! edges from it. The command also compares the graph of each target whose host is the host
//! that runs it with `cargo tree -p ryn-app --target TARGET` (`-e normal,no-proc-macro` for
//! the crates that the app links, `-e normal,build` for all), and fails on a difference.
//!
//! Each row has the name, the version, the licence expression of `Cargo.toml` (the old
//! form `MIT/Apache-2.0` is written `MIT OR Apache-2.0`; a crate with a licence file and no
//! expression gets the licence of `LICENCE_FILES`), the repository address, if the
//! crate gives one, and the column of each system. The rows are sorted by name, then by
//! version. The workspace members are not listed.
//!
//! With `--check`, it writes nothing and fails if a file is not up to date.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::process::Command;

use crate::resolve::{Graph, Metadata, Package, Platform, graph};

/// A system of the switch of the page: its name (the header of its column, and in lower case
/// the id of its radio button), the targets that Readwyn ships for it, and the host that
/// builds them. `tools/make-app --store` builds the Mac app on a Mac with Apple silicon
/// (`docs/features.md`). `tools/make-linux-packages` builds the Linux packages on that Mac
/// with `cargo zigbuild` (`docs/platforms/linux.md`, "Packages"). The x86_64 work container
/// of Linux builds the Windows app with `cargo-xwin` (`docs/platforms/windows.md`, "Builds").
pub struct System {
    pub name: &'static str,
    pub targets: &'static [&'static str],
    pub host: &'static str,
}

pub const SYSTEMS: &[System] = &[
    System {
        name: "macOS",
        targets: &["aarch64-apple-darwin"],
        host: "aarch64-apple-darwin",
    },
    System {
        name: "Linux",
        targets: &["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"],
        host: "aarch64-apple-darwin",
    },
    System {
        name: "Windows",
        targets: &["x86_64-pc-windows-msvc"],
        host: "x86_64-unknown-linux-gnu",
    },
];

const ROOT: &str = "ryn-app";

const CRATES_FILE: &str = "site/data/crates.csv";
const VENDORED_FILE: &str = "site/data/vendored.csv";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    App,
    /// It only runs while the app is built: a proc macro, a build dependency, or a crate
    /// that one of them needs.
    Build,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::App => "app",
            Kind::Build => "build",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub version: String,
    pub license: String,
    pub repository: String,
    pub kind: Kind,
}

#[derive(Debug, Default, PartialEq)]
pub struct Lists {
    pub crates: Vec<Row>,
    pub vendored: Vec<Row>,
}

/// A row of a data file: a crate and its kind on each system, in the order of `SYSTEMS`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub name: String,
    pub version: String,
    pub license: String,
    pub repository: String,
    pub kinds: Vec<Option<Kind>>,
}

/// The crates whose `Cargo.toml` names a licence file and no licence expression, with the
/// SPDX name of the licence of that file. A person read the file of the crate: add a crate
/// here only after you read its licence file.
pub const LICENCE_FILES: &[(&str, &str)] = &[("language-tokenizer", "WTFPL")];

/// The licence expression of `Cargo.toml` of the crate `name` in the SPDX form: the old
/// separator `/` becomes ` OR `. A crate without a licence expression gets its entry of
/// [`LICENCE_FILES`], or else an empty string.
pub fn license(name: &str, raw: Option<&str>) -> String {
    let Some(raw) = raw else {
        return LICENCE_FILES
            .iter()
            .find(|(of, _)| *of == name)
            .map_or_else(String::new, |(_, licence)| (*licence).to_owned());
    };
    raw.split('/')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" OR ")
}

/// The name and the version of each line of `cargo tree --prefix none -f '{p}'`:
/// `name vVERSION`, then the source of a path or git package and `(*)` for a repeat.
pub fn tree_packages(text: &str) -> BTreeSet<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let name = words.next()?;
            let version = words.next()?.strip_prefix('v')?;
            Some((name.to_string(), version.to_string()))
        })
        .collect()
}

/// The numbers of a version, for the order of the rows: `0.10.2` after `0.9.8`.
fn version_key(version: &str) -> Vec<u64> {
    version
        .split(['.', '-', '+'])
        .map_while(|part| part.parse().ok())
        .collect()
}

fn order(a: (&str, &str), b: (&str, &str)) -> Ordering {
    a.0.to_lowercase()
        .cmp(&b.0.to_lowercase())
        .then_with(|| version_key(a.1).cmp(&version_key(b.1)))
        .then_with(|| a.1.cmp(b.1))
        .then_with(|| a.0.cmp(b.0))
}

/// The rows of the packages of the graph of one target: a package in `linked` is of the kind
/// `app`, another one of `built` of the kind `build`. A proc-macro crate is never linked. A
/// workspace member gives no row. Each other package must come from a registry or a git
/// repository, or from a folder of `vendor/`.
fn rows(meta: &Metadata, graph: &Graph) -> Result<Lists, String> {
    let members: HashSet<&str> = meta.workspace_members.iter().map(String::as_str).collect();
    let packages: HashMap<&str, &Package> =
        meta.packages.iter().map(|p| (p.id.as_str(), p)).collect();
    let mut lists = Lists::default();
    for id in &graph.built {
        let package = packages
            .get(id.as_str())
            .ok_or_else(|| format!("cargo metadata: no package {id}"))?;
        if members.contains(id.as_str()) {
            continue;
        }
        let linked = graph.linked.contains(id) && !package.is_proc_macro();
        let row = Row {
            name: package.name.clone(),
            version: package.version.clone(),
            license: license(&package.name, package.license.as_deref()),
            repository: package.repository.clone().unwrap_or_default(),
            kind: if linked { Kind::App } else { Kind::Build },
        };
        if package.source.is_some() {
            lists.crates.push(row);
        } else if package.manifest_path.contains("/vendor/") {
            lists.vendored.push(row);
        } else {
            return Err(format!(
                "{} {} is a path dependency outside vendor/: {}",
                package.name, package.version, package.manifest_path
            ));
        }
    }
    Ok(lists)
}

/// The union of the lists of several targets of one system, without repeats, in the order
/// of the rows. A crate that one target links and another only runs is linked.
fn merge(all: Vec<Lists>) -> Lists {
    let mut crates = Vec::new();
    let mut vendored = Vec::new();
    for lists in all {
        crates.extend(lists.crates);
        vendored.extend(lists.vendored);
    }
    let tidy = |mut rows: Vec<Row>| {
        rows.sort_by(|a, b| {
            order((&a.name, &a.version), (&b.name, &b.version)).then_with(|| a.kind.cmp(&b.kind))
        });
        rows.dedup_by(|later, first| later.name == first.name && later.version == first.version);
        rows
    };
    Lists {
        crates: tidy(crates),
        vendored: tidy(vendored),
    }
}

/// The lines of a data file from the rows of each system, in the order of `SYSTEMS`: one
/// line for each crate, with its kind on each system.
fn table(systems: &[Vec<Row>]) -> Vec<Line> {
    let mut lines: BTreeMap<(String, String), Line> = BTreeMap::new();
    for (at, rows) in systems.iter().enumerate() {
        for row in rows {
            let line = lines
                .entry((row.name.clone(), row.version.clone()))
                .or_insert_with(|| Line {
                    name: row.name.clone(),
                    version: row.version.clone(),
                    license: row.license.clone(),
                    repository: row.repository.clone(),
                    kinds: vec![None; systems.len()],
                });
            line.kinds[at] = Some(row.kind);
        }
    }
    let mut lines: Vec<Line> = lines.into_values().collect();
    lines.sort_by(|a, b| order((&a.name, &a.version), (&b.name, &b.version)));
    lines
}

/// One field of a CSV row: in double quotes if it has a comma, a quote, or a line break.
fn field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

pub fn csv(names: &[&str], lines: &[Line]) -> String {
    let mut out = format!("name,version,license,repository,{}\n", names.join(","));
    for line in lines {
        let mut fields = vec![
            field(&line.name),
            field(&line.version),
            field(&line.license),
            field(&line.repository),
        ];
        fields.extend(
            line.kinds
                .iter()
                .map(|k| k.map_or("", Kind::label).to_string()),
        );
        out.push_str(&fields.join(","));
        out.push('\n');
    }
    out
}

fn command(program: &str, repo: &Path, args: &[&str]) -> Result<String, String> {
    let shown = format!("{program} {}", args.join(" "));
    let output = Command::new(program)
        .current_dir(repo)
        .args(args)
        .output()
        .map_err(|e| format!("{shown}: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "{shown}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("{shown}: {e}"))
}

fn cargo(repo: &Path, args: &[&str]) -> Result<String, String> {
    command(
        &std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()),
        repo,
        args,
    )
}

fn rustc(repo: &Path, args: &[&str]) -> Result<String, String> {
    command(
        &std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into()),
        repo,
        args,
    )
}

fn tree(repo: &Path, target: &str, edges: &str) -> Result<BTreeSet<(String, String)>, String> {
    let args = [
        "tree", "-q", "-p", ROOT, "-e", edges, "--target", target, "--prefix", "none", "-f", "{p}",
    ];
    Ok(tree_packages(&cargo(repo, &args)?))
}

/// The names and the versions of a set of package ids.
fn named(meta: &Metadata, ids: &BTreeSet<String>) -> BTreeSet<(String, String)> {
    meta.packages
        .iter()
        .filter(|p| ids.contains(&p.id))
        .map(|p| (p.name.clone(), p.version.clone()))
        .collect()
}

/// The differences of the graph of a target from `cargo tree` on this host, one line each.
pub fn differences(
    meta: &Metadata,
    graph: &Graph,
    tree_linked: &BTreeSet<(String, String)>,
    tree_built: &BTreeSet<(String, String)>,
) -> Vec<String> {
    let mut out = Vec::new();
    for (what, ours, theirs) in [
        ("linked", named(meta, &graph.linked), tree_linked),
        ("built", named(meta, &graph.built), tree_built),
    ] {
        for (name, version) in ours.difference(theirs) {
            out.push(format!("{what}: {name} {version} is not in cargo tree"));
        }
        for (name, version) in theirs.difference(&ours) {
            out.push(format!("{what}: {name} {version} of cargo tree is missing"));
        }
    }
    out
}

pub fn run(repo: &Path, check: bool) -> Result<bool, String> {
    let meta: Metadata =
        serde_json::from_str(&cargo(repo, &["metadata", "--format-version", "1"])?)
            .map_err(|e| format!("cargo metadata: {e}"))?;
    let this_host = rustc(repo, &["-vV"])?
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_string))
        .ok_or("rustc -vV gives no host")?;
    let mut platforms = HashMap::new();
    for system in SYSTEMS {
        for triple in system.targets.iter().chain([&system.host]) {
            if !platforms.contains_key(triple) {
                let print = rustc(repo, &["--print", "cfg", "--target", triple])?;
                platforms.insert(*triple, Platform::new(triple, &print));
            }
        }
    }
    let mut crates = Vec::new();
    let mut vendored = Vec::new();
    for system in SYSTEMS {
        let mut all = Vec::new();
        for target in system.targets {
            let graph = graph(&meta, ROOT, &platforms[target], &platforms[system.host])?;
            if system.host == this_host {
                let linked = tree(repo, target, "normal,no-proc-macro")?;
                let built = tree(repo, target, "normal,build")?;
                let faults = differences(&meta, &graph, &linked, &built);
                if !faults.is_empty() {
                    return Err(format!(
                        "the graph of {target} differs from cargo tree:\n{}",
                        faults.join("\n")
                    ));
                }
            }
            all.push(rows(&meta, &graph)?);
        }
        let lists = merge(all);
        crates.push(lists.crates);
        vendored.push(lists.vendored);
    }
    let names: Vec<&str> = SYSTEMS.iter().map(|s| s.name).collect();
    let (crates, vendored) = (table(&crates), table(&vendored));
    let files = BTreeMap::from([
        (CRATES_FILE, csv(&names, &crates)),
        (VENDORED_FILE, csv(&names, &vendored)),
    ]);
    let mut ok = true;
    for (rel, text) in &files {
        let path = repo.join(rel);
        if check {
            if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
                println!("{rel}: not up to date; run tools/site crates");
                ok = false;
            }
        } else {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    println!(
        "{} crates, {} vendored crates",
        crates.len(),
        vendored.len()
    );
    Ok(ok)
}

#[cfg(test)]
#[path = "crates_tests.rs"]
mod tests;
