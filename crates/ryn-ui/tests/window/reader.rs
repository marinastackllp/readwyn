//! The window checks of the reader: find, the keys, the scroll, and private reading.

use super::*;

/// Find, by its key and by its button, puts the keyboard focus in the field of the find
/// bar (`ReaderFind.dc.html`), and the focus stays there after the frames that draw the
/// bar: else Space turns the page.
async fn find_focus_checks(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>) {
    let focused = |cx: &mut AsyncApp| {
        window
            .update(cx, |view, window, cx| {
                view.reader
                    .as_ref()
                    .is_some_and(|r| r.read(cx).find_field_focused(window, cx))
            })
            .expect("the window is open")
    };
    frames(cx, window, 3).await;
    keys(cx, window, &["cmd-f"]);
    wait_reader(cx, window, "the find bar", |r| r.model.find.is_some()).await;
    frames(cx, window, 5).await;
    assert!(focused(cx), "the key of Find focuses the field");
    with_reader(cx, window, |r, cx| r.close_find(cx));
    frames(cx, window, 3).await;
    assert!(!focused(cx), "the pages take the focus again");
    mouse(cx, window, |r, window, cx| r.open_find(window, cx));
    frames(cx, window, 5).await;
    assert!(focused(cx), "the button of Find focuses the field");
    with_reader(cx, window, |r, cx| r.close_find(cx));
    frames(cx, window, 3).await;
}

