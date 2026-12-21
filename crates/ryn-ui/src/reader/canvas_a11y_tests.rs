use super::*;
use ryn_view::reader::layout::FragmentFont;

/// A fragment of `text` from the canonical offset `start`, at `x`, 10 px for each
/// character.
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
    }
}

fn line(top: f32, fragments: Vec<Fragment>, hyphen: Option<Fragment>) -> Line {
    Line {
        top,
        height: 20.0,
        baseline: 15.0,
        fragments,
        marker: None,
        hyphen,
        generated: Vec::new(),
    }
}

/// "information about Pro-" and "ject Gutenberg-tm,": the layout breaks "Project" with a
/// hyphen.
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

/// The pieces of `lines` in the document of chapter 0, as the canvas gives them.
fn runs_of(lines: &[Line]) -> PageRuns {
    let mut runs: PageRuns = lines
        .iter()
        .map(|line| {
            let shaped: Vec<(&Fragment, Option<ShapedLine>)> = line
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

/// The hyphen of the layout is no text of the book, and the word is whole on the line where
/// it starts: Orca read "about Pro-", then "ject Gutenberg-tm,".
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

/// ↓ puts the caret at the start of the next line of the layout: the caret is on the run of
/// that line, not in the word that the line before took.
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
        start: 0,
        end: 39,
        height: 40.0,
    };
    assert_eq!(
        caret_in_layout(None, &page, 21, 0),
        Some((run_key(0, 26), 0))
    );
    assert_eq!(
        caret_in_layout(None, &page, 23, 0),
        Some((run_key(0, 0), 23))
    );
    assert_eq!(
        caret_in_layout(None, &page, 30, 0),
        Some((run_key(0, 26), 4))
    );
}

/// In the document of the chapter, the pages of a chapter are one text: a word that the
/// layout breaks at the end of a page is whole on the last line of its page, and the next
/// page starts after it. Otherwise Orca reads "the assiduous atten-" as the last line of a
/// page of Pride and Prejudice, and "tions which…" as the first line of the next page.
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
    // A caret at the start of the page after is on its first line, also while the page
    // before holds the word.
    assert_eq!(
        caret_at_line_start(&after_runs, Some(19)),
        Some((run_key(0, 25), 0))
    );
    // In a page that does not show, the rest of the word is in the last run of the page
    // before.
    let before_page = Page {
        lines: before,
        images: Vec::new(),
        rules: Vec::new(),
        start: 0,
        end: 19,
        height: 20.0,
    };
    let after_page = Page {
        lines: after,
        images: Vec::new(),
        rules: Vec::new(),
        start: 19,
        end: 33,
        height: 20.0,
    };
    assert_eq!(
        caret_in_layout(Some(&before_page), &after_page, 19, 0),
        Some((run_key(0, 25), 0))
    );
    assert_eq!(
        caret_in_layout(Some(&before_page), &after_page, 21, 0),
        Some((run_key(0, 0), 21))
    );
    assert_eq!(
        caret_in_layout(Some(&before_page), &after_page, 27, 0),
        Some((run_key(0, 25), 2))
    );
}

/// A word that goes on in a link on the next page stays broken, as on one page.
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

/// A line without a hyphen of the layout keeps its text: a hyphen of the book stays.
#[test]
fn a_hyphen_of_the_book_stays_at_the_end_of_its_line() {
    let lines = vec![
        line(0.0, vec![fragment("Project Gutenberg-", 0, 0.0)], None),
        line(20.0, vec![fragment("tm eBooks", 18, 0.0)], None),
    ];
    assert_eq!(
        texts(&runs_of(&lines)),
        vec!["Project Gutenberg-", "tm eBooks "]
    );
}

/// A page with a picture alone, such as the cover of Meditations, gives one line that says
/// that it has no text, with the caret on it: with no text in its document, Say All read
/// nothing, and Orca said only "Page document frame".
#[test]
fn a_page_without_text_gives_one_line_that_says_so() {
    let cover = Page {
        lines: Vec::new(),
        images: Vec::new(),
        rules: Vec::new(),
        start: 0,
        end: 1,
        height: 600.0,
    };
    let bounds = Bounds::new(point(px(0.), px(0.)), size(px(400.), px(600.)));
    let piece = no_text_piece(&cover, Some(3), bounds).expect("the line of the cover");
    assert_eq!(piece.run.text, "No text on this page");
    assert_eq!(piece.run.key, Some(run_key(3, 0)));
    assert_eq!(piece.run.positions.len(), piece.run.text.chars().count());
    assert_eq!(piece.run.widths.len(), piece.run.text.chars().count());
    assert_eq!(no_text_caret(&cover, 3, None), Some((run_key(3, 0), 0)));
    assert_eq!(no_text_caret(&cover, 3, Some(0)), Some((run_key(3, 0), 0)));
    assert_eq!(no_text_caret(&cover, 3, Some(40)), None);
    let pages = vec![Arc::new(cover)];
    assert!(is_blank(&pages, 0));
    // A page with text gives its own lines.
    let text = Page {
        lines: broken_lines(),
        images: Vec::new(),
        rules: Vec::new(),
        start: 0,
        end: 39,
        height: 40.0,
    };
    assert!(no_text_piece(&text, Some(3), bounds).is_none());
    assert_eq!(no_text_caret(&text, 3, None), None);
    // A page without text whose start a page with text holds gives no line: its key would
    // be the key of a run of that page.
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

/// The line of a page of pictures says them, not only "No text on this page" (the cover of
/// Meditations).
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
        }],
        rules: Vec::new(),
        start: 0,
        end: 1,
        height: 600.0,
    };
    let bounds = Bounds::new(point(px(0.), px(0.)), size(px(400.), px(600.)));
    let piece = no_text_piece(&cover, Some(3), bounds).expect("the line of the cover");
    assert_eq!(piece.run.text, "An image, and no text on this page");
    assert_eq!(piece.run.positions.len(), piece.run.text.chars().count());
    assert_eq!(piece.offsets.len(), piece.run.text.chars().count());
}

/// A footnote reference gives its own words, apart from the word before it: Say All and the
/// lines read it as a digit joined to the word ("morning1"), and never said that it was a
/// note.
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
        },
        focus: None,
    }];
    let shaped: Vec<(&Fragment, Option<ShapedLine>)> =
        line.fragments.iter().map(|f| (f, None)).collect();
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
