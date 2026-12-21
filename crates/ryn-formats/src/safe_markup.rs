//! The rules for the book files that the app writes from a book: a KEPUB, a converted
//! EPUB, a MOBI, and the books of a split or a merge (`docs/security.md`, "Files that the
//! app writes from a book", names where each file takes them). A reading system that
//! opens such a file runs no script, sends no form, loads no frame or plug-in, follows no
//! refresh, and loads no resource from outside the book.
//!
//! The rules have one home each: [`element_action`] (the elements, by their local name in
//! any case), [`clean_attribute`] (the attributes), [`safe_url`] (a link and a resource,
//! as a browser reads the URL: with its references and its CSS escapes decoded),
//! [`safe_declaration`] and [`clean_css`] (CSS), [`clean_document`] (the markup that an
//! HTML parser reads otherwise than an XML parser), and [`clean_package`] (a package
//! file). A `data:` URL of an SVG image is not a safe resource (`DATA_TYPES`).
//!
//! [`clean_document`] cleans an XHTML or SVG document and keeps every other byte: the
//! text, the safe markup, and so the canonical text (`ChapterText`) stay. Only the text
//! of a removed element (`script`) goes. [`clean_css`] cleans a style sheet in the same
//! way. The converters of `ryn-convert`, which build a new tree, use the same rules
//! through [`element_action`], [`clean_attribute`], [`safe_declaration`], and
//! [`safe_url`].

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use ryn_parse::{entities, escape, percent};

use crate::markup::{Token, Tokenizer, declaration_parts, local_name};

/// The void elements of the canonical-text rules (`booktext.rs`): an element of these
/// names has no content, also without a closing slash.
const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// What a URL of a document names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrlUse {
    /// A link that the reading system follows only when the user chooses it: the `href`
    /// of `a` and `area`. It can name a web page or a mail address.
    Link,
    /// A file that the reading system loads by itself: an image, a style sheet, a font, or
    /// an SVG `use`. It must be a file of the book, or a `data:` image, font, or sound.
    Resource,
}

/// What the cleaner does with an element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Keep,
    /// The start and end tags go; the content stays, so the text of the book stays.
    Unwrap,
    /// The element goes with its content: its content is code, not text.
    Remove,
}

/// The `data:` media types that a resource can have: images that run no code, fonts,
/// and sounds and videos.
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

/// The attributes that always go: they send a form, ping a server, change the base of
/// every URL, or hold a list of URLs or a whole document.
const DROPPED: [&str; 6] = [
    "action",
    "formaction",
    "ping",
    "srcset",
    "imagesrcset",
    "srcdoc",
];

/// The attributes of SVG whose value can hold `url(...)`: a paint server, a filter, a
/// clip, a mask, a marker, a cursor, or a value of an animation.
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

/// The folder of a path in the book, with a final `/`, or empty.
fn folder_of(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

/// A URL as a browser reads it: without tab, line feed, and carriage return, without
/// leading and trailing spaces and control characters, and with `\` as `/`.
fn normalized(url: &str) -> String {
    let joined: String = url
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    joined.trim_matches(|c: char| c <= ' ').replace('\\', "/")
}

/// The scheme of a normalized URL in ASCII lowercase, for example `https`, or `None`
/// for a relative URL.
fn scheme(url: &str) -> Option<String> {
    let colon = url.find(':')?;
    let name = &url[..colon];
    let mut chars = name.chars();
    let first = chars.next()?;
    (first.is_ascii_alphabetic()
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')))
    .then(|| name.to_ascii_lowercase())
}

/// A `data:` URL of a media type of [`DATA_TYPES`].
fn safe_data(url: &str) -> bool {
    let rest = url.get(5..).unwrap_or_default();
    let end = rest.find([';', ',']).unwrap_or(rest.len());
    let media = rest[..end].trim().to_ascii_lowercase();
    DATA_TYPES.iter().any(|t| media.starts_with(t))
}

/// A relative path that stays inside the book when it is read from `folder`: it climbs
/// no higher than the root of the book. Percent escapes count as their characters, so
/// `%2e%2e` is `..`.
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

/// Whether a document of the folder `folder` can keep the URL `url` for the use `kind`.
/// Without a folder, a relative path stays and only the scheme counts.
///
/// - A link can name `http`, `https`, or `mailto`.
/// - A resource can have no scheme but `data:` with a media type of an image, a font, or
///   a sound.
/// - A URL without a scheme is a path of the book: it does not start with `/` (an
///   absolute path, or `//` of another server) and does not climb above the root.
/// - A character reference that is still in the URL before the first `/`, `?`, or `#`
///   makes the URL unsafe, because another parser can read a scheme there:
///   `javascript&colon;`, or `javascript&#58` without its `;`.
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

/// A value that starts with a URL of a script: `javascript:`, `vbscript:`, or
/// `livescript:`.
fn names_a_script(value: &str) -> bool {
    matches!(
        scheme(&normalized(value)).as_deref(),
        Some("javascript" | "vbscript" | "livescript")
    )
}

/// What the cleaner does with the element `name` (a local name) with the attributes
/// `attrs`.
///
/// - `script` and the `handler` and `listener` of SVG go with their content.
/// - An animation of SVG that sets an `href` goes: it can make a link of a script.
/// - A form, a form field, a frame, a plug-in (`object`, `embed`, `applet`), `base`, and
///   a `meta` with an `http-equiv` other than `Content-Type` (for example a refresh) lose
///   their tags. Their content stays.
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

/// A name that XML allows for an attribute: letters, digits, `-`, `_`, `.`, and `:`, not
/// starting with a digit, `-`, or `.`.
fn is_attribute_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_alphabetic() || matches!(c, '_' | ':'))
        && chars.all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
}

