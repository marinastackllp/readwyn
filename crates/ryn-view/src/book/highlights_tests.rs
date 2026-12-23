use super::super::tests::middlemarch;
use super::*;
use crate::notebook::actions::export_notebook_book;
use ryn_api::{
    AnnotationKind, ApiResult, HighlightColor, HighlightHits, PageNumber, PartialBackend,
};

fn highlight(id: &str, color: HighlightColor, chapter: Option<&str>) -> Annotation {
    Annotation {
        id: id.into(),
        source: "kobo".into(),
        kind: AnnotationKind::Highlight,
        color,
        text: id.into(),
        note: None,
        chapter_title: chapter.map(str::to_owned),
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: Some(PageNumber::Print("3".into())),
    }
}

fn unplaced(id: &str) -> Annotation {
    Annotation {
        page: None,
        ..highlight(id, HighlightColor::Yellow, Some("One"))
    }
}

fn list() -> Vec<Annotation> {
    vec![
        highlight("a", HighlightColor::Yellow, Some("One")),
        unplaced("b"),
        highlight("c", HighlightColor::Pink, Some("One")),
        highlight("d", HighlightColor::Yellow, None),
        highlight("e", HighlightColor::Yellow, Some("Two")),
    ]
}

fn placed(index: usize, chapter: Option<&str>) -> PlacedHighlight {
    PlacedHighlight {
        index,
        chapter: chapter.map(str::to_owned),
    }
}

#[test]
fn each_chapter_title_shows_once_and_the_unplaced_highlights_come_last() {
    let all = list();
    let sections = highlight_sections(&all, None, &NotebookState::default());
    assert_eq!(sections.searched, all);
    assert_eq!(
        sections.placed,
        vec![
            placed(0, Some("One")),
            placed(2, None),
            placed(3, None),
            placed(4, Some("Two")),
        ]
    );
    assert_eq!(sections.unplaced, vec![1]);
    assert_eq!(sections.total(), 5);
}

#[test]
fn the_colour_filter_narrows_the_list_but_not_the_chips() {
    let all = list();
    let notebook = NotebookState {
        color: Some(HighlightColor::Pink),
        ..NotebookState::default()
    };
    let sections = highlight_sections(&all, None, &notebook);
    assert_eq!(sections.searched.len(), 5);
    assert_eq!(sections.placed, vec![placed(2, Some("One"))]);
    assert!(sections.unplaced.is_empty());
}

/// A search or a delete can leave no highlight of the chosen colour, and then its chip is
/// gone too: every highlight that is left shows, as with "All".
#[test]
fn a_colour_without_highlights_filters_nothing() {
    let all = list();
    let notebook = NotebookState {
        color: Some(HighlightColor::Pink),
        ..NotebookState::default()
    };
    let search = HighlightSearch {
        hits: Some((
            "query".into(),
            vec![HighlightHits {
                book: BookId(7),
                title: "Middlemarch".into(),
                authors: vec![],
                annotations: vec![all[0].clone(), all[3].clone()],
            }],
        )),
        asked: crate::asks::Asks::at(1),
    };
    let found = highlight_sections(&all, Some((&search, BookId(7))), &notebook);
    assert_eq!(found.total(), 2);
    assert_eq!(found.color, None);

    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("home".into()));
    let mut detail = middlemarch();
    detail.annotations = all;
    state.build_highlights(&detail);
    state.notebook.color = Some(HighlightColor::Pink);
    let shown = |state: &ViewState| {
        let marks = state.book.loaded_annotations(detail.row.id);
        let sections = highlight_sections(marks.unwrap_or_default(), None, &state.notebook);
        (sections.total(), sections.color)
    };
    assert_eq!(shown(&state), (1, Some(HighlightColor::Pink)));
    let asked = state
        .annotations_request()
        .expect("the dialog shows a book");
    let mut after = detail.clone();
    after
        .annotations
        .retain(|a| a.color != HighlightColor::Pink);
    state.apply_reloaded_annotations(after, &asked);
    assert_eq!(shown(&state), (4, None));
}

