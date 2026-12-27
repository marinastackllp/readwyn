use super::*;
use crate::{
    AnnotationKind, BookOrigin, BookRow, BookVoice, HighlightColor, PageNumber, Timestamp,
};

fn annotation(
    text: &str,
    note: Option<&str>,
    chapter: Option<&str>,
    page: PageNumber,
) -> Annotation {
    Annotation {
        id: text.to_owned(),
        source: "mac".into(),
        kind: if note.is_some() {
            AnnotationKind::Note
        } else {
            AnnotationKind::Highlight
        },
        color: HighlightColor::Yellow,
        text: text.into(),
        note: note.map(str::to_owned),
        chapter_title: chapter.map(str::to_owned),
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: Some(page),
    }
}

fn plain(text: &str, note: Option<&str>, chapter: Option<&str>) -> Annotation {
    Annotation {
        page: None,
        ..annotation(text, note, chapter, PageNumber::Percent(0))
    }
}

fn in_copy(text: &str, note: Option<&str>, chapter: Option<&str>) -> Annotation {
    Annotation {
        context: Some(crate::AnnotationContext {
            before: String::new(),
            after: String::new(),
            notes: Vec::new(),
        }),
        ..plain(text, note, chapter)
    }
}

#[test]
fn one_annotation_copies_as_quote_and_note() {
    assert_eq!(
        annotation_copy_text(&plain("Fear is the mind-killer.", None, None)),
        "“Fear is the mind-killer.”"
    );
    assert_eq!(
        annotation_copy_text(&plain("Fear.", Some("The litany.\nLine two."), None)),
        "“Fear.”\n\nThe litany.\nLine two."
    );
    let mut paged = plain("Fear.", None, None);
    paged.page = Some(PageNumber::Print("142".into()));
    assert_eq!(annotation_copy_text(&paged), "“Fear.” (p. 142)");
}

#[test]
fn all_annotations_copy_with_the_book_and_chapter_headings() {
    let all = [
        in_copy("One.", Some("A note."), Some("Book One")),
        in_copy("Two.", None, Some("Book One")),
        in_copy("Three.", None, Some("Book Two")),
        in_copy("Four.", None, None),
    ];
    assert_eq!(
        annotations_copy_text("Dune", &["Frank Herbert".to_owned()], &all),
        "Dune — Frank Herbert\n\n## Book One\n\n“One.”\n\nA note.\n\n“Two.”\n\n## Book Two\n\n“Three.”\n\n## Chapter not known\n\n“Four.”\n"
    );
}

#[test]
fn the_highlights_without_a_known_chapter_have_their_own_heading_after_the_chapters() {
    let mut book = middlemarch();
    let mut no_title = in_copy("The chapter has no title.", None, None);
    no_title.chapter_index = Some(0);
    book.annotations = vec![
        no_title,
        in_copy("First without a chapter.", None, None),
        in_copy("One.", None, Some("Chapter 40")),
        annotation(
            "Second without a chapter.",
            None,
            None,
            PageNumber::Estimated { page: 12, of: 400 },
        ),
        plain("Elsewhere.", None, None),
    ];
    let export = export_highlights(&book, ExportFormat::Markdown);
    assert_eq!(
        export.text,
        "# Middlemarch: A Study\n\nGeorge Eliot\n\n> The chapter has no title.\n\n\
         ## Chapter 40\n\n> One.\n\n\
         ## Chapter not known\n\n> First without a chapter.\n\n\
         > Second without a chapter.\n>\n> — ~p. 12\n\n\
         ## Not found in this copy\n\n> Elsewhere.\n"
    );
    assert_eq!(
        annotations_copy_text("Dune", &[], &book.annotations),
        "Dune\n\n“The chapter has no title.”\n\n## Chapter 40\n\n“One.”\n\n\
         ## Chapter not known\n\n“First without a chapter.”\n\n\
         “Second without a chapter.” (~p. 12)\n\n\
         ## Not found in this copy\n\n“Elsewhere.”\n"
    );
}

