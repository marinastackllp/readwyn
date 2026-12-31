mod ticks {
    use super::super::*;

    fn entry(depth: u32, chapter: u32, offset: u32) -> TocEntry {
        TocEntry {
            title: "Entry".into(),
            depth,
            chapter,
            offset,
        }
    }

    #[test]
    fn the_track_has_a_tick_at_each_top_level_entry() {
        let lengths = [100, 300, 400, 200];
        let toc = vec![
            entry(0, 0, 0),
            entry(0, 1, 0),
            entry(1, 1, 150),
            entry(0, 2, 200),
            entry(0, 2, 202),
            entry(0, 3, 0),
        ];
        assert_eq!(chapter_ticks(&toc, &lengths), vec![0.1, 0.6, 0.8]);
        assert_eq!(chapter_ticks(&[], &lengths), Vec::<f32>::new());
        assert_eq!(chapter_ticks(&toc, &[]), Vec::<f32>::new());
    }

    #[test]
    fn a_table_of_contents_out_of_reading_order_keeps_the_ticks_of_its_chapters() {
        let lengths = [100, 300, 400, 200];
        let toc = [
            entry(0, 3, 100),
            entry(0, 1, 0),
            entry(0, 2, 0),
            entry(0, 3, 0),
        ];
        assert_eq!(chapter_ticks(&toc, &lengths), vec![0.1, 0.4, 0.8, 0.9]);
    }

    #[test]
    fn a_share_of_the_book_is_a_place_in_a_chapter() {
        let lengths = [100, 300, 600];
        assert_eq!(place_at_share(0.0, &lengths), (0, 0));
        assert_eq!(place_at_share(0.05, &lengths), (0, 50));
        assert_eq!(place_at_share(0.1, &lengths), (1, 0));
        assert_eq!(place_at_share(0.25, &lengths), (1, 150));
        assert_eq!(place_at_share(0.7, &lengths), (2, 300));
        assert_eq!(place_at_share(1.0, &lengths), (2, 600));
        assert_eq!(place_at_share(1.5, &lengths), (2, 600));
        assert_eq!(place_at_share(-1.0, &lengths), (0, 0));
        assert_eq!(place_at_share(0.5, &[]), (0, 0));
    }

    #[test]
    fn the_reader_opens_at_the_progress_if_it_differs_from_the_stored_place() {
        let lengths = [100, 300, 600];
        assert_eq!(
            open_place(&lengths, Some((1, 150)), Some(25.0)),
            Some((1, 150))
        );
        assert_eq!(
            open_place(&lengths, Some((1, 150)), Some(25.7)),
            Some((1, 150))
        );
        assert_eq!(open_place(&lengths, Some((1, 150)), None), Some((1, 150)));
        assert_eq!(
            open_place(&lengths, Some((1, 150)), Some(70.0)),
            Some((2, 300))
        );
        assert_eq!(open_place(&lengths, None, Some(70.0)), Some((2, 300)));
        assert_eq!(
            open_place(&lengths, Some((0, 0)), Some(70.0)),
            Some((2, 300))
        );
        assert_eq!(open_place(&lengths, None, None), None);
        assert_eq!(open_place(&lengths, None, Some(0.0)), None);
        assert_eq!(open_place(&lengths, Some((0, 0)), Some(0.0)), Some((0, 0)));
    }

    #[test]
    fn a_book_of_pictures_has_its_places_by_its_pictures() {
        let lengths = [1; 5];
        assert_eq!(open_place(&lengths, None, Some(20.0)), Some((1, 0)));
        assert_eq!(open_place(&lengths, Some((3, 0)), Some(20.0)), Some((1, 0)));
        assert_eq!(open_place(&lengths, Some((3, 0)), Some(60.0)), Some((3, 0)));
        assert_eq!(open_place(&lengths, None, Some(100.0)), Some((4, 1)));
        assert_eq!(place_at_share(0.0, &lengths), (0, 0));
        assert_eq!(place_at_share(0.4, &lengths), (2, 0));
        assert_eq!(place_at_share(1.0, &lengths), (4, 1));
        assert_eq!(percent_at(&lengths, 1, 0), 20);
        assert_eq!(share_at(&lengths, 2, 0), 0.4);
        assert_eq!(percent_at(&lengths, 4, 0), 80);
        assert_eq!(share_at(&lengths, 4, 1), 1.0);
    }

    #[test]
    fn one_chapter_of_pictures_opens_at_its_stored_place() {
        assert_eq!(open_place(&[0], None, Some(20.0)), None);
        assert_eq!(open_place(&[0], Some((0, 0)), Some(20.0)), Some((0, 0)));
    }

    #[test]
    fn one_chapter_of_pictures_has_an_end_that_is_not_its_start() {
        let lengths = [4];
        let end = (0, end_of_chapter(&lengths, 0));
        assert_ne!(end, (0, 0));
        assert_eq!(percent_at(&lengths, 0, 0), 0);
        assert_eq!(percent_at(&lengths, 0, 3), 75);
        assert_eq!(percent_at(&lengths, end.0, end.1), 100);
        assert_eq!(share_at(&lengths, end.0, end.1), 1.0);
        assert_eq!(place_at_share(1.0, &lengths), end);
        assert_eq!(place_at_share(0.99, &lengths), (0, 3));
        assert_eq!(open_place(&lengths, Some(end), None), Some(end));
        assert_eq!(open_place(&lengths, Some(end), Some(100.0)), Some(end));
        assert_eq!(open_place(&lengths, Some(end), Some(0.0)), Some((0, 0)));
        assert_eq!(open_place(&lengths, None, Some(50.0)), Some((0, 2)));
    }

    #[test]
    fn the_end_of_another_chapter_is_its_length() {
        assert_eq!(end_of_chapter(&[100, 0], 0), 100);
        assert_eq!(end_of_chapter(&[100, 0], 1), 0);
        assert_eq!(end_of_chapter(&[0, 0], 1), 0);
        assert_eq!(end_of_chapter(&[], 0), 0);
    }

    #[test]
    fn the_share_counts_the_text_before_the_place() {
        assert_eq!(share_at(&[100, 300], 0, 0), 0.0);
        assert_eq!(share_at(&[100, 300], 1, 100), 0.5);
        assert_eq!(share_at(&[], 0, 0), 0.0);
    }
}

