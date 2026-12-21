//! The styles of a book, for its line of `corpus/book-styles.json`: the kinds of styled
//! text that its chapters hold, from their elements, their `epub:type`, and their classes.

use std::collections::BTreeSet;
use std::path::Path;

use ryn_formats::{Epub, WalkEvent, walk};

/// The style of one element, if it has one that the measure counts.
pub fn style_of(name: &str, attrs: &[(&str, String)]) -> Vec<&'static str> {
    let value = |key: &str| {
        attrs
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.to_ascii_lowercase())
            .unwrap_or_default()
    };
    let words = format!("{} {}", value("epub:type"), value("class"));
    let has = |word: &str| words.contains(word);
    let mut out = Vec::new();
    match name {
        "table" => out.push("table"),
        "hr" => out.push("scene break"),
        "img" | "image" | "svg" => out.push("picture"),
        "blockquote" => out.push("block quotation"),
        "ol" | "ul" => out.push("list"),
        "dl" => out.push("definition list"),
        "math" => out.push("formula"),
        "pre" => out.push("preformatted text"),
        _ => {}
    }
    if has("poem") || has("verse") || has("song") || has("hymn") || has("stanza") {
        out.push("poetry");
    }
    if has("letter") {
        out.push("letter");
    }
    if has("signature") || has("valediction") || has("salutation") {
        out.push("signature");
    }
    if has("epigraph") {
        out.push("epigraph");
    }
    if has("dedication") {
        out.push("dedication");
    }
    if has("drama") || has("persona") || has("stage-direction") || has("stagedir") {
        out.push("drama");
    }
    if has("titlepage") || has("halftitle") {
        out.push("title page");
    }
    if has("footnote") || has("endnote") || has("noteref") {
        out.push("notes");
    }
    if has("smallcaps") || has("small-caps") || words.split_whitespace().any(|w| w == "sc") {
        out.push("small capitals");
    }
    if has("center") || has("centre") {
        out.push("centred text");
    }
    if words
        .split_whitespace()
        .any(|w| w.starts_with("right") || w.ends_with("-right") || w.contains("align-right"))
    {
        out.push("right-aligned text");
    }
    if has("index") {
        out.push("index");
    }
    out
}

/// The styles of the book at `path`, sorted.
pub fn describe(path: &Path) -> Result<Vec<String>, String> {
    let mut book = Epub::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut styles = BTreeSet::new();
    for document in book.spine_documents() {
        let Ok(Some(bytes)) = book.read_entry(&document) else {
            continue;
        };
        let html = ryn_formats::decode_text_file(&bytes);
        walk(&html, &mut |event| {
            if let WalkEvent::Open {
                name,
                attrs,
                in_head: false,
                ..
            } = event
            {
                styles.extend(style_of(name, attrs));
            }
        });
    }
    Ok(styles.into_iter().map(str::to_owned).collect())
}

#[cfg(test)]
#[path = "describe_tests.rs"]
mod tests;
