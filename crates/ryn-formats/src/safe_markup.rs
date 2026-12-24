//! The rules for the book files that the app writes from a book. Every other byte stays, and so
//! does the canonical text (`ChapterText`), which does not know the entities that a file declares.

mod own_entities;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

use ryn_parse::{bytes, entities, escape, percent};

use crate::markup::{
    MAX_TAG_ATTRIBUTES, Token, Tokenizer, declaration_parts, instruction_end, local_name,
};
use crate::meta::{decode_text_file, is_binary_document};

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
    if ["&#", "&colon;", "&tab;", "&newline;"]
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

fn url_use(element: &str, name: &str) -> Option<UrlUse> {
    match name {
        "href" if matches!(element, "a" | "area") => Some(UrlUse::Link),
        "cite" | "longdesc" => Some(UrlUse::Link),
        "href" | "src" | "poster" | "background" | "data" | "codebase" | "classid" | "archive"
        | "lowsrc" | "dynsrc" | "manifest" | "icon" | "profile" | "usemap" => {
            Some(UrlUse::Resource)
        }
        _ => None,
    }
}

fn is_read_by_a_rule(element: &str, name: &str) -> bool {
    matches!(name, "style" | "attributename")
        || URL_VALUES.contains(&name)
        || url_use(element, name).is_some()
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
        let css = match one_line_css(value) {
            Cow::Borrowed(css) => clean_declarations(css, folder),
            Cow::Owned(css) => Cow::Owned(clean_declarations(&css, folder).into_owned()),
        };
        return (!css.trim().is_empty()).then_some(css);
    }
    if URL_VALUES.contains(&local.as_str()) {
        let css = one_line_css(value);
        let safe = |css: &str| matches!(clean_css_in(css, folder), Cow::Borrowed(_));
        // SVG splits `values` at each `;`, also in a string.
        let each_safe = local != "values" || css.split(';').all(safe);
        return (!names_a_script(value) && each_safe && safe(&css)).then_some(css);
    }
    let safe = match url_use(element, &local) {
        Some(kind) => safe_url(value, folder, kind),
        None => !names_a_script(value),
    };
    safe.then_some(Cow::Borrowed(value))
}

/// An XML parser reads a line break in an attribute as a space. An HTML parser keeps it, and it
/// ends a string. With spaces, both read the same.
fn one_line_css(css: &str) -> Cow<'_, str> {
    if css.contains(['\n', '\r']) && css.contains(['"', '\'', '\\']) {
        Cow::Owned(css.replace("\r\n", " ").replace(['\n', '\r'], " "))
    } else {
        Cow::Borrowed(css)
    }
}

pub fn without_comments(css: &str) -> String {
    replace_comments(css, " ")
}

pub fn replace_comments(css: &str, with: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut end = 0;
    while end < css.len() {
        let start = end;
        (_, end) = css_token(css, start);
        let token = css.get(start..end).unwrap_or_default();
        out.push_str(if token.starts_with("/*") { with } else { token });
    }
    out
}

pub fn has_open_string(css: &str) -> bool {
    let mut end = 0;
    while end < css.len() {
        let start = end;
        let token;
        (token, end) = css_token(css, start);
        if matches!(token, CssToken::Text(_)) && !string_end(css, start).1 {
            return true;
        }
    }
    false
}

pub fn css_marks(css: &str) -> impl Iterator<Item = (usize, u8)> {
    let mut end = 0;
    std::iter::from_fn(move || {
        while end < css.len() {
            let at = end;
            let token;
            (token, end) = css_token(css, at);
            match token {
                CssToken::Function(_) => return Some((end - 1, b'(')),
                CssToken::Other(mark) => return Some((at, mark)),
                _ => {}
            }
        }
        None
    })
}