/// The find bar of the reader (`docs/reading/search.md`).
pub(crate) async fn find_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let calls_contain = |text: &str| calls.calls.lock().unwrap().iter().any(|c| c == text);
    // Not Dune: the reader checks open Dune first, and the reader keeps the page counts
    // of a book that it showed.
    let book = window
        .update(cx, |view, _, cx| {
            let emma = view
                .state
                .library
                .rows
                .iter()
                .find(|r| r.title == "Emma")
                .unwrap()
                .id;
            view.select_book(emma, cx);
            emma
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| view.open_reader(window, cx))
        .unwrap();
    wait_for(cx, window, "the reader", |v| v.reader.is_some()).await;
    find_focus_checks(cx, window).await;
    with_reader(cx, window, |r, cx| {
        r.start_find("fourth hour", None, false, cx)
    });
    wait_reader(cx, window, "the find bar", |r| r.find_done("fourth hour")).await;
    assert!(calls_contain(&format!("search book {book} fourth hour")));
    with_reader(cx, window, |r, cx| {
        let find = r.model.find.as_ref().unwrap();
        assert_eq!(find.current, Some(0), "the first match");
        assert!(find.shown);
        assert!(!find.list_open);
        let n = find.matches.len();
        assert!(n > 3, "{n}");
        assert!(find.contexts.contains_key(&0));
        assert_eq!(find.contexts.len(), n.min(32));
        r.step_match(true, cx);
        assert_eq!(r.model.find.as_ref().unwrap().current, Some(1));
        r.step_match(false, cx);
        assert_eq!(r.model.find.as_ref().unwrap().current, Some(0));
        r.step_match(false, cx);
        assert_eq!(r.model.find.as_ref().unwrap().current, Some(n - 1));
        r.step_match(true, cx);
        assert_eq!(r.model.find.as_ref().unwrap().current, Some(0));
        assert_eq!(
            r.model.find.as_ref().unwrap().position_text().unwrap(),
            format!("1 of {n}")
        );
    });
    // A search keeps the place the user was reading (`BackToReading`). In Emma, the
    // reader opens at the start, and the first match is on the first spread: the page
    // moves away from the place only at the last match.
    let n = with_reader(cx, window, |r, cx| {
        let n = r.model.find.as_ref().unwrap().matches.len();
        r.show_match(n - 1, cx);
        n
    });
    let away = |place: (u32, u32)| {
        move |r: &ReaderView| {
            r.model.place.spread.chapter != place.0
                || r.current_offset().is_some_and(|o| o > place.1)
        }
    };
    wait_reader(cx, window, "the last match", away((0, 0))).await;
    let place = with_reader(cx, window, |r, _| r.back_place()).expect("the place is kept");
    assert_eq!(place, (0, 0), "the start of the book");
    with_reader(cx, window, |r, cx| {
        r.step_match(false, cx);
        assert_eq!(r.model.find.as_ref().unwrap().current, Some(n - 2));
        assert_eq!(
            r.back_place(),
            Some(place),
            "later moves keep the first place"
        );
        r.close_find(cx);
        assert_eq!(r.back_place(), Some(place));
    });
    // The key of Back (⌘[, Alt+← on Linux) is also the key of Go › Back. While "Back to …"
    // shows, it goes back to the kept place, and the book stays open.
    frames(cx, window, 3).await;
    keys(cx, window, &["cmd-["]);
    wait_reader(cx, window, "no kept place", |r| r.back_place().is_none()).await;
    wait_reader(cx, window, "back at the place", |r| {
        r.model.place.spread.chapter == place.0 && r.current_offset().is_some_and(|o| o <= place.1)
    })
    .await;
    with_reader(cx, window, |r, cx| {
        r.start_find("fourth hour", None, false, cx)
    });
    wait_reader(cx, window, "the find bar", |r| r.find_done("fourth hour")).await;
    wait_reader(cx, window, "no kept place", |r| r.back_place().is_none()).await;
    let positions = || {
        calls
            .calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("position "))
            .count()
    };
    let stored = positions();
    with_reader(cx, window, |r, cx| r.show_match(n - 1, cx));
    wait_reader(cx, window, "the last match", away(place)).await;
    assert_eq!(
        positions(),
        stored,
        "the stored position stays at the place"
    );
    wait_reader(cx, window, "the laid-out match", |r| {
        r.current_offset().is_some()
    })
    .await;
    let last = with_reader(cx, window, |r, cx| {
        assert_eq!(r.back_place(), Some(place));
        r.stay_here(cx);
        assert_eq!(r.back_place(), None);
        (r.model.place.spread.chapter, r.current_offset())
    });
    wait_reader(cx, window, "the stored page", |_| positions() > stored).await;
    with_reader(cx, window, |r, _| {
        assert_eq!(
            (r.model.place.spread.chapter, r.current_offset()),
            last,
            "the page stays"
        );
        assert_eq!(r.back_place(), None);
    });
    with_reader(cx, window, |r, cx| r.close(cx));
    with_reader(cx, window, |r, _| assert!(r.model.find.is_none()));
    with_reader(cx, window, |r, cx| r.start_find("tide", None, true, cx));
    wait_reader(cx, window, "the find in the book", |r| r.find_done("tide")).await;
    assert!(calls_contain(&format!("search book {book} tide")));
    wait_reader(cx, window, "the context of the rows", |r| {
        r.model
            .find
            .as_ref()
            .is_some_and(|f| f.contexts.contains_key(&0))
    })
    .await;
    with_reader(cx, window, |r, cx| {
        assert!(r.model.find.as_ref().unwrap().list_open);
        r.close(cx);
        assert!(!r.model.find.as_ref().unwrap().list_open);
        r.close(cx);
        assert!(r.model.find.is_none());
        r.start_find("xyzzy", None, true, cx);
    });
    wait_reader(cx, window, "no match", |r| r.find_done("xyzzy")).await;
    with_reader(cx, window, |r, cx| {
        assert_eq!(
            r.model.find.as_ref().unwrap().position_text().unwrap(),
            "No matches"
        );
        r.close_find(cx);
        r.close(cx);
    });
    wait_for(cx, window, "the reader closed", |v| v.reader.is_none()).await;
    // The reader stores its position, then releases the book, on a background thread.
    // The checks after these open the book at its start.
    let released = format!("close reader {}", book.0);
    let started = Instant::now();
    while !calls_contain(&released) {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the book was not released"
        );
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
    *calls.position.lock().unwrap() = None;
    window
        .update(cx, |view, _, cx| view.go(Screen::Library, cx))
        .unwrap();
}