mod path {
    use super::super::*;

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

    #[test]
    fn the_current_entry_is_the_last_one_at_or_before_the_place() {
        let toc = middlemarch();
        assert_eq!(current_entry(&toc, 0, 10), Some(0));
        assert_eq!(current_entry(&toc, 2, 0), Some(3));
        assert_eq!(current_entry(&toc, 2, 4999), Some(3));
        assert_eq!(current_entry(&toc, 2, 5000), Some(4));
        assert_eq!(current_entry(&toc, 3, 9), Some(5));
        let late = vec![entry("One", 0, 1, 0)];
        assert_eq!(current_entry(&late, 0, 100), None);
    }

    #[test]
    fn the_chapter_path_names_the_part_and_the_chapter() {
        let toc = middlemarch();
        assert_eq!(
            chapter_path(&toc, 2, 6000).as_deref(),
            Some("Book II · Chapter XX")
        );
        assert_eq!(chapter_path(&toc, 0, 0).as_deref(), Some("Prelude"));
        assert_eq!(
            chapter_path(&toc, 1, 50).as_deref(),
            Some("Book I · Miss Brooke")
        );
        let colon = vec![entry("Part One: The Boy", 0, 0, 0), entry("1", 1, 0, 10)];
        assert_eq!(chapter_path(&colon, 0, 20).as_deref(), Some("Part One · 1"));
        assert_eq!(chapter_path(&[], 0, 20), None);
    }

    fn entry(title: &str, depth: u32, chapter: u32, offset: u32) -> TocEntry {
        TocEntry {
            title: title.into(),
            depth,
            chapter,
            offset,
        }
    }
}

mod branch {
    use super::super::*;

    fn entry(title: &str, depth: u32) -> TocEntry {
        TocEntry {
            title: title.into(),
            depth,
            chapter: 0,
            offset: 0,
        }
    }

    fn toc() -> Vec<TocEntry> {
        vec![
            entry("Prelude", 0),
            entry("Book I · Miss Brooke", 0),
            entry("Chapter I", 1),
            entry("Book II · Old and Young", 0),
            entry("Chapter XIX", 1),
            entry("Chapter XX", 1),
            entry("A section", 2),
            entry("Finale", 0),
        ]
    }
    #[test]
    fn the_ancestors_of_an_entry_open_its_branch() {
        let toc = toc();
        assert_eq!(ancestors(&toc, 6), [3, 5]);
        assert_eq!(ancestors(&toc, 4), [3]);
        assert!(ancestors(&toc, 7).is_empty());
    }
}

mod ranges {
    use super::super::*;
    use crate::{RunStyle, StyledRun};

    fn block(start: u32, pieces: &[&str]) -> TextBlock {
        let mut inlines = Vec::new();
        let mut at = start;
        for (i, piece) in pieces.iter().enumerate() {
            if i > 0 {
                inlines.push(Inline::LineBreak);
            }
            inlines.push(Inline::Text(StyledRun {
                text: (*piece).into(),
                start: at,
                style: RunStyle::default(),
                link: None,
                ..Default::default()
            }));
            at += piece.chars().count() as u32 + 1;
        }
        TextBlock {
            inlines,
            ..TextBlock::default()
        }
    }

