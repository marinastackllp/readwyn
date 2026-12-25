use super::*;
use crate::reader::click::ClickTarget;
use crate::reader::layout::tests::{FakeMeasure, paragraph, run};
use crate::reader::layout::{
    LayoutConfig, Page, link_at, link_reference_at, note_places, paginate,
};
use ryn_api::{ImageBlock, Inline, RenderBlock, RenderChapter, StyledRun, TextBlock};

fn config() -> LayoutConfig {
    LayoutConfig {
        width: 100.0,
        height: 1000.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
    }
}

fn target(chapter: u32, offset: u32, footnote: Option<&str>) -> LinkTarget {
    LinkTarget {
        chapter,
        offset,
        footnote: footnote.map(str::to_owned),
        web: None,
        ..LinkTarget::default()
    }
}

fn linked(text: &str, start: u32, link: LinkTarget) -> Inline {
    let Inline::Text(run) = run(text, start) else {
        unreachable!("`run` makes a text run");
    };
    Inline::Text(StyledRun {
        link: Some(link.into()),
        ..run
    })
}

fn page(inlines: Vec<Inline>) -> Page {
    let chapter = RenderChapter {
        length: 1000,
        blocks: vec![RenderBlock::Text(TextBlock {
            inlines,
            ..paragraph("", 0)
        })],
        ..RenderChapter::default()
    };
    let layout = paginate(&chapter, &config(), &FakeMeasure);
    layout.pages[0].as_ref().clone()
}

#[test]
fn a_page_gives_its_links_in_reading_order_with_their_text() {
    let page = page(vec![
        run("Go to ", 0),
        linked("the lamp", 6, target(1, 40, None)),
        run(" and back.", 14),
        linked("1", 24, target(0, 900, Some("A note."))),
    ]);
    let links = page_links(&page);
    let found: Vec<(&str, std::ops::Range<u32>, u32)> = links
        .iter()
        .map(|l| (l.text.as_str(), l.range.clone(), l.target.offset))
        .collect();
    assert_eq!(found, [("the lamp", 6..14, 40), ("1", 24..25, 900)]);
    assert_eq!(links[0].rects.len(), 1);
    assert_eq!(links[0].rects[0].x, 30.0);
    assert_eq!(links[0].rects[0].width, 40.0);
}

#[test]
fn a_link_split_over_two_lines_is_one_link_with_a_box_on_each_line() {
    let page = page(vec![
        run("Keeper to ", 0),
        linked("the night watch", 10, target(0, 500, None)),
        run(" again.", 25),
    ]);
    let links = page_links(&page);
    assert_eq!(links.len(), 1, "{links:?}");
    let link = &links[0];
    assert_eq!(link.text, "the night watch");
    assert_eq!(link.range, 10..25);
    assert_eq!(link.rects.len(), 2);
    assert!(link.rects[1].y > link.rects[0].y);
}

#[test]
fn two_links_side_by_side_stay_two_links() {
    let page = page(vec![
        linked("one", 0, target(1, 0, None)),
        run(" ", 3),
        linked("two", 4, target(2, 0, None)),
    ]);
    let texts: Vec<String> = page_links(&page).into_iter().map(|l| l.text).collect();
    assert_eq!(texts, ["one", "two"]);
}

#[test]
fn return_on_a_footnote_reference_opens_its_note_at_the_reference() {
    let page = page(vec![
        run("Every morning", 0),
        linked("1", 13, target(0, 900, Some("A note."))),
    ]);
    let links = page_links(&page);
    match ClickTarget::of_link(&links[0], (100.0, 50.0)) {
        ClickTarget::Footnote { link, label, at } => {
            assert_eq!(link.footnote.as_deref(), Some("A note."));
            assert_eq!(label, "1");
            assert_eq!((at.x, at.y), (100.0 + 65.0, 50.0 + links[0].rects[0].y));
        }
        other => panic!("{other:?}"),
    }
    let page = self::page(vec![linked("the lamp", 0, target(1, 40, None))]);
    assert_eq!(
        ClickTarget::of_link(&page_links(&page)[0], (0.0, 0.0)),
        ClickTarget::Link(target(1, 40, None))
    );
}

