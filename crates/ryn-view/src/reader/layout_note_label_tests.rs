use super::tests::{FakeMeasure, paragraph, run};
use super::*;
use ryn_api::LinkTarget;

fn chapter(blocks: Vec<RenderBlock>) -> RenderChapter {
    RenderChapter {
        index: 0,
        path: "c.xhtml".into(),
        blocks,
        length: 1000,
        ..Default::default()
    }
}

fn notes_chapter() -> RenderChapter {
    let mut reference = paragraph("The keeper checked them every morning.", 0);
    if let Inline::Text(mut note) = run("1", 38) {
        note.link = Some(std::sync::Arc::new(LinkTarget {
            chapter: 0,
            offset: 40,
            footnote: Some("The tide tables.".into()),
            ..LinkTarget::default()
        }));
        reference.inlines.push(Inline::Text(note));
    }
    chapter(vec![
        RenderBlock::Text(reference),
        RenderBlock::Rule {
            offset: 40,
            width: None,
            space: None,
            before_notes: true,
        },
        RenderBlock::Text(TextBlock {
            marker: Some("1".into()),
            margin_left: 1.4,
            scale: 14.5 / 19.0,
            ..paragraph("The tide tables.", 42)
        }),
        RenderBlock::Text(TextBlock {
            marker: Some("1.".into()),
            margin_left: 1.4,
            role: ryn_api::BlockRole::ListItem,
            ..paragraph("A list item.", 60)
        }),
    ])
}

#[test]
fn a_rule_of_the_book_before_the_target_of_a_short_link_stays_a_rule() {
    let mut chapter = notes_chapter();
    let heading = RenderBlock::Text(TextBlock {
        role: ryn_api::BlockRole::Heading(2),
        ..paragraph("2", 40)
    });
    chapter.blocks.splice(2.., [heading]);
    let RenderBlock::Rule { before_notes, .. } = &mut chapter.blocks[1] else {
        panic!("a rule");
    };
    *before_notes = false;
    let config = LayoutConfig {
        width: 400.0,
        height: 2000.0,
        font_size: 19.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
    };
    let layout = paginate(&chapter, &config, &FakeMeasure);
    let page = &layout.pages[0];
    let markers: Vec<&Marker> = page.lines.iter().flat_map(|l| &l.marker).collect();
    assert!(markers.is_empty(), "{markers:?}");
    let rules: Vec<(f32, f32)> = page.rules.iter().map(|r| (r.x, r.width)).collect();
    assert_eq!(rules, [(120.0, 160.0)], "in the middle of the column");
}

fn marker_of(page: &Page, start: u32) -> Marker {
    page.lines
        .iter()
        .find(|line| line.fragments.first().is_some_and(|f| f.start == start))
        .and_then(|line| line.marker.clone())
        .expect("a line with a marker")
}

#[test]
fn the_label_of_a_printed_note_is_a_note_label_at_the_left_of_its_room() {
    let config = LayoutConfig {
        width: 400.0,
        height: 2000.0,
        font_size: 19.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
    };
    let layout = paginate(&notes_chapter(), &config, &FakeMeasure);
    let page = &layout.pages[0];
    let label = marker_of(page, 42);
    assert_eq!(label.text, "1");
    assert!(label.note, "the label of a printed note");
    assert_eq!(label.x, 0.0, "at the left of the column");
    assert!(
        (label.size - 12.0).abs() < 0.01,
        "12 px of the board: {}",
        label.size
    );
    let item = marker_of(page, 60);
    assert!(!item.note, "a list marker");
    assert!((item.size - 19.0).abs() < 0.01);
}

#[test]
fn the_label_of_a_printed_note_scales_with_the_text() {
    let config = LayoutConfig {
        width: 400.0,
        height: 2000.0,
        font_size: 38.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
    };
    let layout = paginate(&notes_chapter(), &config, &FakeMeasure);
    let label = marker_of(&layout.pages[0], 42);
    assert!(label.note);
    assert!((label.size - 24.0).abs() < 0.01, "{}", label.size);
}

#[test]
fn a_printed_note_has_the_size_and_the_line_of_the_board() {
    let config = LayoutConfig {
        width: 80.0,
        height: 2000.0,
        font_size: 19.0,
        line_spacing: 31.0 / 19.0,
        hyphenate: false,
        scroll: false,
    };
    let mut chapter = notes_chapter();
    chapter.blocks.insert(
        3,
        RenderBlock::Text(TextBlock {
            margin_left: 1.4,
            scale: 14.5 / 19.0,
            ..paragraph("Low.", 58)
        }),
    );
    let layout = paginate(&chapter, &config, &FakeMeasure);
    let heights = |from: u32, to: u32| -> Vec<f32> {
        layout.pages[0]
            .lines
            .iter()
            .filter(|l| {
                l.fragments
                    .first()
                    .is_some_and(|f| (from..to).contains(&f.start))
            })
            .map(|l| l.height)
            .collect()
    };
    let note = heights(42, 60);
    assert!(note.len() > 1, "{note:?}");
    assert!(note.iter().all(|h| (h - 23.0).abs() < 0.01), "{note:?}");
    for text in [heights(0, 38), heights(60, 80)] {
        assert!(text.iter().all(|h| (h - 31.0).abs() < 0.01), "{text:?}");
    }
}

#[test]
fn a_heading_has_closer_lines_than_the_text() {
    let heading = |level: u8, scale: f32| {
        chapter(vec![RenderBlock::Text(TextBlock {
            role: ryn_api::BlockRole::Heading(level),
            scale,
            ..paragraph("Chapter XX", 0)
        })])
    };
    let line = |chapter: &RenderChapter, line_spacing: f32| {
        let config = LayoutConfig {
            width: 400.0,
            height: 2000.0,
            font_size: 19.0,
            line_spacing,
            hyphenate: false,
            scroll: false,
        };
        paginate(chapter, &config, &FakeMeasure).pages[0].lines[0].height
    };
    let title = heading(2, 24.0 / 19.0);
    let normal = 31.0 / 19.0;
    assert!((line(&title, normal) - 32.0).abs() < 0.01);
    assert!(line(&title, 1.9) > line(&title, normal));
    assert!(
        (line(&title, 1.4) - 24.0 * 1.2).abs() < 0.01,
        "never closer"
    );
    assert!((line(&heading(4, 1.0), normal) - 31.0).abs() < 0.01);
}
