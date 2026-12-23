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

#[test]
fn each_letter_of_a_ligature_starts_where_the_ligature_starts() {
    let mut ligature = span("a\u{FB03}n", 10.0, 40.0, 100.0, 10.0);
    ligature.starts = vec![10.0, 20.0, 30.0];
    let piece = piece(&ligature);
    assert_eq!(piece.text, "affin");
    assert_eq!(piece.starts, [10.0, 20.0, 20.0, 20.0, 30.0]);
}

fn texts(lines: &[Line]) -> Vec<String> {
    lines.iter().map(Line::text).collect()
}

#[test]
fn joins_spans_into_lines_with_superscripts() {
    let content = PageContent {
        width: 400.0,
        height: 600.0,
        spans: vec![
            span("Hello", 50.0, 80.0, 100.0, 10.0),
            span("world", 83.0, 110.0, 100.2, 10.0),
            span("1", 110.5, 114.0, 96.0, 6.0),
            span("Next line", 50.0, 100.0, 112.0, 10.0),
        ],
        ..PageContent::default()
    };
    let lines = page_lines(&content, 0);
    assert_eq!(texts(&lines), ["Hello world1", "Next line"]);
    assert_eq!(lines[0].pieces[2].script, Script::Super);
}

#[test]
fn reads_two_columns_in_order() {
    let mut spans = vec![span("Title over both", 100.0, 300.0, 50.0, 14.0)];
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
    let content = PageContent {
        width: 400.0,
        height: 600.0,
        spans,
        ..PageContent::default()
    };
    let lines = page_lines(&content, 0);
    let t = texts(&lines);
    assert_eq!(t[0], "Title over both");
    assert!(t[1].starts_with("left 0"));
    assert!(t[10].starts_with("left 9"));
    assert!(t[11].starts_with("right 0"));
    assert_eq!(lines[11].column, 1);
}

#[test]
fn joins_a_drop_cap_to_its_word() {
    let content = PageContent {
        width: 400.0,
        height: 600.0,
        spans: vec![
            span("T", 50.0, 70.0, 124.0, 36.0),
            span("he first line of text", 74.0, 300.0, 100.0, 10.0),
            span("the second line of text", 74.0, 300.0, 112.0, 10.0),
            span("the third line of text", 74.0, 300.0, 124.0, 10.0),
            span("the fourth line of text", 50.0, 300.0, 136.0, 10.0),
        ],
        ..PageContent::default()
    };
    let lines = page_lines(&content, 0);
    assert_eq!(texts(&lines)[0], "The first line of text");
    assert_eq!(lines.len(), 4);
    assert!(lines.iter().all(|l| (l.x0 - 50.0).abs() < 1e-6));
}

#[test]
fn expands_ligatures() {
    assert_eq!(
        expand_ligatures("\u{FB01}nd e\u{FB03}cient"),
        "find efficient"
    );
}

#[test]
fn a_table_is_not_two_columns() {
    let mut spans = Vec::new();
    for i in 0..10 {
        let y = 100.0 + 12.0 * f64::from(i);
        spans.push(span("cell", 40.0, 60.0, y, 10.0));
        spans.push(span("42", 210.0, 220.0, y, 10.0));
    }
    let content = PageContent {
        width: 400.0,
        height: 600.0,
        spans,
        ..PageContent::default()
    };
    let lines = page_lines(&content, 0);
    assert_eq!(texts(&lines)[0], "cell 42");
}

fn lines_of(spans: Vec<TextSpan>) -> Vec<Line> {
    let content = PageContent {
        width: 400.0,
        height: 600.0,
        spans,
        ..PageContent::default()
    };
    page_lines(&content, 0)
}

#[test]
fn short_lines_beside_a_drop_cap_stay_lines() {
    let lines = lines_of(vec![
        span("T", 50.0, 74.0, 124.0, 44.0),
        span("he sun rose", 76.0, 130.0, 100.0, 10.0),
        span("and shone", 76.0, 122.0, 112.0, 10.0),
        span("upon the sea", 76.0, 134.0, 124.0, 10.0),
    ]);
    assert_eq!(texts(&lines), ["The sun rose", "and shone", "upon the sea"]);
    let pieces = lines.iter().flat_map(|line| &line.pieces);
    assert!(pieces.into_iter().all(|p| p.script == Script::Normal));
}

#[test]
fn a_formula_with_a_large_letter_keeps_its_scripts() {
    let lines = lines_of(vec![
        span("E", 50.0, 66.0, 100.0, 24.0),
        span("2", 66.5, 71.5, 90.0, 10.0),
        span("i", 66.5, 69.5, 105.0, 10.0),
        span("the energy of the body", 50.0, 170.0, 140.0, 12.0),
    ]);
    assert_eq!(lines.len(), 2);
    let scripts: Vec<Script> = lines[0].pieces.iter().map(|p| p.script).collect();
    assert_eq!(scripts, [Script::Normal, Script::Super, Script::Sub]);
}

#[test]
fn the_parts_of_a_row_go_left_to_right_if_one_is_slightly_lower() {
    let lines = lines_of(vec![
        span("Name", 50.0, 80.0, 100.0, 10.0),
        span("Age", 150.0, 170.0, 100.2, 10.0),
        span("City", 250.0, 270.0, 100.0, 10.0),
    ]);
    assert_eq!(texts(&lines), ["Name Age City"]);
}

#[test]
fn a_drop_cap_joins_the_first_word_if_the_words_beside_it_are_slightly_higher() {
    let lines = lines_of(vec![
        span("T", 50.0, 72.0, 124.0, 36.0),
        span("he", 74.0, 82.0, 100.2, 10.0),
        span("old", 91.0, 106.0, 100.0, 10.0),
        span("by", 74.0, 82.0, 112.2, 10.0),
        span("sea", 91.0, 106.0, 112.0, 10.0),
        span("and slept in the long evening", 50.0, 180.0, 136.0, 10.0),
    ]);
    assert_eq!(
        texts(&lines),
        ["The old", "by sea", "and slept in the long evening"]
    );
}

#[test]
fn a_drop_cap_that_is_a_word_keeps_the_space_after_it() {
    let opening = |first_x0: f64, second: &str, second_x0: f64| {
        let lines = lines_of(vec![
            span("I", 50.0, 60.0, 124.0, 36.0),
            span("was born in the year", first_x0, 180.0, 100.0, 10.0),
            span(second, second_x0, 180.0, 112.0, 10.0),
            span("in the city of York", 62.0, 180.0, 124.0, 10.0),
            span("of a good family there", 50.0, 180.0, 136.0, 10.0),
        ]);
        texts(&lines)[0].clone()
    };
    assert_eq!(
        opening(66.0, "sixteen hundred and", 62.0),
        "I was born in the year"
    );
    assert_eq!(
        opening(62.0, "sixteen hundred and", 62.0),
        "Iwas born in the year"
    );
    assert_eq!(
        opening(62.0, "\u{201c}York,\u{201d} he said", 60.0),
        "Iwas born in the year"
    );
}