pub(crate) async fn reader_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let calls_contain = |text: &str| calls.calls.lock().unwrap().iter().any(|c| c == text);
    window
        .update(cx, |view, _, cx| view.select_book(BookId(1), cx))
        .unwrap();
    wait_for(cx, window, "the book detail", |v| {
        v.state
            .book
            .detail
            .as_ref()
            .is_some_and(|d| d.row.id == BookId(1))
    })
    .await;
    window
        .update(cx, |view, window, cx| view.open_reader(window, cx))
        .unwrap();
    wait_reader(cx, window, "the first chapter", |r| {
        r.layout(0).is_some_and(|l| l.complete)
    })
    .await;
    let (pages, per_spread, highlights, offset) = with_reader(cx, window, |r, _| {
        (
            r.layout(0).unwrap().pages.len(),
            r.pages_per_spread(),
            r.visible_highlights(),
            r.current_offset(),
        )
    });
    assert!(pages > 8, "the chapter fills several pages, not {pages}");
    assert_eq!(per_spread, 2, "a wide window shows two pages");
    assert_eq!(highlights, ["h-reader"], "the highlight shows in place");
    assert_eq!(offset, Some(0));

    let family = with_reader(cx, window, |r, _| r.family());
    assert_eq!(family, "Literata");
    wait_reader(cx, window, "the Daylight page", |r| {
        r.family() == "Literata" && r.layout(0).is_some() && r.model.place.spread.page == 0
    })
    .await;

    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_keystroke(Keystroke::parse("right").unwrap(), cx);
    })
    .unwrap();
    wait_reader(cx, window, "the arrow key", |r| {
        !r.is_turning() && r.model.place.spread.page == 2
    })
    .await;
    let start = with_reader(cx, window, |r, _| r.current_offset().unwrap());
    wait_for(cx, window, "the stored position", |_| {
        calls_contain(&format!("position text/one.xhtml {start}"))
    })
    .await;

    with_reader(cx, window, |r, cx| {
        for (dx, phase) in [
            (-40.0, TouchPhase::Started),
            (-40.0, TouchPhase::Moved),
            (-40.0, TouchPhase::Moved),
            (0.0, TouchPhase::Ended),
        ] {
            r.scroll(
                &ScrollWheelEvent {
                    position: point(px(700.), px(500.)),
                    delta: ScrollDelta::Pixels(point(px(dx), px(0.))),
                    modifiers: Modifiers::default(),
                    touch_phase: phase,
                },
                cx,
            );
        }
    });
    wait_reader(cx, window, "the swipe", |r| {
        !r.is_turning() && r.model.place.spread.page == 4
    })
    .await;

    let width = window
        .update(cx, |_, window, _| f32::from(window.viewport_size().width))
        .unwrap();
    click_at(cx, window, point(px(width * 0.1), px(500.)));
    wait_reader(cx, window, "the left click", |r| {
        !r.is_turning() && r.model.place.spread.page == 2
    })
    .await;
    click_at(cx, window, point(px(width * 0.9), px(500.)));
    wait_reader(cx, window, "the right click", |r| {
        !r.is_turning() && r.model.place.spread.page == 4
    })
    .await;

    for (i, kind) in PageTurn::ALL.into_iter().enumerate() {
        let forward = i % 2 == 0;
        with_reader(cx, window, |r, cx| {
            let settings = ReaderSettings {
                page_turn: kind,
                ..r.model.doc.settings
            };
            r.set_settings(settings, cx);
            r.model.place.frozen_turn = Some(0.5);
            if forward {
                r.next_page(cx)
            } else {
                r.previous_page(cx)
            }
        });
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
        let turning = with_reader(cx, window, |r, _| r.turning());
        if kind == PageTurn::None {
            assert_eq!(turning, None, "no animation turns at once");
        } else {
            assert_eq!(turning, Some(kind), "the {kind:?} animation runs");
        }
        with_reader(cx, window, |r, _| r.model.place.frozen_turn = None);
        let target = if forward { 6 } else { 4 };
        wait_reader(
            cx,
            window,
            &format!("the end of the {kind:?} animation"),
            |r| !r.is_turning() && r.model.place.spread.page == target,
        )
        .await;
        assert!(calls_contain(&format!("reader settings {kind:?}")));
    }

    wait_reader(cx, window, "the whole first chapter", |r| {
        r.page_count(0).is_some()
    })
    .await;
    let before = with_reader(cx, window, |r, cx| {
        let before = r.page_count(0).unwrap();
        let settings = ReaderSettings {
            font_size: Some(28.0),
            margins: ReaderMargins::Wide,
            line_spacing: LineSpacing::Loose,
            ..r.model.doc.settings
        };
        r.set_settings(settings, cx);
        before
    });
    wait_reader(cx, window, "the new layout", |r| {
        r.page_count(0).is_some_and(|pages| pages > before)
    })
    .await;

    window
        .update(cx, |_, window, _| window.resize(size(px(900.), px(900.))))
        .unwrap();
    wait_reader(cx, window, "one page", |r| r.pages_per_spread() == 1).await;
    window
        .update(cx, |_, window, _| window.resize(size(px(1280.), px(800.))))
        .unwrap();
    wait_reader(cx, window, "two pages", |r| r.pages_per_spread() == 2).await;
    with_reader(cx, window, |r, cx| {
        let settings = ReaderSettings::default();
        r.set_settings(settings, cx);
    });

    with_reader(cx, window, |r, cx| {
        r.toggle_panel(ReaderPanel::Contents, cx)
    });
    wait_reader(cx, window, "the contents", |r| {
        r.panels.panel == Some(ReaderPanel::Contents)
    })
    .await;
    with_reader(cx, window, |r, cx| {
        let entry = r
            .model
            .doc
            .book
            .toc
            .iter()
            .position(|e| e.chapter == 1)
            .expect("chapter 2 has an entry");
        r.open_entry(entry, cx)
    });
    wait_reader(cx, window, "chapter 2", |r| {
        r.model.place.spread.chapter == 1 && r.layout(1).is_some() && r.panels.panel.is_none()
    })
    .await;

    with_reader(cx, window, |r, cx| r.go_to(0, 0, cx));
    wait_reader(cx, window, "chapter 1 again", |r| {
        r.model.place.spread.chapter == 0 && r.model.place.spread.page == 0 && r.layout(0).is_some()
    })
    .await;
    let at = with_reader(cx, window, |r, _| {
        let layout = r.layout(0).unwrap();
        let (line, fragment) = layout.pages[0]
            .lines
            .iter()
            .find_map(|l| {
                l.fragments
                    .iter()
                    .find(|f| f.link.is_some())
                    .map(|f| (l, f))
            })
            .expect("the footnote reference is on the first page");
        let (left, top) = r.text_origin(width, 0).unwrap();
        point(
            px(left + fragment.x + fragment.width / 2.0),
            px(top + line.top + line.height / 2.0),
        )
    });
    click_at(cx, window, at);
    wait_reader(cx, window, "the footnote", |r| {
        r.popovers.footnote.as_deref() == Some(FOOTNOTE)
    })
    .await;

    with_reader(cx, window, |r, cx| r.close(cx));
    highlight_checks(cx, window, calls, width).await;
    lookup_checks(cx, window, calls, width).await;
    selection_checks(cx, window, calls, width).await;

    with_reader(cx, window, |r, cx| r.go_to(0, start, cx));
    wait_reader(cx, window, "the stored place", |r| {
        r.model.place.spread.page == 2
    })
    .await;
    with_reader(cx, window, |r, _| {
        r.popovers.footnote = Some(FOOTNOTE.into())
    });
    let closed = |c: &String| c.starts_with("close reader ");
    let closes = calls
        .calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| closed(c))
        .count();
    for _ in 0..2 {
        cx.update_window(window.into(), |_, window, cx| {
            window.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
        })
        .unwrap();
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
    }
    wait_for(cx, window, "the reader to close", |v| v.reader.is_none()).await;
    // The core releases the book after the last position is stored.
    let started = std::time::Instant::now();
    while calls
        .calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| closed(c))
        .count()
        == closes
    {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "no close_reader call"
        );
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
    {
        let recorded = calls.calls.lock().unwrap();
        let close = recorded.iter().rposition(closed).unwrap();
        let position = recorded
            .iter()
            .rposition(|c| c.starts_with("position "))
            .unwrap();
        assert!(
            position < close,
            "the position is stored before the close: {recorded:?}"
        );
    }
    assert_eq!(
        calls.position.lock().unwrap().as_ref().map(|p| p.offset),
        Some(start)
    );
    window
        .update(cx, |view, window, cx| view.open_reader(window, cx))
        .unwrap();
    wait_reader(cx, window, "the reopened reader", |r| {
        r.layout(0).is_some() && r.model.place.spread.page == 2 && r.current_offset() == Some(start)
    })
    .await;
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
    })
    .unwrap();
    wait_for(cx, window, "the reader to close again", |v| {
        v.reader.is_none()
    })
    .await;
}

