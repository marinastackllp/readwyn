use crate::book::LONG_TEXT;
use crate::common;
use crate::library_book_menu::{goodreads, reading_on_goodreads};

use common::*;
use gpui::accesskit::Role;
use gpui::{ClipboardEntry, Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::state::{BookTab, Screen};

fn middlemarch() -> BookDetail {
    detail(row(1, "Middlemarch", &["George Eliot"]))
}

fn press_item(vcx: &mut VisualTestContext, start: &str) {
    let nodes = tree(vcx);
    let item = [Role::MenuItem, Role::MenuItemCheckBox, Role::MenuItemRadio]
        .into_iter()
        .find_map(|role| find_with_id(&nodes, role, start));
    let (id, _) = item.unwrap_or_else(|| panic!("no item {start}"));
    a11y_press(vcx, id);
}

/// "More" is also the start of "More actions".
fn press_named(vcx: &mut VisualTestContext, wanted: &str) {
    let nodes = tree(vcx);
    let mut buttons = nodes.iter().filter(|(_, n)| n.role() == Role::Button);
    let button = buttons.find(|(_, n)| name(&nodes, n) == wanted);
    let id = *button.unwrap_or_else(|| panic!("no button {wanted}")).0;
    a11y_press(vcx, id);
}

fn rating(vcx: &mut VisualTestContext) -> Option<f64> {
    labeled(&tree(vcx), Role::Slider, "Your rating").and_then(|slider| slider.numeric_value())
}

#[test]
fn a_click_on_a_star_and_the_keys_of_the_slider_set_the_rating() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page_on(&mut cx, Fake::new(vec![middlemarch()]), BookTab::Review);
    click_on(vcx, "review-star-part-14");
    assert_eq!(
        rating(vcx),
        Some(3.5),
        "the second quarter of the fourth star"
    );
    assert!(press_to(vcx, "tab", 40, Role::Slider, "Your rating"));
    for (key, stars) in [
        ("right", 3.75),
        ("up", 4.),
        ("left", 3.75),
        ("down", 3.5),
        ("end", 5.),
        ("right", 5.),
        ("home", 0.),
        ("left", 0.),
    ] {
        press(vcx, key);
        assert_eq!(rating(vcx), Some(stars), "the key {key}");
    }
}

#[test]
fn each_button_of_the_head_of_a_page_does_its_action() {
    let chapter = chapter(PROSE, 10, vec![]);
    let reader = reader_book("Middlemarch", &chapter, 3);
    let mut fake = Fake::new(vec![middlemarch()]);
    fake.reader = Some((reader, chapter));
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, fake);
    for (button, menu) in [
        ("Status: Reading", Menu::Status),
        ("More actions", Menu::More),
        ("Add to shelf", Menu::Shelves),
    ] {
        press_button(vcx, button);
        let open = view.read_with(vcx, |v, _| v.desk.menu);
        assert_eq!(open, Some(menu), "{button}");
        press(vcx, "escape");
    }
    press_button(vcx, "Edit details");
    assert!(view.read_with(vcx, |v, _| v.edit_open()), "Edit details");
    press(vcx, "escape");
    press_button(vcx, "Continue reading Middlemarch");
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()), "Read");
}

fn choose_in_more(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, item: &str) {
    update(view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    press_item(vcx, item);
    let menu = view.read_with(vcx, |v, _| v.desk.menu);
    assert_eq!(menu, None, "{item} closes the menu");
}

fn page_with_a_review(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut book = middlemarch();
    book.review = Some("A calm book.".into());
    let fake = Fake::new(vec![book, detail(row(2, "Persuasion", &["Jane Austen"]))]);
    open_page(cx, fake)
}

#[test]
fn highlights_and_merge_of_more_actions_do_their_actions() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = page_with_a_review(&mut cx);
    choose_in_more(&view, vcx, "Highlights");
    let tab = view.read_with(vcx, |v, _| v.state.book.book_tab);
    assert_eq!(tab, BookTab::Highlights);
    choose_in_more(&view, vcx, "Merge with other books");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Library);
        assert!(v.selection().len() == 1 && v.selection().contains(BookId(1)));
    });
}

fn the_item_opens_the_dialog(item: &str, dialog: &str) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = page_with_a_review(&mut cx);
    choose_in_more(&view, vcx, item);
    let dialogs = names_of_role(vcx, Role::Dialog);
    assert!(dialogs.iter().any(|d| d.starts_with(dialog)), "{dialogs:?}");
    for _ in 0..dialogs.len() {
        press(vcx, "escape");
    }
    assert_eq!(names_of_role(vcx, Role::Dialog), [""; 0]);
}

#[test]
fn share_review_of_more_actions_opens_its_sheet() {
    the_item_opens_the_dialog("Share review", "Share your review");
}

#[test]
fn edit_details_of_more_actions_opens_its_sheet() {
    the_item_opens_the_dialog("Edit details", "Edit details");
}

#[test]
fn fetch_details_of_more_actions_opens_its_sheet() {
    the_item_opens_the_dialog("Fetch details", "Edit details");
}

