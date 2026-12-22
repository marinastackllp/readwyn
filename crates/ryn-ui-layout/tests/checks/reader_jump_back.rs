//! The way back after a jump from the contents panel (`ReaderBackAfterJump.dc.html`): a
//! chapter, a bookmark, and a highlight keep the place before the jump, as a search does.
//! The reading position goes with the page.

use std::sync::{Arc, Mutex};

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

/// Takes a row of the contents panel that is far from the first page, as a click does.
type Jump = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

/// The reading positions that the reader stored.
type Stored = Arc<Mutex<Vec<ReadingPosition>>>;

/// Middlemarch with a chapter, a bookmark, and a highlight that are far from its first page.
fn open_book(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext, Stored) {
    let fake = annotated_middlemarch(vec![anchored("far", 12000, 12040, HighlightColor::Pink)]);
    let stored = fake.positions.clone();
    let (view, vcx) = open_highlighted(cx, fake);
    update_reader(&view, vcx, |r, _, _| {
        r.model.doc.book.toc[1].offset = 12000;
        r.model.doc.book.bookmarks = vec![Bookmark {
            id: "far".into(),
            position: ReadingPosition {
                chapter: "c.xhtml".into(),
                offset: 12000,
            },
            title: Some("Chapter 1".into()),
            text: "Some discouragement".into(),
            created: Timestamp::now(),
        }];
    });
    (view, vcx, stored)
}

const JUMPS: [(&str, Jump); 3] = [
    ("a chapter", |view, vcx| {
        update_reader(view, vcx, |r, _, cx| r.open_entry(1, cx))
    }),
    ("a bookmark", |view, vcx| {
        update_reader(view, vcx, |r, _, cx| r.open_bookmark("far", cx))
    }),
    ("a highlight", |view, vcx| {
        // The tab loads the highlights as it opens.
        update_reader(view, vcx, |r, _, cx| r.toggle_highlights(cx));
        settle(vcx);
        update_reader(view, vcx, |r, _, cx| r.show_highlight(0, cx))
    }),
];

fn page(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> usize {
    read_reader(view, vcx, |r| r.model.place.spread.page)
}

/// The label of "Back to p. 1" in the footer, if it shows.
fn way_back(vcx: &mut VisualTestContext) -> Option<String> {
    tree(vcx)
        .values()
        .filter(|n| n.role() == Role::Button)
        .filter_map(|n| n.label())
        .find(|label| label.starts_with("Back to p. "))
        .map(str::to_owned)
}

#[test]
fn a_jump_from_the_contents_panel_offers_the_way_back_and_back_uses_it() {
    for (what, jump) in JUMPS {
        let mut cx = TestAppContext::single();
        let (view, vcx, _) = open_book(&mut cx);
        assert_eq!(way_back(vcx), None, "{what}");
        jump(&view, vcx);
        settle(vcx);
        assert!(page(&view, vcx) > 0, "{what}: the page moves");
        assert_eq!(way_back(vcx).as_deref(), Some("Back to p. 1"), "{what}");
        let key = ryn_ui::keys::label("⌘[");
        assert!(
            live_statuses(vcx)
                .contains(&format!("You were at p. 1. Press {key} to go back there.")),
            "{what}: {:?}",
            live_statuses(vcx)
        );
        press(vcx, &shortcut("cmd-["));
        assert!(
            view.read_with(vcx, |v, _| v.reader.is_some()),
            "{what}: Back keeps the book open"
        );
        assert_eq!(page(&view, vcx), 0, "{what}");
        assert_eq!(way_back(vcx), None, "{what}");
    }
}

/// A user who chooses a chapter reads on there: the book opens there the next time, also
/// without "Stay here". After a search, the position stays at the place before it.
#[test]
fn the_reading_position_goes_with_the_page_of_a_jump() {
    for (what, jump) in JUMPS {
        let mut cx = TestAppContext::single();
        let (view, vcx, positions) = open_book(&mut cx);
        jump(&view, vcx);
        settle(vcx);
        assert!(way_back(vcx).is_some(), "{what}");
        let stored = positions.lock().unwrap().last().map(|p| p.offset);
        let shown = read_reader(&view, vcx, |r| r.current_offset());
        assert!(shown.is_some_and(|offset| offset > 0), "{what}");
        assert_eq!(stored, shown, "{what}");
    }
}

/// A jump to the page that shows moves nothing: there is no way back to offer.
#[test]
fn a_jump_to_the_page_that_shows_offers_no_way_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_book(&mut cx);
    update_reader(&view, vcx, |r, _, cx| r.open_entry(0, cx));
    settle(vcx);
    assert_eq!(way_back(vcx), None);
}
