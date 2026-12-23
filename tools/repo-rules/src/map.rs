use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use crate::crates::{crate_doc, first_sentence, workspace};
use crate::{read, toml_of, tracked_files};

pub const PATH: &str = "docs/map.md";

pub const WRITE_COMMAND: &str = "cargo run -p ryn-repo-rules --bin write-map";

pub const LAYERS: [&str; 4] = ["ryn-api", LOGIC, "ryn-view", "ryn-ui"];

pub const LOGIC: &str = "ryn-core";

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

fn crates_part(root: &Path, out: &mut String) {
    out.push_str(CRATES);
    for member in workspace(root) {
        let job = first_sentence(&crate_doc(root, &member.folder));
        let _ = writeln!(out, "| `{}` | `{}` | {job} |", member.name, member.folder);
    }
    out.push('\n');
}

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

/// A private import of an item (`use ryn_text::text;`) reads as a moved module too: `features_part`
/// drops it.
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
        if !line.starts_with(char::is_whitespace)
            && let Some(name) = without_visibility(line)
                .strip_prefix("mod ")
                .and_then(|rest| rest.strip_suffix('{'))
                .map(|name| name.trim().to_owned())
        {
            let body: Vec<&str> = lines.by_ref().take_while(|l| *l != "}").collect();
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

fn module_place(root: &Path, krate: &str, name: &str) -> String {
    let folder = format!("crates/{krate}/src/{name}/");
    if root.join(&folder).is_dir() {
        folder
    } else {
        format!("crates/{krate}/src/{name}.rs")
    }
}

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

fn features_part(root: &Path, files: &[String], out: &mut String) {
    let mut layers_of: BTreeMap<String, Vec<&str>> = BTreeMap::new();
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

fn is_name_of(stem: &str, name: &str) -> bool {
    stem.replace('-', "_") == name
}

const CRATES: &str = "## The crates\n\n\
The job of each crate of the workspace. `docs/information/architecture.md`, \"The crates\", \
gives the crates that it may depend on.\n\n\
| Crate | Folder | Job |\n|---|---|---|\n";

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
