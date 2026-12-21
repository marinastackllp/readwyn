use super::*;

fn middlemarch() -> Vec<TocEntry> {
    vec![
        entry("Prelude", 0, 0, 0),
        entry("Book I · Miss Brooke", 0, 1, 0),
        entry("Book II · Old and Young", 0, 2, 0),
        entry("Chapter XIX", 1, 2, 0),
        entry("Chapter XX", 1, 2, 5000),
        entry("Finale", 0, 3, 0),
    ]
}

fn entry(title: &str, depth: u32, chapter: u32, offset: u32) -> TocEntry {
    TocEntry {
        title: title.into(),
        depth,
        chapter,
        offset,
    }
}

#[test]
fn the_line_under_the_pages_names_the_page_of_the_book() {
    assert_eq!(
        page_line(Some(196), Some(880)).as_deref(),
        Some("p. 196 of 880")
    );
    // While the app counts the pages, the line says so (`ReaderCounting.dc.html`).
    assert_eq!(page_line(Some(3), None).as_deref(), Some("p. 3 of …"));
    assert_eq!(page_line(None, Some(880)), None);
}

#[test]
fn page_numbers_count_the_pages_of_the_chapters_before() {
    let counts = [Some(3), Some(10), None, Some(4)];
    assert_eq!(book_page(&counts, 0, 0), Some(1));
    assert_eq!(book_page(&counts, 1, 4), Some(8));
    assert_eq!(book_page(&counts, 2, 0), Some(14));
    assert_eq!(book_page(&counts, 3, 0), None);
    assert_eq!(total_pages(&counts), None);
    assert_eq!(total_pages(&[Some(3), Some(10)]), Some(13));
}

#[test]
fn a_chapter_in_a_part_names_its_part() {
    let toc = vec![
        entry("Prelude", 0, 0, 0),
        entry("Book II · Old and Young", 0, 1, 0),
        entry("Chapter XIX", 1, 1, 40),
        entry("Chapter XX", 1, 2, 0),
        entry("A section", 2, 2, 600),
    ];
    assert_eq!(part_label(&toc, 2).as_deref(), Some("Book II"));
    assert_eq!(part_label(&toc, 0), None);
    assert_eq!(part_label(&toc, 1), None);
    assert_eq!(part_label(&toc, 3), None);
    assert_eq!(part_label(&[], 0), None);
}

#[test]
fn the_left_page_names_the_book_and_the_right_page_the_chapter() {
    let toc = middlemarch();
    let head =
        |side, chapter, start, end| running_head(&toc, "Middlemarch", side, chapter, start, end);
    assert_eq!(
        head(PageSide::Left, 2, 6000, 7000).as_deref(),
        Some("Middlemarch")
    );
    assert_eq!(
        head(PageSide::Right, 2, 7000, 8000).as_deref(),
        Some("Book II · Chapter XX")
    );
    assert_eq!(
        head(PageSide::Single, 2, 7000, 8000).as_deref(),
        Some("Book II · Chapter XX")
    );
    assert_eq!(head(PageSide::Left, 2, 4000, 5200), None);
    assert_eq!(head(PageSide::Single, 2, 4000, 5200), None);
    // Before the first entry, only the left page has a head.
    let late = vec![entry("One", 0, 1, 0)];
    assert_eq!(
        running_head(&late, "Book", PageSide::Left, 0, 10, 900).as_deref(),
        Some("Book")
    );
    assert_eq!(
        running_head(&late, "Book", PageSide::Right, 0, 900, 1800),
        None
    );
    let blank = vec![entry(" ", 0, 0, 0)];
    assert_eq!(
        running_head(&blank, "Book", PageSide::Single, 0, 10, 900),
        None
    );
}

#[test]
fn a_page_estimate_takes_the_share_of_the_chapter() {
    let counts = [Some(3), Some(10), None];
    let lengths = [300, 1000, 500];
    assert_eq!(estimated_page(&counts, &lengths, 0, 0), Some(1));
    assert_eq!(estimated_page(&counts, &lengths, 1, 0), Some(4));
    assert_eq!(estimated_page(&counts, &lengths, 1, 550), Some(9));
    assert_eq!(estimated_page(&counts, &lengths, 1, 1000), Some(13));
    assert_eq!(estimated_page(&counts, &lengths, 2, 0), None);
}