#[test]
fn cancel_closes_each_alert_of_more_actions_and_send_sends_the_progress() {
    let mut fake = reading_on_goodreads();
    fake.services = vec![goodreads()];
    let stored = fake.stored_changes.clone();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.state.sync.services = vec![goodreads()];
        cx.notify();
    });
    let ask = |vcx: &mut VisualTestContext, item: &str| {
        update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
        press_item(vcx, item);
        assert_eq!(names_of_role(vcx, Role::Dialog).len(), 1, "{item} asks");
    };
    for item in ["Remove from library", "Send progress to Goodreads"] {
        ask(vcx, item);
        press_button(vcx, "Cancel");
        assert_eq!(names_of_role(vcx, Role::Dialog), [""; 0], "Cancel: {item}");
    }
    assert_eq!(*stored.lock().unwrap(), [""; 0]);
    ask(vcx, "Send progress to Goodreads");
    press_button(vcx, "Send");
    assert_eq!(names_of_role(vcx, Role::Dialog), [""; 0]);
    assert_eq!(*stored.lock().unwrap(), ["progress of 1 to goodreads"]);
}

#[test]
fn each_button_of_the_details_tab_does_its_action() {
    let mut cx = TestAppContext::single();
    let book = long_detail(row(1, "Middlemarch", &["George Eliot"]));
    let (view, vcx) = open_page_on(&mut cx, Fake::new(vec![book]), BookTab::Details);
    press_button(vcx, "Copy Web address");
    assert_eq!(
        copied(vcx),
        "urn:uuid:2f6c9a3e-1b2c-4d5e-8f9a-0b1c2d3e4f5a-and-a-long-tail"
    );
    press_button(vcx, "Open in Goodreads");
    let url = vcx.opened_url().expect("the page of the book on Goodreads");
    assert!(
        url.contains("goodreads.com") && url.contains("19089"),
        "{url}"
    );
    press_button(vcx, "Fetch details");
    assert!(
        view.read_with(vcx, |v, _| v.edit_open()),
        "Fetch opens the sheet"
    );
}

pub fn copied(vcx: &mut VisualTestContext) -> String {
    let item = vcx.read_from_clipboard().expect("a text in the clipboard");
    item.text().expect("a text in the clipboard")
}

fn open_two_highlights(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut fake = highlights_fake();
    let mut book = fake.details.lock().unwrap().remove(0);
    book.row.id = BookId(1);
    book.annotations[0].context = Some(AnnotationContext {
        before: "She put down her pen. ".into(),
        after: " Nobody had written in it.".into(),
        notes: Vec::new(),
    });
    fake = Fake::new(vec![book]);
    open_page_on(cx, fake, BookTab::Highlights)
}

#[test]
fn a_colour_of_the_highlights_tab_shows_only_its_highlights() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_two_highlights(&mut cx);
    for (chip, shown) in [
        ("Green", &["Gulls"][..]),
        ("Yellow", &["The log book"]),
        ("All", &["Gulls", "The log book"]),
    ] {
        press_button(vcx, chip);
        let rows = names_of_role(vcx, Role::ListItem);
        for start in ["Gulls", "The log book"] {
            assert_eq!(
                rows.iter().any(|row| row.starts_with(start)),
                shown.contains(&start),
                "{chip}: {rows:?}"
            );
        }
    }
}

#[test]
fn copy_and_show_context_of_the_highlights_tab_act_on_their_highlight() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_two_highlights(&mut cx);
    press_button(vcx, "Copy: “Gulls");
    let one = copied(vcx);
    assert!(
        one.contains("Gulls settled") && !one.contains("log book"),
        "{one}"
    );
    press_button(vcx, "Copy all");
    let all = copied(vcx);
    assert!(
        all.contains("Gulls settled") && all.contains("log book"),
        "{all}"
    );
    assert!(!shows_words(vcx, "She put down her pen."));
    press_button(vcx, "Show context: “The log book");
    assert!(
        shows_words(vcx, "She put down her pen."),
        "the text before the highlight"
    );
}

#[test]
fn copy_image_of_a_shared_review_puts_a_picture_in_the_clipboard() {
    let mut book = middlemarch();
    book.review = Some("A calm book.".into());
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page_on(&mut cx, Fake::new(vec![book]), BookTab::Review);
    click_on(vcx, "book-review-share");
    press_button(vcx, "Copy image");
    let item = vcx
        .read_from_clipboard()
        .expect("a picture in the clipboard");
    let pictures = item.entries().iter();
    assert!(
        pictures
            .into_iter()
            .any(|e| matches!(e, ClipboardEntry::Image(_)))
    );
}

#[test]
fn more_and_less_of_a_long_description_show_and_hide_its_end() {
    let mut book = middlemarch();
    book.description = Some(LONG_TEXT.repeat(6));
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, Fake::new(vec![book]));
    let short = bounds(vcx, "book-overview").size.height;
    press_named(vcx, "More");
    let long = bounds(vcx, "book-overview").size.height;
    assert!(long > short, "More: {short:?}, {long:?}");
    press_named(vcx, "Less");
    assert_eq!(bounds(vcx, "book-overview").size.height, short, "Less");
}