/// The value that the attribute `name` of the element `element` (a local name) keeps, or
/// `None` if the attribute goes. `value` is decoded. `folder` is the folder of the
/// document in the book, if the caller knows it.
///
/// - An event attribute (`on...`), `xml:base`, and the attributes of [`DROPPED`] go, and
///   so does an attribute whose name XML does not allow.
/// - `style` keeps its safe declarations ([`clean_declarations`]).
/// - A URL attribute keeps a URL that [`safe_url`] allows: `href` of `a` and `area`,
///   `cite`, and `longdesc` are links; `src`, every other `href`, and the other URL
///   attributes name resources.
/// - An attribute of [`URL_VALUES`] keeps only safe `url(...)` values.
/// - Another attribute goes if its value starts with a URL of a script.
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

/// Splits the declarations of a `style` attribute at `;` outside strings and brackets.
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

/// Whether a CSS declaration (`property: value`) is safe: it is no `behavior` or
/// `-moz-binding` (they load code in old engines), it holds no `expression(...)`, and
/// each URL in it is a safe resource ([`clean_css`]).
pub fn safe_declaration(declaration: &str, folder: Option<&str>) -> bool {
    let lower = declaration.to_ascii_lowercase();
    let property = lower.split(':').next().unwrap_or_default().trim();
    !matches!(property, "behavior" | "-moz-binding")
        && !lower.contains("expression(")
        && matches!(clean_css_in(declaration, folder), Cow::Borrowed(_))
}

/// The declarations of a `style` attribute without the unsafe ones
/// ([`safe_declaration`]). A value with only safe declarations stays as it is.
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

/// A character that can start a CSS identifier: a letter, `-`, `_`, `\` (an escape), or
/// a character outside ASCII.
fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || matches!(b, b'-' | b'_' | b'\\') || b >= 0x80
}

/// Reads one CSS escape after its `\`, from `chars`: up to six hexadecimal digits and
/// one white space, or one other character. Returns the character and the byte offset
/// (in the text of `chars`) after the escape, or `None` for a `\` before a line break
/// or the end.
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

/// The CSS identifier at `start`, with its escapes decoded, and the byte offset after it.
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

/// The text of a CSS string or URL with its escapes decoded.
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

/// The byte offset after the CSS string that starts with the quote at `open`: after its
/// closing quote, or at the line break or the end where it stops.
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

/// The decoded text of the string from `open` (its quote) to `end` ([`string_end`]).
fn string_value(css: &str, open: usize, end: usize) -> String {
    let bytes = css.as_bytes();
    let inner_end = if end > open + 1 && bytes.get(end - 1) == Some(&bytes[open]) {
        end - 1
    } else {
        end
    };
    unescaped(css.get(open + 1..inner_end).unwrap_or_default())
}

/// The byte offset after the `)` that closes the bracket at `open`, with nested brackets
/// and strings skipped, or the end of the text.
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

/// The URL of `url(...)` whose bracket opens at `open` and closes before `close`.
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

/// The decoded strings between `from` and `to`.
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

/// [`clean_css`] for the folder `folder`, or without a folder.
fn clean_css_in<'a>(css: &'a str, folder: Option<&str>) -> Cow<'a, str> {
    let bytes = css.as_bytes();
    let unsafe_url = |url: &str| !safe_url(url, folder, UrlUse::Resource);
    // The byte ranges that go, in order and without overlaps.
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