#[test]
fn copy_all_puts_the_highlights_that_are_not_in_this_copy_last_under_their_own_heading() {
    let all = [
        plain("Elsewhere.", None, None),
        in_copy("One.", None, Some("Book One")),
        in_copy("Two.", None, Some("Book Two")),
        plain("Other edition.", Some("Kept."), None),
    ];
    assert!(all[0].is_unplaced() && all[3].is_unplaced());
    assert_eq!(
        annotations_copy_text("Dune", &[], &all),
        "Dune\n\n## Book One\n\n“One.”\n\n## Book Two\n\n“Two.”\n\n\
         ## Not found in this copy\n\n“Elsewhere.”\n\n“Other edition.”\n\nKept.\n"
    );
}

#[test]
fn an_export_puts_the_highlights_that_are_not_in_this_copy_last_under_their_own_heading() {
    let mut book = middlemarch();
    book.annotations
        .push(plain("A line of another edition.", None, None));
    let export = export_highlights(&book, ExportFormat::PlainText);
    assert!(
        export.text.ends_with(
            "“Well wadded with stupidity.” (~22%)\n\n\
             Not found in this copy\n\n“A line of another edition.”\n"
        ),
        "{}",
        export.text
    );
}

#[test]
fn a_highlight_without_anchor_page_and_context_is_not_in_this_copy() {
    let mut a = annotation("a", None, None, PageNumber::Percent(1));
    assert!(!a.is_unplaced(), "it has a page");
    a.page = None;
    assert!(a.is_unplaced());
    a.context = Some(crate::AnnotationContext {
        before: String::new(),
        after: String::new(),
        notes: Vec::new(),
    });
    assert!(!a.is_unplaced(), "it has a context");
    a.context = None;
    a.anchor = Some(crate::AnnotationAnchor::default());
    assert!(!a.is_unplaced(), "it has an anchor");
}

#[test]
fn a_highlight_shows_in_the_book_at_its_anchor_or_its_chapter_progress() {
    let chapters = vec!["text/a.xhtml".to_owned(), "text/b.xhtml".to_owned()];
    let lengths = vec![100, 400];
    let mut a = annotation("a", None, None, PageNumber::Percent(1));
    assert_eq!(place_in_book(&chapters, &lengths, &a, &[]), None);
    a.chapter_index = Some(1);
    a.chapter_progress = 0.25;
    assert_eq!(place_in_book(&chapters, &lengths, &a, &[]), Some((1, 100)));
    a.anchor = Some(crate::AnnotationAnchor {
        chapter: "text/b.xhtml".into(),
        start: 321,
        end: 330,
        ..crate::AnnotationAnchor::default()
    });
    assert_eq!(place_in_book(&chapters, &lengths, &a, &[]), Some((1, 321)));
    assert_eq!(anchor_chapter(&chapters, &a), Some(1));
    a.anchor.as_mut().unwrap().chapter = "text/z.xhtml".into();
    assert_eq!(place_in_book(&chapters, &lengths, &a, &[]), Some((1, 100)));
    assert_eq!(anchor_chapter(&chapters, &a), None);
}

#[test]
fn a_highlight_shows_in_the_book_where_the_reader_places_it() {
    let chapters = vec!["text/a.xhtml".to_owned(), "text/b.xhtml".to_owned()];
    let lengths = vec![100, 4_000];
    let mut a = annotation("a", None, None, PageNumber::Percent(1));
    a.anchor = Some(crate::AnnotationAnchor {
        chapter: "text/b.xhtml".into(),
        start: 127,
        end: 167,
        ..crate::AnnotationAnchor::default()
    });
    let placed = |id: &str, start: u32| PlacedHighlight {
        id: id.to_owned(),
        start,
        end: start + 40,
        color: HighlightColor::Yellow,
        note: None,
    };
    assert_eq!(
        place_in_book(
            &chapters,
            &lengths,
            &a,
            &[placed("b", 9), placed("a", 3_990)]
        ),
        Some((1, 3_990))
    );
    assert_eq!(
        place_in_book(&chapters, &lengths, &a, &[placed("b", 9)]),
        Some((1, 127))
    );
}

#[test]
fn a_note_of_white_space_is_no_note() {
    assert_eq!(clean_note(Some(" \n ".into())), None);
    assert_eq!(clean_note(None), None);
    assert_eq!(clean_note(Some(" a ".into())), Some(" a ".to_owned()));
}

