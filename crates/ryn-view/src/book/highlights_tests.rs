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
            placed(4, Some("Two")),
            placed(3, Some("Chapter not known")),
        ]
    );
    assert_eq!(sections.unplaced, vec![1]);
    assert_eq!(sections.total(), 5);
}

#[test]
fn a_highlight_without_a_title_never_shows_under_the_title_of_another_chapter() {
    let untitled = |id: &str, chapter| Annotation {
        chapter_index: Some(chapter),
        ..highlight(id, HighlightColor::Pink, None)
    };
    let all = [
        untitled("before the first title", 0),
        highlight("a", HighlightColor::Yellow, Some("One")),
        untitled("after a title", 5),
        highlight("b", HighlightColor::Pink, Some("Two")),
    ];
    let shown = |color| {
        let notebook = NotebookState {
            color,
            ..NotebookState::default()
        };
        highlight_sections(&all, None, &notebook).placed
    };
    assert_eq!(
        shown(None),
        [
            placed(0, None),
            placed(1, Some("One")),
            placed(3, Some("Two")),
            placed(2, Some("Chapter not known")),
        ]
    );
    assert_eq!(
        shown(Some(HighlightColor::Pink)),
        [
            placed(0, None),
            placed(3, Some("Two")),
            placed(2, Some("Chapter not known")),
        ],
        "a colour chip moves no highlight to another group"
    );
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
    let other = highlight_sections(&all, Some((&search, BookId(8))), &NotebookState::default());
    assert_eq!(other.total(), 0);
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

const LAYOUT_LIBRARY: &str = "reader-pages";

fn chapter_paths(count: usize) -> Vec<String> {
    (0..count).map(|c| format!("c{c}.xhtml")).collect()
}

fn layout_key(lengths: &[u32], width: f32) -> remembered::Key {
    remembered::Key {
        source: LAYOUT_LIBRARY.into(),
        book: 7,
        paths: chapter_paths(lengths.len()),
        lengths: lengths.to_vec(),
        sizes: [width.to_bits(), 0, 0, 0, 0, 0],
        family: "Literata",
        hyphenate: false,
        fonts: 0,
        private: false,
        scroll: false,
    }
}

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
                    marks: Vec::new(),
                    openings: Vec::new(),
                    notes: vec![],
                },
            )
        })
        .collect()
}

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

