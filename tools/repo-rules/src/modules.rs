use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};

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

/// Not `syn::parse_file`: for all files of the tree, it uses more CPU time than a test may.
fn declared(path: &str, source: &str) -> Vec<Declared> {
    if !source.contains("mod") {
        return Vec::new();
    }
    let tokens = source.parse().unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut found = Vec::new();
    find_modules(tokens, &[], &mut found);
    found
}

fn find_modules(tokens: TokenStream, inside: &[String], found: &mut Vec<Declared>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut attributes = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Punct(p) if p.as_char() == ';' => attributes.clear(),
            TokenTree::Group(group) if at > 0 && is_punct(&tokens[at - 1], '#') => {
                attributes.push(group);
            }
            TokenTree::Group(group) => {
                match &tokens[..at] {
                    before if is_macro(before) => {}
                    [.., module, TokenTree::Ident(name)] if is_ident(module, "mod") => {
                        let inside = [inside, &[name.to_string()]].concat();
                        find_modules(group.stream(), &inside, found);
                    }
                    _ => find_modules(group.stream(), inside, found),
                }
                if group.delimiter() == Delimiter::Brace {
                    attributes.clear();
                }
            }
            TokenTree::Ident(_) if is_ident(token, "mod") => {
                if let [_, TokenTree::Ident(name), end, ..] = &tokens[at..]
                    && is_punct(end, ';')
                {
                    found.push(Declared {
                        inside: inside.to_vec(),
                        name: name.to_string(),
                        path: attributes.iter().find_map(|a| path_of(a)),
                    });
                }
            }
            _ => {}
        }
    }
}

fn is_macro(before: &[TokenTree]) -> bool {
    match before {
        [.., TokenTree::Ident(_), not] if is_punct(not, '!') => true,
        [.., rules, not, TokenTree::Ident(_)] => {
            is_punct(not, '!') && is_ident(rules, "macro_rules")
        }
        _ => false,
    }
}

fn is_punct(token: &TokenTree, c: char) -> bool {
    matches!(token, TokenTree::Punct(p) if p.as_char() == c)
}

fn is_ident(token: &TokenTree, name: &str) -> bool {
    matches!(token, TokenTree::Ident(i) if i == name)
}

fn path_of(attribute: &Group) -> Option<String> {
    match syn::parse2(attribute.stream()).ok()? {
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
    }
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
                    let folder = format!("{inner}/{}", module.name.trim_start_matches("r#"));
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
