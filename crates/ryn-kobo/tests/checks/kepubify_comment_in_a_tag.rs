use ryn_formats::ChapterText;
use ryn_kobo::kepubify::convert_chapter;

#[test]
fn fuzz_convert_chapter_keeps_the_canonical_text_around_a_comment() {
    let html = "<html><body><svg><<!-- c -->b>x</svg></body></html>";
    let kepub = convert_chapter(html);
    assert_eq!(
        ChapterText::parse(&kepub).text(),
        ChapterText::parse(html).text(),
        "the KEPUB chapter: {kepub}"
    );
}
