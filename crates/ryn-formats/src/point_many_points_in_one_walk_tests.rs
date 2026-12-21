//! Many points of one chapter convert in one walk, with the result of each point alone
//! (`docs/security.md`).

use std::time::Duration;

use super::*;
use crate::ChapterText;

const CHAPTER: &str = "<?xml version=\"1.0\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T</title></head>\n<body>\n<h1>The Title</h1>\n<p>First <em>stress</em> and &amp; more.</p>\n<p>Second paragraph, அறம் 😀 end.</p>\n</body></html>";

#[test]
fn the_points_of_every_position_convert_in_one_walk_and_lead_back() {
    let text: Vec<char> = ChapterText::parse(CHAPTER).text().chars().collect();
    let positions: Vec<usize> = (0..text.len()).filter(|&p| text[p] != ' ').collect();
    // Every start and every end, in an order that is not the order of the chapter, and
    // each twice.
    let mut requests: Vec<(usize, bool)> = positions
        .iter()
        .rev()
        .flat_map(|&p| [(p, false), (p + 1, true)])
        .collect();
    requests.extend(requests.clone());
    let points = points_for(CHAPTER, &requests);
    assert_eq!(points.len(), requests.len());
    let texts: Vec<&str> = points
        .iter()
        .map(|p| p.as_deref().expect("each position has a point"))
        .collect();
    let back = positions_for_points(CHAPTER, &texts);
    for (i, &(position, _)) in requests.iter().enumerate() {
        assert_eq!(back[i], Some(position), "point {}", texts[i]);
    }
}

#[test]
fn a_point_without_text_or_form_gives_none_among_others() {
    let points = [
        "/1/4/2/1:0",
        "garbage",
        "/1/4/99/1:0",
        "/1:0",
        "/1/4/2/1:0",
        "/1/4/4/2/1:0",
    ];
    let found = positions_for_points(CHAPTER, &points);
    let one_by_one: Vec<Option<usize>> = points
        .iter()
        .map(|point| positions_for_points(CHAPTER, &[point]).pop().flatten())
        .collect();
    assert_eq!(found, one_by_one);
    assert_eq!(found[0], Some(0));
    assert_eq!(found[1], None);
    assert_eq!(found[2], None);
    assert_eq!(found[3], None);
    assert_eq!(found[4], Some(0));
    assert!(found[5].is_some());
    assert_eq!(
        points_for(CHAPTER, &[(0, true), (10_000, false)]),
        [None, None]
    );
}

#[test]
fn fix_many_points_give_the_positions_of_one_point_each() {
    let text: Vec<char> = ChapterText::parse(CHAPTER).text().chars().collect();
    let mut points: Vec<String> = Vec::new();
    for (p, c) in text.iter().enumerate() {
        if *c == ' ' {
            continue;
        }
        points.extend(point_for(CHAPTER, p, false));
        points.extend(point_for(CHAPTER, p + 1, true));
    }
    // Points that name no text, a point twice, a point after the last character of a
    // chunk, and points that do not read.
    for extra in [
        "/1/4/99/1:0",
        "/1/4/2/1:0",
        "point(/1/4/2/1:0)",
        "/1/4/2/1:9",
        "/1/4/2/1:99",
        "/1/4/4/2:0",
        "/1/4/4/2/2/1:0",
        "/1:0",
        "/1/3:0",
        "garbage",
        "",
    ] {
        points.push(extra.to_owned());
    }
    let refs: Vec<&str> = points.iter().map(String::as_str).collect();
    let found = positions_for_points(CHAPTER, &refs);
    let one_by_one: Vec<Option<usize>> = refs
        .iter()
        .map(|p| position_for_point(CHAPTER, p))
        .collect();
    assert_eq!(found, one_by_one);
    assert!(found.iter().filter(|p| p.is_some()).count() > text.len());
}

#[test]
fn fix_points_of_similar_paths_and_of_the_root_match_as_one_point_each() {
    let html = "<html>a<head></head>b<body><p><i>x</i></p>c<p><i>y</i>z</p></body>d</html>";
    let mut points = Vec::new();
    for steps in [
        "/1", "/1/2", "/1/4", "/1/4/2", "/1/4/2/2", "/1/4/4", "/1/4/4/2",
    ] {
        for chunk in 1..6 {
            for offset in 0..3 {
                points.push(format!("{steps}/{chunk}:{offset}"));
            }
        }
    }
    let refs: Vec<&str> = points.iter().map(String::as_str).collect();
    let one_by_one: Vec<Option<usize>> = refs.iter().map(|p| position_for_point(html, p)).collect();
    assert_eq!(positions_for_points(html, &refs), one_by_one);
}

/// A chapter of 200,000 paragraphs (about 9 MB) and a point at the start and at the end of
/// the first word of 10,000 of them. A walk of the chapter for each point walks it 20,000
/// times.
#[test]
fn fix_the_points_of_many_highlights_of_a_large_chapter_take_one_walk() {
    let paragraphs = 200_000;
    let highlights = 10_000;
    let mut html = String::from("<html><head><title>T</title></head><body>");
    for _ in 0..paragraphs {
        html.push_str("<p>The harbor lights came on one by one.</p>");
    }
    html.push_str("</body></html>");
    let mut points = Vec::new();
    for i in 1..=highlights {
        points.push(format!("/1/4/{}/1:0", 2 * i));
        points.push(format!("/1/4/{}/1:3", 2 * i));
    }
    let html = std::sync::Arc::new(html);
    let points = std::sync::Arc::new(points);
    // A run under nextest took 3.2 s of CPU time (2026-12-18), so the budget of CPU time is
    // about ten times that.
    let found = {
        let (html, points) = (html.clone(), points.clone());
        ryn_test_rules::cpu::within(
            Duration::from_secs(35),
            "the points of 10,000 highlights of one chapter",
            move || {
                let refs: Vec<&str> = points.iter().map(String::as_str).collect();
                positions_for_points(&html, &refs)
            },
        )
    };
    assert_eq!(found.len(), 2 * highlights);
    for at in [0, 1, 2 * highlights - 1] {
        let one = position_for_point(&html, &points[at]);
        assert!(one.is_some());
        assert_eq!(found[at], one, "{}", points[at]);
    }
}
