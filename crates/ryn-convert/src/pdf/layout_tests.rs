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

fn drawn_from_the_right(text: &str, right: f64, baseline: f64) -> Vec<TextSpan> {
    let letters = text.chars().enumerate();
    letters
        .filter(|(_, c)| *c != ' ')
        .map(|(i, c)| {
            let x1 = right - 6.0 * i as f64;
            span(&c.to_string(), x1 - 6.0, x1, baseline, 10.0)
        })
        .collect()
}

/// `shown` is the line from the left to the right, as the page shows it.
fn drawn_from_the_left(shown: &str, x0: f64, baseline: f64) -> TextSpan {
    let x1 = x0 + 6.0 * shown.chars().count() as f64;
    let mut line = span(shown, x0, x1, baseline, 10.0);
    line.starts = (0..shown.chars().count())
        .map(|i| (x0 + 6.0 * i as f64) as f32)
        .collect();
    line
}

fn shown_from_the_left(shown: &str) -> String {
    let lines = lines_of(vec![drawn_from_the_left(shown, 40.0, 100.0)]);
    texts(&lines).join("|")
}

#[test]
fn a_hebrew_line_reads_from_right_to_left() {
    let letters = lines_of(drawn_from_the_right("שלום", 124.0, 100.0));
    assert_eq!(texts(&letters), ["שלום"]);
    let words = lines_of(drawn_from_the_right("שלום לכל הקוראים", 300.0, 100.0));
    assert_eq!(texts(&words), ["שלום לכל הקוראים"]);
    assert_eq!(shown_from_the_left("םיארוקה לכל םולש"), "שלום לכל הקוראים");
}

#[test]
fn numbers_and_latin_words_keep_their_order_in_a_right_to_left_line() {
    for (shown, text) in [
        ("2026 תנשב םולש", "שלום בשנת 2026"),
        ("הזה רפסב 3.14 אוה", "הוא 3.14 בספר הזה"),
        ("ץראב 10-12 םיאליג", "גילאים 10-12 בארץ"),
        ("ריחמהמ 50% החנה", "הנחה 50% מהמחיר"),
        ("הנכות Windows 11 תכרעמ", "מערכת Windows 11 תוכנה"),
        ("(ןורחא) קרפ", "פרק (אחרון)"),
        ("12-10 ةحفص", "صفحة 10-12"),
        ("2026/05/01 خيرات", "تاريخ 2026/05/01"),
        ("ךכ ןעוט Smith (2020) רפסה", "הספר Smith (2020) טוען כך"),
        ("אוה Smith (ךרעב 2020)", "(2020 בערך) Smith הוא"),
        ("הלעפהה תכרעמ איה Windows .1", "1. Windows היא מערכת ההפעלה"),
        ("בושיח ןויליג אוה Excel (2", "2) Excel הוא גיליון חישוב"),
        ("תיבה לא) ךלהו (ובש", "שבו) והלך (אל הבית"),
    ] {
        assert_eq!(shown_from_the_left(shown), text);
    }
}

#[test]
fn a_page_whose_brackets_are_correct_keeps_them() {
    let page = lines_of(vec![
        drawn_from_the_left(")ןורחא( קרפ", 40.0, 100.0),
        drawn_from_the_left("תיבה לא( ךלהו )ובש", 40.0, 112.0),
    ]);
    assert_eq!(texts(&page), ["פרק (אחרון)", "שבו) והלך (אל הבית"]);
}

#[test]
fn a_right_to_left_word_reads_in_its_order_in_a_latin_line() {
    assert_eq!(
        shown_from_the_left("The word םולש ברע means good evening here"),
        "The word ערב שלום means good evening here"
    );
    let mut page: Vec<TextSpan> = (0..6)
        .map(|i| {
            let line = "The book gives each verse in two languages.";
            drawn_from_the_left(line, 40.0, 100.0 + 12.0 * f64::from(i))
        })
        .collect();
    page.push(drawn_from_the_left("2 קרפ תישארב", 40.0, 172.0));
    assert_eq!(texts(&lines_of(page))[6], "בראשית פרק 2");
}

