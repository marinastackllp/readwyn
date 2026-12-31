use super::*;

fn line(top: f32, height: f32) -> Line {
    Line {
        top,
        height,
        baseline: height * 0.8,
        fragments: Vec::new(),
        marker: None,
        hyphen: None,
        goes_on: false,
        generated: Vec::new(),
    }
}

#[test]
fn a_table_row_with_a_line_at_an_infinite_top_ends() {
    let config = LayoutConfig {
        width: 560.0,
        height: 700.0,
        font_size: 19.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
    };
    let mut pager = Pager::new(config, &RenderChapter::default());
    let lines = vec![line(0.0, f32::INFINITY), line(f32::INFINITY, f32::INFINITY)];
    place_row(
        &mut pager,
        lines,
        Vec::new(),
        f32::INFINITY,
        7.6,
        Some((0.0, 560.0)),
        &[],
    );
    let placed: usize = pager.pages.iter().map(|p| p.lines.len()).sum();
    let pages = pager.pages.len();
    assert_eq!(placed, 2, "both lines of the row are on a page");
    assert!(pages <= 3, "the row takes a few pages, not {pages}");
    assert!(
        pager.y.is_finite(),
        "the next block starts at a finite place: {}",
        pager.y
    );
}