fn middlemarch() -> BookDetail {
    BookDetail {
        spine: None,
        file_spine: false,
        narrated: false,
        guest_sees: None,
        row: BookRow {
            id: BookId(1),
            title: "Middlemarch: A Study".into(),
            authors: vec!["George Eliot".into()],
            series: None,
            status: None,
            shelves: Vec::new(),
            rating: None,
            percent_read: None,
            last_read: None,
            date_added: Timestamp(0),
            languages: Vec::new(),
            formats: Vec::new(),
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 3,
            notes: 0,
            reviewed: false,
            series_group: None,
        },
        description: None,
        publisher: None,
        pubdate: None,
        identifiers: Default::default(),
        genres: Vec::new(),
        tags: Vec::new(),
        page_count: Some(880),
        page_count_estimated: false,
        word_count: None,
        time_spent_seconds: None,
        rest_of_book_estimate_seconds: None,
        review: None,
        reads: Vec::new(),
        bookmarks: Vec::new(),
        annotations: vec![
            annotation(
                "Here and there is born a Saint Theresa.",
                Some("The whole book in one sentence."),
                Some("Prelude"),
                PageNumber::Print("3".into()),
            ),
            annotation(
                "If we had a keen vision.",
                None,
                Some("Chapter XX"),
                PageNumber::Estimated { page: 196, of: 880 },
            ),
            annotation(
                "Well wadded with stupidity.",
                None,
                Some("Chapter XX"),
                PageNumber::Percent(22),
            ),
        ],
        files: Vec::new(),
        extra: Default::default(),
        voice: BookVoice::default(),
        review_spoilers: false,
        service_reviews: Vec::new(),
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: BookOrigin::Added,
        time_left_seconds: None,
        comic: None,
        section: Default::default(),
    }
}

#[test]
fn a_query_matches_inside_words_without_regard_to_case() {
    assert!(matches_query("Sweetheart", "HEART"));
    assert!(matches_query("potsss", "sss"));
    assert!(!matches_query("Mississippi", "sss"));
    assert!(!matches_query("villé", "ville"));
    assert!(matches_query("அறம் ஒரு கதை", "ஒரு"));
    assert!(!matches_query("anything", ""));
}

#[test]
fn a_query_steps_over_a_soft_hyphen_inside_a_word() {
    assert!(matches_query("a won\u{AD}der\u{AD}ful day", "wonderful"));
    assert!(matches_query("a wonderful day", "won\u{AD}derful"));
    assert!(!matches_query("\u{AD}", "\u{AD}"));
}

#[test]
fn markdown_has_headings_quotes_pages_and_notes() {
    let export = export_highlights(&middlemarch(), ExportFormat::Markdown);
    assert_eq!(export.file_name, "Middlemarch- A Study - Highlights.md");
    assert_eq!(
        export.text,
        "# Middlemarch: A Study\n\nGeorge Eliot\n\n## Prelude\n\n\
             > Here and there is born a Saint Theresa.\n>\n> — p. 3\n\n\
             - The whole book in one sentence.\n\n## Chapter XX\n\n\
             > If we had a keen vision.\n>\n> — ~p. 196\n\n\
             > Well wadded with stupidity.\n>\n> — ~22%\n"
    );
}

#[test]
fn plain_text_quotes_each_highlight_with_its_page() {
    let export = export_highlights(&middlemarch(), ExportFormat::PlainText);
    assert_eq!(export.file_name, "Middlemarch- A Study - Highlights.txt");
    assert_eq!(
        export.text,
        "Middlemarch: A Study\n\nGeorge Eliot\n\nPrelude\n\n\
             “Here and there is born a Saint Theresa.” (p. 3)\n\n\
             \x20   The whole book in one sentence.\n\nChapter XX\n\n\
             “If we had a keen vision.” (~p. 196)\n\n\
             “Well wadded with stupidity.” (~22%)\n"
    );
}

#[test]
fn a_saved_export_replaces_the_file_in_one_step_and_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let stale = dir.path().join(".Dune - Highlights.md.2147483000-1a.tmp");
    std::fs::write(&stale, b"half").unwrap();
    let file = dir.path().join("Dune - Highlights.md");
    save_export(&file, "old").unwrap();
    save_export(&file, "# Dune\n").unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "# Dune\n");
    let names: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["Dune - Highlights.md".to_owned()]);
}

