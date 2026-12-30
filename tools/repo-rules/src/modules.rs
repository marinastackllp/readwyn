use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use crate::daily::Entry;
use crate::{members, read, toml_of, tracked_files};

pub struct Package<'a> {
    pub name: &'a str,
    pub folder: &'a str,
    pub manifest: &'a toml::Table,
    pub files: &'a [String],
    pub read: &'a dyn Fn(&str) -> String,
}

pub fn each_package(root: &Path, mut visit: impl FnMut(&Package)) {
    let tracked = tracked_files(root);
    for folder in members(root) {
        let manifest = toml_of(root, &format!("{folder}/Cargo.toml"));
        let name = manifest
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str())
            .unwrap_or_else(|| panic!("{folder}/Cargo.toml has no [package] name"));
        let inside = format!("{folder}/");
        let files: Vec<String> = tracked
            .iter()
            .filter(|f| f.starts_with(&inside) && f.ends_with(".rs"))
            .cloned()
            .collect();
        visit(&Package {
            name,
            folder: &folder,
            manifest: &manifest,
            files: &files,
            read: &|file| read(root, file),
        });
    }
}

#[derive(Clone)]
struct Declared {
    inside: Vec<String>,
    name: String,
    path: Option<String>,
}

/// A full parse of all files uses more CPU time than a test may. rustfmt puts each top-level item at
/// the start of a line; `None` asks for the full parse.
fn module_items(source: &str) -> Option<String> {
    let lines: Vec<&str> = source.lines().collect();
    let mut items = String::new();
    for (at, line) in lines.iter().enumerate() {
        if !(line.ends_with(';') && line.contains("mod ")) {
            continue;
        }
        let item = line.trim_start();
        let item = match item.strip_prefix("pub") {
            Some(rest) => rest.split_once(' ').map_or("", |(_, item)| item),
            None => item,
        };
        if !item.starts_with("mod ") {
            continue;
        }
        let first = lines[..at]
            .iter()
            .rposition(|l| !l.starts_with("#["))
            .map_or(0, |before| before + 1);
        if line.starts_with(' ') || (first > 0 && lines[first - 1].ends_with(")]")) {
            return None;
        }
        for line in &lines[first..=at] {
            items.push_str(line);
            items.push('\n');
        }
    }
    Some(items)
}

fn declared(path: &str, source: &str) -> Vec<Declared> {
    let items = module_items(source);
    let source = items.as_deref().unwrap_or(source);
    #[derive(Default)]
    struct Modules {
        inside: Vec<String>,
        found: Vec<Declared>,
    }
    impl<'a> syn::visit::Visit<'a> for Modules {
        fn visit_item_mod(&mut self, module: &'a syn::ItemMod) {
            let name = module.ident.to_string();
            if module.content.is_some() {
                self.inside.push(name);
                syn::visit::visit_item_mod(self, module);
                self.inside.pop();
                return;
            }
            let path = module.attrs.iter().find_map(|a| match &a.meta {
                syn::Meta::NameValue(syn::MetaNameValue {
                    path,
                    value:
                        syn::Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Str(file),
                            ..
                        }),
                    ..
                }) if path.is_ident("path") => Some(file.value()),
                _ => None,
            });
            self.found.push(Declared {
                inside: self.inside.clone(),
                name,
                path,
            });
        }
    }
    let file = syn::parse_file(source).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut modules = Modules::default();
    syn::visit::Visit::visit_file(&mut modules, &file);
    modules.found
}

fn roots(package: &Package) -> BTreeMap<String, String> {
    let Package { name, folder, .. } = package;
    let mut roots = BTreeMap::new();
    for (table, kind) in [("bin", "bin/"), ("test", "")] {
        let targets = package.manifest.get(table).and_then(|t| t.as_array());
        for target in targets.into_iter().flatten() {
            let text = |key: &str| target.get(key).and_then(|v| v.as_str());
            if let (Some(target), Some(path)) = (text("name"), text("path")) {
                roots.insert(
                    format!("{folder}/{path}"),
                    format!("{name}::{kind}{target}"),
                );
            }
        }
    }
    for file in package.files {
        let Some(inside) = file
            .strip_prefix(folder)
            .and_then(|rest| rest.strip_prefix('/'))
            .and_then(|rest| rest.strip_suffix(".rs"))
        else {
            continue;
        };
        let binary = match inside.split('/').collect::<Vec<_>>()[..] {
            ["src", "lib"] => (*name).to_owned(),
            ["src", "main"] => format!("{name}::bin/{name}"),
            ["src", "bin", target] | ["src", "bin", target, "main"] => {
                format!("{name}::bin/{target}")
            }
            ["tests", target] | ["tests", target, "main"] => format!("{name}::{target}"),
            _ => continue,
        };
        roots.entry(file.clone()).or_insert(binary);
    }
    roots
}

fn join(folder: &str, path: &str) -> String {
    let mut parts: Vec<&str> = folder.split('/').collect();
    for part in path.split('/') {
        match part {
            "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

fn folder_of(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(folder, _)| folder)
}

pub fn places(package: &Package) -> BTreeMap<String, Vec<Entry>> {
    let files: HashSet<&str> = package.files.iter().map(String::as_str).collect();
    let mut known: HashMap<String, Vec<Declared>> = HashMap::new();
    let mut places: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
    let mut waiting: Vec<(String, String, Entry)> = roots(package)
        .into_iter()
        .filter(|(file, _)| files.contains(file.as_str()))
        .map(|(file, binary)| {
            let folder = folder_of(&file).to_owned();
            let path = String::new();
            (file, folder, Entry { binary, path })
        })
        .collect();
    while let Some((file, children, place)) = waiting.pop() {
        let modules = known
            .entry(file.clone())
            .or_insert_with(|| declared(&file, &(package.read)(&file)));
        for module in modules.iter() {
            let mut inner = vec![children.as_str()];
            inner.extend(module.inside.iter().map(String::as_str));
            let inner = inner.join("/");
            let (candidates, own_folder) = match &module.path {
                Some(path) => {
                    let from = if module.inside.is_empty() {
                        folder_of(&file)
                    } else {
                        inner.as_str()
                    };
                    let target = join(from, path);
                    let folder = folder_of(&target).to_owned();
                    (vec![target], folder)
                }
                None => {
                    let folder = format!("{inner}/{}", module.name);
                    (
                        vec![format!("{folder}.rs"), format!("{folder}/mod.rs")],
                        folder,
                    )
                }
            };
            let Some(target) = candidates.into_iter().find(|f| files.contains(f.as_str())) else {
                continue;
            };
            let mut path = module.inside.clone();
            path.push(module.name.clone());
            waiting.push((target, own_folder, place.inner(&path.join("::"))));
        }
        places.entry(file).or_default().push(place);
    }
    places
}

#[cfg(test)]
#[path = "modules_tests.rs"]
mod tests;
