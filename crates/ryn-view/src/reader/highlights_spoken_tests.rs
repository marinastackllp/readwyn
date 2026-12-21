//! The text of a range as a screen reader hears it on the page: a formula is its words.

use ryn_api::{Formula, Inline, RenderBlock, StyledRun, TextBlock};

use super::*;
use crate::reader::selection::{MenuTarget, spoken_menu};

fn run(start: u32, text: &str, formula: Option<u32>) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        formula,
        ..StyledRun::default()
    })
}

/// "of about d=3.57h kilometres.": the formula is offsets 9 to 16.
fn chapter(description: Option<&str>) -> RenderChapter {
    RenderChapter {
        blocks: vec![RenderBlock::Text(TextBlock {
            inlines: vec![
                run(0, "of about ", None),
                run(9, "d=3.57h", Some(0)),
                run(16, " kilometres.", None),
            ],
            ..TextBlock::default()
        })],
        length: 28,
        formulas: vec![Formula {
            start: 9,
            end: 16,
            mathml: "<math><mi>d</mi><mo>=</mo><mn>3.57</mn><msqrt><mi>h</mi></msqrt></math>"
                .into(),
            description: description.map(str::to_owned),
            block: false,
        }],
        ..RenderChapter::default()
    }
}

#[test]
fn a_formula_with_a_description_is_its_description() {
    assert_eq!(
        spoken_range_text(&chapter(Some("d equals root h")), 0..28),
        "of about d equals root h kilometres."
    );
}

#[test]
fn a_formula_without_a_description_is_the_words_of_its_mathml() {
    let said = spoken_range_text(&chapter(None), 0..28);
    assert!(said.starts_with("of about "), "{said}");
    assert!(said.contains("square root"), "{said}");
    assert!(said.ends_with(" kilometres."), "{said}");
    assert!(!said.contains("3.57h"), "{said}");
}

#[test]
fn a_range_that_starts_in_a_formula_says_the_whole_formula() {
    assert_eq!(
        spoken_range_text(&chapter(Some("d equals root h")), 12..28),
        "d equals root h kilometres."
    );
}

#[test]
fn a_range_without_a_formula_is_its_text() {
    assert_eq!(
        spoken_range_text(&chapter(Some("d equals root h")), 0..8),
        "of about"
    );
}

/// The menu of the selection quotes a formula as the page says it (the square root), not as
/// "…of about d=3.57h kilometres.".
#[test]
fn the_menu_of_a_selection_quotes_a_formula_as_its_words() {
    let text = spoken_range_text(&chapter(None), 0..28);
    let menu = spoken_menu(&MenuTarget::Selection(0..28), &text, None, None);
    assert!(menu.contains("square root"), "{menu}");
    assert!(!menu.contains("3.57h"), "{menu}");
}