async fn bookmark_keys(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>) {
    keys(cx, window, &["cmd-d"]);
    wait_reader(cx, window, "the bookmark", |r| {
        r.model.doc.book.bookmarks.len() == 1
    })
    .await;
    assert_eq!(with_reader(cx, window, |r, _| r.shown_bookmarks().len()), 1);
    keys(cx, window, &["cmd-d"]);
    wait_reader(cx, window, "no bookmark", |r| {
        r.model.doc.book.bookmarks.is_empty()
    })
    .await;
}

/// Escape closes the menu of a chip of the player bar first: the reader stays open.
async fn listen_menu_keys(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>) {
    with_reader(cx, window, |r, cx| {
        r.popovers.listen_menu = Some(ListenMenu::Voice);
        cx.notify();
    });
    keys(cx, window, &["escape"]);
    wait_reader(cx, window, "no menu of the voice chip", |r| {
        r.popovers.listen_menu.is_none()
    })
    .await;
    let open = window.update(cx, |v, _, _| v.reader.is_some()).unwrap();
    assert!(open, "Escape closed the reader, not the menu");
}

/// The selection of the keyboard: Shift-Right selects the first word of the page, the
/// menu key opens the menu of the selection, and Escape closes the menu.
async fn selection_keys(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>) {
    keys(cx, window, &["shift-right", "shift-right"]);
    wait_reader(cx, window, "two words", |r| {
        r.model
            .marks
            .selection
            .as_ref()
            .is_some_and(|s| !s.is_empty())
    })
    .await;
    keys(cx, window, &["ctrl-enter"]);
    wait_reader(cx, window, "the menu of the selection", |r| {
        r.popovers.word_menu.is_some()
    })
    .await;
    keys(cx, window, &["escape"]);
    wait_reader(cx, window, "no menu and no selection", |r| {
        r.popovers.word_menu.is_none() && r.model.marks.selection.is_none()
    })
    .await;
}

