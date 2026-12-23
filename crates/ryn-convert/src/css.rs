//! Makes a style sheet parse: removes the HTML comment and CDATA markers that old books
//! put around the content of a `style` element (also in escaped form), keeps every rule
//! whose braces balance, and drops text outside rules. The declarations stay as they
//! are; the canonical text does not depend on CSS.

use ryn_formats::safe_markup::{has_open_string, split_declarations, string_end, without_comments};

pub fn clean(css: &str) -> String {
    clean_with(css, &|_| true)
}

/// The deepest nesting of blocks that the cleaner keeps. Real style sheets nest a few
/// levels (a rule in `@supports` in `@media`). A block with nested blocks deeper than this
/// is dropped, so that a crafted sheet cannot make the cleaner recurse once for each of
/// thousands of levels and scan the sheet again at each level.
const MAX_DEPTH: usize = 32;

/// Like [`clean`], and drops each declaration with a `url(...)` that `keep_url` rejects,
/// for example a file that the book does not have.
pub fn clean_with(css: &str, keep_url: &dyn Fn(&str) -> bool) -> String {
    let mut text = ryn_parse::entities::decode_sheet(css);
    for marker in ["<![CDATA[", "]]>", "<!--", "-->"] {
        text = text.replace(marker, " ");
    }
    let mut out = String::with_capacity(text.len());
    clean_rules(&text, keep_url, 0, &mut out);
    out
}

/// Cleans the rules of `css` (a style sheet, or the inner text of a block nested
/// `depth` levels deep) into `out`.
fn clean_rules(css: &str, keep_url: &dyn Fn(&str) -> bool, depth: usize, out: &mut String) {
    let mut prelude = String::new();
    let mut i = 0;
    while let Some(c) = css[i..].chars().next() {
        if css[i..].starts_with("/*") {
            i = comment_end(css, i);
            continue;
        }
        match c {
            '{' => {
                let Some((end, nested)) = block_end(css, i) else {
                    // An unclosed block: the rest is dropped.
                    break;
                };
                let selector = clean_prelude(&prelude);
                if !selector.is_empty() {
                    clean_block(&selector, &css[i + 1..end], nested, keep_url, depth, out);
                }
                prelude.clear();
                i = end + 1;
            }
            ';' if prelude.trim_start().starts_with('@') => {
                // A statement such as `@import url(x);` or `@charset "utf-8";`.
                let statement = clean_prelude(&prelude);
                if !statement.is_empty() && !statement.starts_with("@charset") {
                    out.push_str(&statement);
                    out.push_str(";\n");
                }
                prelude.clear();
                i += 1;
            }
            '}' | ';' => {
                // A stray brace or semicolon outside a rule.
                prelude.clear();
                i += 1;
            }
            _ => {
                prelude.push(c);
                i += c.len_utf8();
            }
        }
    }
}

/// The byte offset after the comment that starts at `start`.
fn comment_end(css: &str, start: usize) -> usize {
    let inner = start + 2;
    css[inner..]
        .find("*/")
        .map_or(css.len(), |end| inner + end + 2)
}

/// The byte offset of the brace that closes the block opened at `open`, with strings and
/// comments skipped, and whether the block holds nested blocks.
fn block_end(css: &str, open: usize) -> Option<(usize, bool)> {
    let mut depth = 0usize;
    let mut nested = false;
    let mut i = open;
    while let Some(&b) = css.as_bytes().get(i) {
        match b {
            b'/' if css[i..].starts_with("/*") => {
                i = comment_end(css, i);
                continue;
            }
            b'"' | b'\'' => {
                i = string_end(css, i).0;
                continue;
            }
            b'{' => {
                nested |= depth > 0;
                depth += 1;
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((i, nested));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// A selector or at-rule prelude without the lines that are not CSS (for example the
/// `//` of a script comment).
fn clean_prelude(prelude: &str) -> String {
    let lines: Vec<&str> = prelude
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .collect();
    let joined = lines.join(" ");
    let joined = joined.trim();
    let valid = joined
        .chars()
        .all(|c| !matches!(c, '&' | '<' | '\\' | '{' | '}' | ';') || c == '\\');
    if valid {
        joined.to_owned()
    } else {
        String::new()
    }
}

/// A block with its selector, written to `out`: nested blocks (for `@media`) are cleaned
/// like a style sheet; a declaration block keeps its declarations. `inner` is the text
/// between the braces, `nested` whether it holds nested blocks, and `depth` the nesting of
/// the rules around the block. A block with nested blocks deeper than [`MAX_DEPTH`] is dropped.
fn clean_block(
    selector: &str,
    inner: &str,
    nested: bool,
    keep_url: &dyn Fn(&str) -> bool,
    depth: usize,
    out: &mut String,
) {
    if nested {
        if depth + 1 >= MAX_DEPTH {
            return;
        }
        out.push_str(selector);
        out.push_str(" {\n");
        clean_rules(inner, keep_url, depth + 1, out);
        out.push_str("}\n");
    } else {
        out.push_str(selector);
        out.push_str(" {");
        for declaration in split_declarations(&without_comments(inner)) {
            let d = declaration.trim();
            let d = d.trim_end_matches(';').trim();
            if d.is_empty() || d.starts_with("//") || has_open_string(d) {
                continue;
            }
            if d.contains(':') && !d.contains('<') && urls(d).iter().all(|u| keep_url(u)) {
                out.push(' ');
                out.push_str(d);
                out.push(';');
            }
        }
        out.push_str(" }\n");
    }
}

/// The URLs of `url(...)` in a declaration, without quotes.
pub fn urls(declaration: &str) -> Vec<String> {
    let mut out = Vec::new();
    let lower = declaration.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find("url(") {
        let start = from + i + 4;
        let Some(end) = declaration[start..].find(')') else {
            break;
        };
        let url = declaration[start..start + end]
            .trim()
            .trim_matches(['"', '\''])
            .trim();
        out.push(url.to_owned());
        from = start + end;
    }
    out
}

#[cfg(test)]
#[path = "css_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "css_and_xml_bad_input_tests.rs"]
mod css_and_xml_bad_input_tests;

#[cfg(test)]
#[path = "css_nested_blocks_time_tests.rs"]
mod css_nested_blocks_time_tests;

#[cfg(test)]
#[path = "css_nesting_limit_tests.rs"]
mod css_nesting_limit_tests;
