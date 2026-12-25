//! A test binary of its own: the app keeps an added font for the process, and its tile would move
//! the rows of the other tests of the panel.

mod common;

use std::sync::{Mutex, PoisonError};

use common::*;
use gpui::accesskit::Role;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::reader::ReaderPanel;

/// The tests of this binary share the added fonts of the process.
static TURN: Mutex<()> = Mutex::new(());

#[test]
fn an_added_font_shows_as_a_tile_and_a_failed_file_gives_a_message() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Settings, cx)
    });
    click(vcx, "reader-customize".into());
    let before = read_reader(&view, vcx, |r| r.model.doc.settings);

    update_reader(&view, vcx, |r, _, cx| {
        r.add_font_files(vec!["/tmp/notes.ttf".into()], cx)
    });
    let message = read_reader(&view, vcx, |r| r.model.doc.font_error.clone()).unwrap();
    assert_eq!(
        message,
        "Could not add “notes.ttf”. This file is not a font."
    );
    assert_eq!(read_reader(&view, vcx, |r| r.model.doc.settings), before);
    assert!(drawn(vcx, "reader-font-help".into()));

    update_reader(&view, vcx, |r, _, cx| {
        r.add_font_files(vec!["/tmp/booker.ttf".into()], cx)
    });
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.font_error.clone()),
        None
    );
    let font = read_reader(&view, vcx, |r| r.model.doc.settings.font);
    assert_eq!(font, ReaderFont::Added(77));
    assert_eq!(read_reader(&view, vcx, |r| r.family()), "Booker");
    let index = ReaderFont::ALL.len();
    assert!(drawn(vcx, format!("reader-choice Font {index}")));

    click(vcx, format!("reader-font-remove {index}"));
    let settings = read_reader(&view, vcx, |r| r.model.doc.settings);
    assert_eq!(settings.font, ReaderFont::Literata, "the font of the style");
    assert_eq!(settings.selected_style(), Some(ReaderStyle::Classic));
    assert!(!ryn_ui::fonts::added().contains(&font));
}

#[test]
fn the_file_of_a_font_that_the_computer_lacks_fills_the_tile_of_that_font() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Settings, cx)
    });
    click(vcx, "reader-customize".into());
    let georgia = ReaderFont::ALL
        .iter()
        .position(|font| *font == ReaderFont::Georgia)
        .unwrap();
    let missing = |vcx: &mut VisualTestContext| {
        let tiles = names_of_role(vcx, Role::RadioButton);
        let of_georgia = tiles.iter().filter(|name| *name == "Georgia").count();
        assert_eq!(of_georgia, 1, "one tile: {tiles:?}");
        description_of(&tree(vcx), Role::RadioButton, "Georgia").contains("Not on this computer")
    };
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    assert!(missing(vcx));

    update_reader(&view, vcx, |r, _, cx| {
        r.add_font_files(vec!["/tmp/georgia.ttf".into()], cx)
    });
    let state = read_reader(&view, vcx, |r| {
        let doc = &r.model.doc;
        (doc.font_error.clone(), doc.settings.font, r.family())
    });
    assert_eq!(state, (None, ReaderFont::Georgia, "Georgia"));
    assert!(!missing(vcx));

    click(vcx, format!("reader-font-remove {georgia}"));
    assert!(missing(vcx));
    let font = read_reader(&view, vcx, |r| r.model.doc.settings.font);
    assert_eq!(font, ReaderFont::Literata, "the font of the style");
}

#[test]
fn a_double_click_on_the_remove_of_a_font_removes_only_that_font() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    let fonts = [(81, "Alder"), (82, "Birch"), (83, "Cedar")].map(|(id, family)| AddedFont {
        id,
        family: family.into(),
        faces: vec![vec![0]],
    });
    vcx.update(|_, cx| ryn_ui::fonts::load_added(fonts.into(), cx))
        .expect("the fonts load");
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Settings, cx)
    });
    click(vcx, "reader-customize".into());
    let first = format!("reader-font-remove {}", ReaderFont::ALL.len());
    let at = bounds(vcx, leak(first)).center();
    double_click_at(vcx, at);
    let left = ryn_ui::fonts::added();
    for font in &left {
        if let ReaderFont::Added(id) = font {
            ryn_ui::fonts::hide_added(*id);
        }
    }
    assert_eq!(left, [ReaderFont::Added(82), ReaderFont::Added(83)]);
}

#[test]
fn a_second_face_of_the_font_of_the_open_book_lays_its_pages_out_again() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    let add = |vcx: &mut VisualTestContext, face: u8| {
        let font = AddedFont {
            id: 84,
            family: "Elder".into(),
            faces: vec![vec![face]],
        };
        vcx.update(|_, cx| ryn_ui::fonts::load_added(vec![font], cx))
            .expect("the font loads");
        settle(vcx);
    };
    add(vcx, 0);
    update_reader(&view, vcx, |r, _, cx| {
        let font = ReaderFont::Added(84);
        r.set_settings(
            ReaderSettings {
                font,
                ..r.model.doc.settings
            },
            cx,
        )
    });
    let key = |vcx: &mut VisualTestContext| read_reader(&view, vcx, |r| r.model.pages.layout_key);
    let regular = key(vcx);
    add(vcx, 0);
    assert_eq!(key(vcx), regular, "the same face changes no layout");
    add(vcx, 1);
    let with_bold = key(vcx);
    ryn_ui::fonts::hide_added(84);
    assert_ne!(with_bold, regular);
}

struct Stored(ApiResult<StoredFonts>);

impl PartialBackend for Stored {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(Vec::new())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn reader_fonts(&self) -> ApiResult<StoredFonts> {
        self.0.clone()
    }
}

#[test]
fn a_font_file_that_does_not_read_at_the_start_gives_a_message_and_keeps_the_other_fonts() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let fault = ryn_api::fault::Fault::NoAccess;
    let good = StoredFonts {
        fonts: vec![AddedFont {
            id: 91,
            family: "Dahlia".into(),
            faces: vec![vec![0]],
        }],
        fault: Some(fault.error()),
    };
    for (stored, shown) in [
        (Err(fault.error()), vec![]),
        (Ok(good), vec![ReaderFont::Added(91)]),
    ] {
        let mut cx = TestAppContext::single();
        cx.update(|cx| {
            ryn_ui::install(cx);
            ryn_ui::theme::apply(Appearance::default(), cx);
        });
        let backend = std::sync::Arc::new(Stored(stored));
        let (_, vcx) =
            cx.add_window_view(move |window, cx| ryn_ui::LibraryWindow::new(backend, window, cx));
        vcx.update(|window, _| window.set_a11y_forced(true));
        settle(vcx);
        let fonts = ryn_ui::fonts::added();
        ryn_ui::fonts::hide_added(91);
        assert_eq!(fonts, shown);
        let alerts = names_of_role(vcx, Role::Alert);
        assert!(
            alerts.iter().any(|a| a.contains(&fault.message())),
            "{alerts:?}"
        );
    }
}

fn click(vcx: &mut VisualTestContext, selector: String) {
    let at = bounds(vcx, leak(selector)).center();
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
}