pub fn split_css(css: &str, separator: u8) -> impl Iterator<Item = &str> {
    let mut marks = css_marks(css);
    let mut next = Some(0);
    std::iter::from_fn(move || {
        let start = next?;
        let mut depth = 0usize;
        for (at, mark) in marks.by_ref() {
            match mark {
                b'(' | b'[' => depth += 1,
                b')' | b']' => depth = depth.saturating_sub(1),
                _ if mark == separator && depth == 0 => {
                    next = Some(at + 1);
                    return css.get(start..at);
                }
                _ => {}
            }
        }
        next = None;
        css.get(start..)
    })
}

pub fn split_declarations(css: &str) -> Vec<&str> {
    split_css(css, b';').collect()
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
    let kept = kept.join("; ");
    let safe = matches!(clean_css_in(&kept, folder), Cow::Borrowed(_));
    Cow::Owned(if safe { kept } else { String::new() })
}

fn escape_at(text: &str, at: usize) -> (Option<char>, usize) {
    let rest = text.get(at + 1..).unwrap_or_default();
    let digits = rest
        .bytes()
        .take(6)
        .take_while(u8::is_ascii_hexdigit)
        .count();
    let (hex, after) = rest.split_at(digits);
    let next = after.chars().next();
    let width = if after.starts_with("\r\n") {
        2
    } else {
        next.map_or(0, char::len_utf8)
    };
    let end = at + 1 + digits;
    if hex.is_empty() {
        let escaped = next.filter(|c| !matches!(c, '\n' | '\r' | '\u{C}'));
        return (escaped, end + width);
    }
    let decoded = u32::from_str_radix(hex, 16)
        .ok()
        .and_then(char::from_u32)
        .unwrap_or('\u{FFFD}');
    if next.is_some_and(|c| c.is_ascii_whitespace()) {
        (Some(decoded), end + width)
    } else {
        (Some(decoded), end)
    }
}

/// CSS reads a NUL as U+FFFD, a character of a name.
fn ident(css: &str, start: usize) -> (String, usize) {
    let mut name = String::new();
    let mut end = start;
    while let Some(c) = css.get(end..).and_then(|rest| rest.chars().next()) {
        if c == '\\' {
            let (Some(decoded), after) = escape_at(css, end) else {
                break;
            };
            name.push(decoded);
            end = after;
        } else if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '\0') || !c.is_ascii() {
            name.push(c);
            end += c.len_utf8();
        } else {
            break;
        }
    }
    (name, end)
}

fn unescaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(c) = text.get(at..).and_then(|rest| rest.chars().next()) {
        if c == '\\' {
            let (decoded, after) = escape_at(text, at);
            out.extend(decoded);
            at = after;
        } else {
            out.push(c);
            at += c.len_utf8();
        }
    }
    out
}

pub fn string_end(css: &str, open: usize) -> (usize, bool) {
    let bytes = css.as_bytes();
    let mut i = open + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i = escape_at(css, i).1,
            b'\n' | b'\r' | b'\x0C' => return (i, false),
            b if b == bytes[open] => return (i + 1, true),
            _ => i += 1,
        }
    }
    (bytes.len(), false)
}

enum CssToken {
    Gap,
    Text(String),
    Url(String),
    Function(String),
    Import,
    Other(u8),
}

