use crate::common;

use common::*;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::HighlightColor;
use ryn_ui::menus::CloseWindow;
use ryn_view::settings::state::Tab;

use crate::common::quit_over_other_views::{
    in_a_book, in_a_comic, in_the_3d_library, in_the_story,
};
use crate::quit_while_importing::alert_open;

fn close(vcx: &mut VisualTestContext) {
    vcx.update(|window, _| window.activate_window());
    vcx.run_until_parked();
    vcx.dispatch_action(CloseWindow);
    vcx.run_until_parked();
}

#[test]
fn close_closes_the_book_and_keeps_the_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_a_book(&mut cx);
    close(vcx);
    assert_eq!(vcx.windows().len(), 1, "the window stays open");
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()), "the book");
    assert!(!alert_open(&view, vcx), "nothing ends the import");
}

#[test]
fn close_by_its_key_stores_a_typed_note_before_it_closes_the_book() {
    let mut cx = TestAppContext::single();
    let fake = annotated_middlemarch(vec![anchored("left", 5, 19, HighlightColor::Yellow)]);
    let details = fake.details.clone();
    let (view, vcx) = open_short_highlighted(&mut cx, fake);
    vcx.update(|window, _| window.activate_window());
    update_reader(&view, vcx, |r, window, cx| {
        let highlight = r.model.pages.chapters[&0].highlights[0].clone();
        r.open_highlight(&highlight, cx);
        r.edit_note(window, cx);
        r.set_note_text("Read this again", cx);
    });
    press(vcx, &shortcut("cmd-w"));
    press(vcx, &shortcut("cmd-w"));
    let note = details.lock().unwrap()[0].annotations[0].note.clone();
    assert_eq!(note.as_deref(), Some("Read this again"));
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()), "the book");
    assert_eq!(vcx.windows().len(), 1, "the window stays open");
}

#[test]
fn close_closes_the_comic_and_keeps_the_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_a_comic(&mut cx);
    close(vcx);
    assert_eq!(vcx.windows().len(), 1, "the window stays open");
    assert!(view.read_with(vcx, |v, _| v.comic.is_none()), "the comic");
    assert!(!alert_open(&view, vcx), "nothing ends the import");
}

#[test]
fn close_over_the_question_of_a_quit_keeps_the_book_and_the_question() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_a_book(&mut cx);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    assert!(alert_open(&view, vcx), "the question");
    close(vcx);
    assert!(alert_open(&view, vcx), "the question stays");
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()), "the book");
}

#[test]
fn close_over_the_slides_of_the_introduction_keeps_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_a_book(&mut cx);
    vcx.cx.update(ryn_ui::intro::show_in_library_window);
    settle(vcx);
    close(vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()), "the book");
    assert!(view.read_with(vcx, |v, _| v.intro.is_some()), "the slides");
}

#[test]
fn close_asks_over_the_3d_library_while_an_import_runs() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_the_3d_library(&mut cx);
    close(vcx);
    assert!(alert_open(&view, vcx), "the close did not ask");
}

#[test]
fn close_asks_over_the_story_while_an_import_runs() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_the_story(&mut cx);
    close(vcx);
    assert!(alert_open(&view, vcx), "the close did not ask");
}

#[test]
fn close_closes_the_window_over_the_story() {
    let mut cx = TestAppContext::single();
    let mut fake = victorian_shelf();
    fake.review = Some(herbert_review());
    let (view, vcx) = open_with(&mut cx, fake);
    vcx.executor().set_block_on_ticks(1000..=1000);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    assert!(view.read_with(vcx, |v, _| v.state.stats.story.is_some()));
    close(vcx);
    assert!(vcx.windows().is_empty(), "the window closes");
}

#[test]
fn close_of_the_menu_closes_settings() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, victorian_shelf(), Tab::Reading);
    close(vcx);
    assert!(vcx.windows().is_empty(), "Settings closes");
}