#[test]
fn a_screen_reader_hears_the_place_in_words() {
    let pages = |first, last, total| Pages { first, last, total };
    assert_eq!(
        spoken_place(Some(pages(12, 12, Some(300))), "4%"),
        "Page 12 of 300, 4%"
    );
    assert_eq!(
        spoken_place(Some(pages(12, 13, Some(24))), "50%"),
        "Pages 12 to 13 of 24, 50%"
    );
    // While the app counts the pages, the place says no total; the footer says the place
    // once, with the total when it comes (`SpokenPlace`), so the words say no "counting".
    assert_eq!(spoken_place(Some(pages(3, 3, None)), "1%"), "Page 3, 1%");
    assert_eq!(
        spoken_place(Some(pages(2, 3, None)), "1%"),
        "Pages 2 to 3, 1%"
    );
    assert_eq!(spoken_place(None, "0%"), "0%");
}

#[test]
fn a_page_number_finds_its_chapter_and_its_page_in_the_chapter() {
    let counts = [Some(3), Some(5), None, Some(2)];
    assert_eq!(locate_page(&counts, 1), Some((0, 0)));
    assert_eq!(locate_page(&counts, 3), Some((0, 2)));
    assert_eq!(locate_page(&counts, 4), Some((1, 0)));
    assert_eq!(locate_page(&counts, 8), Some((1, 4)));
    // The chapter after the eighth page is not counted yet.
    assert_eq!(locate_page(&counts, 9), None);
    assert_eq!(locate_page(&counts, 0), None);
    assert_eq!(locate_page(&[Some(2)], 3), None);
}

#[test]
fn the_page_field_takes_a_number_of_the_book_only() {
    assert_eq!(page_entry(" 412 ", 880), Some(412));
    assert_eq!(page_entry("1", 880), Some(1));
    assert_eq!(page_entry("880", 880), Some(880));
    assert_eq!(page_entry("881", 880), None);
    assert_eq!(page_entry("0", 880), None);
    assert_eq!(page_entry("4a", 880), None);
    assert_eq!(page_entry("", 880), None);
    assert_eq!(page_range(880), "1\u{2013}880");
}

/// The footer says the place of a new book once, not again as the page and then the total
/// of the pages become known.
#[test]
fn the_footer_says_a_place_once() {
    let pages = |first, last, total| Pages { first, last, total };
    let mut spoken = SpokenPlace::default();
    // The page is not known yet: the percent alone is no news.
    assert_eq!(spoken.words(None, "0%"), ("0%".to_owned(), false));
    // The place where the book opens waits for the total of the pages: no news before it.
    assert_eq!(
        spoken.words(Some(pages(1, 2, None)), "0%"),
        ("Pages 1 to 2, 0%".to_owned(), false)
    );
    assert_eq!(
        spoken.words(Some(pages(1, 2, Some(773))), "0%"),
        ("Pages 1 to 2 of 773, 0%".to_owned(), true)
    );
    // A turn says the new place with its total.
    assert_eq!(
        spoken.words(Some(pages(3, 4, Some(773))), "0%"),
        ("Pages 3 to 4 of 773, 0%".to_owned(), true)
    );
    // A later place without a total keeps its words when the total comes.
    assert_eq!(
        spoken.words(Some(pages(5, 6, None)), "1%"),
        ("Pages 5 to 6, 1%".to_owned(), true)
    );
    assert_eq!(
        spoken.words(Some(pages(5, 6, Some(773))), "1%"),
        ("Pages 5 to 6, 1%".to_owned(), true)
    );
}

/// Where Am I on the page says the page and the percent: the document of the page has the
/// place as its description, with the words that the footer said, and the look at them
/// changes nothing. A total of the pages that the footer did not say is in the description
/// once it is known.
#[test]
fn the_place_of_the_document_keeps_the_words_of_the_footer() {
    let pages = |first, last, total| Pages { first, last, total };
    let mut spoken = SpokenPlace::default();
    assert_eq!(spoken.peek(None, "0%"), "0%");
    assert_eq!(spoken.shown(), None, "a look says nothing");
    spoken.words(Some(pages(1, 2, Some(773))), "0%");
    spoken.words(Some(pages(3, 4, None)), "0%");
    assert_eq!(
        spoken.peek(Some(pages(3, 4, None)), "0%"),
        "Pages 3 to 4, 0%"
    );
    assert_eq!(
        spoken.peek(Some(pages(3, 4, Some(773))), "0%"),
        "Pages 3 to 4 of 773, 0%"
    );
    assert_eq!(
        spoken.peek(Some(pages(773, 773, Some(773))), "100%"),
        "Page 773 of 773, 100%"
    );
}

