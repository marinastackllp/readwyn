//! The rules for the book files that the app writes from a book: a KEPUB, a converted
//! EPUB, a MOBI, and the books of a split or a merge. A reading system that opens such
//! a file runs no script, sends no form, loads no frame or plug-in, follows no refresh,
//! and loads no resource from outside the book.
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

use ryn_parse::{bytes, entities, escape, percent};

use crate::markup::{MAX_TAG_ATTRIBUTES, Token, Tokenizer, declaration_parts, local_name};
use crate::meta::{decode_text_file, is_binary_document};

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

/// The use of the URL in the attribute `name` of the element `element` (local names), if the
/// attribute holds a URL.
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

/// Whether a rule reads the attribute `name` of the element `element` (local names) as CSS, a
/// URL, or the name of an attribute. The value of another attribute is text.
fn is_read_by_a_rule(element: &str, name: &str) -> bool {
    matches!(name, "style" | "attributename")
        || URL_VALUES.contains(&name)
        || url_use(element, name).is_some()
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

/// The CSS of an attribute as an XML parser reads it: a line break is a space. An HTML
/// parser keeps the break, which ends a string, so a value with a break and a string or an
/// escape is written with spaces, and both read the same.
fn one_line_css(css: &str) -> Cow<'_, str> {
    if css.contains(['\n', '\r']) && css.contains(['"', '\'', '\\']) {
        Cow::Owned(css.replace("\r\n", " ").replace(['\n', '\r'], " "))
    } else {
        Cow::Borrowed(css)
    }
}

/// The CSS with a space in place of each comment.
pub fn without_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut end = 0;
    while end < css.len() {
        let start = end;
        (_, end) = css_token(css, start);
        let token = css.get(start..end).unwrap_or_default();
        out.push_str(if token.starts_with("/*") { " " } else { token });
    }
    out
}

/// Whether a CSS string has no closing quote on its line.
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

/// Splits the declarations of a `style` attribute or a rule at each `;` outside brackets.
pub fn split_declarations(css: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut depth = 0usize;
    let mut end = 0;
    while end < css.len() {
        let at = end;
        let token;
        (token, end) = css_token(css, at);
        match token {
            CssToken::Function(_) | CssToken::Other(b'(') => depth += 1,
            CssToken::Other(b')') => depth = depth.saturating_sub(1),
            CssToken::Other(b';') if depth == 0 => {
                parts.push(css.get(start..at).unwrap_or_default());
                start = end;
            }
            _ => {}
        }
    }
    parts.push(css.get(start..).unwrap_or_default());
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
/// ([`safe_declaration`]). A value with only safe declarations stays as it is. If the
/// declarations that stay are not safe side by side, none stays.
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

/// The CSS escape whose `\` is at `at`: up to six hexadecimal digits and one white space,
/// or one other character. Returns the character, or `None` for a `\` before a line break
/// or the end, and the byte offset after the escape. CR LF is one white space.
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

/// The CSS name at `start`, with its escapes decoded, and the byte offset after it, or an
/// empty name and `start`. CSS reads a NUL as U+FFFD, a character of a name.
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

/// The text of a CSS string or URL with its escapes decoded.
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

/// The byte offset after the CSS string that starts with the quote at `open`: after its
/// closing quote, or at the line break or the end where it stops. The `bool` says whether
/// it has its closing quote.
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

/// A token of CSS (CSS Syntax Level 3), as far as the end of a token or a URL depends on it.
enum CssToken {
    /// A white space or a comment.
    Gap,
    /// A string, decoded.
    Text(String),
    /// `url(...)` with a URL without quotes, decoded.
    Url(String),
    /// A name with its `(`. The name is in ASCII lowercase.
    Function(String),
    /// `@import`.
    Import,
    /// Another token, with its first byte.
    Other(u8),
}

/// The token of `css` at `at`, which is before the end, and the byte offset after it.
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
            let (end, closed) = string_end(css, at);
            let text = css.get(at + 1..end - usize::from(closed));
            (CssToken::Text(unescaped(text.unwrap_or_default())), end)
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
                let (url, end) = bare_url(css, end + 1);
                return (CssToken::Url(url), end);
            }
            (CssToken::Function(name), end + 1)
        }
    }
}

