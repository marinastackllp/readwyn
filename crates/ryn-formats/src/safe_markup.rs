//! The rules for the book files that the app writes from a book. Every other byte stays, and so
//! does the canonical text (`ChapterText`).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use ryn_parse::{entities, escape, percent};

use crate::markup::{Token, Tokenizer, declaration_parts, local_name};

/// The void elements of the canonical-text rules (`booktext.rs`).
const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrlUse {
    Link,
    Resource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Keep,
    Unwrap,
    Remove,
}

/// Only images that run no code, so no SVG image.
const DATA_TYPES: [&str; 12] = [
    "image/png",
    "image/jpeg",
    "image/jpg",
    "image/gif",
    "image/webp",
    "image/bmp",
    "font/",
    "application/font-",
    "application/x-font-",
    "application/vnd.ms-opentype",
    "audio/",
    "video/",
];

const DROPPED: [&str; 6] = [
    "action",
    "formaction",
    "ping",
    "srcset",
    "imagesrcset",
    "srcdoc",
];

const URL_VALUES: [&str; 15] = [
    "fill",
    "stroke",
    "filter",
    "clip-path",
    "mask",
    "marker",
    "marker-start",
    "marker-mid",
    "marker-end",
    "cursor",
    "color-profile",
    "to",
    "from",
    "by",
    "values",
];

fn folder_of(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

/// As a browser reads it.
fn normalized(url: &str) -> String {
    let joined: String = url
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    joined.trim_matches(|c: char| c <= ' ').replace('\\', "/")
}

fn scheme(url: &str) -> Option<String> {
    let colon = url.find(':')?;
    let name = &url[..colon];
    let mut chars = name.chars();
    let first = chars.next()?;
    (first.is_ascii_alphabetic()
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')))
    .then(|| name.to_ascii_lowercase())
}

fn safe_data(url: &str) -> bool {
    let rest = url.get(5..).unwrap_or_default();
    let end = rest.find([';', ',']).unwrap_or(rest.len());
    let media = rest[..end].trim().to_ascii_lowercase();
    DATA_TYPES.iter().any(|t| media.starts_with(t))
}

fn stays_inside(folder: &str, url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or_default();
    let path = percent::decode(path).replace('\\', "/");
    if path.starts_with('/') {
        return false;
    }
    let mut depth = folder.split('/').filter(|s| !s.is_empty()).count();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => match depth.checked_sub(1) {
                Some(up) => depth = up,
                None => return false,
            },
            _ => depth += 1,
        }
    }
    true
}

/// A character reference that is still in the URL is unsafe before the first `/`, `?`, or `#`:
/// another parser can read a scheme there, for example in `javascript&colon;` or `javascript&#58`.
pub fn safe_url(url: &str, folder: Option<&str>, kind: UrlUse) -> bool {
    let url = normalized(url);
    // The `#` of `&#` starts a character reference, not a fragment.
    let bytes = url.as_bytes();
    let head_end = bytes
        .iter()
        .enumerate()
        .position(|(i, &b)| {
            matches!(b, b'/' | b'?') || (b == b'#' && (i == 0 || bytes[i - 1] != b'&'))
        })
        .unwrap_or(url.len());
    let head = url[..head_end].to_ascii_lowercase();
    if ["&#", "&colon", "&tab", "&newline"]
        .iter()
        .any(|r| head.contains(r))
    {
        return false;
    }
    if let Some(scheme) = scheme(&url) {
        return match kind {
            UrlUse::Link => matches!(scheme.as_str(), "http" | "https" | "mailto"),
            UrlUse::Resource => scheme == "data" && safe_data(&url),
        };
    }
    if url.starts_with('/') {
        return false;
    }
    folder.is_none_or(|folder| stays_inside(folder, &url))
}

fn names_a_script(value: &str) -> bool {
    matches!(
        scheme(&normalized(value)).as_deref(),
        Some("javascript" | "vbscript" | "livescript")
    )
}

