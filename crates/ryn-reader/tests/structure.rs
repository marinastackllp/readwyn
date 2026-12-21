//! The render tree of the sample book of the structure of a page
//! (`ryn_fixtures::structure`): what a screen reader needs from each chapter.

use ryn_api::{BlockRole, Inline, RenderBlock, RenderChapter, TextBlock};
use ryn_reader::ReaderDoc;

fn sample() -> (tempfile::TempDir, ReaderDoc) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("structure.epub");
    std::fs::write(&path, ryn_fixtures::structure::epub()).unwrap();
    let doc = ReaderDoc::open(&path, &dir.path().join("images")).unwrap();
    (dir, doc)
}

fn text(block: &TextBlock) -> String {
    block
        .inlines
        .iter()
        .map(|i| match i {
            Inline::Text(run) => run.text.clone(),
            Inline::LineBreak => "\n".to_owned(),
        })
        .collect()
}

fn headings(chapter: &RenderChapter) -> Vec<(u8, String)> {
    chapter
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => match t.role {
                BlockRole::Heading(level) => Some((level, text(t))),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

#[test]
fn the_sample_book_has_three_chapters_with_headings_of_three_levels() {
    let (_dir, doc) = sample();
    assert_eq!(doc.chapters().len(), 3);
    let first = doc.chapter(0).unwrap();
    assert_eq!(first.lang.as_deref(), Some("en"));
    assert_eq!(
        headings(&first),
        [
            (1, "The Lamp Room".to_owned()),
            (2, "The Lens".to_owned()),
            (3, "Cleaning the Glass".to_owned()),
            (2, "The Night Watch".to_owned()),
        ]
    );
}

#[test]
fn the_images_keep_their_description_and_the_decoration_its_empty_one() {
    let (_dir, doc) = sample();
    let first = doc.chapter(0).unwrap();
    let alts: Vec<Option<String>> = first
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Image(image) => Some(image.alt.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        alts,
        [
            Some("A brass lens with rings of glass prisms around a lamp".to_owned()),
            Some(String::new()),
        ]
    );
}

#[test]
fn the_lists_know_their_items() {
    let (_dir, doc) = sample();
    let first = doc.chapter(0).unwrap();
    let items: Vec<(u32, u32, bool, String)> = first
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => t
                .lists
                .last()
                .map(|place| (place.item, place.items, place.ordered, text(t))),
            _ => None,
        })
        .collect();
    assert_eq!(items.len(), 7);
    assert_eq!(items[0], (1, 3, false, "A soft linen cloth".to_owned()));
    assert_eq!(items[6], (4, 4, true, "Polish the brass last.".to_owned()));
}

#[test]
fn the_table_has_a_header_row_and_the_letter_is_in_french() {
    let (_dir, doc) = sample();
    let second = doc.chapter(1).unwrap();
    let headers = second.blocks.iter().find_map(|b| match b {
        RenderBlock::Table { headers, .. } => Some(headers.clone()),
        _ => None,
    });
    assert_eq!(
        headers,
        Some(vec![
            vec![true, true, true],
            vec![false, false, false],
            vec![false, false, false],
            vec![false, false, false],
        ])
    );
    let french: Vec<String> = second
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(t),
            _ => None,
        })
        .flat_map(|t| &t.inlines)
        .filter_map(|i| match i {
            Inline::Text(run) if run.lang.as_deref() == Some("fr") => Some(run.text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(french.len(), 2, "{french:?}");
    assert!(french[0].starts_with("Chère amie"));
    assert_eq!(french[1], "merci");
}

#[test]
fn the_formulas_keep_their_description_and_their_source() {
    let (_dir, doc) = sample();
    let third = doc.chapter(2).unwrap();
    let formulas: Vec<(Option<&str>, bool)> = third
        .formulas
        .iter()
        .map(|f| (f.description.as_deref(), f.block))
        .collect();
    assert_eq!(
        formulas[..3],
        [
            (Some("d equals 3.57 times the square root of h"), false),
            (None, true),
            (None, false),
        ]
    );
    assert!(third.formulas[1].mathml.contains("<mfrac>"));
    // The section "Sums and Roots" has the formulas of `design/quire/ReaderMaths.dc.html`,
    // without descriptions: four of their own and fifteen in lines.
    let sums = &formulas[3..];
    assert_eq!(sums.len(), 19);
    assert!(sums.iter().all(|(description, _)| description.is_none()));
    assert_eq!(sums.iter().filter(|(_, block)| *block).count(), 4);
    for element in ["<mroot>", "<munderover>", "<mtable>", "<msubsup>"] {
        assert!(
            third.formulas.iter().any(|f| f.mathml.contains(element)),
            "{element}"
        );
    }
    // Each formula of the sample book parses and draws.
    for formula in &third.formulas {
        ryn_api::math::parse(&formula.mathml).unwrap();
    }
}