/// A style sheet of the book file `path` without its unsafe URLs: each `url(...)`,
/// `image(...)`, `image-set(...)`, or `cross-fade(...)` with a URL that [`safe_url`]
/// does not allow as a resource goes, and so does the string of an `@import`. The
/// declaration or the rule that held it then no longer parses, so the reading system
/// skips it. A sheet with only safe URLs stays as it is.
pub fn clean_css<'a>(css: &'a str, path: &str) -> Cow<'a, str> {
    clean_css_in(css, Some(folder_of(path)))
}

/// An open element of [`clean_document`].
struct Open {
    name: String,
    /// The element lost its tags ([`Action::Unwrap`]), so its end tag goes too.
    unwrapped: bool,
}

/// Writes a start tag with the attributes `attrs`.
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

/// A comment that every parser reads as a comment: it ends with `-->`, and it holds no
/// `<`, `>`, or `--!`, so an HTML parser cannot end it early (`<!-->`, `--!>`).
fn safe_comment(comment: &str) -> bool {
    comment
        .strip_prefix("<!--")
        .and_then(|rest| rest.strip_suffix("-->"))
        .is_some_and(|body| !body.contains(['<', '>']) && !body.contains("--!"))
}

/// Writes the markup between two tokens of the tokenizer: comments, declarations,
/// processing instructions, end tags without a name, and a start tag that does not end.
/// The XML declaration, a `DOCTYPE` without its internal subset (whose entities could
/// hold markup), safe comments, and end tags without a name stay; the rest goes.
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
            // The same end as the tokenizer finds: quotes and comments of the subset can
            // hold `]` and `>` (`markup::declaration_parts`).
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
            // A start tag that does not end: the parser gives no token after it.
            rest.len()
        };
        rest = rest.get(end..).unwrap_or_default();
    }
}

/// Cleans an XHTML or SVG document of the book file `path` (its path in the book) with
/// the rules of this module, and keeps every other byte.
///
/// - [`element_action`] decides each element. The end tag of an element closes the
///   innermost open element of its name and every element inside it, as in the
///   canonical text.
/// - [`clean_attribute`] decides each attribute. A start tag with a changed attribute is
///   written again; another start tag keeps its bytes.
/// - The content of a `style` element goes through [`clean_css`]. It must be safe when it
///   is read with its references decoded (XML) and as it is (HTML).
/// - A `link` that loses its `href` goes.
/// - A CDATA section that holds `<` becomes escaped text: an HTML parser ends a CDATA
///   section at its first `>`.
/// - [`clean_gap`] decides the markup between the tokens.
pub fn clean_document(src: &str, path: &str) -> String {
    let folder = folder_of(path);
    let mut out = String::with_capacity(src.len());
    let mut tokens = Tokenizer::new(src);
    let mut copied = 0usize;
    let mut stack: Vec<Open> = Vec::new();
    // The count of open elements of each name, so that an end tag of a name that is not
    // open does not search the whole stack.
    let mut open: HashMap<String, usize> = HashMap::new();
    // The place in `stack` of the element that goes with its content.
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
                    // A `link` that lost its target goes. It is void, so nothing is open.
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
                // The content of a `style` element (a `script` always goes). An XML
                // parser decodes its references, an HTML parser does not: both readings
                // must be safe.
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

/// The elements of a package file that name a file: a manifest `item`, a `reference` of
/// the guide, and a `link` of the metadata.
const PACKAGE_REFERENCES: [&str; 3] = ["item", "reference", "link"];

/// Whether the attributes of a package element name a file of the book: an `href` that
/// [`safe_url`] allows for a resource of the folder `folder`.
fn names_a_book_file(attrs: &[(&str, String)], folder: &str) -> bool {
    attrs
        .iter()
        .any(|(n, v)| local_name(n) == "href" && safe_url(v, Some(folder), UrlUse::Resource))
}

/// The value of the attribute whose local name is `name`.
fn attribute_value<'v>(attrs: &'v [(&str, String)], name: &str) -> Option<&'v str> {
    attrs
        .iter()
        .find(|(n, _)| local_name(n) == name)
        .map(|(_, v)| v.trim())
}

/// Cleans a package file (OPF) of the book file `path` (its path in the book) with the
/// rules of this module, and keeps every other byte:
///
/// - A manifest `item`, a `reference` of the guide, and a `link` of the metadata whose
///   `href` names no file of the book go: a URL of a server, an absolute path, a drive
///   (`C:\`), a share (`\\server`), or a path above the root of the book ([`safe_url`]).
///   The `itemref` of each item that goes goes too, so the spine names no such file.
/// - An `href` that stays has `/` in place of each `\`, as `archive_path` reads it.
/// - [`clean_document`] then cleans the result as an XML document.
pub fn clean_package(src: &str, path: &str) -> String {
    let folder = folder_of(path);
    // The IDs of the items that go.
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
    // The local name of an element that goes with its content, while it is open.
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
