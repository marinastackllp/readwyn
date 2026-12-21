use super::*;
use crate::ChapterText;

const CHAPTER: &str = "<?xml version=\"1.0\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T</title></head>\n<body>\n<h1>The Title</h1>\n<p>First <em>stress</em> and &amp; more.</p>\n<p>Second paragraph, அறம் 😀 end.</p>\n</body></html>";

#[test]
fn a_point_goes_down_elements_and_text_chunks() {
    let text = ChapterText::parse(CHAPTER).text();
    let at = |s: &str| text[..text.find(s).unwrap()].chars().count();
    // "The" is the first text of h1, the first child of body (the second child of
    // html).
    assert_eq!(
        point_for(CHAPTER, at("The Title"), false).as_deref(),
        Some("/1/4/2/1:0")
    );
    // "stress" is inside em, the first child of the first p.
    assert_eq!(
        point_for(CHAPTER, at("stress"), false).as_deref(),
        Some("/1/4/4/2/1:0")
    );
    // "and" follows em: the third chunk of p, after the space.
    assert_eq!(
        point_for(CHAPTER, at("and"), false).as_deref(),
        Some("/1/4/4/3:1")
    );
    // The end of "more." counts the decoded "&" as one unit.
    assert_eq!(
        point_for(CHAPTER, at("more.") + 5, true).as_deref(),
        Some("/1/4/4/3:12")
    );
    // UTF-16 units: the emoji counts two.
    assert_eq!(
        point_for(CHAPTER, at("end."), false).as_deref(),
        Some("/1/4/6/1:26")
    );
}

#[test]
fn points_and_positions_convert_both_ways() {
    let text: Vec<char> = ChapterText::parse(CHAPTER).text().chars().collect();
    for (p, c) in text.iter().enumerate() {
        if *c == ' ' {
            continue;
        }
        let start = point_for(CHAPTER, p, false).unwrap();
        assert_eq!(
            position_for_point(CHAPTER, &start),
            Some(p),
            "start {start}"
        );
        let end = point_for(CHAPTER, p + 1, true).unwrap();
        assert_eq!(position_for_point(CHAPTER, &end), Some(p + 1), "end {end}");
    }
    let (file, point) = split_container_path("OEBPS/text/ch1.xhtml#point(/1/4/2/1:0)").unwrap();
    assert_eq!((file, point), ("OEBPS/text/ch1.xhtml", "/1/4/2/1:0"));
    assert_eq!(position_for_point(CHAPTER, "point(/1/4/2/1:0)"), Some(0));
    assert_eq!(position_for_point(CHAPTER, "/1/4/99/1:0"), None);
    assert_eq!(position_for_point(CHAPTER, "garbage"), None);
}

#[test]
fn a_point_matches_only_its_own_path_after_the_walk_leaves_a_similar_one() {
    let html =
        "<html><head><title>T</title></head><body><p><em>x</em></p><p><em>y</em></p></body></html>";
    let text = ChapterText::parse(html).text();
    let x = text.find('x').unwrap();
    let y = text.find('y').unwrap();
    assert_eq!(position_for_point(html, "/1/4/2/2/1:0"), Some(x));
    assert_eq!(position_for_point(html, "/1/4/4/2/1:0"), Some(y));
    assert_eq!(position_for_point(html, "/1/4/4/2/1:1"), Some(y + 1));
    assert_eq!(position_for_point(html, "/1/4/4/1:0"), None);
    assert_eq!(position_for_point(html, "/1/4/4/2/2/1:0"), None);
    assert_eq!(position_for_point(html, "/1/4/4/2/3:0"), None);
    assert_eq!(point_for(html, y, false).as_deref(), Some("/1/4/4/2/1:0"));
}