/// An animation of SVG that sets an `href` can make a link of a script.
pub fn element_action<'a>(
    name: &str,
    attrs: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Action {
    match name.to_ascii_lowercase().as_str() {
        "script" | "handler" | "listener" => Action::Remove,
        "form" | "input" | "iframe" | "frame" | "frameset" | "object" | "embed" | "applet"
        | "param" | "base" | "portal" | "fencedframe" => Action::Unwrap,
        "meta" => {
            let http = attrs.into_iter().any(|(n, v)| {
                local_name(n) == "http-equiv" && !v.trim().eq_ignore_ascii_case("content-type")
            });
            if http { Action::Unwrap } else { Action::Keep }
        }
        "set" | "animate" | "animatemotion" | "animatetransform" | "animatecolor" => {
            let link = attrs
                .into_iter()
                .any(|(n, v)| local_name(n) == "attributename" && local_name(v.trim()) == "href");
            if link { Action::Remove } else { Action::Keep }
        }
        _ => Action::Keep,
    }
}

fn is_attribute_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_alphabetic() || matches!(c, '_' | ':'))
        && chars.all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
}

pub fn clean_attribute<'v>(
    element: &str,
    name: &str,
    value: &'v str,
    folder: Option<&str>,
) -> Option<Cow<'v, str>> {
    if !is_attribute_name(name) {
        return None;
    }
    let local = local_name(name);
    if local.starts_with("on")
        || name.eq_ignore_ascii_case("xml:base")
        || DROPPED.contains(&local.as_str())
    {
        return None;
    }
    if local == "style" {
        let css = clean_declarations(value, folder);
        return (!css.trim().is_empty()).then_some(css);
    }
    let kind = match local.as_str() {
        "href" if matches!(element, "a" | "area") => Some(UrlUse::Link),
        "cite" | "longdesc" => Some(UrlUse::Link),
        "href" | "src" | "poster" | "background" | "data" | "codebase" | "classid" | "archive"
        | "lowsrc" | "dynsrc" | "manifest" | "icon" | "profile" | "usemap" => {
            Some(UrlUse::Resource)
        }
        _ => None,
    };
    let safe = match kind {
        Some(kind) => safe_url(value, folder, kind),
        None if URL_VALUES.contains(&local.as_str()) => {
            !names_a_script(value) && matches!(clean_css_in(value, folder), Cow::Borrowed(_))
        }
        None => !names_a_script(value),
    };
    safe.then_some(Cow::Borrowed(value))
}

fn split_declarations(css: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut depth = 0usize;
    let mut quote: Option<char> = None;
    for (i, c) in css.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => depth = depth.saturating_sub(1),
            (None, ';') if depth == 0 => {
                parts.push(&css[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&css[start..]);
    parts
}

pub fn safe_declaration(declaration: &str, folder: Option<&str>) -> bool {
    let lower = declaration.to_ascii_lowercase();
    let property = lower.split(':').next().unwrap_or_default().trim();
    !matches!(property, "behavior" | "-moz-binding")
        && !lower.contains("expression(")
        && matches!(clean_css_in(declaration, folder), Cow::Borrowed(_))
}

pub fn clean_declarations<'a>(css: &'a str, folder: Option<&str>) -> Cow<'a, str> {
    let parts = split_declarations(css);
    if parts.iter().all(|d| safe_declaration(d, folder)) {
        return Cow::Borrowed(css);
    }
    let kept: Vec<&str> = parts
        .into_iter()
        .filter(|d| safe_declaration(d, folder))
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .collect();
    Cow::Owned(kept.join("; "))
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || matches!(b, b'-' | b'_' | b'\\') || b >= 0x80
}

