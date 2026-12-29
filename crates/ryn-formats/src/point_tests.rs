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
    let mut places: Vec<(usize, bool)> = (0..text.len())
        .rev()
        .filter(|&p| text[p] != ' ')
        .flat_map(|p| [(p, false), (p + 1, true)])
        .collect();
    places.extend(places.clone());
    let points = points_for(CHAPTER, &places);
    assert_eq!(points.len(), places.len());
    let points: Vec<&str> = points
        .iter()
        .map(|point| point.as_deref().expect("each place has a point"))
        .collect();
    let back = positions_for_points(CHAPTER, &points);
    assert_eq!(back.len(), places.len());
    for ((point, back), (place, end)) in points.iter().zip(back).zip(places) {
        assert_eq!(back, Some(place), "{point}, end: {end}");
    }
    let (file, point) = split_container_path("OEBPS/text/ch1.xhtml#point(/1/4/2/1:0)").unwrap();
    assert_eq!((file, point), ("OEBPS/text/ch1.xhtml", "/1/4/2/1:0"));
    assert_eq!(position_for_point(CHAPTER, "point(/1/4/2/1:0)"), Some(0));
    assert_eq!(position_for_point(CHAPTER, "garbage"), None);
}

#[test]
fn a_point_matches_only_its_own_path_after_the_walk_leaves_a_similar_one() {
    let html = "<html>a<head></head>b<body><p><i>x</i></p>c<p><i>y</i>z</p></body>d</html>";
    let text = ChapterText::parse(html).text();
    let at = |c: char| text.chars().position(|t| t == c);
    let after = |c: char| at(c).map(|p| p + 1);
    let cases = [
        ("/1/1:0", at('a')),
        ("/1/2/1:0", None),
        ("/1/3:0", at('b')),
        ("/1/4/1:0", None),
        ("/1/4/2/1:0", None),
        ("/1/4/2/2/1:0", at('x')),
        ("/1/4/2/2/3:0", None),
        ("/1/4/2/3:0", None),
        ("/1/4/3:0", at('c')),
        ("/1/4/4/1:0", None),
        ("/1/4/4/2/1:0", at('y')),
        ("/1/4/4/2/1:1", after('y')),
        ("/1/4/4/2/2/1:0", None),
        ("/1/4/4/2/3:0", None),
        ("/1/4/4/3:0", at('z')),
        ("/1/4/4/3:2", None),
        ("/1/4/5:0", None),
        ("/1/5:0", at('d')),
        ("/1/5:1", after('d')),
    ];
    let found = positions_for_points(html, &cases.map(|(point, _)| point));
    for ((point, expected), found) in cases.into_iter().zip(found) {
        assert_eq!(found, expected, "{point} of {text:?}");
    }
    let y = at('y').unwrap();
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
