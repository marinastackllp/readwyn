use super::*;
use ryn_view::reader::flow::is_blank;
use ryn_view::reader::layout::FragmentFont;

fn fragment(text: &str, start: u32, x: f32) -> Fragment {
    Fragment {
        text: text.into(),
        start,
        x,
        width: 10.0 * text.chars().count() as f32,
        size: 16.0,
        font: FragmentFont::default(),
        shift: 0.0,
        underline: false,
        strikethrough: false,
        overline: false,
        link: None,
        math: None,
        generated: false,
        ruby: None,
        picture: None,
    }
}

fn line(top: f32, fragments: Vec<Fragment>, hyphen: Option<Fragment>) -> Line {
    Line {
        top,
        height: 20.0,
        baseline: 15.0,
        fragments,
        marker: None,
        goes_on: hyphen.is_some(),
        hyphen,
        generated: Vec::new(),
    }
}

fn broken_lines() -> Vec<Line> {
    vec![
        line(
            0.0,
            vec![fragment("information about Pro", 0, 0.0)],
            Some(fragment("-", 21, 210.0)),
        ),
        line(20.0, vec![fragment("ject Gutenberg-tm,", 21, 0.0)], None),
    ]
}

fn runs_of(lines: &[Line]) -> PageRuns {
    let mut runs: PageRuns = lines
        .iter()
        .map(|line| {
            let shaped: Vec<ShapedFragment> = line
                .fragments
                .iter()
                .chain(&line.hyphen)
                .map(|f| (f, None))
                .collect();
            let pieces = line_pieces(
                line,
                &shaped,
                &[],
                None,
                &[],
                point(px(0.), px(0.)),
                Some(0),
            );
            (!pieces.is_empty()).then_some(pieces)
        })
        .collect();
    join_hyphenated(lines, &mut runs, Some(0));
    runs
}

fn texts(runs: &PageRuns) -> Vec<String> {
    runs.iter()
        .flatten()
        .map(|pieces| pieces.iter().map(|p| p.run.text.as_str()).collect())
        .collect()
}

#[test]
fn a_word_that_the_layout_breaks_with_a_hyphen_is_whole_on_its_first_line() {
    let runs = runs_of(&broken_lines());
    assert_eq!(
        texts(&runs),
        vec!["information about Project ", "Gutenberg-tm, "]
    );
    let first = &runs[0].as_ref().expect("the first line")[0];
    assert_eq!(first.run.positions.len(), first.run.text.chars().count());
    assert_eq!(first.offsets.len(), first.run.text.chars().count());
    assert_eq!(
        first.offsets[21],
        Some(21),
        "the rest of the word keeps its offsets"
    );
    let second = &runs[1].as_ref().expect("the second line")[0];
    assert_eq!(second.run.key, Some(run_key(0, 26)));
    assert_eq!(second.start(), Some(26));
}

#[test]
fn the_caret_at_the_start_of_a_broken_line_is_on_that_line() {
    let lines = broken_lines();
    let runs = runs_of(&lines);
    assert_eq!(caret_in(&runs, Some(21)), Some((run_key(0, 26), 0)));
    assert_eq!(caret_in(&runs, Some(23)), Some((run_key(0, 0), 23)));
    let page = Page {
        lines,
        images: Vec::new(),
        rules: Vec::new(),
        marks: Vec::new(),
        start: 0,
        end: 39,
        height: 40.0,
    };
    assert_eq!(
        caret_in_layout(None, (&page, &[]), 21, 0),
        Some((run_key(0, 26), 0))
    );
    assert_eq!(
        caret_in_layout(None, (&page, &[]), 23, 0),
        Some((run_key(0, 0), 23))
    );
    assert_eq!(
        caret_in_layout(None, (&page, &[]), 30, 0),
        Some((run_key(0, 26), 4))
    );
}