/// The URL without quotes at `start`, after `url(`, and the byte offset after its `)`. The
/// first `)` without a `\` ends it, also after a quote, a `(`, or a comment.
fn bare_url(css: &str, start: usize) -> (String, usize) {
    let mut end = start;
    while let Some(&b) = css.as_bytes().get(end) {
        match b {
            b')' => break,
            b'\\' => end = escape_at(css, end).1,
            _ => end += 1,
        }
    }
    let url = css.get(start..end).unwrap_or_default().trim();
    (unescaped(url), (end + 1).min(css.len()))
}

/// Whether the strings in the CSS function `name` (in lowercase) are URLs.
fn holds_urls(name: &str) -> bool {
    matches!(name, "url" | "src" | "image")
        || name.ends_with("image-set")
        || name.ends_with("cross-fade")
}

/// Whether the CSS function `name` (in lowercase) gives a value that stands in another place.
/// The value can be the string of a URL.
fn takes_a_value(name: &str) -> bool {
    matches!(name, "var" | "attr" | "inherit") || name.starts_with("--")
}

/// The outermost open function of [`holds_urls`], while [`clean_css_in`] reads it.
struct UrlFunction {
    start: usize,
    /// It is the target of an `@import`.
    imported: bool,
    /// The count of its brackets that are open.
    depth: usize,
    unsafe_url: bool,
}

/// [`clean_css`] for the folder `folder`, or without a folder.
fn clean_css_in<'a>(css: &'a str, folder: Option<&str>) -> Cow<'a, str> {
    let unsafe_url = |url: &str| !safe_url(url, folder, UrlUse::Resource);
    // The byte ranges that go, in order and without overlaps.
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    let mut open: Option<UrlFunction> = None;
    // Only white space, comments, and cuts stand between an `@import` and the token.
    let mut import = false;
    // The end of the last word without quotes, so that no text is read twice.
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
        // A function without its last `)` ends with the text.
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
        // Without it, the two sides of the cut can join to one token. A space does not do: an
        // escape before the cut would take it.
        out.push_str("/**/");
    }
    out.push_str(css.get(last..).unwrap_or_default());
    Cow::Owned(out)
}

/// A style sheet of the book file `path` without its unsafe URLs: each `url(...)`,
/// `src(...)`, `image(...)`, `image-set(...)`, or `cross-fade(...)` with a URL that
/// [`safe_url`] does not allow as a resource, or with a value from another place
/// (`var(...)`), goes, and so does the string or the word of an `@import`. The declaration
/// or the rule that held it then no longer parses, so the reading system skips it. A sheet
/// with only safe URLs stays as it is.
pub fn clean_css<'a>(css: &'a str, path: &str) -> Cow<'a, str> {
    clean_css_in(css, Some(folder_of(path)))
}

/// The rules that a file of a book needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileRules {
    pub css: bool,
    pub markup: bool,
}

impl FileRules {
    /// The rules for the file `path` with the bytes `data`. `media_types` are the types, in
    /// lowercase, that the manifest gives it. A file whose name and types disagree gets the
    /// rules of each, because a reading system can go by either.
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
        // The rules would damage an image, and an XML parser refuses its bytes. A reading
        // system can read XHTML that does not parse as HTML, so XHTML has no exception.
        let binary = is_binary_document(data);
        let xml_can_parse = rules.markup || !binary;
        for media_type in media_types {
            // The media types of the Office files hold `openxml`; the files are ZIP archives.
            let xml = media_type.contains("xml") && !media_type.contains("openxml");
            rules.css |= media_type.contains("css");
            rules.markup |= media_type.contains("html") || (xml && xml_can_parse);
        }
        // A chapter can load a style sheet or open a page that the manifest does not name,
        // or names with another type.
        if !rules.css && !rules.markup && !binary && !in_meta_inf {
            rules.css = true;
            let text = decode_text_file(data);
            // An obfuscated font can start with `<` and hold no NUL byte in its head. The
            // control characters show it: a page holds none of them.
            let control = |c: char| c < ' ' && !matches!(c, '\t' | '\n' | '\u{C}' | '\r');
            rules.markup = bytes::text_without_boms(&text)
                .trim_start()
                .starts_with('<')
                && !text.chars().take(1_024).any(control);
        }
        rules
    }

    /// The text of the file `path` after its rules.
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

/// A text that is safe as a style sheet and as markup. What one rule removes can end a
/// comment or a string of the other language, so the passes go on until nothing changes. A
/// text that still changes after [`MAX_PASSES`] becomes empty.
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

/// An open element of [`clean_document`].
struct Open {
    name: String,
    /// The element lost its tags ([`Action::Unwrap`]), so its end tag goes too.
    unwrapped: bool,
}