/// "Go to page…" (⌥⌘G): the field "Page" takes the focus with the page that shows, a
/// typed number replaces it, Return turns to that page, and Escape closes the popover.
async fn go_to_page_keys(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>) {
    wait_reader(cx, window, "the page count", |r| {
        r.model.page_total().is_some()
    })
    .await;
    let total = with_reader(cx, window, |r, _| r.model.page_total()).unwrap_or(0);
    let (chapter, start) = with_reader(cx, window, |r, _| {
        (
            r.model.place.spread.chapter,
            r.current_offset().unwrap_or(0),
        )
    });
    assert!(total >= 3, "the book has {total} pages");
    keys(cx, window, &["alt-cmd-g"]);
    wait_reader(cx, window, "the popover", |r| r.go_to_page_open()).await;
    keys(cx, window, &["escape"]);
    wait_reader(cx, window, "the popover to close", |r| !r.go_to_page_open()).await;
    keys(cx, window, &["alt-cmd-g", "3", "enter"]);
    wait_reader(cx, window, "page 3", |r| {
        !r.go_to_page_open() && r.shows_spread() && r.model.current_page() == Some(3)
    })
    .await;
    with_reader(cx, window, |r, cx| r.go_to(chapter, start, cx));
    wait_reader(cx, window, "the page before", |r| {
        r.shows_spread() && r.current_offset() == Some(start)
    })
    .await;
}

