use super::tests::{FakeMeasure, paragraph};
use super::*;
use ryn_api::{BlockPlace, ImageBlock, Length, TextAlignment};

const NEXT: u32 = 200;

fn config(width: f32) -> LayoutConfig {
    LayoutConfig {
        width,
        height: 400.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
    }
}

fn floating(text: &str, start: u32, side: BlockPlace, width: Length) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        float: Some(side),
        width: Some(width),
        ..paragraph(text, start)
    })
}

fn page_of(blocks: Vec<RenderBlock>, width: f32) -> Arc<Page> {
    let chapter = RenderChapter {
        blocks,
        length: 1000,
        ..RenderChapter::default()
    };
    paginate(&chapter, &config(width), &FakeMeasure).pages[0].clone()
}

fn rects(page: &Page, range: Range<u32>) -> Vec<Rect> {
    let rects = range_rects(page, range.clone(), &FakeMeasure);
    assert!(!rects.is_empty(), "no text of {range:?}");
    rects
}

fn bottom(rects: &[Rect]) -> f32 {
    rects.iter().map(|r| r.y + r.height).fold(0.0, f32::max)
}

fn assert_apart(page: &Page, blocks: &[Range<u32>]) {
    for (index, one) in blocks.iter().enumerate() {
        for other in &blocks[index + 1..] {
            for a in rects(page, one.clone()) {
                for b in rects(page, other.clone()) {
                    let apart = a.x + a.width <= b.x
                        || b.x + b.width <= a.x
                        || a.y + a.height <= b.y
                        || b.y + b.height <= a.y;
                    assert!(apart, "{one:?} at {a:?} and {other:?} at {b:?}");
                }
            }
        }
    }
}

#[test]
fn a_block_without_room_beside_a_float_starts_below_it() {
    let cases = [
        (BlockPlace::Start, Length::Percent(100.0), 0.0),
        (BlockPlace::End, Length::Percent(100.0), 0.0),
        (BlockPlace::Start, Length::Em(7.0), 3.0),
        (BlockPlace::End, Length::Em(7.0), 3.0),
    ];
    for (side, width, margin_left) in cases {
        let page = page_of(
            vec![
                floating(
                    "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj",
                    0,
                    side,
                    width,
                ),
                RenderBlock::Text(TextBlock {
                    margin_left,
                    ..paragraph("The next text goes on.", NEXT)
                }),
            ],
            100.0,
        );
        let next = rects(&page, NEXT..NEXT + 22);
        let float_end = bottom(&rects(&page, 0..49));
        assert!(float_end >= 45.0, "{float_end}");
        assert!(next[0].y >= float_end, "{side:?} {width:?}: {next:?}");
        assert_eq!(next[0].x, margin_left * 10.0);
        assert!(next[0].width > 40.0, "{next:?}");
    }
}

#[test]
fn two_floats_and_the_next_block_are_apart() {
    use BlockPlace::{End, Start};
    let em = Length::Em;
    for (one, two) in [
        ((Start, em(3.0)), (End, em(2.0))),
        ((End, em(3.0)), (Start, em(2.0))),
        ((Start, em(3.0)), (Start, em(3.0))),
        ((End, em(3.0)), (End, em(3.0))),
        ((Start, em(6.0)), (End, em(6.0))),
        ((Start, em(3.0)), (End, Length::Percent(100.0))),
    ] {
        let page = page_of(
            vec![
                floating("aaaa bbbb", 0, one.0, one.1),
                floating("cccc dddd eeee", 100, two.0, two.1),
                RenderBlock::Text(paragraph("The next text goes on.", NEXT)),
            ],
            100.0,
        );
        assert_apart(&page, &[0..9, 100..114, NEXT..NEXT + 22]);
    }
}

#[test]
fn a_left_and_a_right_float_that_fit_are_on_one_line() {
    let half = Length::Percent(50.0);
    let page = page_of(
        vec![
            floating("London", 0, BlockPlace::Start, half),
            floating("Folio", 100, BlockPlace::End, half),
        ],
        100.0,
    );
    let (london, folio) = (rects(&page, 0..6)[0], rects(&page, 100..105)[0]);
    assert_eq!((london.x, london.y), (0.0, 0.0));
    assert_eq!((folio.x, folio.y), (50.0, 0.0));
}

#[test]
fn a_long_text_after_a_left_and_a_right_float_is_below_both() {
    let page = |next: TextBlock| {
        page_of(
            vec![
                floating("London", 0, BlockPlace::Start, Length::Percent(40.0)),
                floating("Folio", 100, BlockPlace::End, Length::Percent(40.0)),
                RenderBlock::Text(next),
            ],
            300.0,
        )
    };
    let letter = page(paragraph(&"word ".repeat(30), NEXT));
    let body = rects(&letter, NEXT..NEXT + 149);
    assert!(body[0].y >= 15.0, "{body:?}");
    assert!(body[0].x == 0.0 && body[0].width > 200.0, "{body:?}");
    let header = page(TextBlock {
        align: TextAlignment::Center,
        ..paragraph("Title", NEXT)
    });
    let title = rects(&header, NEXT..NEXT + 5)[0];
    assert_eq!((title.x + title.width / 2.0, title.y), (150.0, 0.0));
}

#[test]
fn a_picture_or_a_rule_after_empty_lines_is_below_the_float() {
    let picture = RenderBlock::Image(ImageBlock {
        path: "map.png".into(),
        width: Some(80),
        height: Some(40),
        ..ImageBlock::default()
    });
    let rule = RenderBlock::Rule {
        offset: NEXT,
        width: None,
        space: None,
        before_notes: false,
    };
    for block in [picture, rule] {
        let page = page_of(
            vec![
                floating("aaaa bbbb cccc dddd", 0, BlockPlace::Start, Length::Em(3.0)),
                RenderBlock::Text(TextBlock {
                    lines_before: 1,
                    ..paragraph("", 100)
                }),
                block,
            ],
            100.0,
        );
        let top = page
            .images
            .iter()
            .map(|image| image.rect.y)
            .chain(page.rules.iter().map(|rule| rule.y))
            .next()
            .expect("a picture or a rule");
        let float_end = bottom(&rects(&page, 0..19));
        assert_eq!(float_end, 60.0);
        assert!(top >= float_end, "{top}");
    }
}
