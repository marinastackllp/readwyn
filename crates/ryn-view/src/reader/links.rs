//! The links of a page: each link is one stop of the keyboard and one node for a screen
//! reader, also when the lines of the page split it (`docs/ui/accessibility.md`, "Links and
//! footnotes").

use std::ops::Range;

use ryn_api::LinkTarget;

use super::layout::{Page, Rect};

/// A link of a page.
#[derive(Debug, Clone, PartialEq)]
pub struct PageLink {
    pub target: LinkTarget,
    /// The text of the link, with a space where a line break took the space between two
    /// of its words.
    pub text: String,
    /// The canonical-text range of the link on the page.
    pub range: Range<u32>,
    /// The box of the link on each of its lines, in the text column of the page, from the
    /// first line to the last.
    pub rects: Vec<Rect>,
}

/// The links of `page` in reading order: the target, the text, the canonical-text range,
/// and a box on each line. A link that the lines split is one link. Two links side by side
/// with the same target are one link too: two links that leave the book to the same
/// address, or two links to the same place of the book. Two links side by side with other
/// targets (another address, another place) stay two links
/// (`adjacent_web_links_merge_only_with_the_same_address`).
pub fn page_links(page: &Page) -> Vec<PageLink> {
    let mut links: Vec<PageLink> = Vec::new();
    // The link that the last fragment is a part of, and the index of its last line.
    let mut open: Option<(PageLink, usize)> = None;
    for (index, line) in page.lines.iter().enumerate() {
        for fragment in &line.fragments {
            let Some(target) = &fragment.link else {
                links.extend(open.take().map(|(link, _)| link));
                continue;
            };
            let rect = Rect {
                x: fragment.x,
                y: line.top,
                width: fragment.width,
                height: line.height,
            };
            // A fragment goes on with the open link if it links to the same place and
            // starts where the link ends, or one character later: a line break takes
            // the space between two words.
            let goes_on = open.as_ref().is_some_and(|(link, _)| {
                link.target == **target
                    && fragment.start >= link.range.end
                    && fragment.start <= link.range.end + 1
            });
            match &mut open {
                Some((link, last)) if goes_on => {
                    if fragment.start > link.range.end {
                        link.text.push(' ');
                    }
                    link.text.push_str(&fragment.text);
                    link.range.end = fragment.end();
                    match link.rects.last_mut() {
                        Some(same) if *last == index => {
                            same.width = fragment.x + fragment.width - same.x;
                        }
                        _ => link.rects.push(rect),
                    }
                    *last = index;
                }
                _ => {
                    links.extend(open.take().map(|(link, _)| link));
                    open = Some((
                        PageLink {
                            target: LinkTarget::clone(target),
                            text: fragment.text.clone(),
                            range: fragment.start..fragment.end(),
                            rects: vec![rect],
                        },
                        index,
                    ));
                }
            }
        }
    }
    links.extend(open.map(|(link, _)| link));
    links
}

#[cfg(test)]
#[path = "links_tests.rs"]
mod tests;
