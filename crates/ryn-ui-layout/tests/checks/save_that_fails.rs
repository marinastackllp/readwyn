use crate::common;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::{
    Context, Entity, Focusable, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent,
    PlatformInput, TestAppContext, VisualTestContext, Window,
};
use ryn_api::*;
use ryn_ui::LibraryWindow;

fn full_disk(
    cx: &mut TestAppContext,
    mut fake: Fake,
) -> (
    Entity<LibraryWindow>,
    &mut VisualTestContext,
    Arc<Mutex<bool>>,
) {
    fake.saves_fail = Arc::new(Mutex::new(true));
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 880.);
    (view, vcx, fails)
}

fn says_the_error(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, not_done: &str) {
    says(view, vcx, &format!("{not_done} The disk is full."));
}

fn says_not_saved(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    says(view, vcx, "The details were not saved. The disk is full.");
}

fn says(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, message: &str) {
    view.read_with(vcx, |v, _| {
        let notices = &v.state.notices;
        assert_eq!(notices.message.as_deref(), Some(message));
        assert!(notices.is_error);
        assert_eq!(notices.pending, 0, "no call runs");
    });
}

fn type_a_description(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(view, vcx, |v, window, cx| v.open_edit(window, cx));
    describe(view, vcx, "A long text.");
}

fn describe(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, text: &str) {
    update(view, vcx, |v, _, cx| {
        v.edit_form_mut()
            .expect("the sheet is open")
            .values
            .description = text.into();
        v.edit_changed(cx);
    });
}

fn description(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| {
        v.edit_form().map(|form| form.values.description.clone())
    })
}

#[test]
fn edit_details_keeps_its_input_until_the_save_works() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let edits = fake.edits.clone();
    let (view, vcx, fails) = full_disk(&mut cx, fake);
    type_a_description(&view, vcx);
    update(&view, vcx, |v, window, cx| v.save_edit(window, cx));
    says_not_saved(&view, vcx);
    assert_eq!(
        description(&view, vcx).as_deref(),
        Some("A long text."),
        "the sheet keeps the text of the user"
    );

    *fails.lock().unwrap() = false;
    update(&view, vcx, |v, window, cx| v.save_edit(window, cx));
    assert_eq!(description(&view, vcx), None, "the sheet closed");
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].1.description, Some(Some("A long text.".into())));
}

#[test]
fn a_sheet_whose_save_runs_takes_no_second_save_and_no_cancel() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let edits = fake.edits.clone();
    let (view, vcx, fails) = full_disk(&mut cx, fake);
    *fails.lock().unwrap() = false;
    type_a_description(&view, vcx);
    update(&view, vcx, |v, window, cx| {
        v.save_edit(window, cx);
        v.save_edit(window, cx);
        v.cancel_edit(window, cx);
        assert!(!v.discard_open());
    });
    assert_eq!(edits.lock().unwrap().len(), 1);
    assert_eq!(description(&view, vcx), None, "the sheet closed");
}

fn act_while_it_saves(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    save: fn(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>),
    keys: &[&str],
    clicks: &[&'static str],
) {
    let places: Vec<_> = clicks.iter().map(|c| bounds(vcx, c).center()).collect();
    vcx.update(|window, cx| {
        view.update(cx, |v, cx| save(v, window, cx));
        for key in keys {
            window.dispatch_keystroke(Keystroke::parse(key).expect("a key"), cx);
        }
        for position in places {
            let (button, modifiers, click_count) = (MouseButton::Left, Modifiers::none(), 1);
            let down = MouseDownEvent {
                button,
                position,
                modifiers,
                click_count,
                first_mouse: false,
            };
            window.dispatch_event(PlatformInput::MouseDown(down), cx);
            let up = MouseUpEvent {
                button,
                position,
                modifiers,
                click_count,
            };
            window.dispatch_event(PlatformInput::MouseUp(up), cx);
        }
    });
    settle(vcx);
}

fn focus_field(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, name: &str) {
    update(view, vcx, |v, window, cx| {
        let input = v.edit_input(name).expect("the field");
        window.focus(&Focusable::focus_handle(input.read(cx), cx));
    });
}

fn type_a_title(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(view, vcx, |v, window, cx| v.open_edit(window, cx));
    focus_field(view, vcx, "title");
    type_text(vcx, "New");
    settle(vcx);
}

#[test]
fn the_fields_keep_what_the_save_sends_while_it_runs() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let edits = fake.edits.clone();
    let (view, vcx, fails) = full_disk(&mut cx, fake);
    type_a_title(&view, vcx);
    let sent = view.read_with(vcx, |v, _| v.edit_form().cloned());
    let title = sent.as_ref().expect("the sheet").values.title.clone();
    assert!(title.ends_with("New"), "{title}");

    let undo = "edit-undo Title";
    let back = ["backspace", "backspace", "backspace"];
    act_while_it_saves(&view, vcx, LibraryWindow::save_edit, &back, &[undo]);
    says_not_saved(&view, vcx);
    view.read_with(vcx, |v, cx| {
        assert_eq!(v.edit_form(), sent.as_ref());
        let field = v.edit_input("title").expect("the field");
        assert_eq!(field.read(cx).text(), title, "the field shows the title");
    });

    *fails.lock().unwrap() = false;
    act_while_it_saves(&view, vcx, LibraryWindow::save_edit, &back, &[undo]);
    assert!(!view.read_with(vcx, |v, _| v.edit_open()), "it closed");
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].1.title.as_deref(), Some(title.as_str()));

    drop(edits);
    *fails.lock().unwrap() = true;
    type_a_title(&view, vcx);
    update(&view, vcx, |v, window, cx| v.save_edit(window, cx));
    vcx.simulate_input("er");
    settle(vcx);
    let title = view.read_with(vcx, |v, _| v.edit_form().map(|f| f.values.title.clone()));
    assert!(title.is_some_and(|title| title.ends_with("Newer")));
}