#[test]
fn a_word_that_the_layout_breaks_in_a_cell_does_not_take_a_word_of_the_next_cell() {
    let lines = vec![
        line(
            0.0,
            vec![fragment("in compli", 0, 0.0)],
            Some(fragment("-", 9, 90.0)),
        ),
        line(0.0, vec![fragment("The second", 40, 200.0)], None),
    ];
    let runs = runs_of(&lines);
    assert_eq!(texts(&runs), vec!["in compli-", "The second "]);
    let page = Page {
        lines,
        images: Vec::new(),
        rules: Vec::new(),
        marks: Vec::new(),
        start: 0,
        end: 50,
        height: 20.0,
    };
    for (caret, place) in [(40, 0), (42, 2), (45, 5)] {
        let place = Some((run_key(0, 40), place));
        assert_eq!(caret_in(&runs, Some(caret)), place);
        assert_eq!(caret_in_layout(None, (&page, &[]), caret, 0), place);
    }
}

#[test]
fn a_word_that_the_layout_breaks_over_three_lines_is_whole_on_its_first_line() {
    let lines = vec![
        line(
            0.0,
            vec![fragment("an incom", 0, 0.0)],
            Some(fragment("-", 8, 80.0)),
        ),
        line(
            20.0,
            vec![fragment("prehen", 8, 0.0)],
            Some(fragment("-", 14, 60.0)),
        ),
        line(40.0, vec![fragment("sible text", 14, 0.0)], None),
    ];
    let runs = runs_of(&lines);
    assert_eq!(texts(&runs), vec!["an incomprehensible ", "text "]);
    for piece in runs.iter().flatten().flatten() {
        assert!(piece.run.key.is_some(), "{:?} has a key", piece.run.text);
    }
    let page = Page {
        lines,
        images: Vec::new(),
        rules: Vec::new(),
        marks: Vec::new(),
        start: 0,
        end: 24,
        height: 60.0,
    };
    for caret in 0..24 {
        let shown = caret_in(&runs, Some(caret));
        assert!(shown.is_some(), "the caret {caret} is on a run");
        assert_eq!(
            caret_in_layout(None, (&page, &[]), caret, 0),
            shown,
            "the caret {caret}"
        );
    }
}

#[test]
fn a_caret_after_a_formula_is_on_the_run_after_it_also_on_a_page_that_does_not_show() {
    let line = line(
        0.0,
        vec![
            fragment("Let ", 0, 0.0),
            fragment("(a+b)/2", 4, 40.0),
            fragment(" be the mean", 11, 110.0),
        ],
        None,
    );
    let formulas = vec![SpokenFormula {
        range: 4..11,
        words: "a plus b over 2".into(),
        parts: None,
    }];
    let shaped: Vec<ShapedFragment> = line.fragments.iter().map(|f| (f, None)).collect();
    let pieces = line_pieces(
        &line,
        &shaped,
        &[],
        None,
        &formulas,
        point(px(0.), px(0.)),
        Some(0),
    );
    let runs: PageRuns = vec![Some(pieces)];
    let page = Page {
        lines: vec![line.clone()],
        images: Vec::new(),
        rules: Vec::new(),
        marks: Vec::new(),
        start: 0,
        end: 23,
        height: 20.0,
    };
    let after = Some((run_key(0, 11), 4));
    assert_eq!(caret_in(&runs, Some(15)), after);
    assert_eq!(caret_in_layout(None, (&page, &formulas), 15, 0), after);
    let formula = Some((run_key(0, 4), 0));
    assert_eq!(caret_in(&runs, Some(4)), formula);
    assert_eq!(caret_in_layout(None, (&page, &formulas), 4, 0), formula);
    assert_eq!(caret_in_layout(None, (&page, &formulas), 6, 0), formula);
}