fn css_token(css: &str, at: usize) -> (CssToken, usize) {
    let bytes = css.as_bytes();
    let rest = css.get(at..).unwrap_or_default();
    match bytes[at] {
        b if b.is_ascii_whitespace() => (CssToken::Gap, at + 1),
        b'/' if rest.starts_with("/*") => {
            let end = rest.get(2..).and_then(|r| r.find("*/"));
            (CssToken::Gap, end.map_or(css.len(), |e| at + 2 + e + 2))
        }
        // One token: its `--` starts no name.
        b'<' if rest.starts_with("<!--") => (CssToken::Other(b'<'), at + 4),
        b'"' | b'\'' => {
            let string = css_string(css, at);
            (CssToken::Text(string.text), string.end)
        }
        b'@' => match ident(css, at + 1) {
            (name, end) if name.eq_ignore_ascii_case("import") => (CssToken::Import, end),
            (_, end) => (CssToken::Other(b'@'), end),
        },
        b'#' => (CssToken::Other(b'#'), ident(css, at + 1).1),
        first => {
            // A number is read as a name too: `1url(` is a unit before a bracket, no URL.
            let (name, end) = ident(css, at);
            if end == at {
                return (CssToken::Other(first), at + 1);
            }
            if bytes.get(end) != Some(&b'(') {
                return (CssToken::Other(first), end);
            }
            let name = name.to_ascii_lowercase();
            let inner = css.get(end + 1..).unwrap_or_default();
            let quoted = inner
                .trim_start_matches(|c: char| c.is_ascii_whitespace())
                .starts_with(['"', '\'']);
            if name == "url" && !quoted {
                let url = bare_url(css, end + 1);
                return (CssToken::Url(url.text), url.end);
            }
            (CssToken::Function(name), end + 1)
        }
    }
}

pub struct CssValue {
    pub text: String,
    pub source: Range<usize>,
    pub end: usize,
}

pub fn css_string(css: &str, open: usize) -> CssValue {
    let (end, closed) = string_end(css, open);
    let source = open + 1..end - usize::from(closed);
    CssValue {
        text: unescaped(css.get(source.clone()).unwrap_or_default()),
        source,
        end,
    }
}

/// The first `)` without a `\` ends the URL, also after a quote, a `(`, or a comment.
fn bare_url(css: &str, start: usize) -> CssValue {
    let mut end = start;
    while let Some(&b) = css.as_bytes().get(end) {
        match b {
            b')' => break,
            b'\\' => end = escape_at(css, end).1,
            _ => end += 1,
        }
    }
    let inner = css.get(start..end).unwrap_or_default();
    let url = inner.trim();
    let from = start + inner.len() - inner.trim_start().len();
    CssValue {
        text: unescaped(url),
        source: from..from + url.len(),
        end: (end + 1).min(css.len()),
    }
}

pub fn css_url(css: &str, after_bracket: usize) -> CssValue {
    let inner = css.get(after_bracket..).unwrap_or_default();
    let value = inner.trim_start_matches(|c: char| c.is_ascii_whitespace());
    if value.starts_with(['"', '\'']) {
        css_string(css, css.len() - value.len())
    } else {
        bare_url(css, after_bracket)
    }
}

fn holds_urls(name: &str) -> bool {
    matches!(name, "url" | "src" | "image")
        || name.ends_with("image-set")
        || name.ends_with("cross-fade")
}

/// The value comes from another place, and it can be the string of a URL.
fn takes_a_value(name: &str) -> bool {
    matches!(name, "var" | "attr" | "inherit") || name.starts_with("--")
}

struct UrlFunction {
    start: usize,
    imported: bool,
    depth: usize,
    unsafe_url: bool,
}

