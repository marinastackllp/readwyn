use std::ops::Range;

use ryn_formats::refs::full_href;
use ryn_formats::{Token, Tokenizer, local_name, parse_smil};

use super::refs::{NewPaths, start_tag};
use super::source::Source;
use crate::epub_out::{Dc, Metadata};

struct Tag {
    range: Range<usize>,
    name: String,
    attrs: Vec<(String, String)>,
}

struct Open {
    name: String,
    start: usize,
    edits: usize,
    tag: Option<Tag>,
    document: Option<String>,
}

/// `None`: no narration stays. `keep` gets the full path and the decoded fragment of a text.
pub(super) fn kept(
    smil: &str,
    full: &str,
    keep: &mut dyn FnMut(&str, Option<&str>) -> bool,
    new_paths: &NewPaths,
) -> Option<String> {
    let mut names = |href: &str| {
        let (path, fragment) = full_href(full, href);
        keep(&path, fragment.as_deref())
    };
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();
    let mut open: Vec<Open> = Vec::new();
    let mut narrated = false;
    // Each part around a text can take the path of the text. In a real file, the new paths are far
    // smaller than the file.
    let mut left = smil.len().min(new_paths.left());
    let mut tokens = Tokenizer::new(smil);
    while let Some(token) = tokens.next() {
        let range = tokens.token_range();
        match token {
            Token::Start {
                name,
                attrs,
                self_closing,
            } => {
                let local = local_name(name);
                let value = |wanted: &str| {
                    attrs
                        .iter()
                        .find(|(n, _)| local_name(n) == wanted)
                        .map(|(_, v)| v.trim())
                };
                if local == "text" {
                    if let Some(par) = open.last_mut().filter(|o| o.name == "par")
                        && let Some(src) = value("src").filter(|src| names(src))
                    {
                        par.document = src.split('#').next().map(str::to_owned);
                    }
                } else if matches!(local.as_str(), "body" | "seq" | "par") {
                    if self_closing {
                        if local != "body" {
                            edits.push((range, String::new()));
                        }
                        continue;
                    }
                    let gone = value("textref").is_some_and(|href| !names(href));
                    open.push(Open {
                        name: local,
                        start: range.start,
                        edits: edits.len(),
                        tag: gone.then(|| Tag {
                            range,
                            name: name.to_owned(),
                            attrs: attrs
                                .iter()
                                .map(|(n, v)| ((*n).to_owned(), v.clone()))
                                .collect(),
                        }),
                        document: None,
                    });
                }
            }
            Token::End { name } => {
                let Some(closed) = open.pop_if(|o| o.name == local_name(name)) else {
                    continue;
                };
                let document = closed.document.filter(|document| {
                    let attrs = closed.tag.iter().flat_map(|tag| &tag.attrs);
                    let grown = attrs
                        .filter(|(name, _)| local_name(name) == "textref")
                        .map(|(_, old)| document.len().saturating_sub(old.len()))
                        .sum();
                    let rest = left.checked_sub(grown);
                    left = rest.unwrap_or(left);
                    rest.is_some()
                });
                let Some(document) = document else {
                    if closed.name != "body" {
                        edits.truncate(closed.edits);
                        edits.push((closed.start..range.end, String::new()));
                    }
                    continue;
                };
                narrated = true;
                if let Some(mut tag) = closed.tag {
                    for (name, value) in &mut tag.attrs {
                        if local_name(name) == "textref" {
                            value.clone_from(&document);
                        }
                    }
                    edits.push((tag.range, start_tag(&tag.name, &tag.attrs, false)));
                }
                if let Some(parent) = open.last_mut() {
                    parent.document.get_or_insert(document);
                }
            }
            _ => {}
        }
    }
    if !narrated {
        return None;
    }
    edits.sort_by_key(|(range, _)| range.start);
    let mut out = String::with_capacity(smil.len());
    let mut last = 0;
    for (range, new) in edits {
        out.push_str(&smil[last..range.start]);
        out.push_str(&new);
        last = range.end;
    }
    out.push_str(&smil[last..]);
    new_paths.count(smil, &out);
    out.shrink_to_fit();
    Some(out)
}

/// In milliseconds. A clip without an end adds nothing, because only its audio file has the end.
pub(super) fn length(smil: &str, full: &str) -> u64 {
    parse_smil(smil, full)
        .iter()
        .filter_map(|clip| Some(clip.end? - clip.begin))
        .fold(0, u64::saturating_add)
}

/// A package can have one name of each kind.
pub(super) fn add_classes(metadata: &mut Metadata, source: &Source) {
    for (property, class) in &source.overlay_classes {
        let known = metadata.properties.iter().any(|p| &p.name == property);
        if !known && !class.is_empty() {
            metadata.properties.push(Dc::new(property, class.as_str()));
        }
    }
}
