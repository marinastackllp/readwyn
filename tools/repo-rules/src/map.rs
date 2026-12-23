//! The text of `docs/map.md`: the job of each crate, the places of each feature in the layers of the app, and
//! the search of the code. The test `the_map_is_the_text_of_the_tree`
//! (`tests/documents.rs`) checks that the file in git is this text, and
//! `cargo run -p ryn-repo-rules --bin write-map` writes the file again.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use crate::crates::{crate_doc, first_sentence, workspace};
use crate::{read, toml_of, tracked_files};

/// The path of the document, relative to the root.
pub const PATH: &str = "docs/map.md";

/// The command that writes the document again.
pub const WRITE_COMMAND: &str = "cargo run -p ryn-repo-rules --bin write-map";

/// The crates whose top-level modules name the features: the types, the logic, the view
/// state and the actions, and the screens.
pub const LAYERS: [&str; 4] = ["ryn-api", LOGIC, "ryn-view", "ryn-ui"];

/// The layer of the logic. Its cell of a feature names the module in `ryn-core`, or the
/// module of the area crate that holds it ([`moved_modules`]).
pub const LOGIC: &str = "ryn-core";

/// The text of `docs/map.md` for the tree at `root`.
pub fn text(root: &Path) -> String {
    let files = tracked_files(root);
    let mut out = String::new();
    out.push_str(
        "# The map of the code\n\n\
         This document names the job of each crate and the places of each feature in the layers of the app. A test of `tools/repo-rules` makes it from the tree and fails if the file \
         differs. Do not edit it by hand: run `",
    );
    out.push_str(WRITE_COMMAND);
    out.push_str("`.\n\n");
    crates_part(root, &mut out);
    features_part(root, &files, &mut out);
    out.push_str(SEARCH);
    out
}

/// The part "The crates": the job of each crate, the first sentence of its documentation.
fn crates_part(root: &Path, out: &mut String) {
    out.push_str(CRATES);
    for member in workspace(root) {
        let job = first_sentence(&crate_doc(root, &member.folder));
        let _ = writeln!(out, "| `{}` | `{}` | {job} |", member.name, member.folder);
    }
    out.push('\n');
}

/// The top-level modules of a crate that `src/lib.rs` declares with `mod NAME;`, except
/// the modules of tests.
pub fn top_modules(lib: &str) -> BTreeSet<String> {
    lib.lines()
        .filter_map(|line| {
            let rest = line
                .strip_prefix("pub ")
                .or_else(|| line.strip_prefix("pub(crate) "))
                .unwrap_or(line);
            let name = rest.strip_prefix("mod ")?.strip_suffix(';')?.trim();
            let module = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && name != "tests"
                && !name.ends_with("_tests");
            module.then(|| name.to_owned())
        })
        .collect()
}

/// The modules of other crates that `src/lib.rs` re-exports at the path of a top-level
/// module, with the crate that holds each and its module there: `pub use ryn_listening as
/// listening;` gives `listening` in `ryn-listening` (the crate itself, `None`), and
/// `pub use ryn_host::reading;` gives `reading` in `ryn-host` (`Some("reading")`). A `pub mod`
/// that moved keeps its path as an inline module of re-exports by name: `pub mod crash {`
/// with `pub use ryn_platform::crash::{…};` in its body gives `crash` in `ryn-platform`
/// (`Some("crash")`), and `pub mod stats {` with `pub use ryn_stats::{…};` gives `stats` in
/// the crate `ryn-stats` itself (`None`). The split of `ryn-core` leaves such a line or module
/// at the path of each module that moved to an area crate. A private import of an item of
/// another crate (`use ryn_text::text;`, a macro) reads as a moved module too: it gives no
/// row, because `features_part` keeps a moved module only if its crate declares a top-level
/// module of that name.
pub fn moved_modules(lib: &str) -> BTreeMap<String, (String, Option<String>)> {
    let is_name =
        |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let without_visibility = |line: &'_ str| -> String {
        let line = line.trim_start();
        line.strip_prefix("pub ")
            .or_else(|| line.strip_prefix("pub(crate) "))
            .unwrap_or(line)
            .to_owned()
    };
    let mut moved = BTreeMap::new();
    let mut lines = lib.lines();
    while let Some(line) = lines.next() {
        // An inline module at the top level: `pub mod NAME {` up to the line `}`.
        if !line.starts_with(char::is_whitespace)
            && let Some(name) = without_visibility(line)
                .strip_prefix("mod ")
                .and_then(|rest| rest.strip_suffix('{'))
                .map(|name| name.trim().to_owned())
        {
            let body: Vec<&str> = lines.by_ref().take_while(|l| *l != "}").collect();
            // The first line `use ryn_<crate>::…` of the body names the source: a module
            // of the crate (`ryn_platform::crash::{…}`), else the root of the crate
            // (`ryn_stats::{…}`, `ryn_stats::figures;`).
            let source = body.iter().find_map(|l| {
                let rest = without_visibility(l);
                let (krate, rest) = rest.strip_prefix("use ryn_")?.split_once("::")?;
                let module = rest
                    .split_once("::")
                    .map(|(module, _)| module)
                    .filter(|module| is_name(module))
                    .map(str::to_owned);
                is_name(krate).then(|| (format!("ryn-{}", krate.replace('_', "-")), module))
            });
            if let Some((krate, module)) = source
                && is_name(&name)
            {
                moved.insert(name, (krate, module));
            }
            continue;
        }
        if let Some((name, place)) = reexport(line, is_name) {
            moved.insert(name, place);
        }
    }
    moved
}

