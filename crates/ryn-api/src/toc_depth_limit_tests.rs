//! The depth of a table of contents stays within `MAX_TOC_DEPTH` levels
//! (`docs/security.md`): a deeper entry goes on the deepest level.

use super::*;

fn entry(depth: u32) -> TocEntry {
    TocEntry {
        title: format!("Depth {depth}"),
        depth,
        chapter: 0,
        offset: 0,
    }
}

#[test]
fn a_depth_within_the_levels_stays() {
    assert_eq!(bounded_depth(0), 0);
    assert_eq!(bounded_depth(1), 1);
    assert_eq!(bounded_depth(MAX_TOC_DEPTH - 1), MAX_TOC_DEPTH - 1);
}

#[test]
fn a_deeper_entry_goes_on_the_deepest_level() {
    let mut toc = vec![entry(0), entry(u32::MAX), entry(100_000), entry(1)];
    bound_depths(&mut toc);
    let depths: Vec<u32> = toc.iter().map(|e| e.depth).collect();
    assert_eq!(depths, vec![0, MAX_TOC_DEPTH - 1, MAX_TOC_DEPTH - 1, 1]);
    assert_eq!(MAX_TOC_DEPTH - 1, 63);
}
