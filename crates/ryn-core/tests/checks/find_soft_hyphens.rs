use ryn_formats::ChapterText;

#[test]
fn find_in_the_book_finds_a_word_with_soft_hyphens() {
    let html = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>One</title></head><body><p>It was a won&shy;der&shy;ful day.</p></body></html>";
    let chapter = ChapterText::parse(html);
    let chapters: Vec<&[char]> = vec![chapter.chars()];
    let matches = ryn_search::find(&chapters, &ryn_search::query_chars("wonderful"));
    assert_eq!(
        matches.len(),
        1,
        "Find in the book must find \"wonderful\", which the page shows; the soft hyphens \
         inside the word (U+00AD, invisible) make the search miss it"
    );
}