fn escape_at(
    chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
    text_len: usize,
) -> Option<(char, usize)> {
    let mut hex = String::new();
    let mut end = 0;
    while hex.len() < 6 {
        match chars.peek() {
            Some(&(at, h)) if h.is_ascii_hexdigit() => {
                hex.push(h);
                end = at + 1;
                chars.next();
            }
            _ => break,
        }
    }
    if hex.is_empty() {
        let (at, c) = chars.next()?;
        if c == '\n' {
            return None;
        }
        return Some((c, at + c.len_utf8()));
    }
    if let Some(&(at, w)) = chars.peek()
        && w.is_ascii_whitespace()
    {
        end = at + 1;
        chars.next();
    }
    let c = u32::from_str_radix(&hex, 16)
        .ok()
        .and_then(char::from_u32)
        .unwrap_or('\u{FFFD}');
    Some((c, end.min(text_len)))
}

fn ident(css: &str, start: usize) -> (String, usize) {
    let text = css.get(start..).unwrap_or_default();
    let mut name = String::new();
    let mut end = 0;
    let mut chars = text.char_indices().peekable();
    while let Some(&(at, c)) = chars.peek() {
        if c == '\\' {
            chars.next();
            match escape_at(&mut chars, text.len()) {
                Some((decoded, after)) => {
                    name.push(decoded);
                    end = after;
                }
                None => break,
            }
        } else if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') || !c.is_ascii() {
            name.push(c);
            end = at + c.len_utf8();
            chars.next();
        } else {
            break;
        }
    }
    (name, start + end)
}

fn unescaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        if c == '\\' {
            if let Some((decoded, _)) = escape_at(&mut chars, text.len()) {
                out.push(decoded);
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn string_end(bytes: &[u8], open: usize) -> usize {
    let quote = bytes[open];
    let mut i = open + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'\n' => return i,
            b if b == quote => return i + 1,
            _ => i += 1,
        }
    }
    bytes.len()
}

fn string_value(css: &str, open: usize, end: usize) -> String {
    let bytes = css.as_bytes();
    let inner_end = if end > open + 1 && bytes.get(end - 1) == Some(&bytes[open]) {
        end - 1
    } else {
        end
    };
    unescaped(css.get(open + 1..inner_end).unwrap_or_default())
}

fn function_end(bytes: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'"' | b'\'' => {
                i = string_end(bytes, i);
                continue;
            }
            b'\\' => i += 1,
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    bytes.len()
}

fn url_value(css: &str, open: usize, close: usize) -> String {
    let bytes = css.as_bytes();
    let mut start = open + 1;
    while start < close && bytes[start].is_ascii_whitespace() {
        start += 1;
    }
    if matches!(bytes.get(start), Some(b'"' | b'\'')) {
        let end = string_end(bytes, start).min(close);
        return string_value(css, start, end);
    }
    let end = if bytes.get(close.wrapping_sub(1)) == Some(&b')') {
        close - 1
    } else {
        close
    };
    unescaped(css.get(start..end).unwrap_or_default().trim_end())
}

