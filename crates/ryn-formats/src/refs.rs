//! Finds and changes the references of the files of a book that the app writes again: the
//! attributes `href`, `src`, `poster`, and `epub:textref`, and `data` of `object`, of content
//! documents, SVG files, package files, NCX files, and SMIL files, and `url(...)` and `@import` in CSS
//! files, in `style` elements, and in `style` attributes. Only the start
//! tags with a changed reference are written again; the text of the document keeps its
//! bytes.
//!
//! The merge and the split of `ryn-convert` move files to new paths, and the KEPUB writer
//! of `ryn-kobo` gives a file with a name that is not clean a new name
//! ([`crate::clean_archive_path`], `docs/security.md`, "Files that the app writes from a
//! book"). Both use this one home.

use std::collections::{HashMap, HashSet};

use ryn_parse::{escape, percent};

use crate::{Token, Tokenizer, clean_archive_path, local_name, resolve_href, twin_path};

/// Where a reference points in the new book.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    Keep,
    /// The target has a new full path, with a fragment.
    Moved(String, Option<String>),
    /// The target is not in the new book. A link loses its `href`.
    Gone,
}

/// The function that decides each reference: it gets the full path of the target and
/// its decoded fragment.
pub type Resolve<'a> = &'a mut dyn FnMut(&str, Option<&str>) -> Target;

/// The new paths of the files of a book whose paths are not clean
/// ([`crate::clean_archive_path`]), for a book that the app writes.
#[derive(Debug, Default)]
pub struct Renamed {
    /// The new path of each old path.
    exact: HashMap<String, String>,
    /// The new path of each old path in ASCII lowercase, the first one of a folded path.
    folded: HashMap<String, String>,
}

impl Renamed {
    /// A clean path for each path of `paths` that is not clean, or a twin of it
    /// ([`crate::twin_path`]) if a path of `taken` has it. `taken` holds the paths of the
    /// book in ASCII lowercase, and it gets each new path, so no two files get one path in
    /// any case. The first of two equal paths counts.
    pub fn clean<'a>(
        paths: impl IntoIterator<Item = &'a str>,
        taken: &mut HashSet<String>,
    ) -> Renamed {
        let mut renamed = Renamed::default();
        for path in paths {
            if renamed.exact.contains_key(path) {
                continue;
            }
            let clean = clean_archive_path(path);
            if clean == path {
                continue;
            }
            let new = if taken.contains(&clean.to_ascii_lowercase()) {
                twin_path(&clean, taken)
            } else {
                clean
            };
            taken.insert(new.to_ascii_lowercase());
            renamed
                .folded
                .entry(path.to_ascii_lowercase())
                .or_insert_with(|| new.clone());
            renamed.exact.insert(path.to_owned(), new);
        }
        renamed
    }

    /// True if no path changes.
    pub fn is_empty(&self) -> bool {
        self.exact.is_empty()
    }

    /// The new path of the file at `path`: the path that is renamed exactly, else in
    /// another ASCII case, as a reader finds a file in another case.
    pub fn get(&self, path: &str) -> Option<&String> {
        self.exact
            .get(path)
            .or_else(|| self.folded.get(&path.to_ascii_lowercase()))
    }

    /// The new path of the file at `path` if it is renamed exactly.
    pub fn get_exact(&self, path: &str) -> Option<&String> {
        self.exact.get(path)
    }

    /// Each old path and its new path.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &String)> {
        self.exact.iter()
    }

    /// Where a reference to `path#fragment` points: [`Target::Moved`] for a renamed file,
    /// else [`Target::Keep`]. A function for [`rewrite_markup`] and [`rewrite_css`].
    pub fn target(&self, path: &str, fragment: Option<&str>) -> Target {
        match self.get(path) {
            Some(new) => Target::Moved(new.clone(), fragment.map(str::to_owned)),
            None => Target::Keep,
        }
    }
}

