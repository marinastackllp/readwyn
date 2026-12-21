//! The rule of the two sets of tests (`docs/process.md`, "Landing on main"): each test of
//! the workspace runs in the gate or each day. The step `nextest` of the gate runs the tests
//! of the profile `container` of `.config/nextest.toml` without the daily set, and the
//! detector `gate` of `tools/repair` runs the daily set (`tools/land-tool/src/daily.rs`).
//! Each test that the profile `container` leaves out runs in another place each day, or on
//! request ([`ELSEWHERE`]).

/// The places of the tests that the profile `container` leaves out: the start of the text of
/// each part of its filter, and where those tests run.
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

/// The parts of a filter of nextest at its top level: the texts between the `|` outside
/// parentheses and outside a `(/regular expression/)`, trimmed.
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

/// The parts of the filter `not ( ... )` of the profile `container`: the tests that it
/// leaves out. `None` if the filter has another form.
pub fn left_out(filter: &str) -> Option<Vec<String>> {
    let inner = filter
        .trim()
        .strip_prefix("not")?
        .trim()
        .strip_prefix('(')?
        .strip_suffix(')')?;
    Some(alternatives(inner))
}

/// The faults of the parts of the filter of the profile `container`: a part that no entry of
/// `elsewhere` names, and an entry of `elsewhere` that names no part.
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

/// The filter of the daily set in the text of `tools/land-tool/src/daily.rs`: the string
/// literals of the macro `daily!`, one after the other.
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

/// One entry of the daily set: `binary_id(BINARY) & test(=PATH)` names one test, and
/// `binary_id(BINARY) & test(/^PATH::/)` the tests of one module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub binary: String,
    pub path: String,
}

impl Entry {
    /// The package of the binary: the part of its id before `::`.
    pub fn package(&self) -> &str {
        self.binary.split("::").next().unwrap_or_default()
    }

    /// The last name of the path: the function of the test, or the module.
    pub fn name(&self) -> &str {
        self.path.rsplit("::").next().unwrap_or_default()
    }
}

/// The entry of the part `part` of the daily set, or `None` if it has another form.
pub fn entry(part: &str) -> Option<Entry> {
    let inner = part.strip_prefix('(')?.strip_suffix(')')?;
    let (binary, test) = inner.split_once(" & ")?;
    let binary = binary.strip_prefix("binary_id(")?.strip_suffix(')')?;
    let test = test.strip_prefix("test(")?.strip_suffix(')')?;
    let path = match test.strip_prefix('=') {
        Some(path) => path,
        None => test.strip_prefix("/^")?.strip_suffix("::/")?,
    };
    let name_like = |s: &str| {
        !s.is_empty()
            && s.split("::")
                .all(|n| !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_'))
    };
    (name_like(path) && !binary.is_empty()).then(|| Entry {
        binary: binary.to_owned(),
        path: path.to_owned(),
    })
}

/// The faults of the daily set `filter`: a part that is not an entry, and an entry whose
/// last name is not a word of the sources of its package (`sources` gives the texts of the
/// `.rs` files of a package). `none()` is the empty set.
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

/// The packages whose tests guard the data of a user: the stores, the sync, the writes to an
/// e-reader, the formats of the books and their notes, and the protocol. A test of these
/// packages stays in the gate, whatever its time (`docs/process.md`, "The gate and the daily
/// set"). `ryn-convert` is not one: it writes a new file from a book and leaves the book as
/// it is.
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

/// The tests of [`USER_DATA`] in the daily set, each with its reason: the name of the test,
/// and why it guards no data of a user.
pub const USER_DATA_EXCEPTIONS: [(&str, &str); 1] = [(
    "the_panel_of_a_library_of_60000_books_opens_in_less_than_1_s",
    "the time to open a panel of the window over 60,000 books: it reads the library and \
     writes nothing",
)];

/// The faults of the daily set `filter` for the rule of the data of a user: an entry of a
/// package of [`USER_DATA`] whose name is not in [`USER_DATA_EXCEPTIONS`].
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

/// The words in the body of a test that checks whether it runs as the superuser: the call
/// `libc::geteuid`, and the skip "the test runs as the superuser" of `ryn_test_rules::skip`
/// or a helper `superuser()`.
pub const SUPERUSER_WORDS: [&str; 2] = ["geteuid", "superuser"];

/// The names of the tests of a source file (the functions with the attribute `test`) whose
/// body holds a word of [`SUPERUSER_WORDS`]. Panics with the path if the file does not parse.
pub fn superuser_tests(path: &str, source: &str) -> Vec<String> {
    struct Tests<'s> {
        lines: Vec<&'s str>,
        found: Vec<String>,
    }
    impl<'a> syn::visit::Visit<'a> for Tests<'_> {
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            if f.attrs.iter().any(|a| a.path().is_ident("test")) {
                let first = f.sig.fn_token.span.start().line;
                let last = f.block.brace_token.span.close().end().line;
                let body = self.lines[first - 1..last].join("\n");
                if SUPERUSER_WORDS.iter().any(|w| body.contains(w)) {
                    self.found.push(f.sig.ident.to_string());
                }
            }
            syn::visit::visit_item_fn(self, f);
        }
    }
    let file = syn::parse_file(source).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut tests = Tests {
        lines: source.lines().collect(),
        found: Vec::new(),
    };
    syn::visit::Visit::visit_file(&mut tests, &file);
    tests.found
}

/// The faults of the parts of the filter of the profile `container` (`parts`) for the tests
/// that check whether they run as the superuser (`names`): a part that names such a test.
/// Such a test checks less as root, so the profile `container` starts it as a normal user
/// (the wrapper `normal-user`), and no part leaves it out. A test that skips in each run of its set is in neither
/// set.
pub fn superuser_faults(parts: &[String], names: &[String]) -> Vec<String> {
    let mut faults = Vec::new();
    for name in names {
        for part in parts.iter().filter(|part| has_word(part, name)) {
            faults.push(format!(
                "the profile `container` leaves out `{name}`, a test that checks whether it \
                 runs as the superuser (`{part}`): the container runs it as a normal user"
            ));
        }
    }
    faults
}

/// The faults of the filter of the wrapper `normal-user` of the profile `container`
/// (`filter`) for the tests that check whether they run as the superuser (`names`): a test
/// that the filter does not name runs as root, and checks less.
pub fn wrapper_faults(filter: &str, names: &[String]) -> Vec<String> {
    names
        .iter()
        .filter(|name| !has_word(filter, name))
        .map(|name| {
            format!(
                "`{name}` checks whether it runs as the superuser, and the filter of the \
                 wrapper `normal-user` in .config/nextest.toml does not name it: the container \
                 runs it as root"
            )
        })
        .collect()
}

/// The places of a test with `#[ignore]`: its reason starts with one of them and a colon
/// (`#[ignore = "on request, a live service: sends requests to Goodreads"]`). An ignored
/// test runs in no set of the gate, so its reason says where it runs. `docs/process.md`,
/// "The gate and the daily set", gives the decision of the owner on the places "on request".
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

/// The ignored tests of a source file and their faults: each `#[test]` function with
/// `#[ignore]`, or with `ignore` in a `cfg_attr` whose condition is not `windows`,
/// `target_os = "windows"`, or `target_os = "macos"` (with these, Linux runs the test in the
/// gate or in the daily set). Its reason must start with a place of [`IGNORE_PLACES`] and a
/// colon. Gives the names of the ignored tests and the faults. Panics with the path if the
/// file does not parse.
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
            if f.attrs.iter().any(|a| a.path().is_ident("test")) {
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

/// True if `text` has `word` with no letter, digit, or `_` on either side.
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