/// The view Scroll (`docs/reading/reader.md`, "The view Scroll") with the real text system: the
/// keys move the column, across a chapter, and the place stays through a change of the
/// view. The wheel is checked headless: the guest gets no wheel events.
pub(crate) async fn reader_scroll_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let stored = calls.position.lock().unwrap().clone();
    window
        .update(cx, |view, window, cx| view.open_reader(window, cx))
        .unwrap();
    wait_reader(cx, window, "the reader", |r| r.shows_spread()).await;
    bookmark_keys(cx, window).await;
    go_to_page_keys(cx, window).await;
    selection_keys(cx, window).await;
    listen_menu_keys(cx, window).await;
    let pages = with_reader(cx, window, |r, cx| {
        let settings = r.model.doc.settings;
        r.set_settings(
            ReaderSettings {
                view: ReadingView::Scroll,
                ..settings
            },
            cx,
        );
        settings
    });
    wait_reader(cx, window, "the column", |r| {
        r.geometry().is_some_and(|g| g.scroll && g.pages == 1) && r.shows_spread()
    })
    .await;
    let offset = with_reader(cx, window, |r, _| r.current_offset());
    assert_eq!(offset, stored.as_ref().map(|p| p.offset));
    bookmark_keys(cx, window).await;
    with_reader(cx, window, |r, cx| r.go_to(0, 0, cx));
    wait_reader(cx, window, "the start", |r| {
        r.shows_spread() && r.scroll_offset() == 0.0
    })
    .await;
    let place = |r: &ReaderView| (r.model.place.spread, r.scroll_offset());
    for (forward, back) in [
        ("down", "up"),
        ("space", "shift-space"),
        ("pagedown", "pageup"),
        ("right", "left"),
    ] {
        let start = with_reader(cx, window, |r, _| place(r));
        keys(cx, window, &[forward]);
        wait_reader(cx, window, forward, |r| place(r) != start).await;
        keys(cx, window, &[back]);
        wait_reader(cx, window, back, |r| place(r) == start).await;
    }
    let chapters = with_reader(cx, window, |r, _| r.model.doc.book.chapters.len() as u32);
    let mut seen = 0;
    for _ in 0..2_000 {
        let start = with_reader(cx, window, |r, _| place(r));
        keys(cx, window, &["space"]);
        wait_reader(cx, window, "the next view", |r| {
            place(r) != start || r.at_last_spread()
        })
        .await;
        let (chapter, end) = with_reader(cx, window, |r, _| {
            (r.model.place.spread.chapter, r.at_last_spread())
        });
        seen = seen.max(chapter);
        if end {
            break;
        }
    }
    assert_eq!(seen, chapters - 1, "the column reached the last chapter");
    assert_eq!(with_reader(cx, window, |r, _| r.percent()), 100);
    keys(cx, window, &["home"]);
    wait_reader(cx, window, "home", |r| {
        r.shows_spread() && r.model.place.spread.chapter == 0 && r.scroll_offset() == 0.0
    })
    .await;
    let (x, y) = with_reader(cx, window, |r, _| {
        let (chapter, page, top) = r.column_pages()[0];
        let layout = r.layout(chapter).unwrap();
        let line = &layout.pages[page].lines[2];
        let left = r.geometry().map(|g| g.left + g.margin_x).unwrap();
        (left + 40.0, top + line.top + line.height / 2.0)
    });
    mouse(cx, window, |r, window, cx| {
        let at = point(px(x), px(y));
        r.mouse_down(at, window, cx);
        r.mouse_move(point(px(x + 120.0), px(y)), window, cx);
        r.mouse_up(point(px(x + 120.0), px(y)), window, cx);
    });
    wait_reader(cx, window, "the selection", |r| r.popovers.selection_open).await;
    let start = with_reader(cx, window, |r, _| {
        r.model.marks.selection.clone().unwrap().start
    });
    let past = with_reader(cx, window, |r, _| {
        TOOLBAR_HEIGHT + r.geometry().unwrap().view_height + 30.0
    });
    mouse(cx, window, |r, window, cx| {
        r.mouse_down(point(px(x), px(y)), window, cx);
        r.mouse_move(point(px(x + 120.0), px(past)), window, cx);
    });
    wait_reader(cx, window, "the column under a drag", |r| {
        r.scroll_offset() > 0.0
    })
    .await;
    mouse(cx, window, |r, window, cx| {
        r.mouse_up(point(px(x + 120.0), px(past)), window, cx);
    });
    let (stopped, selection) = with_reader(cx, window, |r, _| {
        (r.scroll_offset(), r.model.marks.selection.clone().unwrap())
    });
    assert_eq!(selection.start, start, "the drag started at the same word");
    cx.background_executor()
        .timer(Duration::from_millis(100))
        .await;
    assert_eq!(with_reader(cx, window, |r, _| r.scroll_offset()), stopped);
    wait_reader(cx, window, "the selection", |r| r.popovers.selection_open).await;
    with_reader(cx, window, |r, cx| {
        r.close(cx);
        r.set_settings(pages, cx);
    });
    wait_reader(cx, window, "the pages", |r| {
        r.pages_per_spread() == 2 && r.shows_spread()
    })
    .await;
    keys(cx, window, &["escape"]);
    wait_for(cx, window, "the reader to close", |v| v.reader.is_none()).await;
    *calls.position.lock().unwrap() = stored;
}

