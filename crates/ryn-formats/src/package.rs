//! Writes the details of a book into the package document (OPF) of an EPUB: the copy of
//! the book that "Send to device" gives a Kobo carries the details of the library
//! (`docs/devices/kobo.md`, "The details of a sent book").
//!
//! The rewrite changes only the `metadata` element. It replaces the titles, the creators,
//! the publishers, the descriptions, the series (calibre's `meta` elements and the EPUB 3
//! collection), and, if the details give a language, the languages, with every `meta`
//! element that refines one of them. Every other part of the document stays byte for
//! byte: the identifiers (an obfuscated font is keyed by the unique identifier), the
//! manifest, the spine, and the guide.

use std::collections::HashSet;

use ryn_api::SeriesRef;
use ryn_parse::escape::xml;

use crate::markup::{Token, Tokenizer, local_name};

/// The details of a book that a send writes into its package document.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackageDetails {
    pub title: String,
    /// The authors in order. An empty list writes no creator.
    pub authors: Vec<String>,
    /// `None` writes no series.
    pub series: Option<SeriesRef>,
    /// `None` writes no publisher.
    pub publisher: Option<String>,
    /// A BCP 47 tag, for example `en`. `None` keeps the languages of the document.
    pub language: Option<String>,
    /// Plain text. `None` writes no description.
    pub description: Option<String>,
}

/// The namespace of the Dublin Core elements.
// Not UI text: a namespace of XML.
const DC: &str = "http://purl.org/dc/elements/1.1/";

/// The number of a book in its series as a package document writes it: `2`, `2.5`.
pub fn series_number_text(index: f64) -> String {
    if index.is_finite() && index.fract() == 0.0 && index.abs() < 1e15 {
        format!("{}", index as i64)
    } else {
        index.to_string()
    }
}

/// A child of `metadata` that the details replace, by its local name and attributes.
fn replaced(name: &str, attrs: &[(&str, String)], details: &PackageDetails) -> bool {
    let attr = |key: &str| {
        attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.trim())
    };
    match name {
        "title" | "creator" | "publisher" | "description" => true,
        "language" => details.language.is_some(),
        "meta" => {
            // Not UI text: the names of the series of calibre and of EPUB 3.
            matches!(
                attr("name"),
                Some("calibre:series" | "calibre:series_index")
            ) || attr("property") == Some("belongs-to-collection")
        }
        _ => false,
    }
}

/// The ID that a `meta` element refines, without the `#`.
fn refined<'a>(attrs: &'a [(&str, String)]) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("refines"))
        .and_then(|(_, v)| v.trim().strip_prefix('#'))
}

/// The parts of the `metadata` element that the first walk finds.
#[derive(Default)]
struct Found {
    /// The IDs of the replaced elements: a `meta` element that refines one goes too.
    ids: HashSet<String>,
    /// The prefix of the `metadata` element (`opf` of `opf:metadata`), for the new `meta`
    /// elements.
    prefix: Option<String>,
    /// The major version of the package, from its `version` attribute.
    epub3: bool,
    has_metadata: bool,
}

fn find(opf: &str, details: &PackageDetails) -> Found {
    let mut found = Found::default();
    // The depth of elements inside `metadata`: 0 is outside, 1 is the element itself.
    let mut depth = 0usize;
    for token in Tokenizer::new(opf) {
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let local = local_name(name);
                if depth == 0 {
                    if local == "package" {
                        found.epub3 = attrs.iter().any(|(k, v)| {
                            k.eq_ignore_ascii_case("version") && v.trim().starts_with('3')
                        });
                    }
                    if local == "metadata" && !self_closing && !found.has_metadata {
                        found.has_metadata = true;
                        found.prefix = name.rsplit_once(':').map(|(p, _)| p.to_owned());
                        depth = 1;
                    }
                    continue;
                }
                if depth == 1
                    && replaced(&local, &attrs, details)
                    && let Some((_, id)) = attrs.iter().find(|(k, _)| k.eq_ignore_ascii_case("id"))
                {
                    found.ids.insert(id.trim().to_owned());
                }
                if !self_closing {
                    depth += 1;
                }
            }
            Token::End { name } if depth > 0 => {
                depth -= 1;
                if depth == 0 && local_name(name) != "metadata" {
                    // An end tag that does not match: the walk keeps going outside.
                    break;
                }
            }
            _ => {}
        }
    }
    found
}

