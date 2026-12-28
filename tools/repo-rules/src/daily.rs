use crate::modules::{self, Package};

pub const ELSEWHERE: [(&str, &str); 11] = [
    (
        "(package(ryn-render3d) & binary(",
        "the macOS tests of tools/repair (the group 3d)",
    ),
    (
        "(package(ryn-render3d) & test(/^wgpu_backend::gpu::/))",
        "the macOS tests of tools/repair (the group 3d)",
    ),
    (
        "binary_id(ryn-scene3d::hand)",
        "the macOS tests of tools/repair (the group 3d)",
    ),
    (
        "(binary_id(ryn-scene3d::realism)",
        "the macOS tests of tools/repair (the group 3d)",
    ),
    (
        "(binary_id(ryn-scene3d::read)",
        "the macOS tests of tools/repair (the group 3d)",
    ),
    (
        "package(ryn-repo-rules)",
        "the quick checks of tools/land, on the host",
    ),
    (
        "test(/through_the_secret_service$/)",
        "the Linux desktop VM, on request: no daily run has a D-Bus session and a keyring",
    ),
    (
        "(package(ryn-speech) & binary(linux))",
        "the VM of the speech checks, on request",
    ),
    (
        "test(a_library_of_60000_books_counts_each_range_in_less_than_100_ms)",
        "the macOS tests of tools/repair (the group core)",
    ),
    (
        "(package(ryn-convert) & test(",
        "the macOS tests of tools/repair (the group convert)",
    ),
    (
        "(package(ryn-pdf-eval)",
        "the macOS tests of tools/repair (the group convert)",
    ),
];

pub fn alternatives(filter: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut part = String::new();
    let mut depth = 0usize;
    let mut regex = false;
    let mut chars = filter.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' if !regex && part.ends_with('(') => regex = true,
            '/' if regex && chars.peek() == Some(&')') => regex = false,
            '(' if !regex => depth += 1,
            ')' if !regex => depth = depth.saturating_sub(1),
            '|' if !regex && depth == 0 => {
                parts.push(part.trim().to_owned());
                part.clear();
                continue;
            }
            _ => {}
        }
        part.push(c);
    }
    parts.push(part.trim().to_owned());
    parts.retain(|p| !p.is_empty());
    parts
}

pub fn left_out(filter: &str) -> Option<Vec<String>> {
    let inner = filter
        .trim()
        .strip_prefix("not")?
        .trim()
        .strip_prefix('(')?
        .strip_suffix(')')?;
    Some(alternatives(inner))
}

pub fn left_out_faults(parts: &[String], elsewhere: &[(&str, &str)]) -> Vec<String> {
    let mut faults = Vec::new();
    for part in parts {
        if !elsewhere.iter().any(|(start, _)| part.starts_with(start)) {
            faults.push(format!(
                "the profile `container` leaves out `{part}`, and no entry of ELSEWHERE says \
                 where it runs"
            ));
        }
    }
    for (start, _) in elsewhere {
        if !parts.iter().any(|p| p.starts_with(start)) {
            faults.push(format!(
                "ELSEWHERE names `{start}`, and the profile `container` leaves out no such part"
            ));
        }
    }
    faults
}

pub fn daily_filter(source: &str) -> Option<String> {
    let start = source.find("macro_rules! daily")?;
    let body = &source[start..];
    let end = body.find("\n}\n")?;
    let mut filter = String::new();
    for line in body[..end].lines() {
        let line = line.trim();
        if let Some(text) = line.strip_prefix('"') {
            filter.push_str(text.strip_suffix("\",").or(text.strip_suffix('"'))?);
        }
    }
    Some(filter)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub binary: String,
    pub path: String,
}

impl Entry {
    pub fn package(&self) -> &str {
        self.binary.split("::").next().unwrap_or_default()
    }

    pub fn name(&self) -> &str {
        self.path.rsplit("::").next().unwrap_or_default()
    }

    fn covers(&self, test: &Entry) -> bool {
        self.binary == test.binary
            && test
                .path
                .strip_prefix(&self.path)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
    }

    pub fn inner(&self, path: &str) -> Entry {
        let path = match self.path.as_str() {
            "" => path.to_owned(),
            outer => format!("{outer}::{path}"),
        };
        Entry {
            binary: self.binary.clone(),
            path,
        }
    }
}

