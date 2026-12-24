use super::*;
use crate::reader::layout::tests::{FakeMeasure, paragraph, run};
use crate::reader::layout::{LayoutConfig, paginate};
use ryn_api::{Formula, ImageBlock, ListPlace, StyledRun};

fn config(height: f32) -> LayoutConfig {
    LayoutConfig {
        width: 100.0,
        height,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
    }
}

fn heading(text: &str, start: u32, level: u8) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        role: BlockRole::Heading(level),
        ..paragraph(text, start)
    })
}

fn item(text: &str, start: u32, item: u32, items: u32, ordered: bool) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        role: BlockRole::ListItem,
        lists: vec![ListPlace {
            list: 0,
            item,
            items,
            ordered,
        }],
        ..paragraph(text, start)
    })
}

fn french(text: &str, start: u32) -> RenderBlock {
    let Inline::Text(run) = run(text, start) else {
        unreachable!("`run` makes a text run");
    };
    RenderBlock::Text(TextBlock {
        inlines: vec![Inline::Text(StyledRun {
            lang: Some("fr".to_owned()),
            ..run
        })],
        ..paragraph("", start)
    })
}

fn image(offset: u32, alt: Option<&str>) -> RenderBlock {
    RenderBlock::Image(ImageBlock {
        path: "i.jpg".into(),
        width: Some(40),
        height: Some(20),
        alt: alt.map(str::to_owned),
        offset,
        ..ImageBlock::default()
    })
}

fn chapter(blocks: Vec<RenderBlock>) -> RenderChapter {
    RenderChapter {
        lang: Some("en".to_owned()),
        length: 1000,
        blocks,
        ..RenderChapter::default()
    }
}