/// The description of the place where the book opens waits for the total of the pages, and
/// then says the place once with it. Otherwise the place is said without the total ("Pages
/// 267 to 268, 28%"), Where Am I keeps these words after the total is known, and Orca drops
/// "Page 1, 0%" as a description too like the name "Page".
#[test]
fn the_place_where_the_book_opens_waits_for_the_total_of_the_pages() {
    let pages = |first, last, total| Pages { first, last, total };
    let mut spoken = SpokenPlace::default();
    assert_eq!(spoken.peek(Some(pages(267, 268, None)), "28%"), "");
    spoken.words(Some(pages(267, 268, None)), "28%");
    assert_eq!(spoken.peek(Some(pages(267, 268, None)), "28%"), "");
    assert_eq!(
        spoken.peek(Some(pages(267, 268, Some(914))), "28%"),
        "Pages 267 to 268 of 914, 28%"
    );
    spoken.words(Some(pages(267, 268, Some(914))), "28%");
    assert_eq!(
        spoken.peek(Some(pages(267, 268, Some(914))), "28%"),
        "Pages 267 to 268 of 914, 28%"
    );
    let mut single = SpokenPlace::default();
    single.words(Some(pages(1, 1, None)), "0%");
    assert_eq!(
        single.peek(Some(pages(1, 1, Some(557))), "0%"),
        "Page 1 of 557, 0%"
    );
}

/// The first place after a change of the view names the view: otherwise "Page 226, 28%"
/// after the change to the view Scroll, for the place of "Pages 267 to 268", has no word
/// that the view counts its pages again.
#[test]
fn the_first_place_after_a_change_of_the_view_names_the_view() {
    let pages = |first, last, total| Pages { first, last, total };
    let pages_view = At::default();
    let scroll_view = At {
        caret_page: None,
        scrolls: true,
    };
    let mut spoken = SpokenPlace::default();
    spoken.words_at(Some(pages(267, 268, Some(914))), "28%", pages_view);
    let (words, news) = spoken.words_at(Some(pages(226, 226, None)), "28%", scroll_view);
    assert_eq!(
        words,
        "Scroll view: Page 226, 28%. The pages of this view are counted again."
    );
    assert!(news);
    // The words stay while the place stays.
    assert_eq!(
        spoken
            .words_at(Some(pages(226, 226, Some(777))), "28%", scroll_view)
            .0,
        "Scroll view: Page 226, 28%. The pages of this view are counted again."
    );
    // The description says the place alone, with the total once it is known: the name of
    // the document says the view.
    assert_eq!(
        spoken.peek_at(Some(pages(226, 226, Some(777))), "28%", scroll_view),
        "Page 226 of 777, 28%"
    );
    // The next place does not name the view.
    assert_eq!(
        spoken
            .words_at(Some(pages(227, 227, Some(777))), "28%", scroll_view)
            .0,
        "Page 227 of 777, 28%"
    );
    // Back to the view Pages.
    assert_eq!(
        spoken
            .words_at(Some(pages(267, 268, Some(914))), "28%", pages_view)
            .0,
        "Pages view: Pages 267 to 268 of 914, 28%"
    );
}

/// On a spread of two pages, the description names the page of the caret when it is not the
/// first page of the spread, so that Where Am I tells on which page a line is.
#[test]
fn the_description_of_a_spread_names_the_page_of_the_caret() {
    let pages = |first, last, total| Pages { first, last, total };
    let mut spoken = SpokenPlace::default();
    spoken.words(Some(pages(1, 2, Some(32))), "0%");
    let at = |caret_page| At {
        caret_page,
        scrolls: false,
    };
    assert_eq!(
        spoken.peek_at(Some(pages(1, 2, Some(32))), "0%", at(Some(2))),
        "Pages 1 to 2 of 32, 0%. This line is on page 2."
    );
    assert_eq!(
        spoken.peek_at(Some(pages(1, 2, Some(32))), "0%", at(Some(1))),
        "Pages 1 to 2 of 32, 0%"
    );
    assert_eq!(
        spoken.peek_at(Some(pages(1, 2, Some(32))), "0%", at(Some(5))),
        "Pages 1 to 2 of 32, 0%",
        "a caret outside the spread names no page"
    );
    // The footer does not name the page of the caret.
    assert_eq!(
        spoken
            .words_at(Some(pages(1, 2, Some(32))), "0%", at(Some(2)))
            .0,
        "Pages 1 to 2 of 32, 0%"
    );
}