#[test]
fn the_notebook_search_keeps_only_the_hits_of_the_book() {
    let all = list();
    let search = HighlightSearch {
        hits: Some((
            "query".into(),
            vec![HighlightHits {
                book: BookId(7),
                title: "Middlemarch".into(),
                authors: vec![],
                annotations: vec![all[2].clone(), all[1].clone()],
            }],
        )),
        asked: crate::asks::Asks::at(1),
    };
    let sections = highlight_sections(&all, Some((&search, BookId(7))), &NotebookState::default());
    assert_eq!(sections.searched, vec![all[1].clone(), all[2].clone()]);
    assert_eq!(sections.placed, vec![placed(2, Some("One"))]);
    assert_eq!(sections.unplaced, vec![1]);
    // Another book of the search has no hits here.
    let other = highlight_sections(&all, Some((&search, BookId(8))), &NotebookState::default());
    assert_eq!(other.total(), 0);
    // Without a search, every highlight of the book shows.
    let none = HighlightSearch::default();
    assert_eq!(
        highlight_sections(&all, Some((&none, BookId(8))), &NotebookState::default()).total(),
        5
    );
}

#[test]
fn a_highlight_that_this_copy_does_not_have_names_its_source() {
    assert_eq!(unplaced_label("kobo"), "From Kobo");
    assert_eq!(unplaced_label("Kindle"), "From Kindle");
}

/// The library of the layouts of these tests: the remembered counts of the reader are
/// kept for the thread, and each test has its own thread.
const LAYOUT_LIBRARY: &str = "reader-pages";

/// A layout of book 7 with chapters of `lengths`. `width` tells two layouts apart.
fn layout_key(lengths: &[u32], width: f32) -> remembered::Key {
    remembered::Key {
        source: LAYOUT_LIBRARY.into(),
        book: 7,
        lengths: lengths.to_vec(),
        sizes: [width.to_bits(), 0, 0, 0, 0, 0],
        family: "Literata",
        hyphenate: false,
        fonts: 0,
        private: false,
    }
}

/// The counts of a layout: chapter 0 has one page, chapter 1 has four pages that start
/// at 0, 300, 600, and 900. The book has five pages.
fn counted_layout(chapters: &[u32]) -> HashMap<u32, CountedChapter> {
    let starts = |c: u32| {
        if c == 0 {
            vec![0]
        } else {
            vec![0, 300, 600, 900]
        }
    };
    chapters
        .iter()
        .map(|&c| {
            (
                c,
                CountedChapter {
                    starts: starts(c),
                    notes: vec![],
                },
            )
        })
        .collect()
}

/// A yellow highlight at `start` of chapter `chapter`, with the page `page` from the core.
fn highlight_at(chapter: u32, start: u32, page: PageNumber) -> Annotation {
    Annotation {
        chapter_index: Some(chapter),
        anchor: Some(ryn_api::AnnotationAnchor {
            chapter: format!("c{chapter}.xhtml"),
            start,
            end: start + 40,
            ..ryn_api::AnnotationAnchor::default()
        }),
        page: Some(page),
        ..highlight("gulls", HighlightColor::Yellow, Some("One"))
    }
}

fn library() -> LibraryId {
    LibraryId(LAYOUT_LIBRARY.into())
}

/// The Highlights tab gives the page of the last layout of the reader, not an estimate
/// ("about page 2") from the place of the highlight in the book, while the reader shows the
/// highlight on page 3.
#[test]
fn a_highlight_has_the_page_of_the_last_layout_of_the_reader() {
    remembered::put(layout_key(&[100, 1000], 1.0), &counted_layout(&[0, 1]));
    let pages = reader_layout_pages(&library(), BookId(7));
    let gulls = highlight_at(1, 650, PageNumber::Estimated { page: 2, of: 32 });
    // Page 1 is chapter 0; 650 is on the third page of chapter 1.
    assert_eq!(
        pages.as_ref().and_then(|p| p.page(&gulls)),
        Some(PageNumber::Estimated { page: 4, of: 5 })
    );
    let shown = with_reader_page(&gulls, pages.as_ref());
    assert_eq!(shown.page, Some(PageNumber::Estimated { page: 4, of: 5 }));
    assert_eq!(
        crate::notebook::highlight_row_description(&shown, 1, 1),
        "Yellow highlight, about page 4"
    );
    // Without an anchor, the share of the chapter gives the place: 0.95 of 1000 is 950.
    let kobo = Annotation {
        anchor: None,
        chapter_progress: 0.95,
        ..gulls.clone()
    };
    assert_eq!(
        with_reader_page(&kobo, pages.as_ref()).page,
        Some(PageNumber::Estimated { page: 5, of: 5 })
    );
}