/// The module that a line `[pub |pub(crate) ]use ryn_<crate> as <name>;` or
/// `[pub |pub(crate) ]use ryn_<crate>::<module>;` re-exports, with its crate and its module
/// there ([`moved_modules`]).
fn reexport(
    line: &str,
    is_name: impl Fn(&str) -> bool,
) -> Option<(String, (String, Option<String>))> {
    let rest = line
        .strip_prefix("pub ")
        .or_else(|| line.strip_prefix("pub(crate) "))
        .unwrap_or(line);
    let path = rest.strip_prefix("use ryn_")?.strip_suffix(';')?.trim();
    let (krate, name, module) = match path.split_once(" as ") {
        Some((krate, name)) => (krate, name, None),
        None => {
            let (krate, module) = path.split_once("::")?;
            (krate, module, Some(module.to_owned()))
        }
    };
    (is_name(krate) && is_name(name)).then(|| {
        (
            name.to_owned(),
            (format!("ryn-{}", krate.replace('_', "-")), module),
        )
    })
}

/// The place of module `name` of crate `krate`: its folder, if it has one, or its file.
fn module_place(root: &Path, krate: &str, name: &str) -> String {
    let folder = format!("crates/{krate}/src/{name}/");
    if root.join(&folder).is_dir() {
        folder
    } else {
        format!("crates/{krate}/src/{name}.rs")
    }
}

/// The area crates of `ryn-core`, each with its top-level modules, in name order: each crate
/// of `[dependencies]` of `core` (the manifest of `ryn-core`) whose own `[dependencies]` have
/// `ryn-host`. `crate_of` gives the manifest and the text of `src/lib.rs` of a crate, or
/// `None` for a crate outside the tree.
pub fn area_crates(
    core: &toml::Table,
    crate_of: impl Fn(&str) -> Option<(toml::Table, String)>,
) -> Vec<(String, BTreeSet<String>)> {
    let dependencies = |manifest: &toml::Table| -> Vec<String> {
        manifest
            .get("dependencies")
            .and_then(|d| d.as_table())
            .map(|d| d.keys().cloned().collect())
            .unwrap_or_default()
    };
    dependencies(core)
        .into_iter()
        .filter_map(|krate| {
            let (manifest, lib) = crate_of(&krate)?;
            dependencies(&manifest)
                .iter()
                .any(|d| d == "ryn-host")
                .then(|| (krate, top_modules(&lib)))
        })
        .collect()
}

