use super::*;
use crate::ChapterText;

const CHAPTER: &str = "<?xml version=\"1.0\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T</title></head>\n<body>\n<h1>The Title</h1>\n<p>First <em>stress</em> and &amp; more.</p>\n<p>Second paragraph, அறம் 😀 end.</p>\n</body></html>";

#[test]
fn a_point_goes_down_elements_and_text_chunks() {
    let text = ChapterText::parse(CHAPTER).text();
    let at = |s: &str| text[..text.find(s).unwrap()].chars().count();
    assert_eq!(
        point_for(CHAPTER, at("The Title"), false).as_deref(),
        Some("/1/4/2/1:0")
    );
    assert_eq!(
        point_for(CHAPTER, at("stress"), false).as_deref(),
        Some("/1/4/4/2/1:0")
    );
    assert_eq!(
        point_for(CHAPTER, at("and"), false).as_deref(),
        Some("/1/4/4/3:1")
    );
    assert_eq!(
        point_for(CHAPTER, at("more.") + 5, true).as_deref(),
        Some("/1/4/4/3:12")
    );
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

#[test]
fn a_point_after_a_blank_at_the_end_of_a_text_chunk_has_a_position() {
    let quoted = |html: &str, start: &str, end: &str, quote: &str| {
        let chapter = ChapterText::parse(html);
        let from = position_for_point(html, start)?;
        let to = position_for_point(html, end)?;
        Some(chapter.slice(chapter.quote(from..to, quote)?))
    };
    for (start, end, quote) in [
        ("/1/4/4/1:0", "/1/4/4/1:6", "First"),
        ("/1/4/4/1:6", "/1/4/4/2/1:6", "stress"),
        ("/1/4/4/1:6", "/1/4/4/3:12", "stress and & more."),
    ] {
        assert_eq!(
            quoted(CHAPTER, start, end, quote).as_deref(),
            Some(quote),
            "{start} to {end}"
        );
    }
    let last = "<html><head><title>T</title></head><body><p>The end \n</p></body></html>";
    assert_eq!(
        quoted(last, "/1/4/2/1:0", "/1/4/2/1:9", "The end").as_deref(),
        Some("The end")
    );
}