fn clean_css_in<'a>(css: &'a str, folder: Option<&str>) -> Cow<'a, str> {
    let unsafe_url = |url: &str| !safe_url(url, folder, UrlUse::Resource);
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    let mut open: Option<UrlFunction> = None;
    // Only white space, comments, and cuts stand between an `@import` and the token.
    let mut import = false;
    // So that no text is read twice.
    let mut word_end = 0;
    let mut end = 0;
    while end < css.len() {
        let start = end;
        let token;
        (token, end) = css_token(css, start);
        let imported = std::mem::take(&mut import);
        match token {
            CssToken::Gap => import = imported,
            CssToken::Import => import = true,
            CssToken::Url(url) => {
                if unsafe_url(&url) {
                    cuts.push((start, end));
                    import = imported;
                }
            }
            CssToken::Text(url) => {
                if let Some(function) = &mut open {
                    function.unsafe_url |= unsafe_url(&url);
                } else if imported && unsafe_url(&url) {
                    cuts.push((start, end));
                    import = true;
                }
            }
            CssToken::Function(name) => {
                if let Some(function) = &mut open {
                    function.depth += 1;
                    function.unsafe_url |= takes_a_value(&name);
                } else if holds_urls(&name) {
                    open = Some(UrlFunction {
                        start,
                        imported,
                        depth: 1,
                        unsafe_url: false,
                    });
                }
            }
            CssToken::Other(b'(') => {
                if let Some(function) = &mut open {
                    function.depth += 1;
                }
            }
            CssToken::Other(b')') => {
                if let Some(function) = &mut open {
                    function.depth -= 1;
                }
            }
            // A browser that looks for sheets to load early also takes a word without quotes.
            CssToken::Other(_) if imported && start >= word_end => {
                let rest = css.get(start..).unwrap_or_default();
                let word = rest
                    .split(|c: char| c == ';' || c.is_ascii_whitespace())
                    .next()
                    .unwrap_or_default();
                word_end = start + word.len();
                if unsafe_url(word) {
                    end = word_end;
                    cuts.push((start, end));
                    import = true;
                }
            }
            CssToken::Other(_) => {}
        }
        if let Some(function) = open.take_if(|f| f.depth == 0 || end == css.len())
            && function.unsafe_url
        {
            while cuts.pop_if(|cut| cut.0 > function.start).is_some() {}
            cuts.push((function.start, end));
            import = function.imported;
        }
    }
    if cuts.is_empty() {
        return Cow::Borrowed(css);
    }
    let mut out = String::with_capacity(css.len());
    let mut last = 0;
    for (from, to) in cuts {
        out.push_str(css.get(last..from).unwrap_or_default());
        last = to;
        // Without it, the two sides of the cut can join to one token. An escape before the cut
        // would take a space.
        out.push_str("/**/");
    }
    out.push_str(css.get(last..).unwrap_or_default());
    Cow::Owned(out)
}

pub fn clean_css<'a>(css: &'a str, path: &str) -> Cow<'a, str> {
    clean_css_in(css, Some(folder_of(path)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileRules {
    pub css: bool,
    pub markup: bool,
}

impl FileRules {
    /// A file whose name and types disagree gets the rules of each, because a reading system can go
    /// by either.
    pub fn of<'t>(
        media_types: impl IntoIterator<Item = &'t str>,
        path: &str,
        data: &[u8],
    ) -> FileRules {
        let lower = path.to_ascii_lowercase();
        let in_meta_inf = lower.starts_with("meta-inf/");
        let mut rules = FileRules {
            css: lower.ends_with(".css"),
            markup: [
                ".xhtml", ".html", ".htm", ".xht", ".svg", ".ncx", ".smil", ".opf",
            ]
            .iter()
            .any(|e| lower.ends_with(e))
                || (lower.ends_with(".xml") && !in_meta_inf),
        };
        // The rules would damage an image, and an XML parser refuses its bytes. A reading system
        // can read XHTML that does not parse as HTML, so XHTML has no exception.
        let binary = is_binary_document(data);
        let xml_can_parse = rules.markup || !binary;
        for media_type in media_types {
            let xml = media_type.contains("xml") && !media_type.contains("openxml");
            rules.css |= media_type.contains("css");
            rules.markup |= media_type.contains("html") || (xml && xml_can_parse);
        }
        // A chapter can load a style sheet or open a page that the manifest does not name, or names
        // with another type.
        if !rules.css && !rules.markup && !binary && !in_meta_inf {
            rules.css = true;
            let text = decode_text_file(data);
            // An obfuscated font can start with `<` and hold no NUL byte in its head, but it holds
            // control characters. A page holds none of them.
            let control = |c: char| c < ' ' && !matches!(c, '\t' | '\n' | '\u{C}' | '\r');
            rules.markup = bytes::text_without_boms(&text)
                .trim_start()
                .starts_with('<')
                && !text.chars().take(1_024).any(control);
        }
        rules
    }

    pub fn clean(self, text: &str, path: &str) -> String {
        match (self.css, self.markup) {
            (false, false) => text.to_owned(),
            (true, false) => clean_css(text, path).into_owned(),
            (false, true) => clean_document(text, path),
            (true, true) => clean_as_both(text, path),
        }
    }
}

/// The most passes of [`clean_as_both`]. Only a crafted file still changes after them.
const MAX_PASSES: usize = 8;

/// What one rule removes can end a comment or a string of the other language, so the passes go on
/// until nothing changes.
fn clean_as_both(text: &str, path: &str) -> String {
    let mut text = text.to_owned();
    for _ in 0..MAX_PASSES {
        let cleaned = clean_document(&clean_css(&text, path), path);
        if cleaned == text {
            return text;
        }
        text = cleaned;
    }
    String::new()
}

struct Open {
    name: String,
    unwrapped: bool,
}

fn write_attribute(name: &str, value: &str, out: &mut String) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    escape::write_attr(value, out);
    out.push('"');
}