#[test]
fn a_highlight_has_the_page_of_the_last_layout_of_the_reader() {
    remembered::put(layout_key(&[100, 1000], 1.0), &counted_layout(&[0, 1]));
    let pages = reader_layout_pages(&library(), BookId(7));
    let gulls = highlight_at(1, 650, PageNumber::Estimated { page: 2, of: 32 });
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

#[test]
fn without_the_total_of_the_last_layout_the_page_is_the_estimate() {
    let gulls = highlight_at(1, 650, PageNumber::Estimated { page: 2, of: 32 });
    assert_eq!(reader_layout_pages(&library(), BookId(7)), None);
    assert_eq!(
        with_reader_page(&gulls, None).page,
        Some(PageNumber::Estimated { page: 2, of: 32 })
    );
    remembered::put(layout_key(&[100, 1000], 1.0), &counted_layout(&[0, 1]));
    remembered::put(layout_key(&[100, 1000], 2.0), &counted_layout(&[0]));
    let pages = reader_layout_pages(&library(), BookId(7));
    assert_eq!(
        with_reader_page(&gulls, pages.as_ref()).page,
        Some(PageNumber::Estimated { page: 2, of: 32 })
    );
    assert_eq!(reader_layout_pages(&library(), BookId(8)), None);
}

#[test]
fn a_highlight_has_the_page_that_the_reader_kept_in_an_earlier_session() {
    let gulls = highlight_at(1, 650, PageNumber::Estimated { page: 2, of: 32 });
    let kept = page_starts(&chapter_paths(2), &[100, 1000], &counted_layout(&[0, 1]));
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
    let part = page_starts(&chapter_paths(2), &[100, 1000], &counted_layout(&[0]));
    let pages = book_layout_pages(&library(), BookId(7), Some(&part));
    assert_eq!(
        with_reader_page(&gulls, pages.as_ref()).page,
        Some(PageNumber::Estimated { page: 2, of: 32 })
    );
    let mut counted = counted_layout(&[0, 1]);
    counted.insert(
        1,
        CountedChapter {
            starts: vec![0, 500],
            marks: Vec::new(),
            openings: Vec::new(),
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

#[test]
fn the_pages_of_this_session_are_kept_once_counted() {
    assert_eq!(session_page_starts(&library(), BookId(7)), None);
    remembered::put(layout_key(&[100, 1000], 1.0), &counted_layout(&[0]));
    assert_eq!(session_page_starts(&library(), BookId(7)), None);
    remembered::put(layout_key(&[100, 1000], 1.0), &counted_layout(&[0, 1]));
    assert_eq!(
        session_page_starts(&library(), BookId(7)),
        Some(PageStarts {
            paths: vec!["c0.xhtml".into(), "c1.xhtml".into()],
            lengths: vec![100, 1000],
            chapters: vec![Some(vec![0]), Some(vec![0, 300, 600, 900])],
        })
    );
}

#[test]
fn the_page_of_a_highlight_is_in_the_chapter_of_its_anchor() {
    let mut counted = counted_layout(&[0, 1]);
    counted.insert(
        2,
        CountedChapter {
            starts: vec![0, 600],
            marks: Vec::new(),
            openings: Vec::new(),
            notes: vec![],
        },
    );
    let lengths = [100, 1000, 1000];
    remembered::put(layout_key(&lengths, 1.0), &counted);
    let kept = page_starts(&chapter_paths(3), &lengths, &counted);
    let near = PageNumber::Estimated { page: 2, of: 32 };
    let from_a_copy = Annotation {
        chapter_index: Some(1),
        ..highlight_at(2, 650, near.clone())
    };
    let mut from_another_file = from_a_copy.clone();
    if let Some(anchor) = &mut from_another_file.anchor {
        anchor.chapter = "other.xhtml".into();
    }
    for pages in [
        reader_layout_pages(&library(), BookId(7)),
        Some(ReaderLayoutPages::from_starts(&kept)),
    ] {
        assert_eq!(
            with_reader_page(&from_a_copy, pages.as_ref()).page,
            Some(PageNumber::Estimated { page: 7, of: 7 })
        );
        assert_eq!(
            with_reader_page(&from_another_file, pages.as_ref()).page,
            Some(near.clone())
        );
    }
}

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

#[test]
fn the_row_of_the_only_highlight_says_that_return_goes_to_its_actions() {
    let yellow = highlight("a", HighlightColor::Yellow, Some("One"));
    for (at, of, words) in [
        (
            1,
            1,
            "Yellow highlight, page 3. Return goes to its actions.",
        ),
        (
            1,
            2,
            "Yellow highlight, page 3. Up and Down arrows go from highlight to highlight, and Return goes to its actions.",
        ),
        (2, 2, "Yellow highlight, page 3"),
    ] {
        assert_eq!(row_description(&yellow, at, of), words, "{at} of {of}");
    }
}

#[test]
fn the_first_highlight_of_the_tab_says_the_buttons_before_the_list() {
    let yellow = highlight("a", HighlightColor::Yellow, Some("One"));
    for (at, of, words) in [
        (
            1,
            1,
            "Yellow highlight, page 3. Return goes to its actions. Shift+Tab goes to Open in Notebook, Export, and Copy all.",
        ),
        (
            1,
            2,
            "Yellow highlight, page 3. Up and Down arrows go from highlight to highlight, and Return goes to its actions. Shift+Tab goes to Open in Notebook, Export, and Copy all.",
        ),
        (2, 2, "Yellow highlight, page 3"),
    ] {
        assert_eq!(book_row_description(&yellow, at, of), words, "{at} of {of}");
    }
}

struct OneBook(BookDetail);

impl PartialBackend for OneBook {
    fn book(&self, from: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        assert_eq!((from, book), (&library(), self.0.row.id));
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

    let kept = page_starts(&chapter_paths(2), &[100, 1000], &counted_layout(&[0, 1]));
    let asked = state.page_starts_request(BookId(7)).expect("a library");
    state.apply_page_starts(asked, Some(kept));
    for text in texts(&state, &detail) {
        assert!(text.contains("(~p. 4)"), "{text}");
        assert!(text.contains("(p. 12)"), "a printed page stays:\n{text}");
    }

    let mut counted = counted_layout(&[0, 1]);
    counted.entry(1).or_default().starts = vec![0, 500];
    remembered::put(layout_key(&[100, 1000], 1.0), &counted);
    for text in texts(&state, &detail) {
        assert!(text.contains("(~p. 3)"), "{text}");
    }
}