    fn chapter() -> RenderChapter {
        RenderChapter {
            index: 0,
            path: "c.xhtml".into(),
            blocks: vec![
                RenderBlock::Text(block(0, &["As it is, the quickest"])),
                RenderBlock::Text(block(23, &["of us walk about"])),
                RenderBlock::Text(block(40, &["well wadded", "with stupidity."])),
            ],
            highlights: Vec::new(),
            length: 67,
            ..Default::default()
        }
    }

    #[test]
    fn the_text_of_a_range_has_its_paragraphs_and_lines() {
        let c = chapter();
        assert_eq!(range_text(&c, 10..22), "the quickest");
        assert_eq!(range_text(&c, 14..33), "quickest\n\nof us walk");
        assert_eq!(range_text(&c, 45..67), "wadded\nwith stupidity.");
        assert_eq!(range_text(&c, 10..23), "the quickest");
    }

    #[test]
    fn a_query_has_one_space_for_each_run_of_white_space() {
        assert_eq!(find_query("quickest\n\nof us"), "quickest of us");
        assert_eq!(find_query("  gave  up "), "gave up");
    }
}

mod paragraphs {
    use super::super::*;
    use crate::{RunStyle, StyledRun, TextAlignment};

    fn run(text: &str, start: u32) -> Inline {
        Inline::Text(StyledRun {
            text: text.into(),
            start,
            style: RunStyle::default(),
            link: None,
            ..Default::default()
        })
    }

    fn paragraph(text: &str, start: u32) -> TextBlock {
        TextBlock {
            inlines: vec![run(text, start)],
            ..TextBlock::default()
        }
    }

    fn chapter(blocks: Vec<RenderBlock>) -> RenderChapter {
        RenderChapter {
            index: 0,
            path: "c.xhtml".into(),
            blocks,
            highlights: Vec::new(),
            length: 100,
            ..Default::default()
        }
    }

    #[test]
    fn the_paragraph_of_an_offset_has_its_text_and_offsets() {
        let mut second = paragraph("she gave ", 10);
        second.inlines.push(run("up", 19));
        let chapter = chapter(vec![
            RenderBlock::Text(paragraph("Chapter 1", 0)),
            RenderBlock::Text(second),
            RenderBlock::Table {
                headers: Vec::new(),
                rows: vec![vec![vec![TextBlock {
                    align: TextAlignment::Center,
                    ..paragraph("cell", 30)
                }]]],
                style: crate::TableStyle::default(),
            },
        ]);
        let (text, offsets) = paragraph_at(&chapter, 15).unwrap();
        assert_eq!(text, "she gave up");
        assert_eq!(offsets, (10..21).collect::<Vec<u32>>());
        assert_eq!(paragraph_at(&chapter, 31).unwrap().0, "cell");
        assert_eq!(paragraph_at(&chapter, 25), None);
        assert_eq!(canonical_range(&offsets, 4, 11), Some(14..21));
        assert_eq!(canonical_range(&offsets, 4, 12), None);
    }

    #[test]
    fn a_line_break_is_a_new_line_of_the_paragraph() {
        let mut block = paragraph("one", 0);
        block.inlines.push(Inline::LineBreak);
        block.inlines.push(run("two", 4));
        let (text, offsets) = paragraph_at(&chapter(vec![RenderBlock::Text(block)]), 5).unwrap();
        assert_eq!(text, "one\ntwo");
        assert_eq!(offsets, [0, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn the_line_breaks_between_two_words_share_one_offset() {
        let verse = |first: &str| TextBlock {
            inlines: vec![
                run(first, 0),
                Inline::LineBreak,
                Inline::LineBreak,
                run("two", 4),
            ],
            ..TextBlock::default()
        };
        for first in ["one", "one "] {
            let chapter = chapter(vec![RenderBlock::Text(verse(first))]);
            let (text, offsets) = paragraph_at(&chapter, 4).unwrap();
            let at = offsets.iter().position(|o| *o == 4).unwrap();
            assert_eq!(text.chars().nth(at), Some('t'), "{text:?} {offsets:?}");
        }
    }

    #[test]
    fn a_paragraph_that_ends_with_line_breaks_does_not_hold_the_next_one() {
        let mut first = paragraph("one", 0);
        first.inlines.extend([Inline::LineBreak, Inline::LineBreak]);
        let chapter = chapter(vec![
            RenderBlock::Text(first),
            RenderBlock::Text(paragraph("two", 4)),
        ]);
        assert_eq!(paragraph_at(&chapter, 4).unwrap().0, "two");
    }

    #[test]
    fn the_first_word_after_an_empty_line_is_in_its_own_paragraph() {
        let chapter = chapter(vec![
            RenderBlock::Text(paragraph("\u{a0}", 0)),
            RenderBlock::Text(paragraph("one", 0)),
        ]);
        assert_eq!(paragraph_at(&chapter, 0).unwrap().0, "one");
    }
}
