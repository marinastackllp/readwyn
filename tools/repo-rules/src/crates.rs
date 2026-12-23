use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::{dependency_tables, members, toml_of};

pub const PATH: &str = "docs/information/architecture.md";

pub const HEADING: &str = "## The crates";

pub const HEADER: &str = "| Crate | Depends on | Tests also use |";

pub const NONE: &str = "–";

pub const TEST_SUPPORT: [&str; 10] = [
    "ryn-add",
    "ryn-api",
    "ryn-device",
    "ryn-device-sync",
    "ryn-host",
    "ryn-library-list",
    "ryn-mtp",
    "ryn-reading",
    "ryn-stats",
    "ryn-store",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub line: usize,
    pub name: String,
    pub uses: BTreeSet<String>,
    pub tests_use: BTreeSet<String>,
}

pub fn rows(doc: &str) -> Result<Vec<Row>, String> {
    let lines: Vec<&str> = doc.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim_end() == HEADING)
        .ok_or_else(|| format!("{PATH} has no heading `{HEADING}`"))?;
    let header = (start + 1..lines.len())
        .find(|&i| lines[i].starts_with('|') || lines[i].starts_with("## "))
        .filter(|&i| lines[i].starts_with('|'))
        .ok_or_else(|| format!("{PATH}: the part `{HEADING}` has no table"))?;
    if lines[header].trim_end() != HEADER {
        return Err(format!(
            "{PATH}:{}: the header of the table is `{HEADER}`",
            header + 1
        ));
    }
    let mut rows = Vec::new();
    for (i, line) in lines.iter().enumerate().skip(header + 2) {
        if !line.starts_with('|') {
            break;
        }
        rows.push(row(i + 1, line)?);
    }
    Ok(rows)
}

fn row(line: usize, text: &str) -> Result<Row, String> {
    let at = |fault: String| format!("{PATH}:{line}: {fault}");
    let inner = text
        .trim_end()
        .strip_prefix('|')
        .and_then(|t| t.strip_suffix('|'))
        .ok_or_else(|| at("a row starts and ends with `|`".to_owned()))?;
    let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
    let [name, uses, tests_use] = cells[..] else {
        return Err(at(format!(
            "a row has 3 cells (crate, depends on, tests also use), and this one has {}",
            cells.len()
        )));
    };
    let name = crate_name(name).ok_or_else(|| {
        at(format!(
            "the first cell is the name of a crate in backticks: {name}"
        ))
    })?;
    Ok(Row {
        line,
        name: name.to_owned(),
        uses: crate_list(uses).map_err(&at)?,
        tests_use: crate_list(tests_use).map_err(&at)?,
    })
}

fn crate_name(cell: &str) -> Option<&str> {
    let name = cell.strip_prefix('`')?.strip_suffix('`')?;
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    valid.then_some(name)
}

fn crate_list(cell: &str) -> Result<BTreeSet<String>, String> {
    if cell == NONE {
        return Ok(BTreeSet::new());
    }
    let mut names = BTreeSet::new();
    for part in cell.split(',').map(str::trim) {
        let name = crate_name(part).ok_or_else(|| {
            format!("a cell of crates is `{NONE}` or names in backticks, for example `ryn-api`, `ryn-text`: {cell}")
        })?;
        if !names.insert(name.to_owned()) {
            return Err(format!("the cell names `{name}` twice: {cell}"));
        }
    }
    Ok(names)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub folder: String,
    pub name: String,
    pub uses: BTreeSet<String>,
    pub tests_use: BTreeSet<String>,
    pub has_description: bool,
}

pub fn workspace(root: &Path) -> Vec<Member> {
    let manifests: Vec<(String, toml::Table)> = members(root)
        .into_iter()
        .map(|folder| {
            let manifest = toml_of(root, &format!("{folder}/Cargo.toml"));
            (folder, manifest)
        })
        .collect();
    let package =
        |manifest: &toml::Table| manifest.get("package").and_then(|p| p.as_table()).cloned();
    let names: BTreeSet<String> = manifests
        .iter()
        .filter_map(|(_, m)| package(m)?.get("name")?.as_str().map(str::to_owned))
        .collect();
    manifests
        .iter()
        .map(|(folder, manifest)| {
            let package = package(manifest).unwrap_or_default();
            let name = package
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or_else(|| panic!("{folder}/Cargo.toml has no [package] name"))
                .to_owned();
            let mut uses = BTreeSet::new();
            let mut dev = BTreeSet::new();
            for (kind, table) in dependency_tables(manifest) {
                for (key, spec) in table {
                    let dependency = spec.get("package").and_then(|p| p.as_str()).unwrap_or(key);
                    if !names.contains(dependency) {
                        continue;
                    }
                    if kind.ends_with("dev-dependencies") {
                        dev.insert(dependency.to_owned());
                    } else {
                        uses.insert(dependency.to_owned());
                    }
                }
            }
            let tests_use = dev.difference(&uses).cloned().collect();
            Member {
                folder: folder.clone(),
                name,
                uses,
                tests_use,
                has_description: package.contains_key("description"),
            }
        })
        .collect()
}