pub fn entry(part: &str) -> Option<Entry> {
    let inner = part.strip_prefix('(')?.strip_suffix(')')?;
    let (binary, test) = inner.split_once(" & ")?;
    let test = test.strip_prefix("test(")?.strip_suffix(')')?;
    let (binary, path) = if let Some(package) = binary.strip_prefix("package(") {
        let (module, path) = test
            .strip_prefix("/^(")?
            .strip_suffix("$/")?
            .split_once("::)?")?;
        (format!("{}::{module}", package.strip_suffix(')')?), path)
    } else {
        let binary = binary.strip_prefix("binary_id(")?.strip_suffix(')')?;
        let path = match test.strip_prefix('=') {
            Some(path) => path,
            None => test.strip_prefix("/^")?.strip_suffix("::/")?,
        };
        (binary.to_owned(), path)
    };
    let name_like = |s: &str| {
        !s.is_empty()
            && s.split("::")
                .all(|n| !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_'))
    };
    (name_like(path) && !binary.is_empty()).then(|| Entry {
        binary,
        path: path.to_owned(),
    })
}

pub fn entry_faults(filter: &str, sources: &dyn Fn(&str) -> Vec<String>) -> Vec<String> {
    let mut faults = Vec::new();
    for part in alternatives(filter) {
        if part == "none()" {
            continue;
        }
        let Some(entry) = entry(&part) else {
            faults.push(format!(
                "`{part}` is not an entry of the daily set: `(binary_id(B) & test(=PATH))` or \
                 `(binary_id(B) & test(/^PATH::/))`"
            ));
            continue;
        };
        let name = entry.name();
        let found = sources(entry.package())
            .iter()
            .any(|text| has_word(text, name));
        if !found {
            faults.push(format!(
                "the daily set names `{}` of {}, and no source of the package {} has `{name}`",
                entry.path,
                entry.binary,
                entry.package()
            ));
        }
    }
    faults
}

/// `ryn-convert` is not in the list: it writes a new file from a book and leaves the book as it is.
pub const USER_DATA: [&str; 10] = [
    "ryn-client",
    "ryn-core",
    "ryn-device",
    "ryn-formats",
    "ryn-kindle",
    "ryn-kobo",
    "ryn-protocol",
    "ryn-server",
    "ryn-store",
    "ryn-sync",
];

pub const USER_DATA_EXCEPTIONS: [(&str, &str); 1] = [(
    "the_panel_of_a_library_of_60000_books_opens_in_less_than_1_s",
    "the time to open a panel of the window over 60,000 books: it reads the library and \
     writes nothing",
)];

pub fn user_data_faults(filter: &str) -> Vec<String> {
    alternatives(filter)
        .iter()
        .filter_map(|part| entry(part))
        .filter(|e| USER_DATA.contains(&e.package()))
        .filter(|e| {
            !USER_DATA_EXCEPTIONS
                .iter()
                .any(|(name, _)| *name == e.name())
        })
        .map(|e| {
            format!(
                "the daily set has `{}` of `{}`, a package of the data of a user: such a test \
                 stays in the gate, or USER_DATA_EXCEPTIONS gives its reason",
                e.path, e.binary
            )
        })
        .collect()
}

pub fn is_test(attribute: &syn::Attribute) -> bool {
    let name = attribute.path().segments.last();
    name.is_some_and(|name| name.ident == "test")
}

const SUPERUSER_WORDS: [&str; 2] = ["geteuid", "superuser"];
const MODE_CALLS: [&str; 2] = ["from_mode", "set_mode"];

type Args = syn::punctuated::Punctuated<syn::Expr, syn::Token![,]>;

pub fn superuser_tests(path: &str, source: &str) -> Vec<String> {
    let marked = SUPERUSER_WORDS
        .iter()
        .chain(&MODE_CALLS)
        .any(|w| source.contains(w));
    if !marked {
        return Vec::new();
    }
    #[derive(Default)]
    struct Modes {
        takes_away: bool,
    }
    impl Modes {
        fn call(&mut self, name: &syn::Ident, args: &Args) {
            if MODE_CALLS.iter().any(|call| name == call) {
                self.takes_away |= args.iter().any(|arg| {
                    matches!(arg, syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Int(mode), .. })
                        if mode.base10_parse::<u32>().is_ok_and(|mode| mode & 0o600 != 0o600))
                });
            }
        }
    }
    impl<'a> syn::visit::Visit<'a> for Modes {
        fn visit_expr_call(&mut self, call: &'a syn::ExprCall) {
            if let syn::Expr::Path(function) = &*call.func
                && let Some(last) = function.path.segments.last()
            {
                self.call(&last.ident, &call.args);
            }
            syn::visit::visit_expr_call(self, call);
        }
        fn visit_expr_method_call(&mut self, call: &'a syn::ExprMethodCall) {
            self.call(&call.method, &call.args);
            syn::visit::visit_expr_method_call(self, call);
        }
    }
    struct Tests<'s> {
        lines: Vec<&'s str>,
        inside: Vec<String>,
        found: Vec<String>,
    }
    impl<'a> syn::visit::Visit<'a> for Tests<'_> {
        fn visit_item_mod(&mut self, module: &'a syn::ItemMod) {
            self.inside.push(module.ident.to_string());
            syn::visit::visit_item_mod(self, module);
            self.inside.pop();
        }
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            if f.attrs.iter().any(is_test) {
                let first = f.sig.fn_token.span.start().line;
                let last = f.block.brace_token.span.close().end().line;
                let body = self.lines[first - 1..last].join("\n");
                let mut modes = Modes::default();
                modes.visit_block(&f.block);
                if modes.takes_away || SUPERUSER_WORDS.iter().any(|w| body.contains(w)) {
                    let mut path = self.inside.clone();
                    path.push(f.sig.ident.to_string());
                    self.found.push(path.join("::"));
                }
            }
            syn::visit::visit_item_fn(self, f);
        }
    }
    let file = syn::parse_file(source).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut tests = Tests {
        lines: source.lines().collect(),
        inside: Vec::new(),
        found: Vec::new(),
    };
    syn::visit::Visit::visit_file(&mut tests, &file);
    tests.found
}

