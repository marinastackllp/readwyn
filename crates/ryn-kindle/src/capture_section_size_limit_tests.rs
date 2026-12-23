use super::*;

fn book_of(html: &str) -> KindleText {
    KindleText::new(ryn_convert::MobiText {
        text: html.as_bytes().to_vec(),
        utf8: true,
        text_length: html.len() as u32,
        unique_id: Some(1),
        title: None,
        authors: Vec::new(),
    })
}

#[test]
fn fix_a_section_over_the_limit_gives_no_text_and_no_place() {
    let html = format!(
        "<html><body><p>{}</p></body></html>",
        "a".repeat(MAX_SECTION + 1)
    );
    let book = book_of(&html);
    let at = html.find('a').unwrap() as u64 + 100;
    assert_eq!(book.section_of(at), Some(0));
    assert!(book.section(0).is_none());
    assert_eq!(book.text_at(at, Some(at + 10)), None);
}

#[test]
fn fix_a_section_under_the_limit_beside_a_large_one_still_parses() {
    let small = "<html><body><p>The harbor lights came on.</p></body></html>";
    let large = format!("<p>{}</p>", "a".repeat(MAX_SECTION + 1));
    let html = format!("{small}<mbp:pagebreak/>{large}");
    let book = book_of(&html);
    let at = html.find("harbor").unwrap() as u64;
    assert_eq!(book.section_of(at), Some(0));
    assert_eq!(book.text_at(at, Some(at + 6)).as_deref(), Some("harbor"));
    assert!(book.section(1).is_none());
}
