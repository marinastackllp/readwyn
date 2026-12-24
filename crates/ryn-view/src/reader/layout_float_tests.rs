use super::tests::{FakeMeasure, paragraph};
use super::*;
use ryn_api::{BlockPlace, ImageBlock, Length};

const NEXT: u32 = 200;

fn config(width: f32) -> LayoutConfig {
    LayoutConfig {
        width,
        height: 400.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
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