fn quoted_attribute<'s>(source: &'s str, name: &str) -> Option<&'s str> {
    let value = source.get(name.len()..)?.trim_ascii_start();
    let value = value.strip_prefix('=')?.trim_ascii_start();
    let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let after = value.get(1..)?.split_once(quote)?.1;
    source.get(..source.len() - after.len())
}

fn start_tag(name: &str, attrs: &[(&str, Cow<'_, str>)], self_closing: bool, out: &mut String) {
    out.push('<');
    out.push_str(name);
    for (n, v) in attrs {
        write_attribute(n, v, out);
    }
    out.push_str(if self_closing { "/>" } else { ">" });
}

/// An HTML parser that reads `raw` as text, or ends it early, can start or end an element there.
fn holds_a_tag(raw: &str) -> bool {
    raw.get(1..).is_some_and(|rest| rest.contains('<'))
}

/// An HTML parser ends a comment early at `<!-->` or `--!>`.
fn safe_comment(comment: &str) -> bool {
    comment
        .strip_prefix("<!--")
        .and_then(|rest| rest.strip_suffix("-->"))
        .is_some_and(|body| !body.contains(['<', '>']) && !body.contains("--!"))
}

/// The entities of the internal subset of a `DOCTYPE` could hold markup.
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
            let head = declaration
                .get(..subset.unwrap_or(end))
                .unwrap_or(declaration);
            if doctype && !holds_a_tag(head) {
                out.push_str(head.trim_end());
                if subset.is_some() {
                    out.push('>');
                }
            }
            end
        } else if rest.starts_with("<?") {
            let end = instruction_end(rest);
            let instruction = &rest[..end];
            let declaration = instruction.strip_prefix("<?xml").is_some_and(|after| {
                after.starts_with(|c: char| c.is_ascii_whitespace() || c == '?')
            });
            if declaration && instruction.ends_with("?>") && !holds_a_tag(instruction) {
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

/// An HTML parser ends a comment also at `--!>`, an XML parser does not.
fn only_plain_comments(gap: &str) -> bool {
    gap.split_inclusive("-->").all(|comment| {
        comment
            .strip_prefix("<!--")
            .and_then(|rest| rest.strip_suffix("-->"))
            .is_some_and(|body| !body.contains("--!>"))
    })
}

/// An HTML parser knows more names than [`entities::decode`], and it needs no `;` (`&#114l(;`
/// starts with an `r`).
fn has_unknown_reference(raw: &str) -> bool {
    raw.split('&').skip(1).any(|after| {
        if !after.starts_with(|c: char| c == '#' || c.is_ascii_alphabetic()) {
            return false;
        }
        let Some((name, _)) = after.split_once(';') else {
            return true;
        };
        let malformed = name.strip_prefix('#').is_some_and(|number| !match number
            .strip_prefix(['x', 'X'])
        {
            Some(hex) => !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()),
            None => number.bytes().all(|b| b.is_ascii_digit()),
        });
        let reference = format!("&{name};");
        malformed || entities::decode(&reference) == reference
    })
}

/// `None` if an HTML parser can find another text in an SVG image, where it decodes the content
/// too.
fn style_text(content: &str) -> Option<String> {
    let mut text = String::new();
    let mut tokens = Tokenizer::new(content);
    let mut read = 0;
    while let Some(token) = tokens.next() {
        let range = tokens.token_range();
        let gap = content.get(read..range.start)?;
        read = range.end;
        let raw = content.get(range)?;
        let Token::Text(part) = token else {
            return None;
        };
        let plain = if raw.starts_with("<![CDATA[") {
            raw.ends_with("]]>")
        } else {
            !has_unknown_reference(raw)
        };
        if !plain || !only_plain_comments(gap) {
            return None;
        }
        text.push_str(&part);
    }
    only_plain_comments(content.get(read..)?).then_some(text)
}

/// The content must be safe with its markup decoded (XML) and as it is (HTML).
/// `prefixed`: an HTML parser reads the content as markup (`svg:style`).
fn clean_style(content: &str, folder: &str, prefixed: bool, out: &mut String) {
    // Some HTML parsers drop a NUL, others replace it.
    let content = content.replace('\0', "");
    let content = content.as_str();
    let safe = |css: &str| matches!(clean_css_in(css, Some(folder)), Cow::Borrowed(_));
    let text = style_text(content);
    // An HTML parser ends a CDATA section at its first `>`, so a `<` in it can start a tag.
    let markup_in_cdata =
        |text: &str| prefixed && content.contains("<![CDATA[") && text.contains('<');
    // In an element such as `title`, an HTML parser looks for the end tag in a comment too.
    if let Some(text) = &text
        && !content.contains("</")
        && !markup_in_cdata(text)
        && safe(content)
        && safe(text)
    {
        out.push_str(content);
        return;
    }
    // An old book has its rules in a comment, which an HTML parser reads as CSS.
    let text = text
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| entities::decode(content));
    let mut written = String::new();
    escape::write_style(&clean_css_in(&text, Some(folder)), &mut written);
    // The escapes change what an HTML parser reads.
    if safe(&written) {
        out.push_str(&written);
    }
}

struct PrefixedStyle {
    at: usize,
    out_tag: usize,
    out_content: usize,
    src_content: usize,
}

pub fn clean_document(src: &str, path: &str) -> String {
    let src = &*own_entities::expand(src);
    let folder = folder_of(path);
    let mut out = String::with_capacity(src.len());
    let mut tokens = Tokenizer::new(src);
    let mut copied = 0usize;
    let mut stack: Vec<Open> = Vec::new();
    // The count for each name, so that an end tag of a name that is not open does not search the
    // whole stack.
    let mut open: HashMap<String, usize> = HashMap::new();
    // Whether each start tag without a slash is written: XHTML can give it an end tag.
    let mut voids: HashMap<String, Vec<bool>> = HashMap::new();
    let mut removing: Option<usize> = None;
    let mut style: Option<PrefixedStyle> = None;
    while let Some(token) = tokens.next() {
        let range = tokens.token_range();
        if removing.is_none() {
            clean_gap(src.get(copied..range.start).unwrap_or_default(), &mut out);
        }
        copied = range.end;
        let start = range.start;
        let raw = src.get(range).unwrap_or_default();
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let local = local_name(name);
                let void = self_closing || VOID.contains(&local.as_str());
                let prefixed_style = local == "style" && name.contains(':');
                let action = if removing.is_some() {
                    Action::Remove
                } else if (prefixed_style && style.is_some()) || name.contains('<') {
                    Action::Unwrap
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
                } else if !self_closing {
                    voids.entry(local.clone()).or_default().push(false);
                }
                // After `<style/>`, an HTML parser reads the text of the page as CSS.
                if action != Action::Keep || (self_closing && name.eq_ignore_ascii_case("style")) {
                    continue;
                }
                // The tokenizer drops the later attributes, so nothing checked them.
                let mut changed = attrs.len() >= MAX_TAG_ATTRIBUTES || holds_a_tag(raw);
                let mut tag = format!("<{name}");
                let mut has_href = false;
                let offset = |i: usize| {
                    attrs.get(i).map_or(raw.len(), |(n, _)| {
                        n.as_ptr() as usize - raw.as_ptr() as usize
                    })
                };
                for (i, (n, v)) in attrs.iter().enumerate() {
                    let source = raw.get(offset(i)..offset(i + 1)).unwrap_or_default();
                    let Some(value) = clean_attribute(&local, n, v, Some(folder)) else {
                        changed = true;
                        continue;
                    };
                    let attribute = local_name(n);
                    has_href |= attribute == "href";
                    if is_read_by_a_rule(&local, &attribute) {
                        changed |= matches!(value, Cow::Owned(_)) || has_unknown_reference(source);
                        write_attribute(n, &value, &mut tag);
                    } else if let Some(source) = quoted_attribute(source, n) {
                        // The source keeps the names of letters that the app does not know.
                        tag.push(' ');
                        tag.push_str(&source.replace('<', "&lt;"));
                    } else {
                        write_attribute(n, &value, &mut tag);
                    }
                }
                let had_href = attrs.iter().any(|(n, _)| local_name(n) == "href");
                if local == "link" && had_href && !has_href {
                    continue;
                }
                if !self_closing
                    && let Some(written) = voids.get_mut(&local).and_then(|v| v.last_mut())
                {
                    *written = true;
                }
                let out_tag = out.len();
                if changed {
                    out.push_str(&tag);
                    out.push_str(if self_closing { "/>" } else { ">" });
                } else {
                    out.push_str(raw);
                }
                if prefixed_style && !void {
                    style = Some(PrefixedStyle {
                        at: stack.len() - 1,
                        out_tag,
                        out_content: out.len(),
                        src_content: copied,
                    });
                }
            }
            Token::End { name } => {
                let local = local_name(name);
                if open.get(&local).is_none_or(|&count| count == 0) {
                    let written = voids.get_mut(&local).and_then(Vec::pop).unwrap_or(true);
                    if removing.is_none() && written {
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
                if let Some(style) = style.take_if(|s| at <= s.at) {
                    if at == style.at {
                        let content = src.get(style.src_content..start).unwrap_or_default();
                        out.truncate(style.out_content);
                        clean_style(content, folder, true, &mut out);
                    } else {
                        // Without its end tag, it holds the text of the book.
                        out.replace_range(style.out_tag..style.out_content, "");
                    }
                }
                if !unwrapped {
                    out.push_str(raw);
                }
            }
            Token::Text(text) => {
                if removing.is_some() {
                    continue;
                }
                if !raw.starts_with("<![CDATA[") {
                    // The markup after a lone `<` can go, and the `<` must not join the text.
                    out.push_str(&raw.replace('<', "&lt;"));
                } else if text.contains('<') {
                    escape::write_text(&text, &mut out);
                } else {
                    out.push_str(raw);
                }
            }
            Token::Raw(content) => {
                if removing.is_none() {
                    clean_style(content, folder, false, &mut out);
                }
            }
        }
    }
    if removing.is_none() {
        clean_gap(src.get(copied..).unwrap_or_default(), &mut out);
    }
    if let Some(style) = style {
        out.replace_range(style.out_tag..style.out_content, "");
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
    let src = &*own_entities::expand(src);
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

#[cfg(test)]
#[path = "safe_markup_css_syntax_tests.rs"]
mod css_syntax_tests;

#[cfg(test)]
#[path = "safe_markup_style_text_tests.rs"]
mod style_text_tests;

#[cfg(test)]
#[path = "safe_markup_html_text_tests.rs"]
mod html_text_tests;

#[cfg(test)]
#[path = "safe_markup_own_entities_tests.rs"]
mod own_entities_tests;
