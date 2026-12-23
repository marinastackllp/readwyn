//! The recorded narration of a book (EPUB 3 media overlays) in a merge and a split: the
//! `par` elements of a SMIL file whose text a new book holds, and the length of the
//! narration that stays.

use std::ops::Range;

use ryn_formats::refs::full_href;
use ryn_formats::{Token, Tokenizer, local_name, parse_smil};

use super::refs::start_tag;
use super::source::Source;
use crate::epub_out::{Dc, Metadata};

/// A start tag of a SMIL file.
struct Tag {
    range: Range<usize>,
    name: String,
    attrs: Vec<(String, String)>,
}

/// An open `body`, `seq`, or `par` of a SMIL file.
struct Open {
    name: String,
    start: usize,
    /// The edits before the element.
    edits: usize,
    /// The start tag, if its `epub:textref` names a text that is not in the new book.
    tag: Option<Tag>,
    /// The document of the first text of the element that the new book holds, as the SMIL
    /// file writes it.
    document: Option<String>,
}

/// The SMIL file `smil` at the path `full` with only the narration of the texts that
/// `keep` gives: it gets the full path and the decoded fragment of a text.
///
/// - A `par` without a text of the new book goes, and so does a `seq` without a `par`.
/// - The `epub:textref` of a `seq` that stays, but whose text is not in the new book,
///   names the document of the first text of the `seq`.
/// - `None`: no narration stays. A file whose narration stays whole keeps its bytes.
pub(super) fn kept(
    smil: &str,
    full: &str,
    keep: &mut dyn FnMut(&str, Option<&str>) -> bool,
) -> Option<String> {
    let mut names = |href: &str| {
        let (path, fragment) = full_href(full, href);
        keep(&path, fragment.as_deref())
    };
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();
    let mut open: Vec<Open> = Vec::new();
    let mut narrated = false;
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
                let Some(document) = closed.document else {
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
    Some(out)
}

/// The length of the narration of the SMIL file `smil` at the path `full` in
/// milliseconds: the sum of its clips. A clip without an end adds nothing, because only its
/// audio file has the end.
pub(super) fn length(smil: &str, full: &str) -> u64 {
    parse_smil(smil, full)
        .iter()
        .filter_map(|clip| Some(clip.end? - clip.begin))
        .fold(0, u64::saturating_add)
}

/// Gives `metadata` the names of the CSS classes of the active text of `source`. A package
/// can have one name of each kind: a name that `metadata` has stays.
pub(super) fn add_classes(metadata: &mut Metadata, source: &Source) {
    for (property, class) in &source.overlay_classes {
        let known = metadata.properties.iter().any(|p| &p.name == property);
        if !known && !class.is_empty() {
            metadata.properties.push(Dc::new(property, class.as_str()));
        }
    }
}
