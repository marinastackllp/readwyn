//! The place of a position in the table of contents of a book.

use serde::{Deserialize, Serialize};

/// The most levels of a table of contents. Real tables of contents nest a few levels. A
/// deeper entry goes on the deepest level, so a view never indents an entry by a depth
/// that a book or another server chose without a bound (`docs/security.md`). The reader
/// applies it to the table of a book, and the client of another server to the table that
/// the server sends.
pub const MAX_TOC_DEPTH: u32 = 64;

/// `depth` within the [`MAX_TOC_DEPTH`] levels: a deeper entry goes on the deepest level.
pub fn bounded_depth(depth: u32) -> u32 {
    depth.min(MAX_TOC_DEPTH - 1)
}

/// Puts each entry of `toc` within the [`MAX_TOC_DEPTH`] levels ([`bounded_depth`]).
pub fn bound_depths(toc: &mut [TocEntry]) {
    for entry in toc {
        entry.depth = bounded_depth(entry.depth);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TocEntry {
    pub title: String,
    /// 0 for a top-level entry.
    pub depth: u32,
    /// The spine index of the chapter.
    pub chapter: u32,
    /// The canonical-text offset of the target in the chapter.
    pub offset: u32,
}

/// The table-of-contents entry that holds `offset` of `chapter`: the last entry at or
/// before it. Of the entries at the same place, the last one (the deepest) wins. `None`
/// before the first entry.
pub fn current_entry(toc: &[TocEntry], chapter: u32, offset: u32) -> Option<usize> {
    toc.iter()
        .enumerate()
        .filter(|(_, e)| (e.chapter, e.offset) <= (chapter, offset))
        .fold(
            None,
            |best: Option<(usize, &TocEntry)>, (i, e)| match best {
                Some((_, b)) if (b.chapter, b.offset) > (e.chapter, e.offset) => best,
                _ => Some((i, e)),
            },
        )
        .map(|(i, _)| i)
}

/// The part of a title before its first separator: "Book II" of "Book II · Old and
/// Young". A title without a separator stays whole.
pub fn short_title(title: &str) -> &str {
    [" · ", ": ", " — ", " – "]
        .iter()
        .filter_map(|separator| title.find(separator))
        .min()
        .map(|end| title[..end].trim())
        .filter(|short| !short.is_empty())
        .unwrap_or(title.trim())
}

/// The path of the table-of-contents entry that holds `offset` of `chapter`, from the
/// top level: "Book II · Chapter XX". Each entry above the current one gives the part of
/// its title before its own separator (" · ", ": ", " — ", " – "), so "Book II · Old and
/// Young" gives "Book II". `None` before the first entry, and for a blank title.
pub fn chapter_path(toc: &[TocEntry], chapter: u32, offset: u32) -> Option<String> {
    let current = current_entry(toc, chapter, offset)?;
    let title = toc[current].title.trim();
    if title.is_empty() {
        return None;
    }
    // The parent of an entry is the nearest entry before it with a smaller depth.
    let mut parts = vec![title];
    let mut depth = toc[current].depth;
    for entry in toc[..current].iter().rev() {
        if depth == 0 {
            break;
        }
        if entry.depth < depth {
            depth = entry.depth;
            let short = short_title(&entry.title);
            if !short.is_empty() {
                parts.push(short);
            }
        }
    }
    parts.reverse();
    Some(parts.join(" · "))
}

#[cfg(test)]
#[path = "toc_depth_limit_tests.rs"]
mod depth_limit_tests;