/// While the reader counts the pages of its last layout, the total is not known: the
/// page stays the estimate of the core. So does a book that the reader did not show.
#[test]
fn without_the_total_of_the_last_layout_the_page_is_the_estimate() {
    let gulls = highlight_at(1, 650, PageNumber::Estimated { page: 2, of: 32 });
    assert_eq!(reader_layout_pages(&library(), BookId(7)), None);
    assert_eq!(
        with_reader_page(&gulls, None).page,
        Some(PageNumber::Estimated { page: 2, of: 32 })
    );
    remembered::put(layout_key(&[100, 1000], 1.0), &counted_layout(&[0, 1]));
    // A wider window: the new layout counts only chapter 0 so far.
    remembered::put(layout_key(&[100, 1000], 2.0), &counted_layout(&[0]));
    let pages = reader_layout_pages(&library(), BookId(7));
    assert_eq!(
        with_reader_page(&gulls, pages.as_ref()).page,
        Some(PageNumber::Estimated { page: 2, of: 32 })
    );
    // Another book of the library has no layout.
    assert_eq!(reader_layout_pages(&library(), BookId(8)), None);
}

/// While the reader did not show the book in this session, the pages that the reader kept
/// in an earlier session give the page of the reader, not the estimate of the core ("about
/// page 2"). The last layout of this session comes first.
#[test]
fn a_highlight_has_the_page_that_the_reader_kept_in_an_earlier_session() {
    let gulls = highlight_at(1, 650, PageNumber::Estimated { page: 2, of: 32 });
    let kept = page_starts(&[100, 1000], &counted_layout(&[0, 1]));
    assert_eq!(
        kept.chapters,
        vec![Some(vec![0]), Some(vec![0, 300, 600, 900])]
    );
    assert_eq!(book_layout_pages(&library(), BookId(7), None), None);
    let pages = book_layout_pages(&library(), BookId(7), Some(&kept));
    assert_eq!(
        with_reader_page(&gulls, pages.as_ref()).page,
        Some(PageNumber::Estimated { page: 4, of: 5 })
    );
    // Kept pages of a layout that is not counted to its end give no page.
    let part = page_starts(&[100, 1000], &counted_layout(&[0]));
    let pages = book_layout_pages(&library(), BookId(7), Some(&part));
    assert_eq!(
        with_reader_page(&gulls, pages.as_ref()).page,
        Some(PageNumber::Estimated { page: 2, of: 32 })
    );
    // The layout of this session comes first: here chapter 1 has 2 pages.
    let mut counted = counted_layout(&[0, 1]);
    counted.insert(
        1,
        CountedChapter {
            starts: vec![0, 500],
            notes: vec![],
        },
    );
    remembered::put(layout_key(&[100, 1000], 1.0), &counted);
    let pages = book_layout_pages(&library(), BookId(7), Some(&kept));
    assert_eq!(
        with_reader_page(&gulls, pages.as_ref()).page,
        Some(PageNumber::Estimated { page: 3, of: 3 })
    );
}

/// The pages of the last layout of this session are kept for a later session once every
/// chapter is counted.
#[test]
fn the_pages_of_this_session_are_kept_once_counted() {
    assert_eq!(session_page_starts(&library(), BookId(7)), None);
    remembered::put(layout_key(&[100, 1000], 1.0), &counted_layout(&[0]));
    assert_eq!(session_page_starts(&library(), BookId(7)), None);
    remembered::put(layout_key(&[100, 1000], 1.0), &counted_layout(&[0, 1]));
    assert_eq!(
        session_page_starts(&library(), BookId(7)),
        Some(page_starts(&[100, 1000], &counted_layout(&[0, 1])))
    );
}

