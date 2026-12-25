use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

fn run(text: &str, start: u32, link: Option<LinkTarget>) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        style: RunStyle {
            scale: 1.0,
            ..RunStyle::default()
        },
        link: link.map(std::sync::Arc::new),
        ..Default::default()
    })
}

#[test]
fn go_to_the_note_puts_the_caret_on_the_first_character_of_the_printed_note() {
    let mut cx = TestAppContext::single();
    let mut chapter = chapter(PROSE, 40, vec![]);
    let prose = PROSE.chars().count() as u32;
    let aside = chapter.length;
    let note = "The Via Sistina runs from the top of the Spanish Steps in Rome.";
    let start = aside + 1;
    let link = LinkTarget {
        chapter: 0,
        offset: aside,
        footnote: Some(note.into()),
        web: None,
        ..LinkTarget::default()
    };
    if let RenderBlock::Text(block) = &mut chapter.blocks[0] {
        block.inlines.push(run("1", prose, Some(link)));
    }
    chapter.blocks.push(RenderBlock::Rule {
        offset: aside,
        width: None,
        space: None,
        before_notes: true,
    });
    chapter.blocks.push(RenderBlock::Text(TextBlock {
        scale: 0.78,
        margin_left: 1.4,
        marker: Some("1".into()),
        inlines: vec![run(note, start, None)],
        ..TextBlock::default()
    }));
    chapter.length = start + note.chars().count() as u32;
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = middlemarch();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    for _ in 0..20_000 {
        if read_reader(&view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            break;
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| {
        assert!(r.open_first_footnote(cx));
    });
    let go = bounds(vcx, "footnote-go");
    vcx.simulate_click(go.center(), gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(
        caret(&view, vcx),
        Some((0, start)),
        "the caret is on the note"
    );
    let (spread, per, page) = read_reader(&view, vcx, |r| {
        (
            r.model.place.spread.page,
            r.pages_per_spread(),
            r.layout(0).map(|l| l.page_for_offset(start)),
        )
    });
    assert!(
        page.is_some_and(|p| (spread..spread + per).contains(&p)),
        "the spread {spread} shows the page {page:?} of the note"
    );
}

#[test]
fn the_note_of_the_footnote_dialog_is_a_paragraph() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let note = "The tide tables came from the harbour office twice a year.";
    update_reader(&view, vcx, |r, _, cx| {
        r.popovers.footnote = Some(note.to_owned());
        cx.notify();
    });
    settle(vcx);
    assert_eq!(focused(vcx), Some((Role::Paragraph, note.to_owned())));
    let nodes = tree(vcx);
    assert!(
        !nodes.values().any(|n| n.role() == Role::DocFootnote),
        "no node of the role footnote"
    );
}

const NOTE: &str = "The Via Sistina runs from the top of the Spanish Steps in Rome.";

fn open_with_note(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext, u32) {
    let mut chapter = chapter(PROSE, 40, vec![]);
    let prose = PROSE.chars().count() as u32;
    let aside = chapter.length;
    let start = aside + 1;
    let link = LinkTarget {
        chapter: 0,
        offset: aside,
        footnote: Some(NOTE.into()),
        web: None,
        ..LinkTarget::default()
    };
    if let RenderBlock::Text(block) = &mut chapter.blocks[0] {
        block.inlines.push(run("1", prose, Some(link)));
    }
    chapter.blocks.push(RenderBlock::Rule {
        offset: aside,
        width: None,
        space: None,
        before_notes: true,
    });
    chapter.blocks.push(RenderBlock::Text(TextBlock {
        scale: 0.78,
        margin_left: 1.4,
        marker: Some("1".into()),
        inlines: vec![run(NOTE, start, None)],
        ..TextBlock::default()
    }));
    chapter.length = start + NOTE.chars().count() as u32;
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = middlemarch();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out_or_stop(&view, vcx);
    (view, vcx, start)
}

#[test]
fn the_printed_notes_start_with_a_rule_at_the_left_and_the_heading_notes() {
    let mut cx = TestAppContext::single();
    let (view, vcx, start) = open_with_note(&mut cx);
    let (rule, heading, note_top) = read_reader(&view, vcx, |r| {
        let layout = r.layout(0)?;
        let page = layout.pages.get(layout.page_for_offset(start))?;
        let heading = page
            .lines
            .iter()
            .find(|line| line.fragments.is_empty() && line.marker.is_some())?;
        let note = page
            .lines
            .iter()
            .find(|line| line.fragments.first().is_some_and(|f| f.start == start))?;
        Some((
            page.rules.first().copied()?,
            (heading.top, heading.marker.as_ref().map(|m| m.text.clone())),
            note.top,
        ))
    })
    .expect("the rule, the heading, and the note on the page of the note");
    assert_eq!(rule.x, 0.0, "the rule is at the left of the column");
    assert!(
        rule.width > 60.0 && rule.width < 200.0,
        "the short rule: {}",
        rule.width
    );
    assert_eq!(heading.1.as_deref(), Some("Notes"));
    assert!(rule.y < heading.0 && heading.0 < note_top);
}

#[test]
fn go_to_the_note_washes_the_note_until_a_click_on_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx, start) = open_with_note(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        assert!(r.open_first_footnote(cx));
    });
    let go = bounds(vcx, "footnote-go");
    vcx.simulate_click(go.center(), gpui::Modifiers::none());
    settle(vcx);
    let end = start + NOTE.chars().count() as u32;
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.note_wash.clone()),
        Some((0, start..end)),
        "the note has the wash"
    );
    let page = bounds(vcx, "reader-spread");
    vcx.simulate_click(page.center(), gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.note_wash.clone()),
        None
    );
}

