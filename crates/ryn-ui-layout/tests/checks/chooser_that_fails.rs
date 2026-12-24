use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{BookId, ExportFormat};
use ryn_text::text;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderPanel;
use ryn_ui::reader::text::TextRow;
use ryn_view::state::{BookTab, Screen};

fn shown_error(view: &Entity<LibraryWindow>, vcx: &VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| {
        let notices = &v.state.notices;
        notices.message.clone().filter(|_| notices.is_error)
    })
}

#[test]
fn a_chooser_that_does_not_open_shows_an_error_and_a_cancel_shows_none() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, middlemarch_on_shelves());
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));

    update(&view, vcx, |v, _, cx| v.choose_cover(cx));
    vcx.simulate_paths_answer(Ok(None));
    settle(vcx);
    assert_eq!(shown_error(&view, vcx), None);

    update(&view, vcx, |v, _, cx| v.choose_cover(cx));
    vcx.simulate_paths_answer(Err("no portal"));
    settle(vcx);
    let error = shown_error(&view, vcx);
    assert_eq!(error.as_deref(), Some(text!("window-chooser-failed")));
    assert!(view.read_with(vcx, |v, _| v.edit_form().is_some()));
}

#[test]
fn a_save_chooser_that_does_not_open_shows_an_error() {
    let mut cx = TestAppContext::single();
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.row.highlights = 1;
    book.annotations = vec![highlight("tea", "Chapter 1")];
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![book]));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| {
        v.export_notebook_book(ExportFormat::Markdown, cx)
    });
    vcx.simulate_new_path_failure("no portal");
    settle(vcx);
    let error = shown_error(&view, vcx);
    assert_eq!(error.as_deref(), Some(text!("window-chooser-failed")));
}

#[test]
fn an_export_from_the_reader_shows_an_error_if_its_save_chooser_does_not_open() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.export_highlights(ExportFormat::Markdown, cx)
    });
    vcx.simulate_new_path_failure("no portal");
    settle(vcx);
    let notice = read_reader(&view, vcx, |r| r.model.doc.notices.shown().cloned());
    let notice = notice.expect("a notice shows");
    assert!(notice.error);
    assert_eq!(notice.text, text!("window-chooser-failed"));
}

#[test]
fn a_font_chooser_that_does_not_open_shows_an_error_in_the_reader() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Settings, cx);
        r.open_customize(Some(TextRow::Font), cx);
    });
    click_on(vcx, "reader-font-add");
    vcx.simulate_paths_answer(Err("no portal"));
    settle(vcx);
    let shown = update_reader(&view, vcx, |r, _, _| r.model.doc.font_error.clone());
    assert_eq!(shown.as_deref(), Some(text!("window-chooser-failed")));
    assert!(
        said(vcx)
            .iter()
            .any(|s| s == text!("window-chooser-failed"))
    );

    click_on(vcx, "reader-font-add");
    let shown = update_reader(&view, vcx, |r, _, _| r.model.doc.font_error.clone());
    assert_eq!(shown, None, "the next try takes the error away");

    vcx.simulate_paths_answer(Ok(None));
    settle(vcx);
    let shown = update_reader(&view, vcx, |r, _, _| r.model.doc.font_error.clone());
    assert_eq!(shown, None, "a cancel shows no error");
}

#[test]
fn add_books_shows_an_error_if_its_chooser_does_not_open_and_none_after_a_cancel() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch());

    update(&view, vcx, |v, _, cx| v.add_books(cx));
    vcx.simulate_paths_answer(Ok(None));
    settle(vcx);
    assert_eq!(shown_error(&view, vcx), None);

    update(&view, vcx, |v, _, cx| v.add_books(cx));
    vcx.simulate_paths_answer(Err("no portal"));
    settle(vcx);
    let error = shown_error(&view, vcx);
    assert_eq!(error.as_deref(), Some(text!("window-chooser-failed")));
}

#[test]
fn the_import_sheet_shows_an_error_if_its_folder_chooser_does_not_open() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch());
    update(&view, vcx, |v, _, cx| v.import_calibre(None, cx));

    press_button(vcx, "Choose another calibre library");
    vcx.simulate_paths_answer(Err("no portal"));
    settle(vcx);
    let error = shown_error(&view, vcx);
    assert_eq!(error.as_deref(), Some(text!("window-chooser-failed")));
}

#[test]
fn the_image_of_a_review_shows_an_error_if_its_save_chooser_does_not_open_and_none_after_a_cancel()
{
    let mut cx = TestAppContext::single();
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.review = Some("A calm book.".into());
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![book]));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Review, w, cx)
    });
    click_on(vcx, "book-review-share");

    press_button(vcx, "Save as image");
    vcx.simulate_new_path_selection(|_| None);
    settle(vcx);
    assert_eq!(shown_error(&view, vcx), None);

    press_button(vcx, "Save as image");
    vcx.simulate_new_path_failure("no portal");
    settle(vcx);
    let error = shown_error(&view, vcx);
    assert_eq!(error.as_deref(), Some(text!("window-chooser-failed")));
}
