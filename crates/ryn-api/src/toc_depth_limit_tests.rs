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
fn a_deeper_entry_goes_on_the_deepest_level() {
    let mut toc: Vec<TocEntry> = [0, 62, 63, 64, 100_000, u32::MAX, 1].map(entry).into();
    bound_depths(&mut toc);
    let depths: Vec<u32> = toc.iter().map(|e| e.depth).collect();
    assert_eq!(depths, [0, 62, 63, 63, 63, 63, 1]);
}
