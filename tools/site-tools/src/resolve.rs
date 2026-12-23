//! The rules of the feature resolver of Cargo (resolver 2) for a chosen host. Stable `cargo tree`
//! cannot choose it: build scripts and proc macros follow the host that runs the command.
//! The `resolve` of `cargo metadata` has the features of the whole workspace: take only the edges
//! from it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Metadata {
    pub packages: Vec<Package>,
    pub workspace_members: Vec<String>,
    #[serde(default)]
    pub resolve: Resolve,
}

#[derive(Deserialize)]
pub struct Package {
    pub id: String,
    pub name: String,
    pub version: String,
    pub license: Option<String>,
    pub repository: Option<String>,
    pub source: Option<String>,
    pub manifest_path: String,
    pub targets: Vec<Target>,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
    #[serde(default)]
    pub features: BTreeMap<String, Vec<String>>,
}

impl Package {
    pub fn is_proc_macro(&self) -> bool {
        self.targets
            .iter()
            .any(|t| t.kind.iter().any(|k| k == "proc-macro"))
    }
}

#[derive(Deserialize)]
pub struct Target {
    pub kind: Vec<String>,
}

#[derive(Deserialize)]
pub struct Dependency {
    pub name: String,
    pub kind: Option<String>,
    pub rename: Option<String>,
    #[serde(default)]
    pub optional: bool,
    #[serde(default = "yes")]
    pub uses_default_features: bool,
    #[serde(default)]
    pub features: Vec<String>,
    pub target: Option<String>,
}

fn yes() -> bool {
    true
}

impl Dependency {
    fn name_in_toml(&self) -> &str {
        self.rename.as_deref().unwrap_or(&self.name)
    }

    fn is_build(&self) -> bool {
        self.kind.as_deref() == Some("build")
    }
}

#[derive(Deserialize, Default)]
pub struct Resolve {
    pub nodes: Vec<Node>,
}

#[derive(Deserialize)]
pub struct Node {
    pub id: String,
    pub deps: Vec<NodeDep>,
}

#[derive(Deserialize)]
pub struct NodeDep {
    pub pkg: String,
    pub dep_kinds: Vec<DepKind>,
}

#[derive(Deserialize, PartialEq)]
pub struct DepKind {
    pub kind: Option<String>,
    pub target: Option<String>,
}

pub struct Platform {
    triple: String,
    cfg: HashSet<(String, Option<String>)>,
}

impl Platform {
    pub fn new(triple: &str, print: &str) -> Platform {
        let cfg = print
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| match line.split_once('=') {
                Some((key, value)) => (key.to_string(), Some(value.trim_matches('"').to_string())),
                None => (line.to_string(), None),
            })
            .collect();
        Platform {
            triple: triple.to_string(),
            cfg,
        }
    }

    pub fn matches(&self, spec: &str) -> Result<bool, String> {
        let Some(inner) = spec
            .trim()
            .strip_prefix("cfg(")
            .and_then(|s| s.strip_suffix(')'))
        else {
            return Ok(spec.trim() == self.triple);
        };
        let tokens = tokens(inner).map_err(|e| format!("{spec}: {e}"))?;
        let mut at = 0;
        let value = self
            .predicate(&tokens, &mut at)
            .map_err(|e| format!("{spec}: {e}"))?;
        if at != tokens.len() {
            return Err(format!("{spec}: more after the predicate"));
        }
        Ok(value)
    }

    fn predicate(&self, tokens: &[Token], at: &mut usize) -> Result<bool, String> {
        let Some(Token::Ident(name)) = tokens.get(*at) else {
            return Err("a name is missing".into());
        };
        *at += 1;
        match tokens.get(*at) {
            Some(Token::Open) => {
                *at += 1;
                let mut values = Vec::new();
                while tokens.get(*at) != Some(&Token::Close) {
                    values.push(self.predicate(tokens, at)?);
                    match tokens.get(*at) {
                        Some(Token::Comma) => *at += 1,
                        Some(Token::Close) => {}
                        _ => return Err(format!("`,` or `)` is missing in {name}(…)")),
                    }
                }
                *at += 1;
                match name.as_str() {
                    "all" => Ok(values.iter().all(|v| *v)),
                    "any" => Ok(values.iter().any(|v| *v)),
                    "not" if values.len() == 1 => Ok(!values[0]),
                    _ => Err(format!("{name}(…) is not a cfg operator")),
                }
            }
            Some(Token::Equals) => {
                *at += 1;
                let Some(Token::Text(value)) = tokens.get(*at) else {
                    return Err(format!("the value of {name} is missing"));
                };
                *at += 1;
                Ok(self.cfg.contains(&(name.clone(), Some(value.clone()))))
            }
            _ => Ok(self.cfg.contains(&(name.clone(), None))),
        }
    }
}

