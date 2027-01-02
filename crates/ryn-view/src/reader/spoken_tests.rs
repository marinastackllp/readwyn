use ryn_api::{ImageBlock, RenderBlock, RenderChapter};

use super::*;
use crate::reader::layout::tests::{FakeMeasure, chapter, paragraph};
use crate::reader::layout::{LayoutConfig, paginate};

fn pages_of(blocks: Vec<RenderBlock>, length: u32) -> Vec<Arc<Page>> {
    let config = LayoutConfig {
        width: 100.0,
        height: 60.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: true,
        scroll: false,
    };
    let chapter = RenderChapter {
        length,
        ..chapter(blocks)
    };
    paginate(&chapter, &config, &FakeMeasure).pages
}

fn text(text: &str, start: u32) -> RenderBlock {
    RenderBlock::Text(paragraph(text, start))
}

fn empty_lines(count: usize, offset: u32) -> Vec<RenderBlock> {
    vec![text("\u{a0}", offset); count]
}

fn picture(offset: u32) -> RenderBlock {
    RenderBlock::Image(ImageBlock {
        path: "map.png".into(),
        width: Some(20),
        height: Some(10),
        offset,
        ..ImageBlock::default()
    })
}

fn nodes(pages: &[Arc<Page>]) -> Vec<(usize, PageNode)> {
    let of_page = |page| page_nodes(pages, page).into_iter().map(move |n| (page, n));
    (0..pages.len()).flat_map(of_page).collect()
}

fn point(pages: &[Arc<Page>], (page, node): (usize, PageNode)) -> ReadPoint {
    let (offset, kind) = match node {
        PageNode::Blank => {
            let line = blank_line(pages, page).expect("a blank page");
            (line.start, PointKind::Blank(line.number))
        }
        PageNode::Line(line) => (pages[page].lines[line].fragments[0].start, PointKind::Text),
        PageNode::Picture(number) => {
            let before = pages[..page].iter().map(|page| page.images.len());
            let offset = pages[page].images[number].offset;
            (offset, PointKind::Picture(before.sum::<usize>() + number))
        }
    };
    ReadPoint::new(0, offset, kind)
}

/// All of these nodes have the offset 0.
#[test]
fn the_line_of_a_blank_page_comes_before_its_pictures_and_has_a_place_of_its_own() {
    let blocks = [empty_lines(20, 0), vec![picture(0), picture(0)]].concat();
    let pages = pages_of(blocks, 1);
    let nodes = nodes(&pages);
    let last = pages.len() - 1;
    let on_last = [PageNode::Blank, PageNode::Picture(0), PageNode::Picture(1)];
    assert!(
        nodes.ends_with(&on_last.map(|node| (last, node))),
        "{nodes:?}"
    );
    assert!(last >= 2, "{nodes:?}");

    let places = nodes
        .iter()
        .map(|node| node_place(&pages, point(&pages, *node)));
    let places: Vec<_> = places.map(|place| place.expect("a place")).collect();
    assert!(places.is_sorted_by(|a, b| a < b), "{places:?}");
    for page in 0..=last {
        let line = blank_line(&pages, page).expect("a blank page");
        assert_eq!(blank_page(&pages, line), Some(page));
    }
}

#[test]
fn a_blank_page_that_a_new_layout_does_not_have_is_the_last_blank_page_of_its_offset() {
    let pages = pages_of([vec![text("word", 0)], empty_lines(20, 4)].concat(), 4);
    let last = pages.len() - 1;
    let gone = ReadPoint::new(0, 4, PointKind::Blank(40));
    assert_eq!(node_place(&pages, gone), Some((last, 0)));
}

#[test]
fn a_line_with_only_the_rest_of_a_word_is_no_node() {
    let pages = pages_of(vec![text("aaaa bbbb incongruities", 0), picture(23)], 24);
    assert!(pages[0].lines[0].hyphen.is_some());
    let first = PageNode::Line(0);
    assert_eq!(page_nodes(&pages, 0), [first, PageNode::Picture(0)]);
    assert_eq!(node_place(&pages, ReadPoint::text(0, 20)), Some((0, 0)));
}

#[test]
fn the_rest_of_a_word_on_the_next_page_has_the_place_of_the_line_before() {
    let mut blocks: Vec<_> = (0..3).map(|n| text("word", n * 4)).collect();
    blocks.push(text("aaaa bbbb incongruities", 12));
    let pages = pages_of(blocks, 35);
    let rest = pages[1].lines[0].fragments[0].start;
    assert!(pages[0].lines[3].hyphen.is_some());
    assert_eq!(page_nodes(&pages, 1), []);
    assert_eq!(node_place(&pages, ReadPoint::text(0, rest)), Some((0, 3)));
}