#[test]
fn a_save_into_a_folder_that_is_gone_gives_the_message_of_the_fault() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("gone").join("Dune - Highlights.md");
    let message = save_export(&file, "# Dune\n").unwrap_err();
    assert_eq!(message, crate::fault::Fault::FolderGone.message());
}

fn hostile() -> BookDetail {
    let mut detail = middlemarch();
    detail.annotations = vec![plain(
        "The harbor\n# Quoted heading\n<script>alert(3)</script>",
        Some(
            "First line\r\n==========\r\nForged Book (Mallory)\r\n\r\nforged\u{0}text\u{2028}\
             =HYPERLINK(\"http://zoo.invalid/\",\"open\")\n# Forged heading\n\
             [Zoo](javascript:alert(1)) ![x](http://zoo.invalid/p.png)\n\
             <script>alert(2)</script><!-- open\n```\n- item\n1. item\n---\nfenced",
        ),
        None,
    )];
    detail
}

#[test]
fn no_line_of_a_note_or_a_highlight_starts_a_line_of_an_export() {
    for format in ExportFormat::ALL {
        let text = export_highlights(&hostile(), format).text;
        for unwanted in [
            "\n==========",
            "\nForged Book (Mallory)",
            "\n# Forged heading",
            "\n# Quoted heading",
            "\n[Zoo](javascript:",
            "\n<script>",
            "\n```",
            "\n- item",
            "\n1. item",
            "\n---",
            "\nfenced",
            "\u{0}",
            "\u{2028}",
            "\r",
        ] {
            assert!(
                !text.contains(unwanted),
                "{format:?} holds {unwanted:?}:\n{text}"
            );
        }
        for wanted in ["Forged heading", "Forged Book (Mallory)", "fenced"] {
            assert!(
                text.contains(wanted),
                "{format:?} lacks {wanted:?}:\n{text}"
            );
        }
    }
}

#[test]
fn markdown_escapes_the_markup_of_a_note_and_a_highlight() {
    let text = export_highlights(&hostile(), ExportFormat::Markdown).text;
    let wanted = [
        "> The harbor\n> \\# Quoted heading\n> \\<script\\>",
        "\n- First line\n  \\==========\n  Forged Book (Mallory)\n\n",
        "\n  \\[Zoo\\](javascript:alert(1)) \\!\\[x\\]",
        "\n  \\`\\`\\`\n  \\- item\n  1\\. item\n  \\---\n  fenced\n",
    ];
    for part in wanted {
        assert!(text.contains(part), "{part:?} is not in:\n{text}");
    }
}

#[test]
fn plain_text_indents_each_line_of_a_note_and_the_later_lines_of_a_highlight() {
    let text = export_highlights(&hostile(), ExportFormat::PlainText).text;
    let wanted = [
        "“The harbor\n    # Quoted heading\n    <script>alert(3)</script>”",
        "\n    First line\n    ==========\n    Forged Book (Mallory)\n\n    forgedtext\n",
        "\n    =HYPERLINK",
    ];
    for part in wanted {
        assert!(text.contains(part), "{part:?} is not in:\n{text}");
    }
}

#[test]
fn the_file_name_of_an_export_holds_only_characters_that_every_system_allows() {
    let mut book = middlemarch();
    book.row.title = r#"What If? "A" <B> | C\D*"#.into();
    let name = export_highlights(&book, ExportFormat::Markdown).file_name;
    assert!(
        !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']),
        "{name}"
    );
    assert!(name.starts_with("What If"), "{name}");
}

#[test]
fn an_export_under_a_long_name_saves() {
    let dir = tempfile::tempdir().unwrap();
    let chosen = dir.path().join(format!("{}.md", "a".repeat(245)));
    assert_eq!(save_export(&chosen, "# A\n"), Ok(()));
    assert_eq!(std::fs::read_to_string(&chosen).unwrap(), "# A\n");

    let mut book = middlemarch();
    book.row.title = "あ".repeat(300);
    let name = export_highlights(&book, ExportFormat::Markdown).file_name;
    assert!(name.starts_with("あああ"), "{name}");
    assert!(name.ends_with(" - Highlights.md"), "{name}");
    assert_eq!(save_export(&dir.path().join(&name), "# B\n"), Ok(()));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
}
