use super::*;

#[test]
fn a_wide_area_shows_two_pages_on_one_sheet() {
    let settings = ReaderSettings::default();
    let wide = geometry(
        1280.0,
        800.0 - TOOLBAR_HEIGHT - FOOTER_HEIGHT,
        &settings,
        false,
    );
    assert_eq!(wide.pages, 2);
    assert_eq!(wide.left, 72.0);
    assert_eq!(wide.spread_width(), 1136.0);
    assert_eq!(wide.page_width, 568.0);
    assert_eq!(wide.page_height, 682.0);
    assert_eq!(wide.margin_x, 52.0);
    assert_eq!(wide.text_width(), 464.0);
    assert_eq!(wide.head_top, 34.0);
    assert_eq!(wide.margin_top, 66.0);
    assert_eq!(wide.margin_bottom, 56.0);
    assert_eq!(wide.number_top, 642.0);
    assert!(wide.turn_buttons);
    let wider = geometry(1920.0, 900.0, &settings, false);
    assert_eq!(wider.text_width(), 470.0);
    assert_eq!(wider.margin_x, 52.0);
    assert_eq!(wider.left, ((1920.0 - wider.spread_width()) / 2.0).round());
}

#[test]
fn a_narrow_area_shows_one_page() {
    let settings = ReaderSettings::default();
    let narrow = geometry(900.0, 900.0, &settings, false);
    assert_eq!(narrow.pages, 1);
    assert_eq!(narrow.left, 64.0);
    assert_eq!(narrow.page_width, 772.0);
    assert_eq!(narrow.text_width(), 560.0);
    assert_eq!(narrow.margin_x, 106.0);
    assert_eq!(narrow.head_top, 40.0);
    assert!(narrow.turn_buttons);
    let edge = geometry(TURN_BUTTONS_WIDTH, 900.0, &settings, false);
    assert_eq!(edge.left, 64.0);
    assert_eq!(edge.text_width(), 560.0);
    assert_eq!(edge.margin_x, 72.0);
    assert!(edge.turn_buttons);
    let under = geometry(TURN_BUTTONS_WIDTH - 1.0, 900.0, &settings, false);
    assert_eq!(under.left, 24.0);
    assert!((under.text_width() - 560.0).abs() <= 1.0);
    assert!(!under.turn_buttons);
    let wide_margins = ReaderSettings {
        margins: ReaderMargins::Wide,
        ..settings
    };
    assert!(geometry(900.0, 900.0, &wide_margins, false).text_width() < 560.0);
    let large = ReaderSettings {
        font_size: Some(24.0),
        ..settings
    };
    assert!(geometry(1920.0, 900.0, &large, false).text_width() > 560.0);
    let small = geometry(640.0, 700.0, &settings, false);
    assert_eq!(small.left, 24.0);
    assert_eq!(small.page_width, 592.0);
    assert_eq!(small.text_width(), 448.0);
    assert!(!small.turn_buttons);
}

#[test]
fn one_page_always_and_with_the_contents_open() {
    let one = ReaderSettings {
        always_one_page: true,
        ..ReaderSettings::default()
    };
    let always = geometry(1280.0, 694.0, &one, false);
    assert_eq!(always.pages, 1);
    assert_eq!(always.left, 64.0);
    assert_eq!(always.page_width, 1152.0);
    assert_eq!(always.text_width(), 560.0);
    assert!(always.turn_buttons);
    let contents = geometry(1280.0, 694.0, &ReaderSettings::default(), true);
    let spread = geometry(1280.0, 694.0, &ReaderSettings::default(), false);
    assert_eq!(contents.pages, 1);
    assert_eq!(contents.left, 392.0);
    assert_eq!(contents.page_width, 1280.0 - 392.0 - 72.0);
    assert_eq!(contents.text_width(), spread.text_width());
    assert_eq!(contents.text_width(), 464.0);
    assert_eq!(contents.text_height(), spread.text_height());
    assert_eq!(contents.head_top, 34.0);
    assert!(!contents.turn_buttons);
    for width in [1000.0, 1216.0, 1440.0, 1920.0] {
        let open = geometry(width, 694.0, &ReaderSettings::default(), true);
        let closed = geometry(width, 694.0, &ReaderSettings::default(), false);
        assert_eq!(open.text_width(), closed.text_width(), "{width}");
        assert_eq!(open.text_height(), closed.text_height(), "{width}");
    }
    let one_open = geometry(1280.0, 694.0, &one, true);
    assert_eq!(one_open.text_width(), always.text_width());
    assert_eq!(one_open.text_height(), always.text_height());
    let narrow = geometry(900.0, 694.0, &ReaderSettings::default(), true);
    let narrow_closed = geometry(900.0, 694.0, &ReaderSettings::default(), false);
    assert_eq!(narrow.left, 392.0);
    assert_eq!(narrow.page_width, 900.0 - 392.0 - 24.0);
    assert!(narrow.text_width() < narrow_closed.text_width());
    assert!(narrow.left + narrow.margin_x >= 392.0);
    assert!(!narrow.turn_buttons);
}

