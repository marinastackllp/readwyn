//! Changes only `metadata`, and keeps the identifiers: the unique identifier is the key of an
//! obfuscated font.

use std::collections::HashSet;

use ryn_api::SeriesRef;
use ryn_parse::escape::xml;

use crate::markup::{Token, Tokenizer, local_name};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackageDetails {
    pub title: String,
    pub authors: Vec<String>,
    pub series: Option<SeriesRef>,
    pub publisher: Option<String>,
    /// A BCP 47 tag. `None` keeps the languages of the document.
    pub language: Option<String>,
    pub description: Option<String>,
}

// Not UI text: a namespace of XML.
const DC: &str = "http://purl.org/dc/elements/1.1/";

pub fn series_number_text(index: f64) -> String {
    if index.is_finite() && index.fract() == 0.0 && index.abs() < 1e15 {
        format!("{}", index as i64)
    } else {
        index.to_string()
    }
}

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

fn refined<'a>(attrs: &'a [(&str, String)]) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("refines"))
        .and_then(|(_, v)| v.trim().strip_prefix('#'))
}

#[derive(Default)]
struct Found {
    ids: HashSet<String>,
    prefix: Option<String>,
    dc_bound: bool,
    epub3: bool,
    has_metadata: bool,
}

fn find(opf: &str, details: &PackageDetails) -> Found {
    let mut found = Found::default();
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
                    let scope = local == "package" || (local == "metadata" && !self_closing);
                    if scope
                        && !found.has_metadata
                        && let Some((_, uri)) = attrs.iter().find(|(k, _)| *k == "xmlns:dc")
                    {
                        found.dc_bound = uri == DC;
                    }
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
                    break;
                }
            }
            _ => {}
        }
    }
    found
}

fn new_elements(details: &PackageDetails, found: &Found, indent: &str) -> String {
    let dc = if found.dc_bound {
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

#[derive(Default)]
struct Trimmed {
    checked: usize,
    text_end: usize,
}

fn trim_line(out: &mut String, trimmed: &mut Trimmed) {
    let text = out[trimmed.checked..].trim_end_matches([' ', '\t', '\r', '\n']);
    if !text.is_empty() {
        trimmed.text_end = trimmed.checked + text.len();
    }
    if out[..trimmed.text_end].ends_with('>') {
        out.truncate(trimmed.text_end);
    }
    trimmed.checked = out.len();
}

pub fn set_package_details(opf: &str, details: &PackageDetails) -> Option<String> {
    let found = find(opf, details);
    if !found.has_metadata {
        return None;
    }
    let mut out = String::with_capacity(opf.len() + 1024);
    let mut tokens = Tokenizer::new(opf);
    // The end of the source that `out` holds. Comments and declarations give no token, so the text
    // between the tokens is copied too.
    let mut copied = 0usize;
    let mut depth = 0usize;
    let mut skip_to: Option<usize> = None;
    let mut inserted = false;
    let mut trimmed = Trimmed::default();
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
                    trim_line(&mut out, &mut trimmed);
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
                    trim_line(&mut out, &mut trimmed);
                    let line_start = between.rfind('\n').map_or(between.len(), |i| i + 1);
                    let outer = &between[line_start..];
                    let indent = if outer.trim().is_empty() {
                        format!("{outer}  ")
                    } else {
                        "  ".to_owned()
                    };
                    out.push('\n');
                    out.push_str(&new_elements(details, &found, &indent));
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