/// The description that a turn keeps.
#[test]
fn a_held_description_stays_until_the_next_hold() {
    let mut spoken = SpokenPlace::default();
    assert_eq!(spoken.held(), None);
    spoken.hold("Pages 1 to 2 of 32, 0%".to_owned());
    assert_eq!(spoken.held(), Some("Pages 1 to 2 of 32, 0%"));
}

/// After a change of the view, before the total of the new view is known, the place says
/// that the pages are counted again; with the total, it gives it. "Scroll view: Page 226,
/// 28%" for the place of "Pages 267 to 268 of 914" has no total and no word that the view
/// counts its pages in another way.
#[test]
fn a_change_of_the_view_says_that_its_pages_are_counted_again() {
    let pages = |first, last, total| Pages { first, last, total };
    let scroll_view = At {
        caret_page: None,
        scrolls: true,
    };
    let mut counting = SpokenPlace::default();
    counting.words_at(Some(pages(267, 268, Some(914))), "28%", At::default());
    let (words, news) = counting.words_at(Some(pages(226, 226, None)), "28%", scroll_view);
    assert!(news);
    assert!(
        words.starts_with("Scroll view: Page 226, 28%")
            && words.ends_with("The pages of this view are counted again."),
        "{words}"
    );
    let mut counted = SpokenPlace::default();
    counted.words_at(Some(pages(267, 268, Some(914))), "28%", At::default());
    assert_eq!(
        counted
            .words_at(Some(pages(226, 226, Some(777))), "28%", scroll_view)
            .0,
        "Scroll view: Page 226 of 777, 28%"
    );
}

/// The Contents panel narrows the reader to one page, and the footer says "Page 12, 33%"
/// before the pages of the new layout are counted. The description gives the total of the
/// pages once it is known, and the footer keeps the words that it said: a description that
/// keeps the old words is dropped by Orca as too like the name "Page", and Tab to the page
/// says no page.
#[test]
fn the_description_gives_the_total_of_the_pages_once_it_is_known() {
    let pages = |first, last, total| Pages { first, last, total };
    let mut spoken = SpokenPlace::default();
    spoken.words(Some(pages(12, 13, Some(32))), "33%");
    spoken.words(Some(pages(12, 12, None)), "33%");
    assert_eq!(
        spoken.peek(Some(pages(12, 12, None)), "33%"),
        "Page 12, 33%"
    );
    assert_eq!(
        spoken.peek(Some(pages(12, 12, Some(32))), "33%"),
        "Page 12 of 32, 33%"
    );
    assert_eq!(
        spoken.words(Some(pages(12, 12, Some(32))), "33%").0,
        "Page 12, 33%"
    );
}

/// A new layout at the same place (a new text size) has other page counts. The footer
/// keeps no total of the old layout: one place on the screen has one page count. A place
/// said without a total still keeps its words when the total comes.
#[test]
fn the_footer_keeps_no_total_of_another_layout() {
    let pages = |first, last, total| Pages { first, last, total };
    let mut spoken = SpokenPlace::default();
    spoken.words(Some(pages(1, 1, Some(66))), "0%");
    assert_eq!(
        spoken.words(Some(pages(5, 5, Some(66))), "6%").0,
        "Page 5 of 66, 6%"
    );
    assert_eq!(
        spoken.words(Some(pages(5, 5, None)), "6%").0,
        "Page 5, 6%",
        "the new layout is counted"
    );
    assert_eq!(
        spoken.words(Some(pages(5, 5, Some(78))), "6%").0,
        "Page 5, 6%"
    );
    let mut counted = SpokenPlace::default();
    counted.words(Some(pages(1, 1, Some(66))), "0%");
    counted.words(Some(pages(5, 5, Some(66))), "6%");
    assert_eq!(
        counted.words(Some(pages(5, 5, Some(78))), "6%").0,
        "Page 5 of 78, 6%",
        "a layout whose total is known at once"
    );
}