fn write_attribute(name: &str, value: &str, out: &mut String) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    escape::write_attr(value, out);
    out.push('"');
}

/// The attribute at the start of `source`, up to its closing quote, or `None` if its value has
/// no quotes.
fn quoted_attribute<'s>(source: &'s str, name: &str) -> Option<&'s str> {
    let value = source.get(name.len()..)?.trim_ascii_start();
    let value = value.strip_prefix('=')?.trim_ascii_start();
    let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let after = value.get(1..)?.split_once(quote)?.1;
    source.get(..source.len() - after.len())
}

/// Writes a start tag with the attributes `attrs`.
fn start_tag(name: &str, attrs: &[(&str, Cow<'_, str>)], self_closing: bool, out: &mut String) {
    out.push('<');
    out.push_str(name);
    for (n, v) in attrs {
        write_attribute(n, v, out);
    }
    out.push_str(if self_closing { "/>" } else { ">" });
}

/// Whether the markup `raw` holds a `<` after its first character. An HTML parser that reads
/// `raw` as text, or ends it early, can start or end an element there.
fn holds_a_tag(raw: &str) -> bool {
    raw.get(1..).is_some_and(|rest| rest.contains('<'))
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
/// hold markup), safe comments, and end tags without a name stay; the rest goes. A
/// declaration with a `<` in it ([`holds_a_tag`]) goes too.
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
            let end = rest
                .get(2..)
                .and_then(|r| r.find("?>"))
                .map_or(rest.len(), |e| 2 + e + 2);
            let instruction = &rest[..end];
            let declaration = instruction.strip_prefix("<?xml").is_some_and(|after| {
                after.starts_with(|c: char| c.is_ascii_whitespace() || c == '?')
            });
            if declaration && !holds_a_tag(instruction) {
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

/// An HTML parser ends a comment also at `--!>`, an XML parser does not.
fn only_plain_comments(gap: &str) -> bool {
    gap.split_inclusive("-->").all(|comment| {
        comment
            .strip_prefix("<!--")
            .and_then(|rest| rest.strip_suffix("-->"))
            .is_some_and(|body| !body.contains("--!>"))
    })
}

/// Whether an HTML parser can read a reference of `raw` otherwise than [`entities::decode`]:
/// it knows more names, and it needs no `;` (`&#114l(;` starts with an `r`).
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

/// The text of the content of a `style` element as an XML parser reads it, or `None` if an
/// HTML parser can find another text in an SVG image, where it decodes the content too.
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

/// Writes the content of a `style` element, which must be safe with its markup decoded (XML)
/// and as it is (HTML). `prefixed`: an HTML parser reads the content as markup (`svg:style`).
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
    // The escapes change what an HTML parser reads. Only a crafted sheet is unsafe there.
    if safe(&written) {
        out.push_str(&written);
    }
}

/// An open `svg:style`, whose content the tokenizer gives as markup.
struct PrefixedStyle {
    /// Its place in the stack.
    at: usize,
    out_tag: usize,
    out_content: usize,
    src_content: usize,
}

/// Cleans an XHTML or SVG document of the book file `path` (its path in the book) with
/// the rules of this module, and keeps every other byte.
///
/// - [`element_action`] decides each element. The end tag of an element closes the
///   innermost open element of its name and every element inside it, as in the
///   canonical text.
/// - [`clean_attribute`] decides each attribute. A start tag with a changed attribute is
///   written again; another start tag keeps its bytes.
/// - [`clean_style`] decides the content of a `style` element.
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
                }
                // After `<style/>`, an HTML parser reads the text of the page as CSS.
                if action != Action::Keep || (self_closing && name.eq_ignore_ascii_case("style")) {
                    continue;
                }
                // The tokenizer drops the later attributes, so nothing checked them.
                let mut changed = attrs.len() >= MAX_TAG_ATTRIBUTES || holds_a_tag(raw);
                let mut tag = format!("<{name}");
                let mut has_href = false;
                // Each name of an attribute is a part of `raw`.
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
                    // A `link` that lost its target goes. It is void, so nothing is open.
                    continue;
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
            // The content of a `style` element: a `script` always goes.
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

#[cfg(test)]
#[path = "safe_markup_css_syntax_tests.rs"]
mod css_syntax_tests;

#[cfg(test)]
#[path = "safe_markup_style_text_tests.rs"]
mod style_text_tests;

#[cfg(test)]
#[path = "safe_markup_html_text_tests.rs"]
mod html_text_tests;
