use crate::common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::settings::SettingsWindow;
use ryn_view::intro::Intro;
use ryn_view::settings::state::Tab;

type Stored = Arc<Mutex<Option<ReaderSettings>>>;

fn backend(stored: &Stored) -> Fake {
    let mut fake = Fake::new(vec![]);
    let chapter = chapter(PROSE, 40, Vec::new());
    let book = reader_book("Frankenstein", &chapter, 1);
    *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(7),
        copy: PathBuf::from("/cache/opened-files/1/Frankenstein.epub"),
        content: FileContent::Book(ReaderBook {
            opened_from_device: None,
            book: BookId(0),
            ..book.clone()
        }),
    }))));
    fake.reader = Some((book, chapter));
    fake.stored_reader = stored.clone();
    fake
}

fn settings_beside(stored: &Stored, vcx: &mut VisualTestContext) -> Entity<SettingsWindow> {
    let backend = Arc::new(backend(stored));
    let (settings, settings_cx) = vcx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Reading, window, cx));
    settle(settings_cx);
    settings
}

fn larger_text_in_a_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.open_book_files(vec![PathBuf::from("/Downloads/Frankenstein.epub")], cx)
    });
    settle(vcx);
    update_reader(view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx)
    });
    settle(vcx);
    click_on(vcx, "size-up");
}

fn easy_to_read(vcx: &mut VisualTestContext) -> Option<Toggled> {
    tree(vcx)
        .values()
        .find(|n| n.role() == Role::Switch && n.label() == Some("Easy-to-read books"))
        .expect("the sheet of the choices shows")
        .toggled()
}

fn press_easy_to_read(vcx: &mut VisualTestContext) {
    a11y_focus_on(vcx, "Easy-to-read books");
    press(vcx, "space");
}

#[test]
fn easy_to_read_of_the_first_run_keeps_what_the_user_chose_in_settings() {
    let stored = Stored::default();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, backend(&stored));
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    let settings = settings_beside(&stored, vcx);
    let chosen = ReaderSettings {
        font_size: Some(24.),
        view: ReadingView::Scroll,
        ..ReaderSettings::default()
    };
    settings.update(vcx, |v, cx| v.set_reader(chosen, cx));
    settle(vcx);

    press_easy_to_read(vcx);
    let easy = stored.lock().unwrap().expect("the switch stores its style");
    assert_eq!(easy.style, ReaderStyle::Easy);
    assert_eq!(
        (easy.font_size, easy.view),
        (Some(24.), ReadingView::Scroll)
    );
}

#[test]
fn the_first_run_shows_easy_to_read_as_settings_changed_it() {
    let stored = Stored::default();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, backend(&stored));
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    assert_eq!(easy_to_read(vcx), Some(Toggled::False));
    let settings = settings_beside(&stored, vcx);
    let mut easy = ReaderSettings::default();
    easy.toggle_easy_to_read();
    settings.update(vcx, |v, cx| v.set_reader(easy, cx));
    settle(vcx);
    assert_eq!(easy_to_read(vcx), Some(Toggled::True));
}

#[test]
fn easy_to_read_of_the_first_run_keeps_the_text_size_chosen_in_a_book() {
    let stored = Stored::default();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, backend(&stored));
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::first_run(), cx));
    settle(vcx);
    larger_text_in_a_book(&view, vcx);
    let in_the_book = stored.lock().unwrap().expect("the book stores its size");
    assert!(in_the_book.font_size.is_some());
    press(vcx, "escape");
    press(vcx, "escape");
    settle(vcx);

    press_easy_to_read(vcx);
    let easy = stored.lock().unwrap().expect("the switch stores its style");
    assert_eq!(easy.style, ReaderStyle::Easy);
    assert_eq!(easy.font_size, in_the_book.font_size);
}

#[test]
fn a_change_in_settings_keeps_the_text_size_chosen_in_a_book() {
    let stored = Stored::default();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, backend(&stored));
    let settings = settings_beside(&stored, vcx);
    larger_text_in_a_book(&view, vcx);
    let in_the_book = stored.lock().unwrap().expect("the book stores its size");
    assert!(in_the_book.font_size.is_some());

    settings.update(vcx, |v, cx| {
        let next = ReaderSettings {
            always_one_page: true,
            ..v.state.reader
        };
        v.set_reader(next, cx);
    });
    settle(vcx);
    assert_eq!(
        *stored.lock().unwrap(),
        Some(ReaderSettings {
            always_one_page: true,
            ..in_the_book
        })
    );
}