/// The part "The features": one row for each name of a top-level module that is in two
/// or more of the [`LAYERS`]. If `ryn-core` declares no module of a name, the logic cell
/// names the module of that name of an area crate ([`area_crates`]).
fn features_part(root: &Path, files: &[String], out: &mut String) {
    let mut layers_of: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    // The places of the logic: the modules of `ryn-core`, and the modules that moved to an
    // area crate and that `ryn-core` re-exports at their old paths.
    let mut logic: BTreeMap<String, String> = BTreeMap::new();
    for layer in LAYERS {
        let lib = read(root, &format!("crates/{layer}/src/lib.rs"));
        let mut modules = top_modules(&lib);
        if layer == LOGIC {
            for (name, (krate, module)) in moved_modules(&lib) {
                let place = match module {
                    None => format!("crates/{krate}/src/"),
                    Some(module) => {
                        let lib = read(root, &format!("crates/{krate}/src/lib.rs"));
                        if !top_modules(&lib).contains(&module) {
                            continue;
                        }
                        module_place(root, &krate, &module)
                    }
                };
                if modules.insert(name.clone()) {
                    logic.insert(name, place);
                }
            }
        }
        for module in modules {
            layers_of.entry(module).or_default().push(layer);
        }
    }
    let core = toml_of(root, &format!("crates/{LOGIC}/Cargo.toml"));
    let areas = area_crates(&core, |krate| {
        let folder = format!("crates/{krate}");
        root.join(&folder).join("src/lib.rs").is_file().then(|| {
            (
                toml_of(root, &format!("{folder}/Cargo.toml")),
                read(root, &format!("{folder}/src/lib.rs")),
            )
        })
    });
    for (name, layers) in &mut layers_of {
        if layers.contains(&LOGIC) {
            continue;
        }
        if let Some((krate, _)) = areas.iter().find(|(_, modules)| modules.contains(name)) {
            logic.insert(name.clone(), module_place(root, krate, name));
            layers.push(LOGIC);
        }
    }
    out.push_str(
        "## The features\n\n\
         Each row gives a name of a top-level module that two or more of `ryn-api` (the \
         types), `ryn-core` (the logic), `ryn-view` (the state and the actions), and `ryn-ui` \
         (the screens) have, the module in each of these crates, the text of the UI in \
         `locales/en/`, and the documents of `docs/` whose file name is the name of the \
         module. The documentation of \
         `crates/ryn-api/src/calls.rs` tells how to add a call of `Backend`.\n\n\
         | Feature | `ryn-api` | `ryn-core` | `ryn-view` | `ryn-ui` | Text | Documents |\n\
         |---|---|---|---|---|---|---|\n",
    );
    for (name, layers) in layers_of.iter().filter(|(_, l)| l.len() >= 2) {
        let mut cells = vec![name.clone()];
        for layer in LAYERS {
            cells.push(if layers.contains(&layer) {
                let place = match logic.get(name) {
                    Some(place) if layer == LOGIC => place.clone(),
                    _ => module_place(root, layer, name),
                };
                format!("`{place}`")
            } else {
                String::new()
            });
        }
        let text = format!("locales/en/{name}.ftl");
        cells.push(if root.join(&text).is_file() {
            format!("`{text}`")
        } else {
            String::new()
        });
        let documents: Vec<String> = files
            .iter()
            .filter(|f| {
                f.starts_with("docs/") && !f.starts_with("docs/plan/") && f.ends_with(".md")
            })
            .filter(|f| {
                Path::new(f.as_str())
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| is_name_of(s, name))
            })
            .map(|f| format!("`{f}`"))
            .collect();
        cells.push(documents.join(", "));
        let row: Vec<String> = cells
            .iter()
            .map(|c| {
                if c.is_empty() {
                    "| ".to_owned()
                } else {
                    format!("| {c} ")
                }
            })
            .collect();
        let _ = writeln!(out, "{}|", row.concat());
    }
    out.push('\n');
}

/// Whether the file stem `stem` of a document names module `name`: the same words, with
/// `-` or `_` between them.
fn is_name_of(stem: &str, name: &str) -> bool {
    stem.replace('-', "_") == name
}

/// The part "The crates": the pointer to the table of the crates.
const CRATES: &str = "## The crates\n\n\
The job of each crate of the workspace. `docs/information/architecture.md`, \"The crates\", \
gives the crates that it may depend on.\n\n\
| Crate | Folder | Job |\n|---|---|---|\n";

/// The part "The search".
const SEARCH: &str = "## The search\n\n\
- The production code only: `rg PATTERN -g '!*_tests.rs' -g '!**/tests/**'`. A unit test of a \
module is in a file `<stem>_tests.rs` or `<stem>_<what_it_checks>_tests.rs` beside it, and an \
integration test is in the folder `tests/` of its crate.\n\
- The file `.ignore` of the root names the folders that search skips: the data, the copies, \
the translations, and the fixtures. To search a skipped folder, run \
`rg --no-ignore-dot PATTERN <folder>`.\n";

#[cfg(test)]
#[path = "map_tests.rs"]
mod tests;