fn last_line_of_a_hebrew_page(spans: Vec<TextSpan>) -> String {
    let mut page: Vec<TextSpan> = (0..6)
        .flat_map(|i| {
            let baseline = 100.0 + 12.0 * f64::from(i);
            drawn_from_the_right("שלום לכל הקוראים של הספר הזה בעברית", 300.0, baseline)
        })
        .collect();
    page.extend(spans);
    texts(&lines_of(page)).split_off(6).join("|")
}

#[test]
fn a_latin_line_of_a_hebrew_page_reads_from_left_to_right() {
    let line = last_line_of_a_hebrew_page(vec![
        drawn_from_the_left("First", 40.0, 172.0),
        drawn_from_the_left("edition 2026", 76.0, 172.0),
    ]);
    assert_eq!(line, "First edition 2026");
    let line = drawn_from_the_left("The word םולש means good evening here", 40.0, 172.0);
    assert_eq!(
        last_line_of_a_hebrew_page(vec![line]),
        "The word שלום means good evening here"
    );
}

#[test]
fn a_line_with_long_latin_words_keeps_the_direction_of_its_hebrew_page() {
    for (shown, text) in [
        (".Microsoft Windows לש", "של Microsoft Windows."),
        ("Friedrich Nietzsche תאמ", "מאת Friedrich Nietzsche"),
        ("לק JavaScript Programming", "JavaScript Programming קל"),
        ("JavaScript .1", "1. JavaScript"),
    ] {
        let line = drawn_from_the_left(shown, 40.0, 172.0);
        assert_eq!(last_line_of_a_hebrew_page(vec![line]), text);
    }
    let row = vec![
        drawn_from_the_left("Excel-ב", 40.0, 172.0),
        drawn_from_the_left("הנכות", 200.0, 172.0),
    ];
    assert_eq!(last_line_of_a_hebrew_page(row), "תוכנה ב-Excel");
}

#[test]
fn arabic_letter_forms_become_the_letters_of_the_word() {
    assert_eq!(shown_from_the_left("\u{FEE1}\u{FEFC}\u{FEB3}"), "سلام");
}

#[test]
fn a_point_of_a_hebrew_letter_stays_with_its_letter() {
    let mut line = drawn_from_the_left("ם\u{5B8}\u{5E9}", 40.0, 100.0);
    line.starts = vec![40.0, 46.0, 46.0];
    line.x1 = 52.0;
    assert_eq!(texts(&lines_of(vec![line])), ["ש\u{5B8}ם"]);
}

#[test]
fn the_right_column_of_a_hebrew_page_reads_first() {
    let mut spans = Vec::new();
    for i in 0..10 {
        let baseline = 100.0 + 12.0 * f64::from(i);
        spans.push(drawn_from_the_left(
            "השמאלי הטור של הבא הטקסט",
            40.0,
            baseline,
        ));
        spans.push(drawn_from_the_left(
            "הימני הטור של הבא הטקסט",
            210.0,
            baseline,
        ));
    }
    let lines = texts(&lines_of(spans));
    assert_eq!(lines.len(), 20);
    let reversed = |text: &str| -> String { text.chars().rev().collect() };
    assert_eq!(lines[9], reversed("הימני הטור של הבא הטקסט"));
    assert_eq!(lines[10], reversed("השמאלי הטור של הבא הטקסט"));
}

#[test]
fn a_latin_phrase_of_two_fonts_leaves_no_wide_gap_in_a_right_to_left_line() {
    let mut spans = drawn_from_the_right("שלום לכל הקוראים של הספר הזה בעברית", 280.0, 112.0);
    spans.extend([
        drawn_from_the_left("ירבעה רפסה", 216.0, 100.0),
        drawn_from_the_left("A Long Story", 60.0, 100.0),
        drawn_from_the_left("in Two Parts", 138.0, 100.0),
        drawn_from_the_left("רכמנ", 30.0, 100.0),
    ]);
    let lines = lines_of(spans);
    assert_eq!(
        texts(&lines)[..1],
        ["הספר העברי A Long Story in Two Parts נמכר"]
    );
    let gaps = lines[0].pieces.windows(2).map(|w| w[1].x0 - w[0].x1);
    assert!(gaps.into_iter().all(|gap| (0.0..=6.0).contains(&gap)));
}