/// The folder of a path inside the archive, with a final `/`, or empty.
pub fn directory(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

/// An href relative to the file `base` as a full path with its decoded fragment.
pub fn full_href(base: &str, href: &str) -> (String, Option<String>) {
    let href = href.trim();
    let fragment = href
        .split_once('#')
        .map(|(_, f)| percent::decode(f))
        .filter(|f| !f.is_empty());
    let path = href.split('#').next().unwrap_or("");
    let full = if path.is_empty() {
        base.to_owned()
    } else {
        resolve_href(directory(base), path)
    };
    (full, fragment)
}

/// A path relative to the folder `from` (empty or ending in `/`), both inside the
/// archive.
pub fn relative(from: &str, to: &str) -> String {
    let from_parts: Vec<&str> = from.split('/').filter(|p| !p.is_empty()).collect();
    let to_parts: Vec<&str> = to.split('/').collect();
    let (to_dirs, to_file) = to_parts.split_at(to_parts.len().saturating_sub(1));
    let common = from_parts
        .iter()
        .zip(to_dirs)
        .take_while(|(a, b)| a == b)
        .count();
    let mut out = String::new();
    for _ in common..from_parts.len() {
        out.push_str("../");
    }
    for d in &to_dirs[common..] {
        out.push_str(d);
        out.push('/');
    }
    out.push_str(to_file.first().copied().unwrap_or(""));
    out
}

fn is_external(href: &str) -> bool {
    let h = href.trim();
    match h.find(':') {
        Some(colon) => {
            let scheme = &h[..colon];
            !scheme.is_empty()
                && !scheme.contains(['/', '#', '?'])
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
        }
        None => false,
    }
}

/// The value of a reference to `path#fragment`, written in the file `from`.
fn href_value(from: &str, path: &str, fragment: Option<&str>) -> String {
    let fragment = fragment.map(|f| format!("#{}", percent::encode_path(f)));
    if path == from
        && let Some(f) = &fragment
    {
        return f.clone();
    }
    format!(
        "{}{}",
        percent::encode_file_path(&relative(directory(from), path)),
        fragment.unwrap_or_default()
    )
}

/// The new value of one reference, or `None` to keep it. `Some(None)` drops it.
fn change(value: &str, old: &str, new: &str, resolve: Resolve<'_>) -> Option<Option<String>> {
    let v = value.trim();
    if v.is_empty() || is_external(v) {
        return None;
    }
    let (path, fragment) = full_href(old, v);
    match resolve(&path, fragment.as_deref()) {
        Target::Keep if old == new => None,
        Target::Keep => {
            // The file moved; a link to its own fragment stays.
            if v.starts_with('#') {
                None
            } else {
                Some(Some(href_value(new, &path, fragment.as_deref())))
            }
        }
        Target::Moved(p, f) => {
            let value = href_value(new, &p, f.as_deref());
            (value != v).then_some(Some(value))
        }
        Target::Gone => Some(None),
    }
}

/// Rewrites the references of an XHTML or SVG document. `old` is the full path that the
/// references are relative to, `new` the full path of the document in the new book.
pub fn rewrite_markup(html: &str, old: &str, new: &str, resolve: Resolve<'_>) -> String {
    let mut out = String::with_capacity(html.len() + 256);
    let mut tokens = Tokenizer::new(html);
    let mut last = 0;
    let mut in_style = false;
    while let Some(token) = tokens.next() {
        let range = tokens.token_range();
        match &token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let local = local_name(name);
                in_style = local == "style" && !self_closing;
                let mut changed = false;
                let mut new_attrs: Vec<(String, String)> = Vec::with_capacity(attrs.len());
                for (n, v) in attrs {
                    let attr = local_name(n);
                    let is_ref = matches!(attr.as_str(), "href" | "src" | "poster" | "textref")
                        || (attr == "data" && local == "object");
                    if is_ref {
                        match change(v, old, new, resolve) {
                            None => new_attrs.push(((*n).to_owned(), v.clone())),
                            Some(Some(value)) => {
                                changed = true;
                                new_attrs.push(((*n).to_owned(), value));
                            }
                            Some(None)
                                if attr == "href" && matches!(local.as_str(), "a" | "area") =>
                            {
                                changed = true;
                            }
                            Some(None) => new_attrs.push(((*n).to_owned(), v.clone())),
                        }
                    } else if attr == "style" && v.to_ascii_lowercase().contains("url(") {
                        let css = rewrite_css(v, old, new, resolve);
                        changed |= css != *v;
                        new_attrs.push(((*n).to_owned(), css));
                    } else {
                        new_attrs.push(((*n).to_owned(), v.clone()));
                    }
                }
                if changed {
                    out.push_str(&html[last..range.start]);
                    out.push_str(&start_tag(name, &new_attrs, *self_closing));
                    last = range.end;
                }
            }
            Token::Raw(raw) if in_style => {
                let css = rewrite_css(raw, old, new, resolve);
                if css != *raw {
                    out.push_str(&html[last..range.start]);
                    out.push_str(&css);
                    last = range.end;
                }
            }
            Token::End { .. } => in_style = false,
            _ => {}
        }
    }
    out.push_str(&html[last..]);
    out
}