pub fn crate_doc(root: &Path, folder: &str) -> String {
    let lib = format!("{folder}/src/lib.rs");
    let main = format!("{folder}/src/main.rs");
    let path = if root.join(&lib).is_file() { lib } else { main };
    let Ok(source) = std::fs::read_to_string(root.join(&path)) else {
        return String::new();
    };
    source
        .lines()
        .map(str::trim_start)
        .skip_while(|l| !l.starts_with("//!"))
        .map_while(|l| l.strip_prefix("//!"))
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn first_sentence(doc: &str) -> String {
    let paragraph = doc
        .split("\n\n")
        .find(|p| !p.trim().is_empty())
        .unwrap_or_default();
    let line = paragraph.split_whitespace().collect::<Vec<_>>().join(" ");
    let end = line
        .match_indices(". ")
        .map(|(at, _)| at + 1)
        .next()
        .unwrap_or(line.len());
    let sentence = line[..end].replace("[`", "`").replace("`]", "`");
    let sentence = sentence.trim_end_matches([':', ' ']);
    if sentence.is_empty() {
        "(no documentation)".to_owned()
    } else if sentence.ends_with('.') {
        sentence.to_owned()
    } else {
        format!("{sentence}.")
    }
}

const OWN_TEST_SUPPORT: [&str; 1] = ["test-support"];

/// The tests in `tests/` build the crate without `cfg(test)`, so they reach its test support only
/// through this dependency.
pub fn allowed_own_dependency(name: &str, manifest: &toml::Table) -> bool {
    if !TEST_SUPPORT.contains(&name) {
        return false;
    }
    let mut found = false;
    for (kind, table) in dependency_tables(manifest) {
        for (key, spec) in table {
            let dependency = spec.get("package").and_then(|p| p.as_str()).unwrap_or(key);
            if dependency != name {
                continue;
            }
            let features: Option<Vec<&str>> = spec
                .get("features")
                .and_then(|f| f.as_array())
                .and_then(|f| f.iter().map(|v| v.as_str()).collect());
            if !kind.ends_with("dev-dependencies")
                || features.as_deref() != Some(&OWN_TEST_SUPPORT[..])
            {
                return false;
            }
            found = true;
        }
    }
    found
}

pub fn without_allowed_own_edges(
    mut edges: BTreeMap<String, BTreeSet<String>>,
    manifests: &BTreeMap<String, toml::Table>,
) -> BTreeMap<String, BTreeSet<String>> {
    for (name, to) in edges.iter_mut() {
        let allowed = manifests
            .get(name)
            .is_some_and(|manifest| allowed_own_dependency(name, manifest));
        if allowed {
            to.remove(name);
        }
    }
    edges
}

pub fn cycle(edges: &BTreeMap<String, BTreeSet<String>>) -> Option<Vec<String>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Open,
        Done,
    }
    fn visit(
        node: &str,
        edges: &BTreeMap<String, BTreeSet<String>>,
        marks: &mut BTreeMap<String, Mark>,
        path: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        match marks.get(node) {
            Some(Mark::Done) => return None,
            Some(Mark::Open) => {
                let from = path.iter().position(|n| n == node).unwrap_or_default();
                let mut found = path[from..].to_vec();
                found.push(node.to_owned());
                return Some(found);
            }
            None => {}
        }
        marks.insert(node.to_owned(), Mark::Open);
        path.push(node.to_owned());
        for next in edges.get(node).into_iter().flatten() {
            if let Some(found) = visit(next, edges, marks, path) {
                return Some(found);
            }
        }
        path.pop();
        marks.insert(node.to_owned(), Mark::Done);
        None
    }
    let mut marks = BTreeMap::new();
    for node in edges.keys() {
        if let Some(found) = visit(node, edges, &mut marks, &mut Vec::new()) {
            return Some(found);
        }
    }
    None
}

