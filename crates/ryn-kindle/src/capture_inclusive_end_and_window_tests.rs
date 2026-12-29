use super::*;

fn book(html: &str) -> KindleText {
    KindleText::new(ryn_convert::MobiText {
        text: html.as_bytes().to_vec(),
        utf8: true,
        text_length: html.len() as u32,
        unique_id: Some(1),
        title: None,
        authors: Vec::new(),
    })
}

const DECOMPOSED: &str = "<html><head></head><body><p>Un cafe\u{301} noir.</p>\
    <mbp:pagebreak/><p>Le cafe\u{301} est bon. Fin.</p></body></html>";

#[test]
fn mut_final_an_inclusive_end_finds_a_quote_that_only_the_range_gives() {
    let text = book(DECOMPOSED);
    let word = "cafe\u{301}";
    let start = DECOMPOSED.rfind(word).unwrap();
    assert_eq!(text.section_of(start as u64), Some(1));
    let (chapter, range) = text.section(1).unwrap();
    let end = start + 3;
    let found = text.locate(chapter, &range, start as u64, Some(end as u64), "cafe");
    let found = found.expect("the inclusive end gives the range of the quote");
    assert_eq!(chapter.slice(found.clone()), "cafe");
    assert_eq!(chapter.chars()[found.end], '\u{301}');
    assert_eq!(
        text.locate(chapter, &range, start as u64, None, "cafe"),
        None
    );
}

#[test]
fn mut_final_an_inclusive_end_takes_the_range_over_an_equally_near_occurrence() {
    let html = "<html><head></head><body><p>a a a</p></body></html>";
    let text = book(html);
    let (chapter, range) = text.section(0).unwrap();
    assert_eq!(chapter.text(), "a a a");
    let at = html.find("a a a").unwrap();
    let (start, end) = (at + 1, at + 4);
    assert_eq!(chapter.position_at_byte(start), Some(1));
    assert_eq!(chapter.position_at_byte(end), Some(4));
    let found = text.locate(chapter, &range, start as u64, Some(end as u64), "a a");
    assert_eq!(found, Some(2..5));
    assert_eq!(
        text.locate(chapter, &range, start as u64, None, "a a"),
        Some(0..3)
    );
}

#[test]
fn mut_final_without_an_end_an_occurrence_past_the_window_is_not_found() {
    let quote = "Fear is the mind-killer.";
    let filler = "Sand and spice. ".repeat(14);
    let html = format!("<html><head></head><body><p>{filler}{quote}</p></body></html>");
    let text = book(&html);
    let (chapter, range) = text.section(0).unwrap();
    let place = chapter.text().find(quote).unwrap();
    let n = quote.chars().count();
    assert!(place > SEARCH_WINDOW, "{place}");
    assert!(
        place + n <= SEARCH_WINDOW + n * MAX_DECOMPOSITION,
        "{place}"
    );
    assert_eq!(place + n, chapter.len());
    let start = html.find("Sand").unwrap();
    assert_eq!(chapter.position_at_byte(start), Some(0));
    assert_eq!(
        text.locate(chapter, &range, start as u64, None, quote),
        None
    );
    let near = start + 16 * 3;
    let found = text
        .locate(chapter, &range, near as u64, None, quote)
        .expect("the occurrence is in the window of the nearer position");
    assert_eq!(found, place..place + n);
}