/// A start tag of the element `name` with the attributes `attrs`, each value escaped.
pub fn start_tag(name: &str, attrs: &[(String, String)], self_closing: bool) -> String {
    let mut out = String::from("<");
    out.push_str(name);
    for (n, v) in attrs {
        out.push(' ');
        out.push_str(n);
        out.push_str("=\"");
        escape::write_attr(v, &mut out);
        out.push('"');
    }
    out.push_str(if self_closing { "/>" } else { ">" });
    out
}

/// Rewrites `url(...)` and `@import "..."` in CSS.
pub fn rewrite_css(css: &str, old: &str, new: &str, resolve: Resolve<'_>) -> String {
    let bytes = css.as_bytes();
    let lower = css.to_ascii_lowercase();
    let mut out = String::with_capacity(css.len());
    let mut last = 0;
    let mut i = 0;
    while i < bytes.len() {
        // `url(` with an optional quote.
        if lower[i..].starts_with("url(") {
            let mut start = i + 4;
            while start < bytes.len() && bytes[start].is_ascii_whitespace() {
                start += 1;
            }
            let quote = bytes
                .get(start)
                .copied()
                .filter(|b| *b == b'"' || *b == b'\'');
            let value_start = start + usize::from(quote.is_some());
            let end = match quote {
                Some(q) => css[value_start..].find(q as char).map(|e| value_start + e),
                None => css[value_start..].find(')').map(|e| value_start + e),
            };
            let Some(end) = end else { break };
            let value = css[value_start..end].trim_end();
            if let Some(Some(new_value)) = change(value, old, new, resolve) {
                out.push_str(&css[last..value_start]);
                out.push_str(&new_value);
                last = value_start + value.len();
            }
            i = end + 1;
            continue;
        }
        if lower[i..].starts_with("@import") {
            let mut start = i + 7;
            while start < bytes.len() && bytes[start].is_ascii_whitespace() {
                start += 1;
            }
            if let Some(q) = bytes
                .get(start)
                .copied()
                .filter(|b| *b == b'"' || *b == b'\'')
            {
                let value_start = start + 1;
                if let Some(e) = css[value_start..].find(q as char) {
                    let end = value_start + e;
                    let value = &css[value_start..end];
                    if let Some(Some(new_value)) = change(value, old, new, resolve) {
                        out.push_str(&css[last..value_start]);
                        out.push_str(&new_value);
                        last = end;
                    }
                    i = end + 1;
                    continue;
                }
            }
        }
        i += css[i..].chars().next().map_or(1, char::len_utf8);
    }
    out.push_str(&css[last..]);
    out
}

/// The targets that a document or a style sheet refers to: full paths and fragments.
pub fn references(text: &str, full: &str, css: bool) -> Vec<(String, Option<String>)> {
    let mut found = Vec::new();
    let mut record = |path: &str, fragment: Option<&str>| {
        found.push((path.to_owned(), fragment.map(str::to_owned)));
        Target::Keep
    };
    if css {
        rewrite_css(text, full, full, &mut record);
    } else {
        rewrite_markup(text, full, full, &mut record);
    }
    found
}

#[cfg(test)]
#[path = "refs_clean_names_tests.rs"]
mod clean_names_tests;