#[test]
fn a_field_of_names_takes_no_name_while_a_save_runs() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _fails) = full_disk(&mut cx, Fake::new(numbered_books(4)));
    type_a_title(&view, vcx);
    focus_field(&view, vcx, "tags");
    let sent = view.read_with(vcx, |v, _| v.edit_form().cloned());
    act_while_it_saves(&view, vcx, LibraryWindow::save_edit, &["a", "b"], &[]);
    says_not_saved(&view, vcx);
    view.read_with(vcx, |v, cx| {
        assert_eq!(v.edit_form(), sent.as_ref());
        let field = v.edit_input("tags").expect("the field");
        assert_eq!(field.read(cx).text(), "");
    });
}

#[test]
fn a_sheet_whose_save_runs_takes_no_new_cover() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _fails) = full_disk(&mut cx, Fake::new(numbered_books(4)));
    type_a_title(&view, vcx);
    update(&view, vcx, |v, window, cx| {
        v.save_edit(window, cx);
        v.set_cover(None, None, cx);
    });
    says_not_saved(&view, vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.edit_form().expect("the sheet").cover, None);
    });
}

#[test]
fn the_sheet_of_many_books_takes_no_input_while_its_save_runs() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let (view, vcx, _fails) = full_disk(&mut cx, fake);
    update(&view, vcx, |v, window, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        v.open_edit_many(window, cx);
    });
    let click = |vcx: &mut VisualTestContext, element: &'static str| {
        let at = bounds(vcx, element).center();
        vcx.simulate_click(at, Modifiers::none());
        settle(vcx);
    };
    click(vcx, "many-well Tags");
    type_text(vcx, "Tea");
    settle(vcx);
    press(vcx, "enter");
    let form = |vcx: &mut VisualTestContext| view.read_with(vcx, |v, _| v.many_form().cloned());
    let sent = form(vcx);
    let tags = |form: &Option<ryn_view::many::ManyForm>| {
        form.as_ref()
            .and_then(|form| form.tags.names.last().cloned())
    };
    assert_eq!(tags(&sent).as_deref(), Some("Tea"));

    let clicks = ["many-undo Tags", "many-number-in-order"];
    act_while_it_saves(&view, vcx, LibraryWindow::save_many, &["a", "b"], &clicks);
    says_not_saved(&view, vcx);
    assert_eq!(form(vcx), sent);
    update(&view, vcx, |v, window, cx| v.save_many(window, cx));
    assert_eq!(form(vcx), sent);
}

