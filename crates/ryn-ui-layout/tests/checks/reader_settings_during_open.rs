use crate::common;
use crate::library3d::{book_out_in, fake as fake_3d};

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use common::*;
use gpui::{Context, Entity, TestAppContext, VisualTestContext, WindowHandle};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderPanel;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

const BOOK: BookId = BookId(1);
const FRANKENSTEIN: &str = "/Downloads/Frankenstein.epub";

fn a_book_and_a_file() -> Fake {
    let mut fake = Fake::new(vec![detail(row(BOOK.0, "Middlemarch", &["George Eliot"]))]);
    let chapter = chapter(PROSE, 4, Vec::new());
    let book = reader_book("A book", &chapter, 1);
    let file = OpenFile {
        id: FileId(7),
        copy: PathBuf::from("/cache/opened-files/7/book.epub"),
        content: FileContent::Book(ReaderBook {
            book: BookId(0),
            ..book.clone()
        }),
    };
    let answer = FileOpening::Outside(Box::new(file));
    fake.files
        .lock()
        .unwrap()
        .insert(FRANKENSTEIN.into(), answer);
    fake.reader = Some((book, chapter));
    fake
}

fn settings_beside(vcx: &mut VisualTestContext) -> WindowHandle<SettingsWindow> {
    let settings = vcx
        .update(|_, cx| ryn_ui::settings::open(Some(Tab::Reading), cx))
        .expect("the Settings window opens");
    settle(vcx);
    settings
}

fn choose_wide_margins(settings: &WindowHandle<SettingsWindow>, vcx: &mut VisualTestContext) {
    let choose = |v: &mut SettingsWindow, _: &mut _, cx: &mut Context<SettingsWindow>| {
        let margins = ReaderMargins::Wide;
        let next = ReaderSettings {
            margins,
            ..v.state.reader
        };
        v.set_reader(next, cx);
    };
    settings.update(vcx, choose).unwrap();
}

fn until_the_open_read_the_settings(
    vcx: &mut VisualTestContext,
    on_read: &OnCall,
    open: impl FnOnce(&mut VisualTestContext),
) {
    let read = Arc::new(AtomicBool::new(false));
    let seen = read.clone();
    *on_read.lock().unwrap() = Some(Box::new(move || seen.store(true, Ordering::SeqCst)));
    open(vcx);
    while !read.load(Ordering::SeqCst) {
        assert!(vcx.executor().tick(), "the open runs");
    }
}

fn larger_text_keeps_the_wide_margins(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    stored: &std::sync::Mutex<Option<ReaderSettings>>,
) {
    let shown = read_reader(view, vcx, |r| r.model.doc.settings.margins);
    assert_eq!(shown, ReaderMargins::Wide, "the reader shows the choice");
    update_reader(view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Settings, cx)
    });
    click_on(vcx, "size-up");
    let stored = stored.lock().unwrap().expect("the reader stores its size");
    assert!(stored.font_size.is_some());
    assert_eq!(stored.margins, ReaderMargins::Wide);
}

fn chosen_while_a_book_opens(
    cx: &mut TestAppContext,
    open_book: fn(&mut LibraryWindow, &mut Context<LibraryWindow>),
) {
    let fake = a_book_and_a_file();
    let (stored, on_read) = (fake.stored_reader.clone(), fake.on_reader_settings.clone());
    let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, _, cx| v.select_book(BOOK, cx));
    let settings = settings_beside(vcx);
    until_the_open_read_the_settings(vcx, &on_read, |vcx| view.update(vcx, open_book));
    choose_wide_margins(&settings, vcx);
    settle(vcx);
    larger_text_keeps_the_wide_margins(&view, vcx, &stored);
}

#[gpui::test(iterations = 3)]
fn a_setting_chosen_while_a_book_opens_stays(cx: &mut TestAppContext) {
    chosen_while_a_book_opens(cx, |v, cx| v.open_reader_as(false, cx));
}

#[gpui::test(iterations = 3)]
fn a_setting_chosen_while_a_book_opens_from_the_notebook_stays(cx: &mut TestAppContext) {
    chosen_while_a_book_opens(cx, |v, cx| v.open_book_at(BOOK, None, cx));
}

#[gpui::test(iterations = 3)]
fn a_setting_chosen_while_a_file_opens_stays(cx: &mut TestAppContext) {
    chosen_while_a_book_opens(cx, |v, cx| v.open_book_files(vec![FRANKENSTEIN.into()], cx));
}

fn chosen_during_a_read_in_3d(cx: &mut TestAppContext, after_the_open: bool) {
    let fake = fake_3d();
    let (stored, on_read) = (fake.stored_reader.clone(), fake.on_reader_settings.clone());
    let (view, l3d, vcx) = book_out_in(cx, fake, None);
    let settings = settings_beside(vcx);
    until_the_open_read_the_settings(vcx, &on_read, |vcx| l3d.update(vcx, |l, cx| l.read(cx)));
    if after_the_open {
        settle(vcx);
        assert!(view.read_with(vcx, |v, _| v.reader.is_none()), "not yet");
    }
    choose_wide_margins(&settings, vcx);
    settle(vcx);
    l3d.update(vcx, |l, cx| l.skip_read(cx));
    settle(vcx);
    larger_text_keeps_the_wide_margins(&view, vcx, &stored);
}

#[gpui::test(iterations = 3)]
fn a_setting_chosen_while_a_book_of_the_3d_library_opens_stays(cx: &mut TestAppContext) {
    chosen_during_a_read_in_3d(cx, false);
}

#[gpui::test(iterations = 3)]
fn a_setting_chosen_on_the_way_to_the_book_of_the_3d_library_stays(cx: &mut TestAppContext) {
    chosen_during_a_read_in_3d(cx, true);
}

fn settings_say_that_the_disk_is_full(
    settings: &WindowHandle<SettingsWindow>,
    vcx: &mut VisualTestContext,
) {
    choose_wide_margins(settings, vcx);
    settle(vcx);
    let said = settings.read_with(vcx, |v, _| v.state.message.clone());
    assert_eq!(said.unwrap().as_deref(), Some("The disk is full."));
}

#[gpui::test(iterations = 3)]
fn a_failed_store_shows_while_a_book_of_the_3d_library_waits(cx: &mut TestAppContext) {
    let fake = fake_3d();
    let fails = fake.saves_fail.clone();
    let (view, l3d, vcx) = book_out_in(cx, fake, None);
    let settings = settings_beside(vcx);
    l3d.update(vcx, |l, cx| l.read(cx));
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()), "not yet");
    *fails.lock().unwrap() = true;
    settings_say_that_the_disk_is_full(&settings, vcx);
}

#[gpui::test(iterations = 3)]
fn a_failed_store_shows_in_settings_beside_an_open_book(cx: &mut TestAppContext) {
    let fake = a_book_and_a_file();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, _, cx| v.select_book(BOOK, cx));
    view.update(vcx, |v, cx| v.open_reader_as(false, cx));
    settle(vcx);
    let settings = settings_beside(vcx);
    *fails.lock().unwrap() = true;
    settings_say_that_the_disk_is_full(&settings, vcx);
    let shown = read_reader(&view, vcx, |r| r.model.doc.settings.margins);
    assert_eq!(shown, ReaderMargins::Wide);
}