pub fn superuser_faults(parts: &[String], names: &[String]) -> Vec<String> {
    let mut faults = Vec::new();
    for name in names {
        for part in parts.iter().filter(|part| has_word(part, name)) {
            faults.push(format!(
                "the profile `container` leaves out `{name}`, a test that checks whether it \
                 runs as the superuser or takes a permission away (`{part}`): the container \
                 runs it as a normal user"
            ));
        }
    }
    faults
}

pub fn superuser_entries(package: &Package) -> Vec<Entry> {
    let found: Vec<(&String, Vec<String>)> = package
        .files
        .iter()
        .map(|file| (file, superuser_tests(file, &(package.read)(file))))
        .filter(|(_, tests)| !tests.is_empty())
        .collect();
    if found.is_empty() {
        return Vec::new();
    }
    let places = modules::places(package);
    let mut entries = Vec::new();
    for (file, tests) in found {
        let places = places
            .get(file)
            .unwrap_or_else(|| panic!("{file}: no test binary of {} has it", package.name));
        for place in places {
            entries.extend(tests.iter().map(|test| place.inner(test)));
        }
    }
    entries
}

pub fn wrapper_faults(filter: &str, tests: &[Entry]) -> Vec<String> {
    let entries: Vec<Entry> = alternatives(filter)
        .iter()
        .filter_map(|part| entry(part))
        .collect();
    tests
        .iter()
        .filter(|test| !entries.iter().any(|entry| entry.covers(test)))
        .map(|test| {
            format!(
                "`{}` of `{}` checks whether it runs as the superuser or takes a permission \
                 away, and the filter of the wrapper `normal-user` in .config/nextest.toml does \
                 not name it: the container runs it as root",
                test.path, test.binary
            )
        })
        .collect()
}

pub const IGNORE_PLACES: [&str; 10] = [
    "a macOS test group",
    "a child of a test",
    "on request, Windows",
    "on request, the speech checks",
    "on request, the images of the owner",
    "on request, a live service",
    "on request, a measurement in a release build",
    "on request, the tools of the Mac",
    "on request, a browser",
    "on request, the fonts of a change",
];

pub fn ignore_faults(path: &str, source: &str) -> (Vec<String>, Vec<String>) {
    struct Tests<'p> {
        path: &'p str,
        ignored: Vec<String>,
        faults: Vec<String>,
    }
    fn reason(meta: &syn::Meta) -> Option<Option<String>> {
        if !meta.path().is_ident("ignore") {
            return None;
        }
        Some(match meta {
            syn::Meta::NameValue(nv) => match &nv.value {
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(s),
                    ..
                }) => Some(s.value()),
                _ => None,
            },
            _ => None,
        })
    }
    fn on_linux(cond: &syn::Meta) -> bool {
        match cond {
            syn::Meta::Path(p) => p.is_ident("windows"),
            syn::Meta::NameValue(nv) => {
                nv.path.is_ident("target_os")
                    && matches!(&nv.value, syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. })
                        if s.value() == "windows" || s.value() == "macos")
            }
            syn::Meta::List(_) => false,
        }
    }
    impl<'a> syn::visit::Visit<'a> for Tests<'_> {
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            if f.attrs.iter().any(is_test) {
                let name = f.sig.ident.to_string();
                for attr in &f.attrs {
                    let found = if attr.path().is_ident("cfg_attr") {
                        let metas = attr
                            .parse_args_with(
                                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
                            )
                            .unwrap_or_default();
                        let mut metas = metas.iter();
                        let cond = metas.next();
                        match (cond, metas.find_map(reason)) {
                            (Some(cond), Some(_)) if on_linux(cond) => None,
                            (_, found) => found,
                        }
                    } else {
                        reason(&attr.meta)
                    };
                    let Some(found) = found else { continue };
                    self.ignored.push(name.clone());
                    let placed = found.as_deref().is_some_and(|r| {
                        IGNORE_PLACES
                            .iter()
                            .any(|p| r.strip_prefix(p).is_some_and(|rest| rest.starts_with(": ")))
                    });
                    if !placed {
                        self.faults.push(format!(
                            "{}: the test `{name}` is ignored with the reason {found:?}: the \
                             reason starts with a place of IGNORE_PLACES and a colon",
                            self.path
                        ));
                    }
                }
            }
            syn::visit::visit_item_fn(self, f);
        }
    }
    let file = syn::parse_file(source).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut tests = Tests {
        path,
        ignored: Vec::new(),
        faults: Vec::new(),
    };
    syn::visit::Visit::visit_file(&mut tests, &file);
    (tests.ignored, tests.faults)
}

fn has_word(text: &str, word: &str) -> bool {
    let inside = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        !before.is_some_and(inside) && !after.is_some_and(inside)
    })
}

#[cfg(test)]
#[path = "daily_tests.rs"]
mod tests;