#[test]
fn a_word_that_the_layout_breaks_at_the_end_of_a_page_is_whole_on_that_page() {
    let before = vec![line(
        0.0,
        vec![fragment("the assiduous atten", 0, 0.0)],
        Some(fragment("-", 19, 190.0)),
    )];
    let after = vec![line(0.0, vec![fragment("tions which he", 19, 0.0)], None)];
    let mut before_runs = runs_of(&before);
    let mut after_runs = runs_of(&after);
    assert_eq!(texts(&before_runs), vec!["the assiduous atten-"]);
    join_pages(
        &before[0],
        &mut before_runs[0],
        &after[0],
        &mut after_runs[0],
        Some(0),
    );
    assert_eq!(texts(&before_runs), vec!["the assiduous attentions "]);
    assert_eq!(texts(&after_runs), vec!["which he "]);
    let first = &after_runs[0]
        .as_ref()
        .expect("the first line of the page after")[0];
    assert_eq!(first.run.key, Some(run_key(0, 25)));
    assert_eq!(first.line_start, Some(19));
    assert_eq!(
        caret_at_line_start(&after_runs, Some(19)),
        Some((run_key(0, 25), 0))
    );
    let before_page = Page {
        lines: before,
        images: Vec::new(),
        rules: Vec::new(),
        marks: Vec::new(),
        start: 0,
        end: 19,
        height: 20.0,
    };
    let after_page = Page {
        lines: after,
        images: Vec::new(),
        rules: Vec::new(),
        marks: Vec::new(),
        start: 19,
        end: 33,
        height: 20.0,
    };
    assert_eq!(
        caret_in_layout(Some((&before_page, &[])), (&after_page, &[]), 19, 0),
        Some((run_key(0, 25), 0))
    );
    assert_eq!(
        caret_in_layout(Some((&before_page, &[])), (&after_page, &[]), 21, 0),
        Some((run_key(0, 0), 21))
    );
    assert_eq!(
        caret_in_layout(Some((&before_page, &[])), (&after_page, &[]), 27, 0),
        Some((run_key(0, 25), 2))
    );
}

#[test]
fn a_word_that_goes_on_in_a_link_on_the_next_page_stays_broken() {
    let before = vec![line(
        0.0,
        vec![fragment("the assiduous atten", 0, 0.0)],
        Some(fragment("-", 19, 190.0)),
    )];
    let mut linked = fragment("tions which he", 19, 0.0);
    linked.link = Some(ryn_api::LinkTarget::default().into());
    let after = vec![line(0.0, vec![linked], None)];
    let mut before_runs = runs_of(&before);
    let mut after_runs = runs_of(&after);
    join_pages(
        &before[0],
        &mut before_runs[0],
        &after[0],
        &mut after_runs[0],
        Some(0),
    );
    assert_eq!(texts(&before_runs), vec!["the assiduous atten-"]);
    assert_eq!(texts(&after_runs), vec!["tions which he "]);
}

#[test]
fn a_hyphen_of_the_book_stays_at_the_end_of_its_line() {
    let mut lines = vec![
        line(0.0, vec![fragment("Project Gutenberg-", 0, 0.0)], None),
        line(20.0, vec![fragment("tm eBooks", 18, 0.0)], None),
    ];
    lines[0].goes_on = true;
    assert_eq!(
        texts(&runs_of(&lines)),
        vec!["Project Gutenberg-", "tm eBooks "]
    );
}

#[test]
fn a_line_has_only_the_spaces_of_the_book() {
    let mut lines = vec![
        line(
            0.0,
            vec![
                fragment("第", 0, 0.0),
                fragment("章", 1, 15.0),
                fragment("东", 3, 35.0),
            ],
            None,
        ),
        line(20.0, vec![fragment("方的", 4, 0.0)], None),
        line(40.0, vec![fragment("the quay -", 7, 0.0)], None),
    ];
    lines[0].goes_on = true;
    assert_eq!(
        texts(&runs_of(&lines)),
        vec!["第章 东", "方的 ", "the quay - "]
    );
}