/// A printed page from the book's page list stays: it is the page of the printed book.
#[test]
fn a_printed_page_stays() {
    remembered::put(layout_key(&[100, 1000], 1.0), &counted_layout(&[0, 1]));
    let pages = reader_layout_pages(&library(), BookId(7));
    let printed = highlight_at(1, 650, PageNumber::Print("12".into()));
    assert_eq!(
        with_reader_page(&printed, pages.as_ref()).page,
        Some(PageNumber::Print("12".into()))
    );
}

/// The row of the only highlight of a list says that Return goes to its actions. A list of
/// more than one says the keys as before.
#[test]
fn the_row_of_the_only_highlight_says_that_return_goes_to_its_actions() {
    let yellow = highlight("a", HighlightColor::Yellow, Some("One"));
    assert_eq!(
        row_description(&yellow, 1, 1),
        "Yellow highlight, page 3. Return goes to its actions."
    );
    assert_eq!(
        row_description(&yellow, 1, 2),
        crate::notebook::highlight_row_description(&yellow, 1, 2)
    );
    assert_eq!(row_description(&yellow, 2, 2), "Yellow highlight, page 3");
}

/// Return on the Highlights tab puts the focus on the first highlight. The first row of the
/// tab says, after its keys, that Open in Notebook, which exports, and Copy all come before
/// the list; the other rows do not.
#[test]
fn the_first_highlight_of_the_tab_says_the_buttons_before_the_list() {
    let yellow = highlight("a", HighlightColor::Yellow, Some("One"));
    let before = "Shift+Tab goes to Open in Notebook, Export, and Copy all.";
    assert_eq!(
        book_row_description(&yellow, 1, 2),
        format!("{} {before}", row_description(&yellow, 1, 2))
    );
    assert_eq!(
        book_row_description(&yellow, 1, 1),
        format!("Yellow highlight, page 3. Return goes to its actions. {before}")
    );
    assert_eq!(
        book_row_description(&yellow, 2, 2),
        "Yellow highlight, page 3"
    );
}

struct OneBook(BookDetail);

impl PartialBackend for OneBook {
    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        Ok(self.0.clone())
    }
}

#[test]
fn the_export_and_copy_all_give_the_page_that_the_list_shows() {
    let texts = |state: &ViewState, detail: &BookDetail| {
        let request = state
            .export_request(BookId(7), ExportFormat::PlainText)
            .expect("a library shows");
        let export = export_notebook_book(&OneBook(detail.clone()), &request);
        [
            export.expect("the export").text,
            state.highlights_copy_text().expect("the list shows"),
        ]
    };
    let mut detail = middlemarch();
    detail.row.id = BookId(7);
    detail.annotations = vec![
        highlight_at(1, 650, PageNumber::Estimated { page: 2, of: 32 }),
        highlight_at(1, 650, PageNumber::Print("12".into())),
    ];
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.book.selected = Some(BookId(7));
    state.build_highlights(&detail);
    for text in texts(&state, &detail) {
        assert!(text.contains("(~p. 2)"), "no layout is known:\n{text}");
    }

    // The reader kept its pages in an earlier session.
    let kept = page_starts(&[100, 1000], &counted_layout(&[0, 1]));
    let asked = state.page_starts_request(BookId(7)).expect("a library");
    state.apply_page_starts(asked, Some(kept));
    for text in texts(&state, &detail) {
        assert!(text.contains("(~p. 4)"), "{text}");
        assert!(text.contains("(p. 12)"), "a printed page stays:\n{text}");
    }

    // The layout of this session comes first: here chapter 1 has 2 pages.
    let mut counted = counted_layout(&[0, 1]);
    counted.entry(1).or_default().starts = vec![0, 500];
    remembered::put(layout_key(&[100, 1000], 1.0), &counted);
    for text in texts(&state, &detail) {
        assert!(text.contains("(~p. 3)"), "{text}");
    }
}