/// Private reading (`docs/features.md` row 21): pages turn, but the reader
/// stores no position and gives no way to make a highlight, a note, or a My Words entry.
/// After the book closes, it opens again at the stored position.
pub(crate) async fn private_reading_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let width = window
        .update(cx, |_, window, _| f32::from(window.viewport_size().width))
        .unwrap();
    let stored = calls.position.lock().unwrap().clone();
    let first = calls.calls.lock().unwrap().len();
    window
        .update(cx, |view, _, cx| view.open_reader_as(true, cx))
        .unwrap();
    wait_reader(cx, window, "the private reader", |r| {
        r.model.doc.private && r.layout(r.model.place.spread.chapter).is_some()
    })
    .await;
    let page = with_reader(cx, window, |r, _| r.model.place.spread.page);
    keys(cx, window, &["right"]);
    wait_reader(cx, window, "a turn", |r| {
        !r.is_turning() && r.model.place.spread.page > page
    })
    .await;

    let (from, start) = fragment_point(cx, window, width, 1, 1, false);
    let (to, _) = fragment_point(cx, window, width, 1, 3, true);
    drag(cx, window, from, to);
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;
    assert!(with_reader(cx, window, |r, _| r.popovers.selection_open));
    keys(cx, window, &["1", "h", "n"]);
    with_reader(cx, window, |r, cx| {
        r.open_word_menu_at(start, (f32::from(from.x), f32::from(from.y)), cx)
    });
    wait_reader(cx, window, "the word menu", |r| {
        r.popovers.word_menu.is_some()
    })
    .await;
    let items = with_reader(cx, window, |r, _| {
        r.popovers.word_menu.as_ref().unwrap().items()
    });
    assert!(
        items.iter().flatten().all(|i| !matches!(
            i,
            MenuItem::Highlight
                | MenuItem::AddNote
                | MenuItem::EditNote
                | MenuItem::DeleteHighlight
        )),
        "the menu of private reading changes nothing: {items:?}"
    );
    with_reader(cx, window, |r, cx| r.toggle_saved_word(cx));
    keys(cx, window, &["escape"]);
    cx.background_executor()
        .timer(Duration::from_millis(300))
        .await;
    keys(cx, window, &["escape", "escape"]);
    wait_for(cx, window, "the private reader to close", |v| {
        v.reader.is_none()
    })
    .await;
    cx.background_executor()
        .timer(Duration::from_millis(500))
        .await;
    {
        let recorded = calls.calls.lock().unwrap();
        let changes: Vec<&String> = recorded[first..]
            .iter()
            .filter(|c| {
                [
                    "position ",
                    "create ",
                    "update ",
                    "delete ",
                    "save word ",
                    "status ",
                ]
                .iter()
                .any(|p| c.starts_with(p))
            })
            .collect();
        assert!(changes.is_empty(), "private reading stored {changes:?}");
    }
    assert_eq!(*calls.position.lock().unwrap(), stored);

    window
        .update(cx, |view, window, cx| view.open_reader(window, cx))
        .unwrap();
    let offset = stored.as_ref().map(|p| p.offset);
    wait_reader(cx, window, "the stored position", |r| {
        !r.model.doc.private
            && r.layout(r.model.place.spread.chapter).is_some()
            && r.current_offset() == offset
    })
    .await;
    keys(cx, window, &["escape"]);
    wait_for(cx, window, "the reader to close", |v| v.reader.is_none()).await;
}