#[test]
fn the_page_takes_its_colours_from_the_theme() {
    let light = palette(theme::Theme::of(false, ryn_api::Accent::Cobalt));
    let dark = palette(theme::Theme::of(true, ryn_api::Accent::Cobalt));
    assert_eq!((light.page, light.text), (0xffffffff, 0x16181dff));
    assert_eq!((dark.page, dark.text), (0x141a26ff, 0xdfe5eeff));
}

#[test]
fn the_page_theme_sets_the_scheme_of_the_reader_and_keeps_the_accent() {
    let app = theme::Theme::of(true, ryn_api::Accent::Ember);
    assert_eq!(reader_theme(PageTheme::App, app), app);
    let light = reader_theme(PageTheme::Light, app);
    assert_eq!((light.dark, light.accent), (false, ryn_api::Accent::Ember));
    let dark = reader_theme(
        PageTheme::Dark,
        theme::Theme::of(false, ryn_api::Accent::Mint),
    );
    assert_eq!((dark.dark, dark.accent), (true, ryn_api::Accent::Mint));
    let sepia = reader_theme(PageTheme::Sepia, app);
    assert_eq!((sepia.dark, sepia.accent), (false, ryn_api::Accent::Ember));
    assert_eq!(palette(sepia).page, 0xf6efe0ff);
    assert_eq!(palette(sepia).chrome, 0xe7dcc5ff);
}

#[test]
fn space_in_a_panel_presses_its_control_while_the_voice_reads() {
    let contexts = |names: &[&str]| -> Vec<gpui::KeyContext> {
        names
            .iter()
            .map(|name| gpui::KeyContext::parse(name).unwrap())
            .collect()
    };
    let pauses = |contexts: &[gpui::KeyContext]| {
        bindings()
            .iter()
            .filter(|b| b.action().partial_eq(&PlayPause))
            .any(|b| {
                b.predicate()
                    .is_some_and(|p| p.depth_of(contexts).is_some())
            })
    };
    assert!(pauses(&contexts(&["Reader listening"])));
    assert!(!pauses(&contexts(&["Reader listening", PANEL_CONTEXT])));
    assert!(!pauses(&contexts(&["Reader listening", BAR_CONTEXT])));
    assert!(!pauses(&contexts(&["Reader listening", TABS_CONTEXT])));
    assert!(!pauses(&contexts(&["Reader listening", "Menu MenuArrows"])));
}

#[derive(Default)]
struct PositionsBackend {
    stored: std::sync::Mutex<Vec<ryn_api::ReadingPosition>>,
    away: std::sync::atomic::AtomicBool,
}

impl ryn_api::PartialBackend for PositionsBackend {
    fn set_reading_position(
        &self,
        _library: &LibraryId,
        _book: BookId,
        position: &ryn_api::ReadingPosition,
    ) -> ApiResult<()> {
        if self.away.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(ryn_api::ApiError::invalid("The drive is away."));
        }
        self.stored.lock().unwrap().push(position.clone());
        Ok(())
    }
}

fn laid_out_reader(
    cx: &mut gpui::TestAppContext,
    backend: &Arc<PositionsBackend>,
) -> gpui::Entity<ReaderView> {
    use ryn_view::reader::layout::{ChapterLayout, Page};

    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: vec!["c0.xhtml".into()],
        chapter_lengths: vec![60],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    };
    let view = cx.new(|cx| {
        ReaderView::new(
            backend.clone(),
            LibraryId("a".into()),
            book,
            ReaderSettings::default(),
            cx,
        )
    });
    cx.run_until_parked();
    let page = |p: u32| {
        Arc::new(Page {
            lines: vec![],
            images: vec![],
            rules: vec![],
            marks: Vec::new(),
            start: p * 10,
            end: (p + 1) * 10,
            height: 100.0,
        })
    };
    view.update(cx, |view, _| {
        view.model.pages.layouts.insert(
            0,
            Arc::new(ChapterLayout {
                pages: (0..6).map(page).collect(),
                complete: true,
            }),
        );
    });
    view
}