fn strings_in(css: &str, from: usize, to: usize) -> Vec<String> {
    let bytes = css.as_bytes();
    let mut out = Vec::new();
    let mut i = from;
    while i < to {
        if matches!(bytes[i], b'"' | b'\'') {
            let end = string_end(bytes, i);
            out.push(string_value(css, i, end));
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

fn clean_css_in<'a>(css: &'a str, folder: Option<&str>) -> Cow<'a, str> {
    let bytes = css.as_bytes();
    let unsafe_url = |url: &str| !safe_url(url, folder, UrlUse::Resource);
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                i = css
                    .get(i + 2..)
                    .and_then(|rest| rest.find("*/"))
                    .map_or(bytes.len(), |e| i + 2 + e + 2);
            }
            b'"' | b'\'' => i = string_end(bytes, i),
            b'@' => {
                let (name, end) = ident(css, i + 1);
                let mut next = end;
                while next < bytes.len() && bytes[next].is_ascii_whitespace() {
                    next += 1;
                }
                if name.eq_ignore_ascii_case("import")
                    && matches!(bytes.get(next), Some(b'"' | b'\''))
                {
                    let close = string_end(bytes, next);
                    if unsafe_url(&string_value(css, next, close)) {
                        cuts.push((i, close));
                    }
                    i = close;
                } else {
                    i = end.max(i + 1);
                }
            }
            b if is_ident_start(b) => {
                let (name, end) = ident(css, i);
                if end > i && bytes.get(end) == Some(&b'(') {
                    let close = function_end(bytes, end);
                    let lower = name.to_ascii_lowercase();
                    let unsafe_call = if lower == "url" {
                        Some(unsafe_url(&url_value(css, end, close)))
                    } else if lower == "image"
                        || lower.ends_with("image-set")
                        || lower.ends_with("cross-fade")
                    {
                        Some(strings_in(css, end, close).iter().any(|s| unsafe_url(s)))
                    } else {
                        None
                    };
                    match unsafe_call {
                        Some(true) => {
                            cuts.push((i, close));
                            i = close;
                        }
                        Some(false) if lower == "url" => i = close,
                        _ => i = end + 1,
                    }
                } else {
                    // A `\` before a line break or the end reads no identifier.
                    i = end.max(i + 1);
                    while i < bytes.len() && !css.is_char_boundary(i) {
                        i += 1;
                    }
                }
            }
            _ => i += 1,
        }
    }
    if cuts.is_empty() {
        return Cow::Borrowed(css);
    }
    let mut out = String::with_capacity(css.len());
    let mut last = 0;
    for (from, to) in cuts {
        let from = from.max(last);
        if let Some(kept) = css.get(last..from) {
            out.push_str(kept);
        }
        last = to.max(last);
    }
    out.push_str(css.get(last..).unwrap_or_default());
    Cow::Owned(out)
}

pub fn clean_css<'a>(css: &'a str, path: &str) -> Cow<'a, str> {
    clean_css_in(css, Some(folder_of(path)))
}

struct Open {
    name: String,
    unwrapped: bool,
}