pub fn production_files(folder: &Path) -> Vec<(String, usize)> {
    let mut files = Vec::new();
    let mut stack = vec![folder.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                stack.push(path);
            } else if name.ends_with(".rs") && !name.ends_with("_tests.rs") {
                let text = std::fs::read_to_string(&path)
                    .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                let relative = path.strip_prefix(folder).unwrap_or(&path);
                let parts: Vec<String> = relative
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                files.push((parts.join("/"), text.lines().count()));
            }
        }
    }
    files.sort();
    files
}

pub fn production_lines(folder: &Path) -> usize {
    production_files(folder)
        .iter()
        .map(|(_, lines)| lines)
        .sum()
}

pub const GLUE: [&str; 2] = ["calls/", "hosts/"];

pub const CORE_ROOT: &str = "lib.rs";

pub fn is_glue(file: &str) -> bool {
    GLUE.iter().any(|folder| file.starts_with(folder))
}

pub fn join_lines(files: &[(String, usize)]) -> usize {
    files
        .iter()
        .filter(|(file, _)| !is_glue(file) && file != CORE_ROOT)
        .map(|(_, lines)| lines)
        .sum()
}

pub fn join_faults(
    files: &[String],
    join: &[(&str, &str)],
    inside: &[(&str, &str)],
) -> Vec<String> {
    let mut faults = Vec::new();
    let named = |list: &[(&str, &str)], file: &str| list.iter().any(|(f, _)| *f == file);
    for file in files.iter().filter(|f| !is_glue(f)) {
        match (named(join, file), named(inside, file)) {
            (false, false) => faults.push(format!(
                "crates/ryn-core/src/{file} is in no list. If the module joins two or more areas (it orders the \
                 calls of area crates, or it holds what every area needs: the registry, the \
                 stores, the job list), add it to CORE_JOIN with its reason in one sentence. \
                 Else it holds the rules of one feature: put it in the crate of its area \
                 (docs/information/architecture.md, \"`ryn-core` and the area crates\"), and \
                 call that crate from calls/ or hosts/."
            )),
            (true, true) => faults.push(format!(
                "crates/ryn-core/src/{file} is in CORE_JOIN and in CORE_AREAS_STILL_INSIDE. Remove it from \
                 CORE_AREAS_STILL_INSIDE if its area left ryn-core, else from CORE_JOIN."
            )),
            _ => {}
        }
    }
    for (list, entries) in [("CORE_JOIN", join), ("CORE_AREAS_STILL_INSIDE", inside)] {
        for (file, reason) in entries {
            if !files.iter().any(|f| f == file) {
                faults.push(format!(
                    "{list} names {file}, and crates/ryn-core/src has no such production \
                     file. Remove the entry."
                ));
            }
            if reason.trim().is_empty() {
                faults.push(format!(
                    "{list} gives no reason for {file}. Give the reason in one sentence."
                ));
            }
        }
    }
    faults
}

pub fn struct_fields(source: &str, name: &str) -> Option<Vec<String>> {
    let mut lines = source.lines();
    lines.find(|l| {
        let l = l.trim_start();
        let l = l
            .strip_prefix("pub ")
            .or_else(|| l.strip_prefix("pub(crate) "))
            .unwrap_or(l);
        l.strip_prefix("struct ")
            .and_then(|rest| rest.strip_prefix(name))
            .is_some_and(|rest| rest.trim() == "{")
    })?;
    let mut fields = Vec::new();
    let mut depth = 0i32;
    for line in lines {
        let line = line.trim();
        if depth == 0 && line.starts_with('}') {
            return Some(fields);
        }
        if line.starts_with("//") || line.starts_with("#[") {
            continue;
        }
        if depth == 0 {
            let rest = line
                .strip_prefix("pub(crate) ")
                .or_else(|| line.strip_prefix("pub "))
                .unwrap_or(line);
            if let Some((field, after)) = rest.split_once(':') {
                let ident = !field.is_empty()
                    && field.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    && !after.starts_with(':');
                if ident {
                    fields.push(field.to_owned());
                }
            }
        }
        let code = line.replace("->", "").replace("=>", "");
        for c in code.chars() {
            match c {
                '{' | '(' | '[' | '<' => depth += 1,
                '}' | ')' | ']' | '>' => depth -= 1,
                _ => {}
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "crates_tests.rs"]
mod tests;