fn turn_to(
    view: &gpui::Entity<ReaderView>,
    page: usize,
    cx: &mut gpui::TestAppContext,
) -> Option<u32> {
    use ryn_view::reader::model::Turn;
    use ryn_view::reader::turn::Direction;

    view.update(cx, |view, cx| {
        let from = view.model.place.spread;
        let mut to = from;
        to.page = page;
        view.model.place.turn = Some(Turn {
            from,
            to,
            direction: Direction::Forward,
            kind: PageTurn::None,
            started: std::time::Instant::now(),
            duration: std::time::Duration::ZERO,
        });
        view.finish_turn(cx);
        view.model.current_offset()
    })
}

#[test]
fn a_finished_turn_stores_the_place_of_the_new_spread() {
    let mut cx = gpui::TestAppContext::single();
    let backend = Arc::new(PositionsBackend::default());
    let view = laid_out_reader(&mut cx, &backend);
    backend.stored.lock().unwrap().clear();
    let turned_to = turn_to(&view, 2, &mut cx);
    assert!(
        turned_to.is_some_and(|offset| offset > 0),
        "the turn left the first page: {turned_to:?}"
    );
    cx.run_until_parked();
    let stored = backend.stored.lock().unwrap().clone();
    assert_eq!(
        stored.last().map(|p| (p.chapter.as_str(), Some(p.offset))),
        Some(("c0.xhtml", turned_to)),
        "the turn stored no position of its new spread: {stored:?}"
    );
}

#[test]
fn the_close_stores_the_place_whose_store_failed() {
    use std::sync::atomic::Ordering;

    let mut cx = gpui::TestAppContext::single();
    let backend = Arc::new(PositionsBackend::default());
    let view = laid_out_reader(&mut cx, &backend);
    turn_to(&view, 1, &mut cx);
    cx.run_until_parked();
    backend.away.store(true, Ordering::SeqCst);
    let turned_to = turn_to(&view, 2, &mut cx);
    assert_eq!(turned_to, Some(20));
    cx.run_until_parked();
    let offsets = || -> Vec<u32> {
        let stored = backend.stored.lock().unwrap();
        stored.iter().map(|position| position.offset).collect()
    };
    assert_eq!(offsets(), [10]);
    backend.away.store(false, Ordering::SeqCst);
    // A frame does not try again: a drive that stays away would fail in each frame.
    view.update(&mut cx, |view, cx| view.save_position(cx));
    cx.run_until_parked();
    assert_eq!(offsets(), [10]);
    view.update(&mut cx, |view, cx| view.close_book(cx));
    cx.run_until_parked();
    assert_eq!(offsets(), [10, 20], "the close stores the last place");
}

#[test]
fn the_close_does_not_store_a_stored_place_again() {
    let mut cx = gpui::TestAppContext::single();
    let backend = Arc::new(PositionsBackend::default());
    let view = laid_out_reader(&mut cx, &backend);
    turn_to(&view, 2, &mut cx);
    cx.run_until_parked();
    view.update(&mut cx, |view, cx| view.close_book(cx));
    cx.run_until_parked();
    assert_eq!(backend.stored.lock().unwrap().len(), 1);
}

#[gpui::test(iterations = 20)]
fn the_newest_page_is_stored_last_after_quick_turns(cx: &mut gpui::TestAppContext) {
    let backend = Arc::new(PositionsBackend::default());
    let view = laid_out_reader(cx, &backend);
    for page in [1, 2] {
        turn_to(&view, page, cx);
    }
    cx.run_until_parked();
    let last = |backend: &PositionsBackend| {
        let stored = backend.stored.lock().unwrap();
        stored.last().map(|position| position.offset)
    };
    assert_eq!(last(&backend), Some(20));
    for page in [3, 4] {
        turn_to(&view, page, cx);
    }
    view.update(cx, |view, cx| view.close_book(cx));
    cx.run_until_parked();
    assert_eq!(last(&backend), Some(40));
}