fn start_tag(name: &str, attrs: &[(&str, Cow<'_, str>)], self_closing: bool, out: &mut String) {
    out.push('<');
    out.push_str(name);
    for (n, v) in attrs {
        out.push(' ');
        out.push_str(n);
        out.push_str("=\"");
        escape::write_attr(v, out);
        out.push('"');
    }
    out.push_str(if self_closing { "/>" } else { ">" });
}

/// An HTML parser ends a comment early at `<!-->` or `--!>`.
fn safe_comment(comment: &str) -> bool {
    comment
        .strip_prefix("<!--")
        .and_then(|rest| rest.strip_suffix("-->"))
        .is_some_and(|body| !body.contains(['<', '>']) && !body.contains("--!"))
}

/// A `DOCTYPE` loses its internal subset: its entities could hold markup.
fn clean_gap(gap: &str, out: &mut String) {
    let mut rest = gap;
    while !rest.is_empty() {
        let end = if rest.starts_with("<!--") {
            let end = rest
                .get(4..)
                .and_then(|r| r.find("-->"))
                .map_or(rest.len(), |e| 4 + e + 3);
            if safe_comment(&rest[..end]) {
                out.push_str(&rest[..end]);
            }
            end
        } else if rest.starts_with("<!") {
            let (end, subset) = declaration_parts(rest);
            let declaration = rest.get(..end).unwrap_or(rest);
            let doctype = declaration
                .get(..9)
                .is_some_and(|d| d.eq_ignore_ascii_case("<!doctype"));
            if doctype {
                match subset {
                    Some(subset) => {
                        out.push_str(declaration[..subset].trim_end());
                        out.push('>');
                    }
                    None => out.push_str(declaration),
                }
            }
            end
        } else if rest.starts_with("<?") {
            let end = rest
                .get(2..)
                .and_then(|r| r.find("?>"))
                .map_or(rest.len(), |e| 2 + e + 2);
            let instruction = &rest[..end];
            let declaration = instruction.strip_prefix("<?xml").is_some_and(|after| {
                after.starts_with(|c: char| c.is_ascii_whitespace() || c == '?')
            });
            if declaration {
                out.push_str(instruction);
            }
            end
        } else if rest.starts_with("</") {
            let end = rest.find('>').map_or(rest.len(), |e| e + 1);
            out.push_str(&rest[..end]);
            end
        } else {
            rest.len()
        };
        rest = rest.get(end..).unwrap_or_default();
    }
}

/// An HTML parser ends a CDATA section at its first `>`, so a section that holds `<` becomes
/// escaped text.
pub fn clean_document(src: &str, path: &str) -> String {
    let folder = folder_of(path);
    let mut out = String::with_capacity(src.len());
    let mut tokens = Tokenizer::new(src);
    let mut copied = 0usize;
    let mut stack: Vec<Open> = Vec::new();
    // The count for each name, so that an end tag of a name that is not open does not search the
    // whole stack.
    let mut open: HashMap<String, usize> = HashMap::new();
    let mut removing: Option<usize> = None;
    while let Some(token) = tokens.next() {
        let range = tokens.token_range();
        if removing.is_none() {
            clean_gap(src.get(copied..range.start).unwrap_or_default(), &mut out);
        }
        copied = range.end;
        let raw = src.get(range).unwrap_or_default();
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let local = local_name(name);
                let void = self_closing || VOID.contains(&local.as_str());
                let action = if removing.is_some() {
                    Action::Remove
                } else {
                    element_action(&local, attrs.iter().map(|(n, v)| (*n, v.as_str())))
                };
                if !void {
                    if action == Action::Remove && removing.is_none() {
                        removing = Some(stack.len());
                    }
                    *open.entry(local.clone()).or_default() += 1;
                    stack.push(Open {
                        name: local.clone(),
                        unwrapped: action == Action::Unwrap,
                    });
                }
                if action != Action::Keep {
                    continue;
                }
                let mut changed = false;
                let mut kept: Vec<(&str, Cow<'_, str>)> = Vec::with_capacity(attrs.len());
                for (n, v) in &attrs {
                    match clean_attribute(&local, n, v, Some(folder)) {
                        Some(value) => {
                            changed |= matches!(value, Cow::Owned(_));
                            kept.push((*n, value));
                        }
                        None => changed = true,
                    }
                }
                let had_href = attrs.iter().any(|(n, _)| local_name(n) == "href");
                let has_href = kept.iter().any(|(n, _)| local_name(n) == "href");
                if local == "link" && had_href && !has_href {
                    continue;
                }
                if changed {
                    start_tag(name, &kept, self_closing, &mut out);
                } else {
                    out.push_str(raw);
                }
            }
            Token::End { name } => {
                let local = local_name(name);
                if open.get(&local).is_none_or(|&count| count == 0) {
                    if removing.is_none() {
                        out.push_str(raw);
                    }
                    continue;
                }
                let Some(at) = stack.iter().rposition(|o| o.name == local) else {
                    continue;
                };
                let unwrapped = stack[at].unwrapped;
                for closed in stack.drain(at..) {
                    if let Some(count) = open.get_mut(&closed.name) {
                        *count = count.saturating_sub(1);
                    }
                }
                match removing {
                    Some(r) if at > r => continue,
                    Some(r) => {
                        removing = None;
                        if at == r {
                            continue;
                        }
                    }
                    None => {}
                }
                if !unwrapped {
                    out.push_str(raw);
                }
            }
            Token::Text(text) => {
                if removing.is_some() {
                    continue;
                }
                let in_style = stack.last().is_some_and(|o| o.name == "style");
                let cleaned = if in_style {
                    clean_css_in(&text, Some(folder))
                } else {
                    Cow::Borrowed(text.as_str())
                };
                let cdata_with_markup = raw.starts_with("<![CDATA[") && text.contains('<');
                if matches!(cleaned, Cow::Owned(_)) || cdata_with_markup {
                    escape::write_text(&cleaned, &mut out);
                } else {
                    out.push_str(raw);
                }
            }
            Token::Raw(content) => {
                if removing.is_some() {
                    continue;
                }
                // An XML parser decodes the references of a `style` element, an HTML parser does
                // not: both readings must be safe.
                let decoded = entities::decode(content);
                let raw_safe = matches!(clean_css_in(content, Some(folder)), Cow::Borrowed(_));
                let decoded_safe = matches!(clean_css_in(&decoded, Some(folder)), Cow::Borrowed(_));
                if raw_safe && decoded_safe {
                    out.push_str(content);
                } else {
                    let cleaned = clean_css_in(&decoded, Some(folder));
                    for c in cleaned.chars() {
                        match c {
                            '&' => out.push_str("&amp;"),
                            '<' => out.push_str("&lt;"),
                            c => out.push(c),
                        }
                    }
                }
            }
        }
    }
    if removing.is_none() {
        clean_gap(src.get(copied..).unwrap_or_default(), &mut out);
    }
    out
}

const PACKAGE_REFERENCES: [&str; 3] = ["item", "reference", "link"];

fn names_a_book_file(attrs: &[(&str, String)], folder: &str) -> bool {
    attrs
        .iter()
        .any(|(n, v)| local_name(n) == "href" && safe_url(v, Some(folder), UrlUse::Resource))
}

fn attribute_value<'v>(attrs: &'v [(&str, String)], name: &str) -> Option<&'v str> {
    attrs
        .iter()
        .find(|(n, _)| local_name(n) == name)
        .map(|(_, v)| v.trim())
}