#[test]
fn the_sheet_of_many_books_keeps_its_input_until_the_save_works() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let edits = fake.book_edits.clone();
    let (view, vcx, fails) = full_disk(&mut cx, fake);
    update(&view, vcx, |v, window, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        v.open_edit_many(window, cx);
    });
    let publisher = |view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| {
            v.many_form()
                .map(|form| form.text(ryn_view::many::ManyText::Publisher).to_owned())
        })
    };
    update(&view, vcx, |v, _, cx| {
        let form = v.many_form_mut().expect("the sheet is open");
        form.set_text(ryn_view::many::ManyText::Publisher, "Penguin".into());
        v.many_changed(cx);
    });
    update(&view, vcx, |v, window, cx| v.save_many(window, cx));
    says_not_saved(&view, vcx);
    assert_eq!(publisher(&view, vcx).as_deref(), Some("Penguin"));

    *fails.lock().unwrap() = false;
    update(&view, vcx, |v, window, cx| {
        v.save_many(window, cx);
        v.save_many(window, cx);
        v.cancel_many(window, cx);
    });
    assert_eq!(publisher(&view, vcx), None, "the sheet closed");
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].1.publisher, Some(Some("Penguin".into())));
}

#[test]
fn the_merge_sheet_shows_again_with_its_input_if_the_merge_fails() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _fails) = full_disk(&mut cx, Fake::new(numbered_books(4)));
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        v.open_merge(cx);
    });
    let mut form = view
        .read_with(vcx, |v, _| v.merge_form().cloned())
        .expect("the sheet is open");
    form.title = "The two novels".into();
    update(&view, vcx, |v, _, cx| v.open_merge_with(form, cx));
    update(&view, vcx, |v, _, cx| {
        v.merge_now(cx);
        assert!(v.merge_form().is_none(), "the merge runs");
    });
    says_the_error(&view, vcx, "The books were not merged.");
    view.read_with(vcx, |v, _| {
        let form = v.merge_form().expect("the sheet shows again");
        assert_eq!(form.title, "The two novels");
    });
}

#[test]
fn the_split_sheet_shows_again_with_its_input_if_the_split_fails() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(2));
    let entry = |label: &str, words_before| SplitEntry {
        label: label.into(),
        depth: 0,
        words_before,
        splittable: true,
        front_page: false,
    };
    fake.outline = Some(SplitOutline {
        entries: vec![entry("Book One", 0), entry("Book Two", 25_000)],
        words: 50_000,
        words_per_page: 250,
    });
    let (view, vcx, _fails) = full_disk(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.open_split(cx));
    let mut form = view
        .read_with(vcx, |v, _| v.split_form().cloned())
        .expect("the sheet is open");
    form.checked = vec![true, true];
    form.titles[1] = "The second part".into();
    update(&view, vcx, |v, _, cx| v.open_split_with(form, cx));
    update(&view, vcx, |v, _, cx| {
        v.split_now(cx);
        assert!(v.split_form().is_none(), "the split runs");
    });
    says_the_error(&view, vcx, "The book was not split.");
    view.read_with(vcx, |v, _| {
        let form = v.split_form().expect("the sheet shows again");
        assert_eq!(form.titles[1], "The second part");
    });
}

#[test]
fn the_end_of_the_first_run_and_larger_text_of_the_menu_say_that_they_are_not_saved() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = full_disk(&mut cx, Fake::new(numbered_books(4)));
    update(&view, vcx, |v, _, cx| {
        v.open_intro(ryn_view::intro::Intro::first_run(), cx)
    });
    click_on(vcx, "intro-choices-skip");
    assert!(update(&view, vcx, |v, _, _| v.intro.is_none()));
    says_the_error(&view, vcx, "The setting was not saved.");
    update(&view, vcx, |v, _, cx| v.dismiss_message(cx));

    vcx.dispatch_action(ryn_ui::menus::LargerTextUp);
    settle(vcx);
    says_the_error(&view, vcx, "The setting was not saved.");
}

#[test]
fn a_choice_that_settings_made_shows_its_error_only_there() {
    let mut cx = TestAppContext::single();
    let settings_cx = cx.clone();
    let (library, library_cx, saves_fail) = full_disk(&mut cx, Fake::new(numbered_books(4)));
    let same_disk = Fake {
        saves_fail,
        ..middlemarch()
    };
    let settings_cx = Box::leak(Box::new(settings_cx));
    let tab = ryn_view::settings::state::Tab::Accessibility;
    let (_view, vcx) = open_settings(settings_cx, same_disk, tab);
    vcx.update(|window, _| window.activate_window());
    press(vcx, "tab");
    press(vcx, "right");
    let in_settings = names_of_role(vcx, gpui::accesskit::Role::Alert);
    assert_eq!(
        in_settings,
        ["The setting was not saved. The disk is full."]
    );
    let said = library.read_with(library_cx, |v, _| v.state.notices.message.clone());
    assert_eq!(said, None);
}