#[test]
fn the_keys_of_the_page_do_not_act_behind_a_footnote() {
    let mut cx = TestAppContext::single();
    let (view, vcx, start) = open_with_note(&mut cx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    update_reader(&view, vcx, |r, _, cx| {
        assert!(r.open_first_footnote(cx));
    });
    assert!(tab_to(vcx, "Go to the note", 4), "{:?}", focused(vcx));
    for key in ["right", "pagedown", "shift-space"] {
        press(vcx, key);
        let (now, open) = read_reader(&view, vcx, |r| {
            (r.model.place.spread, r.popovers.footnote.is_some())
        });
        assert_eq!((now, open), (spread, true), "{key}");
    }
    press(vcx, "space");
    assert!(read_reader(&view, vcx, |r| r.popovers.footnote.is_none()));
    assert_eq!(
        caret(&view, vcx),
        Some((0, start)),
        "Space goes to the note"
    );
}

#[test]
fn a_swipe_that_turns_the_page_closes_the_footnote() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_with_note(&mut cx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    update_reader(&view, vcx, |r, _, cx| {
        assert!(r.open_first_footnote(cx));
    });
    swipe(vcx, -60.);
    let (now, open) = read_reader(&view, vcx, |r| {
        (r.model.place.spread, r.popovers.footnote.is_some())
    });
    assert_ne!(now, spread, "the swipe turns the page");
    assert!(!open);
}

#[test]
fn a_picture_with_a_link_is_clicked_focused_and_read_as_a_link() {
    let mut cx = TestAppContext::single();
    let mut chapter = chapter(PROSE, 4, vec![]);
    let after = PROSE.chars().count() as u32 + 1;
    let link = |footnote: Option<&str>| LinkTarget {
        footnote: footnote.map(str::to_owned),
        ..LinkTarget::default()
    };
    let picture = |alt: &str, link: LinkTarget| {
        RenderBlock::Image(ImageBlock {
            path: "mark.png".into(),
            width: Some(60),
            height: Some(40),
            alt: Some(alt.into()),
            offset: after,
            link: Some(link.into()),
            ..ImageBlock::default()
        })
    };
    chapter.blocks.splice(
        1..1,
        [picture("2", link(Some(NOTE))), picture("", link(None))],
    );
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out_or_stop(&view, vcx);
    let note = |vcx: &mut VisualTestContext| {
        read_reader(&view, vcx, |r| r.popovers.footnote.clone()).unwrap_or_default()
    };

    let at = read_reader(&view, vcx, |r| {
        let (left, top) = r.text_origin(1280., 0)?;
        let rect = r.layout(0)?.pages[0].images[0].rect;
        Some(gpui::point(
            gpui::px(left + rect.x + rect.width / 2.),
            gpui::px(top + rect.y + rect.height / 2.),
        ))
    })
    .expect("the picture is on the first page");
    vcx.simulate_click(at, gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(note(vcx), NOTE, "a click opens the note");
    press(vcx, "escape");
    settle(vcx);
    assert_eq!(note(vcx), "");

    assert!(tab_to_node(vcx, (Role::Link, "Note 2"), 80));
    let nodes = tree(vcx);
    let inside = |name: &str| {
        let link = nodes
            .values()
            .find(|n| n.role() == Role::Link && n.label() == Some(name))
            .unwrap_or_else(|| panic!("no link {name:?}"));
        link.children()
            .iter()
            .filter_map(|id| nodes.get(id))
            .map(|n| (n.role(), n.label().unwrap_or_default().to_owned()))
            .collect::<Vec<_>>()
    };
    assert_eq!(inside("Note 2"), [(Role::Image, "2".to_owned())]);
    let unnamed = "Image without a description";
    assert_eq!(inside(unnamed), [(Role::Image, unnamed.to_owned())]);
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(note(vcx), NOTE, "Return opens the note");
    press(vcx, "escape");
    settle(vcx);
    assert!(tab_to_node(vcx, (Role::Link, unnamed), 80));
}

#[test]
fn the_footnote_card_draws_the_formulas_of_the_note() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sums.epub");
    let sum = "<mfrac><mi>x</mi><mn>2</mn></mfrac><mo>+</mo>".repeat(40);
    let mut spec = ryn_fixtures::books::BookSpec::new("Sums", "A. Keeper");
    spec.blocks = vec![
        (
            0,
            0,
            "<p>See<a epub:type=\"noteref\" href=\"#n1\">1</a>.</p>".into(),
        ),
        (
            0,
            1,
            format!(
                "<aside epub:type=\"footnote\" id=\"n1\"><p>Because \
                 <math><msup><mi>x</mi><mn>2</mn></msup></math> is \
                 <math alttext=\"a long sum\">{sum}<mn>1</mn></math>.</p></aside>"
            ),
        ),
    ];
    std::fs::write(&path, ryn_fixtures::books::epub(&spec)).unwrap();
    let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images")).unwrap();
    let chapter = doc.chapter(0).unwrap();
    let mut cx = TestAppContext::single();
    let book = reader_book("Sums", &chapter, 1);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out_or_stop(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| assert!(r.open_first_footnote(cx)));
    settle(vcx);
    let words = "Because x squared is a long sum.";
    assert_eq!(focused(vcx), Some((Role::Paragraph, words.to_owned())));
    let drawn = vcx
        .debug_bounds("footnote-formulas")
        .expect("the card draws the formulas");
    let card = bounds(vcx, "footnote-card");
    assert!(drawn.left() >= card.left() && drawn.right() <= card.right());
    assert!(f(drawn.size.height) > 23., "{drawn:?}");
    let go = bounds(vcx, "footnote-go");
    assert!(drawn.bottom() <= go.top() && go.bottom() <= card.bottom());
}