pub fn clean_package(src: &str, path: &str) -> String {
    let folder = folder_of(path);
    let mut gone: HashSet<String> = HashSet::new();
    for token in Tokenizer::new(src) {
        if let Token::Start { name, attrs, .. } = token
            && local_name(name) == "item"
            && !names_a_book_file(&attrs, folder)
            && let Some(id) = attribute_value(&attrs, "id")
        {
            gone.insert(id.to_owned());
        }
    }
    let mut out = String::with_capacity(src.len());
    let mut tokens = Tokenizer::new(src);
    let mut copied = 0usize;
    let mut skipping: Option<String> = None;
    while let Some(token) = tokens.next() {
        let range = tokens.token_range();
        if skipping.is_none() {
            out.push_str(src.get(copied..range.start).unwrap_or_default());
        }
        copied = range.end;
        let raw = src.get(range).unwrap_or_default();
        if let Some(open) = &skipping {
            if let Token::End { name } = &token
                && local_name(name) == *open
            {
                skipping = None;
            }
            continue;
        }
        let Token::Start {
            name,
            attrs,
            self_closing,
        } = &token
        else {
            out.push_str(raw);
            continue;
        };
        let local = local_name(name);
        let reference = PACKAGE_REFERENCES.contains(&local.as_str());
        let goes = if reference {
            !names_a_book_file(attrs, folder)
        } else {
            local == "itemref"
                && attribute_value(attrs, "idref").is_some_and(|id| gone.contains(id))
        };
        if goes {
            if !self_closing {
                skipping = Some(local);
            }
            continue;
        }
        let backslash = attrs
            .iter()
            .any(|(n, v)| local_name(n) == "href" && v.contains('\\'));
        if reference && backslash {
            let kept: Vec<(&str, Cow<'_, str>)> = attrs
                .iter()
                .map(|(n, v)| {
                    let value = if local_name(n) == "href" {
                        Cow::Owned(v.replace('\\', "/"))
                    } else {
                        Cow::Borrowed(v.as_str())
                    };
                    (*n, value)
                })
                .collect();
            start_tag(name, &kept, *self_closing, &mut out);
        } else {
            out.push_str(raw);
        }
    }
    if skipping.is_none() {
        out.push_str(src.get(copied..).unwrap_or_default());
    }
    clean_document(&out, path)
}

#[cfg(test)]
#[path = "safe_markup_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "safe_markup_doctype_quotes_tests.rs"]
mod doctype_quotes_tests;

#[cfg(test)]
#[path = "safe_markup_package_tests.rs"]
mod package_tests;