fn parts(chapter: &RenderChapter, height: f32) -> Vec<Vec<String>> {
    let layout = paginate(chapter, &config(height), &FakeMeasure);
    layout
        .pages
        .iter()
        .map(|page| {
            page_parts(chapter, page, Some("en-GB"), &|_| true)
                .into_iter()
                .map(|part| match part {
                    PagePart::Open(role) => format!("{role:?}"),
                    PagePart::Close => "Close".to_owned(),
                    PagePart::Line(i) => line_text(&page.lines[i]),
                    PagePart::Image { label, .. } => format!("Image {label:?}"),
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_page_gives_its_headings_lists_images_and_languages() {
    let chapter = chapter(vec![
        heading("The Lamp", 0, 1),
        RenderBlock::Text(paragraph("Plain text.", 9)),
        image(21, Some("A lens")),
        image(22, Some("")),
        item("Cloth", 23, 1, 2, false),
        item("Brush", 29, 2, 2, false),
        french("Merci bien.", 35),
    ]);
    let pages = parts(&chapter, 1000.0);
    assert_eq!(
        pages,
        vec![vec![
            "Heading { level: 1, label: \"The Lamp\" }",
            "The Lamp",
            "Close",
            "Plain text.",
            "Image Some(\"A lens\")",
            "List { items: 2, ordered: false }",
            "ListItem { item: 1, items: 2 }",
            "Cloth",
            "Close",
            "ListItem { item: 2, items: 2 }",
            "Brush",
            "Close",
            "Close",
            "Language(\"fr\")",
            "Merci bien.",
            "Close",
        ]]
    );
}

#[test]
fn a_table_gives_its_rows_and_cells() {
    let cell = |text: &str, start: u32| vec![paragraph(text, start)];
    let chapter = chapter(vec![RenderBlock::Table {
        rows: vec![
            vec![cell("Day", 0), cell("High", 4)],
            vec![cell("Monday", 9), cell("06:12", 16)],
        ],
        headers: vec![vec![true, true], vec![false, false]],
        style: ryn_api::TableStyle::default(),
    }]);
    let pages = parts(&chapter, 1000.0);
    assert_eq!(
        pages,
        vec![vec![
            "Table { rows: 2, columns: 2 }",
            "Row { row: 0 }",
            "Cell { row: 0, column: 0, header: true }",
            "Day",
            "Close",
            "Cell { row: 0, column: 1, header: true }",
            "High",
            "Close",
            "Close",
            "Row { row: 1 }",
            "Cell { row: 1, column: 0, header: false }",
            "Monday",
            "Close",
            "Cell { row: 1, column: 1, header: false }",
            "06:12",
            "Close",
            "Close",
            "Close",
        ]]
    );
}

#[test]
fn a_heading_split_over_two_pages_is_a_heading_on_each_page() {
    let chapter = chapter(vec![heading(
        "One two three four five six seven eight nine ten eleven twelve",
        0,
        2,
    )]);
    let pages = parts(&chapter, 30.0);
    assert!(pages.len() >= 2, "{pages:?}");
    for page in &pages {
        assert!(
            page[0].starts_with("Heading { level: 2, label: \""),
            "{page:?}"
        );
        assert_eq!(page.last().map(String::as_str), Some("Close"));
    }
    assert_eq!(
        pages[0][0],
        "Heading { level: 2, label: \"One two three four five six seven eight\" }"
    );
}

#[test]
fn the_name_of_a_heading_has_no_hyphen_of_the_layout() {
    let text = "The Reconstruction of a Well-known International Bridge";
    let chapter = chapter(vec![heading(text, 0, 1)]);
    let hyphenated = LayoutConfig {
        hyphenate: true,
        ..config(1000.0)
    };
    let layout = paginate(&chapter, &hyphenated, &FakeMeasure);
    let page = &layout.pages[0];
    assert!(
        page.lines.iter().any(|line| line.hyphen.is_some()),
        "precondition: a word breaks with a hyphen: {:?}",
        page.lines
    );
    let parts = page_parts(&chapter, page, Some("en"), &|_| true);
    assert_eq!(
        parts[0],
        PagePart::Open(PartRole::Heading {
            level: 1,
            label: text.to_owned(),
        })
    );
}

fn image_labels(chapter: &RenderChapter, height: f32) -> Vec<Vec<String>> {
    let mut pages = parts(chapter, height);
    for page in &mut pages {
        page.retain(|part| part.starts_with("Image"));
    }
    pages
}

#[test]
fn two_pictures_in_a_row_each_give_their_own_description() {
    let plates = |first: Option<&str>, second: Option<&str>| {
        chapter(vec![
            RenderBlock::Text(paragraph("Before", 0)),
            image(7, first),
            image(7, second),
            RenderBlock::Text(paragraph("After", 7)),
        ])
    };
    let map = "Image Some(\"A map\")";
    let lighthouse = "Image Some(\"A lighthouse\")";
    let both = plates(Some("A map"), Some("A lighthouse"));
    assert_eq!(image_labels(&both, 1000.0), [[map, lighthouse]]);
    let pages: Vec<Vec<String>> = image_labels(&both, 30.0)
        .into_iter()
        .filter(|page| !page.is_empty())
        .collect();
    assert_eq!(pages, [[map], [lighthouse]]);
    let after_ornament = plates(Some(""), Some("A lighthouse"));
    assert_eq!(image_labels(&after_ornament, 1000.0), [[lighthouse]]);
    let before_ornament = plates(Some("A map"), Some(""));
    assert_eq!(image_labels(&before_ornament, 1000.0), [[map]]);
    let after_undescribed = plates(None, Some("A lighthouse"));
    assert_eq!(
        image_labels(&after_undescribed, 1000.0),
        [["Image None", lighthouse]]
    );
}

#[test]
fn only_the_visible_lines_are_parts() {
    let chapter = chapter(vec![
        heading("Title", 0, 1),
        RenderBlock::Text(paragraph("Body", 6)),
    ]);
    let layout = paginate(&chapter, &config(1000.0), &FakeMeasure);
    let page = &layout.pages[0];
    let parts = page_parts(&chapter, page, Some("en"), &|i| i == 1);
    assert_eq!(parts, [PagePart::Line(1)]);
}

#[test]
fn a_chapter_in_another_language_than_the_book_is_a_passage_of_that_language() {
    let mut chapter = chapter(vec![RenderBlock::Text(paragraph("Bonjour", 0))]);
    chapter.lang = Some("fr".to_owned());
    let layout = paginate(&chapter, &config(1000.0), &FakeMeasure);
    let page = &layout.pages[0];
    assert_eq!(page_language(&chapter, Some("en")), Some("fr".to_owned()));
    assert_eq!(
        page_parts(&chapter, page, Some("en"), &|_| true),
        [PagePart::Line(0)]
    );
    chapter.lang = None;
    assert_eq!(page_language(&chapter, Some("en")), Some("en".to_owned()));
}

#[test]
fn a_formula_gives_its_description_else_the_words_and_the_parts_of_its_structure() {
    let mut chapter = chapter(vec![RenderBlock::Text(paragraph("Let x2 be y+1 or z.", 0))]);
    let fraction = "<math display=\"block\"><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow>\
                    <mn>2</mn></mfrac></math>";
    chapter.formulas = vec![
        Formula {
            start: 4,
            end: 6,
            mathml: "<math><msup><mi>x</mi><mn>2</mn></msup></math>".to_owned(),
            description: Some("x squared".to_owned()),
            block: true,
        },
        Formula {
            start: 10,
            end: 13,
            mathml: "<math><mi>y</mi><mo>+</mo><mn>1</mn></math>".to_owned(),
            description: None,
            block: false,
        },
        Formula {
            start: 14,
            end: 16,
            mathml: fraction.to_owned(),
            description: None,
            block: true,
        },
        Formula {
            start: 17,
            end: 18,
            description: None,
            ..Formula::default()
        },
    ];
    let layout = paginate(&chapter, &config(1000.0), &FakeMeasure);
    let spoken = spoken_formulas(&chapter, &layout.pages[0]);
    let words: Vec<(Range<u32>, &str)> = spoken
        .iter()
        .map(|f| (f.range.clone(), f.words.as_str()))
        .collect();
    assert_eq!(
        words,
        [
            (4..6, "x squared"),
            (10..13, "y plus 1"),
            (14..16, "the fraction a plus b, over 2, end fraction")
        ]
    );
    let parts = spoken[0].parts.as_ref().expect("the parts");
    assert_eq!(parts.words, "x squared");
    assert!(parts.children.is_empty(), "{:?}", parts.children);
    assert_eq!(spoken[1].parts, None);
    let parts = spoken[2].parts.as_ref().expect("the parts");
    let slots: Vec<(ryn_api::math::Role, &str, usize)> = parts
        .children
        .iter()
        .map(|p| (p.role, p.words.as_str(), p.children.len()))
        .collect();
    assert_eq!(
        slots,
        [
            (ryn_api::math::Role::Numerator, "a plus b", 0),
            (ryn_api::math::Role::Denominator, "2", 0)
        ]
    );
}

#[test]
fn the_block_around_an_offset_is_its_paragraph() {
    let chapter = chapter(vec![
        RenderBlock::Text(paragraph("First paragraph.", 0)),
        RenderBlock::Text(paragraph("Second paragraph here.", 17)),
    ]);
    assert_eq!(block_around(&chapter, 3), Some(0..16));
    assert_eq!(block_around(&chapter, 17), Some(17..39));
    assert_eq!(block_around(&chapter, 38), Some(17..39));
    assert_eq!(block_around(&chapter, 500), None);
}
