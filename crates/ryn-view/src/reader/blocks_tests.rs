use super::*;
use crate::reader::layout::FragmentFont;

fn line(text: &str, start: u32, top: f32) -> Line {
    Line {
        top,
        height: 30.0,
        baseline: 24.0,
        fragments: vec![Fragment {
            text: text.into(),
            start,
            x: 0.0,
            width: 100.0,
            size: 19.0,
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
        }],
        marker: None,
        hyphen: None,
        goes_on: false,
        generated: Vec::new(),
    }
}

fn mark(block: u32) -> Mark {
    Mark {
        block,
        last: block,
        from: 40,
        to: 50,
        is_in_text_line: false,
        is_after_text: false,
        top: 20.0,
        bottom: 20.0,
    }
}

#[test]
fn a_text_after_a_group_is_the_place_and_not_the_text_of_the_cell_before() {
    let page = Page {
        lines: vec![line("One", 10, 20.2), line("Two", 50, 20.0)],
        marks: vec![mark(ReadingPosition::TEXT_AFTER_BLOCKS)],
        ..Page::default()
    };
    let place = block_at(&page, 19.0, 50);
    assert_eq!(place, Some((50, ReadingPosition::TEXT_AFTER_BLOCKS)));
}

#[test]
fn a_text_beside_an_empty_line_keeps_the_offset_of_the_page() {
    let page = Page {
        lines: vec![line("\u{a0}", 40, 20.0), line("Two", 50, 20.0)],
        marks: vec![mark(1), mark(ReadingPosition::TEXT_AFTER_BLOCKS)],
        start: 40,
        ..Page::default()
    };
    assert_eq!(
        place_of_page(&page),
        (40, ReadingPosition::TEXT_AFTER_BLOCKS)
    );
}

#[test]
fn a_view_that_cuts_a_text_with_a_picture_at_its_end_is_at_the_next_line() {
    let picture = Mark {
        is_after_text: true,
        top: 0.0,
        bottom: 30.0,
        ..mark(1)
    };
    let next = Mark {
        top: 30.0,
        bottom: 30.0,
        ..mark(ReadingPosition::TEXT_AFTER_BLOCKS)
    };
    let page = Page {
        lines: vec![line("One", 10, 0.0), line("Two", 50, 30.0)],
        marks: vec![picture, next],
        ..Page::default()
    };
    let place = block_at(&page, 10.0, 50);
    assert_eq!(place, Some((50, ReadingPosition::TEXT_AFTER_BLOCKS)));
}
