//! The graph of the crates of one build of a package, for one target on one host, from the
//! output of `cargo metadata`. `crates.rs` uses it for the page `/acknowledgements/`
//! (`docs/website/site.md`, "Acknowledgements").
//!
//! Stable `cargo tree` cannot choose the host: a build script and a proc macro run on the host
//! that runs the command. This module gives the graph of another host. It follows the rules of
//! the feature resolver of Cargo (resolver 2):
//!
//! - The features come from the root with its default features. A package has one set of
//!   features for the target and another one for the host. A build dependency and a proc
//!   macro are on the host, and each dependency of a package on the host is on the host.
//! - A dependency with a platform (`[target.'cfg(…)'.dependencies]`) counts if the platform
//!   matches: the target for a normal dependency of a package on the target, the host for a
//!   build dependency and for each dependency of a package on the host.
//! - An optional dependency counts if a feature turns it on: `dep:name`, `name/feature`, or
//!   the feature `name` that Cargo makes for it. `name?/feature` turns on a feature of the
//!   dependency only if another feature turns the dependency on.
//! - The dev dependencies are left out.
//!
//! The package of each dependency comes from `resolve` of `cargo metadata`, which has the
//! dependencies of every platform and of the features of the whole workspace: this module
//! takes only the edges from it, not the features. The platforms come from
//! `rustc --print cfg --target TRIPLE`, as in Cargo. `RUSTFLAGS` is left out, so each
//! system that runs the command gets the same graph.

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

/// A dependency as the manifest of its package declares it.
#[derive(Deserialize)]
pub struct Dependency {
    pub name: String,
    /// `None` for a normal dependency, else `build` or `dev`.
    pub kind: Option<String>,
    pub rename: Option<String>,
    #[serde(default)]
    pub optional: bool,
    #[serde(default = "yes")]
    pub uses_default_features: bool,
    #[serde(default)]
    pub features: Vec<String>,
    /// The platform: a target triple or `cfg(…)`.
    pub target: Option<String>,
}

fn yes() -> bool {
    true
}

impl Dependency {
    /// The name that the features of the package use for the dependency.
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

/// A platform: a target triple and the `cfg` values of `rustc --print cfg --target TRIPLE`.
pub struct Platform {
    triple: String,
    cfg: HashSet<(String, Option<String>)>,
}

impl Platform {
    /// `print` is the output of `rustc --print cfg`: one `name` or `name="value"` on a line.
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

    /// Whether the platform of a dependency, a triple or `cfg(…)`, matches.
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

    /// One predicate of a `cfg` expression from `tokens[*at..]`: `all(…)`, `any(…)`,
    /// `not(…)`, `name`, or `name = "value"`.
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

/// The side of a build that a package is built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Side {
    Target,
    Host,
}

/// The ids of the packages of a build of the root.
#[derive(Debug, Default, PartialEq)]
pub struct Graph {
    /// The packages that the root links on the target: the normal dependencies, without the
    /// proc macros.
    pub linked: BTreeSet<String>,
    /// The packages that the build needs: the normal and the build dependencies with the
    /// proc macros and all that they need. It includes `linked`.
    pub built: BTreeSet<String>,
}

/// One edge from a package: the declaration, the package that it resolves to, and the side of
/// that package.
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
    /// The optional dependencies that a feature turned on, by their name in the manifest.
    on: HashMap<(&'a str, Side), BTreeSet<String>>,
    /// The features of `name?/feature` that wait until the dependency `name` is on.
    waiting: HashMap<(&'a str, Side, String), BTreeSet<String>>,
    done: HashSet<(&'a str, Side)>,
}

/// The graph of a build of the workspace member `root` with its default features, for the
/// platform `target` on the platform `host`.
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

    /// The edges of a package on a side whose platform matches, without the dev
    /// dependencies. A declaration whose package is not in the resolve gives no edge: no
    /// feature of the workspace turns it on.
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

    /// The features that a declaration asks of its package: its list, and `default` if it
    /// keeps the default features and the package has them.
    fn asked(&self, edge: &Edge) -> Result<Vec<String>, String> {
        let mut features = edge.dep.features.clone();
        if edge.dep.uses_default_features
            && self.package(edge.pkg)?.features.contains_key("default")
        {
            features.push("default".into());
        }
        Ok(features)
    }

    /// Turns on `features` of a package, and the first time, its dependencies that are not
    /// optional.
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

    /// One value of a feature list: `dep:name`, `name/feature`, `name?/feature`, or a feature.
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

    /// Turns on the optional dependency `name`, and the features that waited for it.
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

    /// `name/feature` (`weak` false) or `name?/feature` (`weak` true).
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

    /// The packages that a walk from the root reaches over the normal edges, and with `build`
    /// also over the build edges and into the proc macros. An optional dependency counts if a
    /// feature turned it on.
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
