//! Find in the book finds a word that the page shows, when the book has soft hyphens in
//! the word. The canonical text keeps each U+00AD of `&shy;`
//! (`crates/ryn-formats/src/booktext.rs`), and `ryn_search::find` steps over it. This is
//! the path of `search_in_book` (`crates/ryn-reading/src/search.rs`):
//! `ryn_search::find` over the canonical text of each chapter, with the folded query of
//! `ryn_search::query_chars`.

use ryn_formats::ChapterText;

#[test]
fn find_in_the_book_finds_a_word_with_soft_hyphens() {
    // A chapter of a book hyphenated by its publisher: the page shows "a wonderful day"
    // (with "won-" at the end of a line where it breaks there).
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