#[derive(Debug, PartialEq)]
enum Token {
    Ident(String),
    Text(String),
    Open,
    Close,
    Comma,
    Equals,
}

fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '(' => out.push(Token::Open),
            ')' => out.push(Token::Close),
            ',' => out.push(Token::Comma),
            '=' => out.push(Token::Equals),
            '"' => {
                let mut value = String::new();
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some(c) => value.push(c),
                        None => return Err("a string has no end".into()),
                    }
                }
                out.push(Token::Text(value));
            }
            c if c.is_whitespace() => {}
            c if c.is_alphanumeric() || c == '_' => {
                let mut name = String::from(c);
                while let Some(&next) = chars.peek() {
                    if !(next.is_alphanumeric() || next == '_') {
                        break;
                    }
                    name.push(next);
                    chars.next();
                }
                out.push(Token::Ident(name));
            }
            c => return Err(format!("`{c}` is not allowed")),
        }
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Side {
    Target,
    Host,
}

#[derive(Debug, Default, PartialEq)]
pub struct Graph {
    pub linked: BTreeSet<String>,
    pub built: BTreeSet<String>,
}

struct Edge<'a> {
    dep: &'a Dependency,
    pkg: &'a str,
    side: Side,
}

struct Walk<'a> {
    packages: HashMap<&'a str, &'a Package>,
    nodes: HashMap<&'a str, &'a Node>,
    target: &'a Platform,
    host: &'a Platform,
    features: HashMap<(&'a str, Side), BTreeSet<String>>,
    on: HashMap<(&'a str, Side), BTreeSet<String>>,
    waiting: HashMap<(&'a str, Side, String), BTreeSet<String>>,
    done: HashSet<(&'a str, Side)>,
}

pub fn graph(
    meta: &Metadata,
    root: &str,
    target: &Platform,
    host: &Platform,
) -> Result<Graph, String> {
    let members: HashSet<&str> = meta.workspace_members.iter().map(String::as_str).collect();
    let root = meta
        .packages
        .iter()
        .find(|p| p.name == root && members.contains(p.id.as_str()))
        .ok_or_else(|| format!("cargo metadata: no workspace member {root}"))?;
    let mut walk = Walk {
        packages: meta.packages.iter().map(|p| (p.id.as_str(), p)).collect(),
        nodes: meta
            .resolve
            .nodes
            .iter()
            .map(|n| (n.id.as_str(), n))
            .collect(),
        target,
        host,
        features: HashMap::new(),
        on: HashMap::new(),
        waiting: HashMap::new(),
        done: HashSet::new(),
    };
    walk.activate(&root.id, Side::Target, &["default".to_string()])?;
    Ok(Graph {
        linked: walk.reach(&root.id, false)?,
        built: walk.reach(&root.id, true)?,
    })
}

impl<'a> Walk<'a> {
    fn package(&self, id: &str) -> Result<&'a Package, String> {
        self.packages
            .get(id)
            .copied()
            .ok_or_else(|| format!("cargo metadata: no package {id}"))
    }

    fn edges(&self, id: &'a str, side: Side) -> Result<Vec<Edge<'a>>, String> {
        let package = self.package(id)?;
        let node = self
            .nodes
            .get(id)
            .ok_or_else(|| format!("cargo metadata: {id} is not in the resolve"))?;
        let mut edges = Vec::new();
        for dep in &package.dependencies {
            if dep.kind.as_deref() == Some("dev") {
                continue;
            }
            let platform = if dep.is_build() || side == Side::Host {
                self.host
            } else {
                self.target
            };
            if let Some(spec) = &dep.target
                && !platform.matches(spec)?
            {
                continue;
            }
            let kind = DepKind {
                kind: dep.kind.clone(),
                target: dep.target.clone(),
            };
            let found: Vec<&'a str> = node
                .deps
                .iter()
                .filter(|d| d.dep_kinds.contains(&kind))
                .filter(|d| self.packages.get(d.pkg.as_str()).map(|p| &p.name) == Some(&dep.name))
                .map(|d| d.pkg.as_str())
                .collect();
            let pkg = match found.as_slice() {
                [] if dep.optional => continue,
                [one] => *one,
                [] => return Err(format!("{id}: {} is not in the resolve", dep.name)),
                _ => {
                    return Err(format!(
                        "{id}: {} resolves to more than one package",
                        dep.name
                    ));
                }
            };
            let host = side == Side::Host || dep.is_build() || self.package(pkg)?.is_proc_macro();
            edges.push(Edge {
                dep,
                pkg,
                side: if host { Side::Host } else { Side::Target },
            });
        }
        Ok(edges)
    }

    fn asked(&self, edge: &Edge) -> Result<Vec<String>, String> {
        let mut features = edge.dep.features.clone();
        if edge.dep.uses_default_features
            && self.package(edge.pkg)?.features.contains_key("default")
        {
            features.push("default".into());
        }
        Ok(features)
    }

    fn activate(&mut self, id: &'a str, side: Side, features: &[String]) -> Result<(), String> {
        for feature in features {
            self.value(id, side, feature)?;
        }
        if !self.done.insert((id, side)) {
            return Ok(());
        }
        for edge in self.edges(id, side)? {
            if !edge.dep.optional {
                let asked = self.asked(&edge)?;
                self.activate(edge.pkg, edge.side, &asked)?;
            }
        }
        Ok(())
    }

    fn value(&mut self, id: &'a str, side: Side, value: &str) -> Result<(), String> {
        if let Some(name) = value.strip_prefix("dep:") {
            return self.dependency(id, side, name);
        }
        if let Some((name, feature)) = value.split_once('/') {
            return match name.strip_suffix('?') {
                Some(name) => self.dependency_feature(id, side, name, feature, true),
                None => self.dependency_feature(id, side, name, feature, false),
            };
        }
        if !self
            .features
            .entry((id, side))
            .or_default()
            .insert(value.to_string())
        {
            return Ok(());
        }
        let list = self.package(id)?.features.get(value).cloned();
        for item in list.unwrap_or_default() {
            self.value(id, side, &item)?;
        }
        Ok(())
    }

    fn dependency(&mut self, id: &'a str, side: Side, name: &str) -> Result<(), String> {
        let new = self
            .on
            .entry((id, side))
            .or_default()
            .insert(name.to_string());
        if new && let Some(waiting) = self.waiting.remove(&(id, side, name.to_string())) {
            for feature in waiting {
                self.dependency_feature(id, side, name, &feature, false)?;
            }
        }
        for edge in self.edges(id, side)? {
            if edge.dep.optional && edge.dep.name_in_toml() == name {
                let asked = self.asked(&edge)?;
                self.activate(edge.pkg, edge.side, &asked)?;
            }
        }
        Ok(())
    }

    fn dependency_feature(
        &mut self,
        id: &'a str,
        side: Side,
        name: &str,
        feature: &str,
        weak: bool,
    ) -> Result<(), String> {
        for edge in self.edges(id, side)? {
            if edge.dep.name_in_toml() != name {
                continue;
            }
            if edge.dep.optional {
                let on = self.on.get(&(id, side)).is_some_and(|on| on.contains(name));
                if weak && !on {
                    self.waiting
                        .entry((id, side, name.to_string()))
                        .or_default()
                        .insert(feature.to_string());
                    continue;
                }
                self.dependency(id, side, name)?;
                // Cargo also turns on the feature of the same name, if the package has one.
                if !weak && self.package(id)?.features.contains_key(name) {
                    self.value(id, side, name)?;
                }
            }
            self.activate(edge.pkg, edge.side, &[feature.to_string()])?;
        }
        Ok(())
    }

    fn reach(&self, root: &'a str, build: bool) -> Result<BTreeSet<String>, String> {
        let mut seen = HashSet::from([(root, Side::Target)]);
        let mut stack = vec![(root, Side::Target)];
        let mut out = BTreeSet::new();
        while let Some((id, side)) = stack.pop() {
            out.insert(id.to_string());
            for edge in self.edges(id, side)? {
                if edge.dep.is_build() && !build {
                    continue;
                }
                if !build && self.package(edge.pkg)?.is_proc_macro() {
                    continue;
                }
                if edge.dep.optional
                    && !self
                        .on
                        .get(&(id, side))
                        .is_some_and(|on| on.contains(edge.dep.name_in_toml()))
                {
                    continue;
                }
                if seen.insert((edge.pkg, edge.side)) {
                    stack.push((edge.pkg, edge.side));
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "resolve_tests.rs"]
pub(crate) mod tests;
