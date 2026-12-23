use super::*;

fn span(text: &str, x0: f64, x1: f64, baseline: f64, size: f64) -> TextSpan {
    TextSpan {
        text: text.into(),
        x0,
        x1,
        baseline,
        size,
        face: Arc::new(FontFace::default()),
        invisible: false,
        starts: Vec::new(),
        rotation: 0,
    }
}

fn texts(lines: &[Line]) -> Vec<String> {
    lines.iter().map(Line::text).collect()
}

/// Two columns on a page 40,000 points wide: the histogram of the gutter search has
/// bins wider than one point there, and it still finds the gutter.
#[test]
fn reads_two_columns_of_a_page_wider_than_the_bins() {
    let mut spans = vec![span("Title over both", 10_000.0, 30_000.0, 50.0, 14.0)];
    for i in 0..10 {
        let y = 100.0 + 12.0 * f64::from(i);
        spans.push(span(
            &format!("left {i} running text of the column"),
            4_000.0,
            19_000.0,
            y,
            10.0,
        ));
        spans.push(span(
            &format!("right {i} running text of the column"),
            21_000.0,
            36_000.0,
            y,
            10.0,
        ));
    }
    let content = PageContent {
        width: 40_000.0,
        height: 600.0,
        spans,
        ..PageContent::default()
    };
    let lines = page_lines(&content, 0);
    let t = texts(&lines);
    assert_eq!(t[0], "Title over both");
    assert!(t[1].starts_with("left 0"), "{t:?}");
    assert!(t[10].starts_with("left 9"), "{t:?}");
    assert!(t[11].starts_with("right 0"), "{t:?}");
    assert_eq!(lines[11].column, 1);
}

/// A span whose end is left of its start (a negative advance) covers no bin of the
/// gutter search.
#[test]
fn a_fragment_that_ends_before_it_starts_does_not_panic() {
    let mut spans: Vec<TextSpan> = (0..8)
        .map(|i| {
            span(
                &format!("line {i} of running text on the page"),
                40.0,
                400.0,
                100.0 + 12.0 * f64::from(i),
                10.0,
            )
        })
        .collect();
    spans.push(span("backwards", 300.0, 200.0, 300.0, 10.0));
    let content = PageContent {
        width: 500.0,
        height: 600.0,
        spans,
        ..PageContent::default()
    };
    let t = texts(&page_lines(&content, 0));
    assert!(t.iter().any(|l| l.contains("backwards")), "{t:?}");
    assert!(t[0].starts_with("line 0"), "{t:?}");
}

#[test]
fn attaches_each_superscript_to_its_own_line_on_a_long_page() {
    let mut spans = Vec::new();
    for i in 0..2_000 {
        let y = 100.0 + 12.0 * f64::from(i);
        spans.push(span(&format!("Line {i} of the text"), 50.0, 150.0, y, 10.0));
        spans.push(span("1", 150.5, 154.0, y - 4.0, 6.0));
    }
    let content = PageContent {
        width: 400.0,
        height: 100.0 + 12.0 * 2_000.0,
        spans,
        ..PageContent::default()
    };
    let lines = page_lines(&content, 0);
    assert_eq!(lines.len(), 2_000);
    for (i, line) in lines.iter().enumerate() {
        assert_eq!(line.text(), format!("Line {i} of the text1"));
        assert_eq!(line.pieces.last().unwrap().script, Script::Super);
    }
}

/// A page of many one-letter spans beside one huge letter: the window of baselines
/// covers the whole page, and the comparison limit keeps the layout short. Some of the
/// small letters join the huge one as scripts before the limit; no letter is lost.
#[test]
fn a_huge_letter_beside_many_small_fragments_stays_bounded() {
    let mut spans: Vec<TextSpan> = (0..20_000)
        .map(|k| span("a", 50.0, 56.0, 20.0 * (k as f64 + 1.0), 10.0))
        .collect();
    spans.push(span("Z", 100.0, 1e6, 200_000.0, 1e6));
    let content = PageContent {
        width: 2e6,
        height: 1e6,
        spans,
        ..PageContent::default()
    };
    let start = std::time::Instant::now();
    let lines = page_lines(&content, 0);
    let text: String = lines.iter().map(Line::text).collect();
    assert_eq!(text.chars().filter(|&c| c == 'a').count(), 20_000);
    assert_eq!(text.chars().filter(|&c| c == 'Z').count(), 1);
    assert!(
        start.elapsed() < std::time::Duration::from_secs(60),
        "the layout took {:?}",
        start.elapsed()
    );
}

/// Ten rows of two columns of running text on a page 400 points wide.
fn two_columns() -> Vec<TextSpan> {
    let mut spans = Vec::new();
    for i in 0..10 {
        let y = 100.0 + 12.0 * f64::from(i);
        spans.push(span(
            &format!("left {i} running text of the column"),
            40.0,
            190.0,
            y,
            10.0,
        ));
        spans.push(span(
            &format!("right {i} running text of the column"),
            210.0,
            360.0,
            y,
            10.0,
        ));
    }
    spans
}

/// The count of comparisons belongs to the page: a gutter search of a page that is
/// already over the limit finds no gutter, and the recursive column search then reads
/// the page as one column.
#[test]
fn a_page_over_the_comparison_limit_gets_no_gutter() {
    let spans = two_columns();
    let refs: Vec<&TextSpan> = spans.iter().collect();
    let parts = fragments(&refs);
    assert!(find_gutter(&parts, 400.0, &mut 0usize).is_some());
    let mut spent = MAX_PAIR_CHECKS;
    assert_eq!(find_gutter(&parts, 400.0, &mut spent), None);

    let mut out = Vec::new();
    let mut spent = MAX_PAIR_CHECKS;
    order(parts, 0, 400.0, 0.0, 400.0, 0, &mut spent, &mut out);
    assert_eq!(out.len(), 10);
    assert!(out.iter().all(|l| l.column == 0));
}

/// The column search counts the comparisons of every band and depth in one count: the
/// whole search costs more than its first gutter search alone.
#[test]
fn the_comparison_count_runs_through_every_band() {
    let spans = two_columns();
    let refs: Vec<&TextSpan> = spans.iter().collect();
    let parts = fragments(&refs);
    let mut first = 0usize;
    assert!(find_gutter(&parts, 400.0, &mut first).is_some());
    let mut all = 0usize;
    let mut out = Vec::new();
    order(parts, 0, 400.0, 0.0, 400.0, 0, &mut all, &mut out);
    assert!(
        all > first,
        "the whole search counted {all}, the first gutter {first}"
    );
    assert_eq!(out.len(), 20);
    assert!(out[10].text().starts_with("right 0"));
}

/// The script attachment counts into the count of the page, and the column search
/// reads the same count: after steps that used the whole limit, the page gets no
/// gutter.
#[test]
fn the_script_step_spends_the_count_of_the_page() {
    let mut spans = two_columns();
    // A superscript after the first line of the left column.
    spans.push(span("1", 190.5, 194.0, 96.0, 6.0));
    let refs: Vec<&TextSpan> = spans.iter().collect();
    let mut spent = 0usize;
    let parts = attach_scripts(fragments(&refs), &mut spent);
    assert!(spent > 0, "the script step counted nothing");
    assert_eq!(parts.len(), 20);
    assert!(find_gutter(&parts, 400.0, &mut 0usize).is_some());

    let mut spent = MAX_PAIR_CHECKS;
    let parts = merge_drop_caps(parts, &mut spent);
    assert_eq!(find_gutter(&parts, 400.0, &mut spent), None);
}