#[test]
fn a_page_without_text_gives_one_line_that_says_so() {
    let cover = Page {
        lines: Vec::new(),
        images: Vec::new(),
        rules: Vec::new(),
        marks: Vec::new(),
        start: 0,
        end: 1,
        height: 600.0,
    };
    let bounds = Bounds::new(point(px(0.), px(0.)), size(px(400.), px(600.)));
    let piece = no_text_piece(&cover, Some(3), 0, bounds).expect("the line of the cover");
    assert_eq!(piece.run.text, "No text on this page");
    assert_eq!(piece.run.key, Some(run_key(3, 0)));
    assert_eq!(piece.run.positions.len(), piece.run.text.chars().count());
    assert_eq!(piece.run.widths.len(), piece.run.text.chars().count());
    assert_eq!(no_text_caret(&cover, 3, 0, None), Some((run_key(3, 0), 0)));
    assert_eq!(
        no_text_caret(&cover, 3, 0, Some(0)),
        Some((run_key(3, 0), 0))
    );
    assert_eq!(no_text_caret(&cover, 3, 0, Some(40)), None);
    let pages = vec![Arc::new(cover)];
    assert!(is_blank(&pages, 0));
    let text = Page {
        lines: broken_lines(),
        images: Vec::new(),
        rules: Vec::new(),
        marks: Vec::new(),
        start: 0,
        end: 39,
        height: 40.0,
    };
    assert!(no_text_piece(&text, Some(3), 0, bounds).is_none());
    assert_eq!(no_text_caret(&text, 3, 0, None), None);
    let shared = vec![
        Arc::new(Page {
            start: 0,
            end: 0,
            ..pages[0].as_ref().clone()
        }),
        Arc::new(text),
    ];
    assert!(!is_blank(&shared, 0));
    assert!(!is_blank(&shared, 1));
}

#[test]
fn a_page_of_pictures_says_them_in_its_line() {
    let cover = Page {
        lines: Vec::new(),
        images: vec![ryn_view::reader::layout::PlacedImage {
            path: "cover.png".into(),
            rect: Rect {
                x: 0.0,
                y: 0.0,
                width: 400.0,
                height: 600.0,
            },
            offset: 0,
            alt: None,
            link: None,
            in_line: false,
            natural: None,
        }],
        rules: Vec::new(),
        marks: Vec::new(),
        start: 0,
        end: 1,
        height: 600.0,
    };
    let bounds = Bounds::new(point(px(0.), px(0.)), size(px(400.), px(600.)));
    let piece = no_text_piece(&cover, Some(3), 0, bounds).expect("the line of the cover");
    assert_eq!(piece.run.text, "An image, and no text on this page");
    assert_eq!(piece.run.positions.len(), piece.run.text.chars().count());
    assert_eq!(piece.offsets.len(), piece.run.text.chars().count());
}

#[test]
fn a_footnote_reference_says_note_and_its_number_apart_from_the_word_before() {
    let target = ryn_api::LinkTarget {
        footnote: Some("The tides of the coast.".into()),
        ..ryn_api::LinkTarget::default()
    };
    let mut reference = fragment("1", 18, 180.0);
    reference.link = Some(target.clone().into());
    let line = line(
        0.0,
        vec![fragment("them every morning", 0, 0.0), reference],
        None,
    );
    let links = vec![CanvasLink {
        link: PageLink {
            target,
            text: "1".into(),
            range: 18..19,
            rects: Vec::new(),
            picture: None,
            large: None,
        },
        focus: None,
    }];
    let shaped: Vec<ShapedFragment> = line.fragments.iter().map(|f| (f, None)).collect();
    let pieces = line_pieces(
        &line,
        &shaped,
        &links,
        None,
        &[],
        point(px(0.), px(0.)),
        Some(0),
    );
    let text: String = pieces.iter().map(|p| p.run.text.as_str()).collect();
    assert_eq!(text, "them every morning Note 1 ");
    let note = pieces.last().expect("the run of the reference");
    assert_eq!(note.link, Some(0));
    assert_eq!(note.start(), Some(18));
    assert_eq!(note.offsets.len(), note.run.text.chars().count());
    assert_eq!(note.run.positions.len(), note.run.text.chars().count());
    assert_eq!(note.run.widths.len(), note.run.text.chars().count());
}
