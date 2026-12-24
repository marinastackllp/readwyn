use std::collections::{HashMap, HashSet};

use ryn_parse::{escape, percent};

use crate::safe_markup::{css_string, css_url};
use crate::{
    MAX_HREF_SIZE, Token, Tokenizer, clean_archive_path, local_name, resolve_href, twin_path,
};

#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    Keep,
    Moved(String, Option<String>),
    Gone,
}

/// Gets the full path of the target and its decoded fragment.
pub type Resolve<'a> = &'a mut dyn FnMut(&str, Option<&str>) -> Target;

#[derive(Debug, Default)]
pub struct Renamed {
    exact: HashMap<String, String>,
    folded: HashMap<String, String>,
}

impl Renamed {
    /// `taken` holds the paths of the book in ASCII lowercase, and gets each new path.
    pub fn clean<'a>(
        paths: impl IntoIterator<Item = &'a str>,
        taken: &mut HashSet<String>,
    ) -> Renamed {
        let mut renamed = Renamed::default();
        let mut twins = HashMap::new();
        for path in paths {
            if renamed.exact.contains_key(path) {
                continue;
            }
            let clean = clean_archive_path(path);
            if clean == path {
                continue;
            }
            let new = if taken.contains(&clean.to_ascii_lowercase()) {
                twin_path(&clean, taken, &mut twins)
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

    pub fn is_empty(&self) -> bool {
        self.exact.is_empty()
    }

    pub fn get(&self, path: &str) -> Option<&String> {
        self.exact
            .get(path)
            .or_else(|| self.folded.get(&path.to_ascii_lowercase()))
    }

    pub fn get_exact(&self, path: &str) -> Option<&String> {
        self.exact.get(path)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &String)> {
        self.exact.iter()
    }

    pub fn target(&self, path: &str, fragment: Option<&str>) -> Target {
        match self.get(path) {
            Some(new) => Target::Moved(new.clone(), fragment.map(str::to_owned)),
            None => Target::Keep,
        }
    }
}

pub fn directory(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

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

/// Many short references can move to one file with a long path, so the new references of a file add
/// at most this: some paths of the greatest length, and the size of the file again.
fn max_growth(text: &str) -> usize {
    4 * MAX_HREF_SIZE + text.len().min(MAX_GROWING_SIZE)
}

/// 10,000 references of one file can each grow by 100 bytes.
const MAX_GROWING_SIZE: usize = 1024 * 1024;

/// `None` keeps the reference, `Some(None)` drops it. `left` holds the bytes that the new
/// references can still add: the reference over that and each later one keep their values.
fn change(
    value: &str,
    old: &str,
    new: &str,
    resolve: Resolve<'_>,
    left: &mut usize,
) -> Option<Option<String>> {
    let v = value.trim();
    if v.is_empty() || is_external(v) {
        return None;
    }
    let (path, fragment) = full_href(old, v);
    let changed = match resolve(&path, fragment.as_deref()) {
        Target::Gone => return Some(None),
        _ if *left == 0 => return None,
        Target::Keep if old == new || v.starts_with('#') => return None,
        Target::Keep => href_value(new, &path, fragment.as_deref()),
        Target::Moved(p, f) => {
            let value = href_value(new, &p, f.as_deref());
            if value == v {
                return None;
            }
            value
        }
    };
    let rest = left.checked_sub(changed.len().saturating_sub(value.len()));
    *left = rest.unwrap_or(0);
    rest.map(|_| Some(changed))
}

/// `old` is the full path that the references are relative to, `new` the full path of the document
/// in the new book.
pub fn rewrite_markup(html: &str, old: &str, new: &str, resolve: Resolve<'_>) -> String {
    let mut out = String::with_capacity(html.len() + 256);
    let mut left = max_growth(html);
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
                        match change(v, old, new, resolve, &mut left) {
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
                        let css = css_within(v, old, new, resolve, &mut left);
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
                let css = css_within(raw, old, new, resolve, &mut left);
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
    out.shrink_to_fit();
    out
}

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

fn moves(value: &str, old: &str, resolve: Resolve<'_>) -> bool {
    let (path, fragment) = full_href(old, value);
    !is_external(value) && matches!(resolve(&path, fragment.as_deref()), Target::Moved(..))
}

pub fn rewrite_css(css: &str, old: &str, new: &str, resolve: Resolve<'_>) -> String {
    let mut out = css_within(css, old, new, resolve, &mut max_growth(css));
    out.shrink_to_fit();
    out
}

fn css_within(css: &str, old: &str, new: &str, resolve: Resolve<'_>, left: &mut usize) -> String {
    let bytes = css.as_bytes();
    let lower = css.to_ascii_lowercase();
    let mut out = String::with_capacity(css.len());
    let mut last = 0;
    let mut i = 0;
    while i < bytes.len() {
        let value = if lower[i..].starts_with("url(") {
            Some(css_url(css, i + 4))
        } else if lower[i..].starts_with("@import") {
            let rest = &css[i + 7..];
            let string = rest.trim_start_matches(|c: char| c.is_ascii_whitespace());
            string
                .starts_with(['"', '\''])
                .then(|| css_string(css, css.len() - string.len()))
        } else {
            None
        };
        if let Some(value) = value {
            // Some Windows tools write `\` between the folders of a path.
            let raw = &css[value.source.clone()];
            let slashes =
                raw != value.text && !moves(&value.text, old, resolve) && moves(raw, old, resolve);
            let href = if slashes { raw } else { &value.text };
            if let Some(Some(new_value)) = change(href, old, new, resolve, left) {
                out.push_str(&css[last..value.source.start]);
                for c in new_value.chars() {
                    match c {
                        '(' => out.push_str("%28"),
                        ')' => out.push_str("%29"),
                        '\'' => out.push_str("%27"),
                        c => out.push(c),
                    }
                }
                last = value.source.end;
            }
            i = value.end;
            continue;
        }
        i += css[i..].chars().next().map_or(1, char::len_utf8);
    }
    out.push_str(&css[last..]);
    out
}

/// `found` gets the full path and the decoded fragment of each reference. A file can hold millions
/// of them, and each path holds the folder of the file: do not keep the paths.
pub fn references(text: &str, full: &str, css: bool, found: &mut dyn FnMut(&str, Option<&str>)) {
    let mut record = |path: &str, fragment: Option<&str>| {
        found(path, fragment);
        Target::Keep
    };
    if css {
        rewrite_css(text, full, full, &mut record);
    } else {
        rewrite_markup(text, full, full, &mut record);
    }
}

#[cfg(test)]
#[path = "refs_clean_names_tests.rs"]
mod clean_names_tests;
