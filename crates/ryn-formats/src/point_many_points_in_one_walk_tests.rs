use std::time::Duration;

use super::*;

const CHAPTER: &str = "<html><head><title>T</title></head>\n<body>\n<h1>The Title</h1>\n<p>First <em>stress</em> and &amp; more.</p>\n</body></html>";

#[test]
fn a_point_without_text_or_form_gives_none_among_others() {
    let points = [
        ("/1/4/2/1:0", Some(0)),
        ("garbage", None),
        ("", None),
        ("/1/4/99/1:0", None),
        ("/1:0", None),
        ("/1/5:0", None),
        ("/1/3:0", Some(0)),
        ("/1/4/2/1:0", Some(0)),
        ("point(/1/4/2/1:0)", Some(0)),
        ("/1/4/2/1:9", Some(9)),
        ("/1/4/2/1:99", None),
        ("/1/4/4/2:0", None),
        ("/1/4/4/2/1:0", Some(16)),
        ("/1/4/4/2/2/1:0", None),
    ];
    let (names, expected): (Vec<&str>, Vec<Option<usize>>) = points.into_iter().unzip();
    let found = positions_for_points(CHAPTER, &names);
    for ((point, found), expected) in names.iter().zip(found).zip(expected) {
        assert_eq!(found, expected, "{point:?}");
    }
    assert_eq!(
        points_for(CHAPTER, &[(0, true), (10_000, false)]),
        [None, None]
    );
}

#[test]
fn fix_the_points_of_many_highlights_of_a_large_chapter_take_one_walk() {
    const PARAGRAPHS: usize = 500;
    let html = format!(
        "<html><head><title>T</title></head><body>{}</body></html>",
        "<p>The harbor lights.</p>".repeat(PARAGRAPHS)
    );
    let points: Vec<String> = (1..=PARAGRAPHS)
        .map(|i| format!("/1/4/{}/1:3", 2 * i))
        .collect();
    let found = ryn_test_rules::cpu::within(
        Duration::from_millis(300),
        "the points of 500 highlights of one chapter",
        move || {
            let points: Vec<&str> = points.iter().map(String::as_str).collect();
            positions_for_points(&html, &points)
        },
    );
    let paragraph = "The harbor lights. ".len();
    let expected: Vec<Option<usize>> = (0..PARAGRAPHS).map(|i| Some(i * paragraph + 3)).collect();
    assert_eq!(found, expected);
}
