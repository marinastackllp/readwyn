use serde::{Deserialize, Serialize};

/// A deeper entry goes on the deepest level, so a view never indents an entry by a depth that a
/// book or another server chose without a bound.
pub const MAX_TOC_DEPTH: u32 = 64;

pub fn bounded_depth(depth: u32) -> u32 {
    depth.min(MAX_TOC_DEPTH - 1)
}

pub fn bound_depths(toc: &mut [TocEntry]) {
    for entry in toc {
        entry.depth = bounded_depth(entry.depth);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TocEntry {
    pub title: String,
    pub depth: u32,
    pub chapter: u32,
    pub offset: u32,
}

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

pub fn short_title(title: &str) -> &str {
    [" · ", ": ", " — ", " – "]
        .iter()
        .filter_map(|separator| title.find(separator))
        .min()
        .map(|end| title[..end].trim())
        .filter(|short| !short.is_empty())
        .unwrap_or(title.trim())
}

pub fn chapter_path(toc: &[TocEntry], chapter: u32, offset: u32) -> Option<String> {
    let current = current_entry(toc, chapter, offset)?;
    let title = toc[current].title.trim();
    if title.is_empty() {
        return None;
    }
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