/// The new elements of the details, each on its own line, indented as `indent`.
fn new_elements(details: &PackageDetails, found: &Found, dc_bound: bool, indent: &str) -> String {
    let dc = if dc_bound {
        String::new()
    } else {
        format!(" xmlns:dc=\"{DC}\"")
    };
    let meta = match &found.prefix {
        Some(prefix) => format!("{prefix}:meta"),
        None => "meta".to_owned(),
    };
    let mut lines = vec![format!("<dc:title{dc}>{}</dc:title>", xml(&details.title))];
    for (n, author) in details.authors.iter().enumerate() {
        if found.epub3 {
            let id = format!("readwyn-creator-{}", n + 1);
            lines.push(format!(
                "<dc:creator{dc} id=\"{id}\">{}</dc:creator>",
                xml(author)
            ));
            lines.push(format!(
                "<{meta} refines=\"#{id}\" property=\"role\" scheme=\"marc:relators\">aut</{meta}>"
            ));
        } else {
            lines.push(format!("<dc:creator{dc}>{}</dc:creator>", xml(author)));
        }
    }
    if let Some(language) = &details.language {
        lines.push(format!("<dc:language{dc}>{}</dc:language>", xml(language)));
    }
    if let Some(publisher) = &details.publisher {
        lines.push(format!(
            "<dc:publisher{dc}>{}</dc:publisher>",
            xml(publisher)
        ));
    }
    if let Some(description) = &details.description {
        lines.push(format!(
            "<dc:description{dc}>{}</dc:description>",
            xml(description)
        ));
    }
    if let Some(series) = &details.series {
        let number = series_number_text(series.index);
        let name = xml(&series.name);
        lines.push(format!(
            "<{meta} name=\"calibre:series\" content=\"{name}\"/>"
        ));
        lines.push(format!(
            "<{meta} name=\"calibre:series_index\" content=\"{number}\"/>"
        ));
        if found.epub3 {
            lines.push(format!(
                "<{meta} property=\"belongs-to-collection\" id=\"readwyn-series\">{name}</{meta}>"
            ));
            lines.push(format!(
                "<{meta} refines=\"#readwyn-series\" property=\"collection-type\">series</{meta}>"
            ));
            lines.push(format!(
                "<{meta} refines=\"#readwyn-series\" property=\"group-position\">{number}</{meta}>"
            ));
        }
    }
    lines
        .iter()
        .map(|line| format!("{indent}{line}\n"))
        .collect()
}

/// Removes the whitespace at the end of `out` back to the end of the last tag, so that a
/// removed element leaves no empty line.
fn trim_line(out: &mut String) {
    let kept = out.trim_end_matches([' ', '\t', '\r', '\n']).len();
    if out[..kept].ends_with('>') {
        out.truncate(kept);
    }
}

/// The package document `opf` with `details` in its `metadata` element. `None` if the
/// document has no `metadata` element with an end tag: the caller keeps the document.
pub fn set_package_details(opf: &str, details: &PackageDetails) -> Option<String> {
    let found = find(opf, details);
    if !found.has_metadata {
        return None;
    }
    let dc_bound =
        opf.contains(&format!("xmlns:dc=\"{DC}\"")) || opf.contains(&format!("xmlns:dc='{DC}'"));
    let mut out = String::with_capacity(opf.len() + 1024);
    let mut tokens = Tokenizer::new(opf);
    // The end of the source that `out` holds. Comments and declarations, which give no
    // token, are copied with the text between the tokens.
    let mut copied = 0usize;
    let mut depth = 0usize;
    // While a replaced element is skipped: the depth at which it ends.
    let mut skip_to: Option<usize> = None;
    let mut inserted = false;
    while let Some(token) = tokens.next() {
        let range = tokens.token_range();
        let between = &opf[copied..range.start];
        if skip_to.is_none() {
            out.push_str(between);
        }
        copied = range.end;
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let local = local_name(name);
                if depth == 0 {
                    if local == "metadata" && !self_closing && !inserted {
                        depth = 1;
                    }
                    out.push_str(&opf[range]);
                    continue;
                }
                if skip_to.is_none()
                    && depth == 1
                    && (replaced(&local, &attrs, details)
                        || (local == "meta"
                            && refined(&attrs).is_some_and(|id| found.ids.contains(id))))
                {
                    trim_line(&mut out);
                    if !self_closing {
                        skip_to = Some(depth);
                        depth += 1;
                    }
                    continue;
                }
                if skip_to.is_none() {
                    out.push_str(&opf[range]);
                }
                if !self_closing {
                    depth += 1;
                }
            }
            Token::End { .. } if depth > 0 => {
                depth -= 1;
                if skip_to == Some(depth) {
                    skip_to = None;
                    continue;
                }
                if skip_to.is_some() {
                    continue;
                }
                if depth == 0 && !inserted {
                    inserted = true;
                    // The new elements go before the end tag, indented as the line of
                    // the end tag and one step more.
                    trim_line(&mut out);
                    let line_start = between.rfind('\n').map_or(between.len(), |i| i + 1);
                    let outer = &between[line_start..];
                    let indent = if outer.trim().is_empty() {
                        format!("{outer}  ")
                    } else {
                        "  ".to_owned()
                    };
                    out.push('\n');
                    out.push_str(&new_elements(details, &found, dc_bound, &indent));
                    out.push_str(if outer.trim().is_empty() { outer } else { "" });
                }
                out.push_str(&opf[range]);
            }
            _ => {
                if skip_to.is_none() {
                    out.push_str(&opf[range]);
                }
            }
        }
    }
    if !inserted {
        return None;
    }
    out.push_str(&opf[copied..]);
    Some(out)
}

#[cfg(test)]
#[path = "package_tests.rs"]
mod tests;