fn web(address: &str) -> LinkTarget {
    LinkTarget {
        web: Some(address.to_owned()),
        ..target(0, 0, None)
    }
}

#[test]
fn adjacent_web_links_merge_only_with_the_same_address() {
    let same = page(vec![
        linked("Moby", 0, web("https://example.org/moby")),
        linked(" Dick", 4, web("https://example.org/moby")),
    ]);
    let found: Vec<(String, std::ops::Range<u32>)> = page_links(&same)
        .into_iter()
        .map(|link| (link.text, link.range))
        .collect();
    assert_eq!(found, [("Moby Dick".to_owned(), 0..9)]);

    let other = page(vec![
        linked("Moby", 0, web("https://example.org/moby")),
        linked(" Dick", 4, web("https://example.org/dick")),
    ]);
    let found: Vec<(String, std::ops::Range<u32>, Option<String>)> = page_links(&other)
        .into_iter()
        .map(|link| (link.text, link.range, link.target.web))
        .collect();
    assert_eq!(
        found,
        [
            (
                "Moby".to_owned(),
                0..4,
                Some("https://example.org/moby".to_owned())
            ),
            (
                "Dick".to_owned(),
                5..9,
                Some("https://example.org/dick".to_owned())
            ),
        ]
    );
}

#[test]
fn a_picture_with_a_link_is_a_link_in_its_place_of_the_reading_order() {
    let picture = |alt: &str, link: Option<LinkTarget>| {
        RenderBlock::Image(ImageBlock {
            width: Some(40),
            height: Some(20),
            alt: Some(alt.to_owned()),
            offset: 7,
            link: link.map(Into::into),
            ..ImageBlock::default()
        })
    };
    let text = |inline: Inline| {
        RenderBlock::Text(TextBlock {
            inlines: vec![inline],
            ..paragraph("", 0)
        })
    };
    let note = target(0, 900, Some("A note."));
    let chapter = RenderChapter {
        length: 1000,
        blocks: vec![
            text(linked("before", 0, target(1, 0, None))),
            picture(" note ", Some(note.clone())),
            picture("plain", None),
            text(linked("after", 7, target(2, 0, None))),
            picture("map", Some(target(3, 0, None))),
        ],
        ..RenderChapter::default()
    };
    let layout = paginate(&chapter, &config(), &FakeMeasure);
    let page = layout.pages[0].as_ref();
    let links = page_links(page);
    let texts: Vec<&str> = links.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(texts, ["before", "note", "after", "map"]);
    let rect = page.images[0].rect;
    assert_eq!(links[1].rects, [rect]);
    assert_eq!(links[1].target, note);
    let pictures: Vec<Option<usize>> = links.iter().map(|l| l.picture).collect();
    assert_eq!(pictures, [None, Some(0), None, Some(2)]);

    let middle = |rect: Rect| (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    let (x, y) = middle(rect);
    assert_eq!(link_at(page, x, y), Some(&note));
    assert_eq!(
        link_reference_at(page, x, y),
        Some(("note".to_owned(), rect))
    );
    let (x, y) = middle(page.images[1].rect);
    assert_eq!(link_at(page, x, y), None);
    assert_eq!(link_reference_at(page, x, y), None);
    assert_eq!(note_places(&chapter), [900]);
}

#[test]
fn a_picture_that_the_page_makes_smaller_is_a_stop_that_opens_it() {
    let picture = |width: u32, alt: &str, offset: u32| {
        RenderBlock::Image(ImageBlock {
            width: Some(width),
            height: Some(width / 2),
            alt: Some(alt.to_owned()),
            offset,
            ..ImageBlock::default()
        })
    };
    let chapter = RenderChapter {
        length: 1000,
        blocks: vec![picture(4000, "A map", 0), picture(20, "A leaf", 1)],
        ..RenderChapter::default()
    };
    let layout = paginate(&chapter, &config(), &FakeMeasure);
    let links: Vec<PageLink> = layout.pages.iter().flat_map(|p| page_links(p)).collect();
    assert_eq!(links.len(), 1, "{links:?}");
    let large = links[0].large.as_ref().expect("a picture that opens");
    assert_eq!(links[0].text, "A map");
    assert_eq!(large.size, (4000.0, 2000.0));
    assert_eq!(links[0].picture, Some(0));
}
