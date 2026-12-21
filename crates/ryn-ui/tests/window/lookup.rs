//! The window checks of My Words and of the lookup.

use super::*;

async fn past_hold(cx: &mut AsyncApp) {
    cx.background_executor()
        .timer(ryn_ui::reader::HOLD + Duration::from_millis(300))
        .await;
}

pub(crate) async fn words_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let lib = LibraryId("lib".into());
    calls.save_word("forlornness", &lib, BookId(1)).unwrap();
    calls.save_word("Perfunctory", &lib, BookId(1)).unwrap();
    window
        .update(cx, |view, _, cx| {
            view.go(Screen::Notebook, cx);
            view.set_notebook_view(NotebookView::Words, cx);
        })
        .unwrap();
    wait_for(cx, window, "the words", |v| {
        v.state
            .notebook
            .words
            .as_ref()
            .is_some_and(|w| w.total == 2)
    })
    .await;
    let headwords = |v: &LibraryWindow| -> Vec<String> {
        v.state
            .notebook
            .words
            .as_ref()
            .unwrap()
            .groups
            .iter()
            .map(|g| g.headword.clone())
            .collect()
    };
    window
        .update(cx, |view, _, cx| {
            assert_eq!(headwords(view), ["Perfunctory", "forlornness"]);
            view.toggle_word_group("Perfunctory", cx);
            assert!(view.state.notebook.word_group_open("perfunctory"));
            view.toggle_word_group("Perfunctory", cx);
            assert!(!view.state.notebook.word_group_open("perfunctory"));
        })
        .unwrap();

    // Speak: a click speaks the headword with the book of its newest term; a second
    // click stops it. The counts start from the calls of the checks before.
    let stops = calls.count("stop speaking");
    let speaks = calls.count("speak Perfunctory");
    window
        .update(cx, |view, _, cx| view.toggle_word_speech(0, cx))
        .unwrap();
    wait_for(cx, window, "the speech of the word", |v| {
        v.word_speaks("Perfunctory") && calls.count("speak Perfunctory 1") == speaks + 1
    })
    .await;
    window
        .update(cx, |view, _, cx| view.toggle_word_speech(0, cx))
        .unwrap();
    wait_for(cx, window, "the stopped speech", |v| {
        !v.word_speaks("Perfunctory") && calls.count("stop speaking") == stops + 1
    })
    .await;
    let speaks_second = calls.count("speak forlornness");
    window
        .update(cx, |view, _, cx| view.toggle_word_speech(1, cx))
        .unwrap();
    wait_for(cx, window, "the speech of the second word", |v| {
        v.word_speaks("forlornness") && calls.count("speak forlornness") == speaks_second + 1
    })
    .await;
    calls.finish_speech();
    wait_for(cx, window, "the end of the speech", |v| {
        !v.word_speaks("forlornness")
    })
    .await;
    window
        .update(cx, |view, _, cx| {
            view.toggle_word_group("Perfunctory", cx);
            view.toggle_word_speech(0, cx);
        })
        .unwrap();
    wait_for(cx, window, "the speech of the open group", |v| {
        calls.count("speak Perfunctory") == speaks + 2 && v.word_speaks("Perfunctory")
    })
    .await;
    window
        .update(cx, |view, _, cx| view.toggle_word_group("Perfunctory", cx))
        .unwrap();
    wait_for(cx, window, "the speech stopped by the close", |v| {
        !v.word_speaks("Perfunctory") && calls.count("stop speaking") == stops + 2
    })
    .await;
    window
        .update(cx, |view, _, cx| view.toggle_word_speech(0, cx))
        .unwrap();
    wait_for(cx, window, "the speech before the Highlights tab", |v| {
        calls.count("speak Perfunctory") == speaks + 3 && v.word_speaks("Perfunctory")
    })
    .await;
    window
        .update(cx, |view, _, cx| {
            view.set_notebook_view(NotebookView::Highlights, cx);
            assert!(!view.word_speaks("Perfunctory"));
            view.set_notebook_view(NotebookView::Words, cx);
        })
        .unwrap();
    wait_for(cx, window, "the speech stopped by the tab", |_| {
        calls.count("stop speaking") == stops + 3
    })
    .await;
    window
        .update(cx, |view, _, cx| view.remove_word_group(0, cx))
        .unwrap();
    wait_for(cx, window, "the removed group", |v| {
        v.state
            .notebook
            .words
            .as_ref()
            .is_some_and(|w| w.total == 1)
    })
    .await;
    assert!(
        calls
            .calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c == "remove words Perfunctory")
    );
    window
        .update(cx, |view, _, cx| {
            assert_eq!(headwords(view), ["forlornness"]);
            view.remove_word_group(0, cx);
        })
        .unwrap();
    wait_for(cx, window, "the empty view", |v| {
        v.state
            .notebook
            .words
            .as_ref()
            .is_some_and(|w| w.total == 0)
    })
    .await;
    window
        .update(cx, |view, _, cx| {
            view.set_notebook_view(NotebookView::Highlights, cx);
            view.go(Screen::Library, cx);
        })
        .unwrap();
}

pub(crate) async fn lookup_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
    width: f32,
) {
    let creates = || {
        calls
            .calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("create "))
            .count()
    };
    with_reader(cx, window, |r, cx| r.go_to(0, 0, cx));
    wait_reader(cx, window, "the first spread", |r| {
        r.model.place.spread.page == 0 && r.layout(0).is_some()
    })
    .await;
    let spread = with_reader(cx, window, |r, _| r.model.place.spread);
    let (on_word, word_start) = fragment_point(cx, window, width, 3, 1, false);
    let on_word = point(on_word.x + px(3.0), on_word.y);

    mouse(cx, window, |r, w, cx| r.mouse_down(on_word, w, cx));
    wait_reader(cx, window, "the lookup popover", |r| {
        r.model.marks.lookup.is_some()
    })
    .await;
    let (pressed, marked, readings) = with_reader(cx, window, |r, _| {
        let popover = r.model.marks.lookup.as_ref().unwrap();
        (
            r.model.marks.selection.is_none(),
            r.marked_term(),
            popover.lookup.readings.len(),
        )
    });
    assert!(pressed);
    assert_eq!(readings, 2);
    assert_eq!(marked.map(|m| m.start), Some(word_start));
    let before = creates();
    mouse(cx, window, |r, w, cx| r.mouse_up(on_word, w, cx));
    let (lookup, after) = with_reader(cx, window, |r, _| {
        (r.model.marks.lookup.is_some(), r.model.place.spread)
    });
    assert!(lookup, "the popover stays open after the release");
    assert_eq!(after, spread);
    assert_eq!(creates(), before);

    with_reader(cx, window, |r, cx| r.choose_reading(1, cx));
    let (reading, marked) = with_reader(cx, window, |r, _| {
        (
            r.model.marks.lookup.as_ref().unwrap().reading,
            r.marked_term(),
        )
    });
    assert_eq!(reading, 1);
    let word = with_reader(cx, window, |r, _| {
        r.model.marks.lookup.as_ref().unwrap().ranges[1].clone()
    });
    assert_eq!(marked, Some(word));

    let saved_states = |cx: &mut AsyncApp| {
        with_reader(cx, window, |r, _| {
            r.model
                .marks
                .lookup
                .as_ref()
                .unwrap()
                .lookup
                .readings
                .iter()
                .map(|r| r.saved)
                .collect::<Vec<bool>>()
        })
    };
    let calls_with = |prefix: &str| {
        calls
            .calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with(prefix))
            .cloned()
            .collect::<Vec<String>>()
    };
    with_reader(cx, window, |r, cx| r.toggle_saved_word(cx));
    wait_reader(cx, window, "the saved word", |r| {
        r.model.marks.lookup.as_ref().unwrap().lookup.readings[1].saved
    })
    .await;
    assert_eq!(saved_states(cx), [false, true]);
    assert_eq!(calls_with("save word").len(), 1);
    with_reader(cx, window, |r, cx| r.toggle_saved_word(cx));
    wait_reader(cx, window, "the removed word", |r| {
        !r.model.marks.lookup.as_ref().unwrap().lookup.readings[1].saved
    })
    .await;
    assert_eq!(calls_with("remove words").len(), 1);

    let term = with_reader(cx, window, |r, _| {
        let popover = r.model.marks.lookup.as_ref().unwrap();
        popover.lookup.readings[popover.reading].text.clone()
    });
    let speaking = |r: &ReaderView| r.model.marks.lookup.as_ref().is_some_and(|l| l.speaking);
    let stops = calls.count("stop speaking");
    with_reader(cx, window, |r, cx| r.toggle_speech(cx));
    assert!(with_reader(cx, window, |r, _| speaking(r)));
    wait_reader(cx, window, "the speech of the term", |_| {
        calls.count(&format!("speak {term} 1")) == 1
    })
    .await;
    with_reader(cx, window, |r, cx| r.toggle_speech(cx));
    assert!(!with_reader(cx, window, |r, _| speaking(r)));
    wait_reader(cx, window, "the stop", |_| {
        calls.count("stop speaking") == stops + 1
    })
    .await;
    with_reader(cx, window, |r, cx| r.toggle_speech(cx));
    wait_reader(cx, window, "the second speech", |_| {
        calls.count(&format!("speak {term} 1")) == 2
    })
    .await;
    calls.finish_speech();
    wait_reader(cx, window, "the end of the speech", |r| !speaking(r)).await;
    with_reader(cx, window, |r, cx| r.toggle_speech(cx));
    wait_reader(cx, window, "the third speech", |_| {
        calls.count(&format!("speak {term} 1")) == 3
    })
    .await;
    with_reader(cx, window, |r, cx| r.choose_reading(0, cx));
    assert!(!with_reader(cx, window, |r, _| speaking(r)));
    wait_reader(cx, window, "the stop by the tab", |_| {
        calls.count("stop speaking") == stops + 2
    })
    .await;
    with_reader(cx, window, |r, cx| r.choose_reading(1, cx));
    with_reader(cx, window, |r, cx| r.toggle_dictionaries(cx));
    assert!(with_reader(cx, window, |r, _| r
        .model
        .marks
        .lookup
        .as_ref()
        .unwrap()
        .picking));
    with_reader(cx, window, |r, cx| r.pick_dictionary("Second".into(), cx));
    wait_reader(cx, window, "the second dictionary", |r| {
        r.model
            .marks
            .lookup
            .as_ref()
            .is_some_and(|l| l.lookup.source == "Second")
    })
    .await;
    assert_eq!(calls_with("look up in Second").len(), 1);
    assert!(!with_reader(cx, window, |r, _| r
        .model
        .marks
        .lookup
        .as_ref()
        .unwrap()
        .picking));

    let stops = calls.count("stop speaking");
    with_reader(cx, window, |r, cx| r.toggle_speech(cx));
    wait_reader(cx, window, "the speech before Escape", |r| {
        r.model.marks.lookup.as_ref().is_some_and(|l| l.speaking)
    })
    .await;
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
    })
    .unwrap();
    cx.background_executor()
        .timer(Duration::from_millis(100))
        .await;
    let open = window
        .update(cx, |v, _, cx| {
            v.reader
                .as_ref()
                .map(|r| r.read(cx).model.marks.lookup.is_some())
        })
        .unwrap();
    assert_eq!(open, Some(false));
    wait_reader(cx, window, "the stop by Escape", |_| {
        calls.count("stop speaking") == stops + 1
    })
    .await;

    mouse(cx, window, |r, w, cx| {
        r.mouse_down(on_word, w, cx);
        r.mouse_move(point(on_word.x + px(2.0), on_word.y), w, cx);
    });
    wait_reader(cx, window, "the lookup after a small move", |r| {
        r.model.marks.lookup.is_some()
    })
    .await;
    let (to, end) = fragment_point(cx, window, width, 3, 3, true);
    let before = creates();
    mouse(cx, window, |r, w, cx| r.mouse_move(to, w, cx));
    let (lookup, selection) = with_reader(cx, window, |r, _| {
        (
            r.model.marks.lookup.is_some(),
            r.model.marks.selection.clone(),
        )
    });
    assert!(!lookup, "the drag closes the popover");
    assert_eq!(selection, Some(word_start..end));
    mouse(cx, window, |r, w, cx| r.mouse_up(to, w, cx));
    let open = with_reader(cx, window, |r, _| r.popovers.selection_open);
    assert!(open, "the release opens the selection popover");
    assert_eq!(creates(), before, "the release makes no highlight");
    with_reader(cx, window, |r, cx| {
        r.pick_color(r.model.marks.new_color, cx)
    });
    wait_reader(cx, window, "the highlight of the drag", |r| {
        r.model.marks.popover.is_some()
    })
    .await;
    assert_eq!(creates(), before + 1);
    let lookup = with_reader(cx, window, |r, _| r.model.marks.lookup.is_some());
    assert!(!lookup);

    mouse(cx, window, |r, w, cx| r.mouse_down(on_word, w, cx));
    wait_reader(cx, window, "the lookup over the highlight", |r| {
        r.model.marks.lookup.is_some()
    })
    .await;
    let popover = with_reader(cx, window, |r, _| r.model.marks.popover.clone());
    assert_eq!(popover, None);
    mouse(cx, window, |r, w, cx| r.mouse_up(on_word, w, cx));
    // A click inside the highlight opens the highlight popover and closes the lookup:
    // the first click closes the lookup, the next one opens the highlight.
    click_at(cx, window, on_word);
    click_at(cx, window, point(on_word.x + px(1.0), on_word.y));
    let (popover, lookup) = with_reader(cx, window, |r, _| {
        (
            r.model.marks.popover.is_some(),
            r.model.marks.lookup.is_some(),
        )
    });
    assert!(popover && !lookup);
    with_reader(cx, window, |r, cx| r.delete_highlight(cx));

    let (gap, _) = fragment_point(cx, window, width, 5, 1, false);
    let gap = point(gap.x - px(3.0), gap.y);
    mouse(cx, window, |r, w, cx| r.mouse_down(gap, w, cx));
    past_hold(cx).await;
    let lookup = with_reader(cx, window, |r, _| r.model.marks.lookup.is_some());
    assert!(!lookup, "a hold on white space looks up nothing");
    mouse(cx, window, |r, w, cx| r.mouse_up(gap, w, cx));
    with_reader(cx, window, |r, cx| r.go_to(0, 0, cx));
    wait_reader(cx, window, "the first spread again", |r| {
        r.model.place.spread.page == 0
    })
    .await;

    mouse(cx, window, |r, w, cx| r.secondary_down(on_word, w, cx));
    wait_reader(cx, window, "the word menu", |r| {
        r.popovers.word_menu.is_some()
    })
    .await;
    let (texts, target, items, selection) = with_reader(cx, window, |r, _| {
        let menu = r.popovers.word_menu.as_ref().unwrap();
        (
            menu.lookup
                .readings
                .iter()
                .map(|r| r.text.clone())
                .collect::<Vec<_>>(),
            menu.target.clone(),
            menu.items(),
            r.model.marks.selection.clone(),
        )
    });
    assert_eq!(texts.len(), 2);
    assert!(texts[0].starts_with(&texts[1]) && texts[0].contains(' '));
    assert!(
        matches!(&target, MenuTarget::Selection(w) if w.start == word_start),
        "{target:?}"
    );
    assert_eq!(selection, Some(target.range()));
    assert_eq!(items[0], Some(MenuItem::LookUp(0)));
    assert!(items.contains(&Some(MenuItem::Highlight)));
    assert!(items.contains(&Some(MenuItem::Find)));
    with_reader(cx, window, |r, cx| r.open_reading(1, cx));
    let (menu, reading, selection) = with_reader(cx, window, |r, _| {
        (
            r.popovers.word_menu.is_some(),
            r.model.marks.lookup.as_ref().map(|l| l.reading),
            r.model.marks.selection.clone(),
        )
    });
    assert!(!menu);
    assert_eq!(reading, Some(1));
    assert_eq!(selection, None, "the lookup ends the selection");
    click_at(cx, window, point(px(width - 40.0), px(400.0)));
    let (lookup, after) = with_reader(cx, window, |r, _| {
        (r.model.marks.lookup.is_some(), r.model.place.spread)
    });
    assert!(!lookup);
    assert_eq!(after.page, 0);

    // The popover takes its place while the button is still down: it measures itself and
    // places itself again with no other input, so the release does not move it. The
    // word is on a low line, so the first estimate of the height has no room under it.
    let lines = with_reader(cx, window, |r, _| {
        let layout = r.layout(r.model.place.spread.chapter).unwrap();
        layout.pages[r.model.place.spread.page]
            .lines
            .iter()
            .filter(|l| l.fragments.len() >= 6)
            .count()
    });
    let (low, _) = fragment_point(cx, window, width, lines - 1, 1, false);
    let low = point(low.x + px(3.0), low.y);
    mouse(cx, window, |r, w, cx| r.mouse_down(low, w, cx));
    // The wait does not redraw the window: only the popover can ask for a frame.
    let started = Instant::now();
    while !with_reader(cx, window, |r, _| r.model.marks.lookup.is_some()) {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "timed out waiting for the lookup on a low line"
        );
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
    cx.background_executor()
        .timer(Duration::from_millis(300))
        .await;
    let held = with_reader(cx, window, |r, _| r.lookup_bounds().0);
    assert!(held.is_some(), "the popover shows while the button is down");
    mouse(cx, window, |r, w, cx| r.mouse_up(low, w, cx));
    cx.background_executor()
        .timer(Duration::from_millis(300))
        .await;
    let released = with_reader(cx, window, |r, _| r.lookup_bounds().0);
    assert_eq!(held, released, "the release does not move the popover");
    let stops = calls.count("stop speaking");
    with_reader(cx, window, |r, cx| r.toggle_speech(cx));
    with_reader(cx, window, |r, cx| r.look_up_at(word_start, cx));
    wait_reader(cx, window, "the new lookup", |r| {
        r.model.marks.lookup.as_ref().is_some_and(|l| !l.speaking)
            && r.marked_term().is_some_and(|m| m.start == word_start)
    })
    .await;
    wait_reader(cx, window, "the stop by the new lookup", |_| {
        calls.count("stop speaking") == stops + 1
    })
    .await;
    click_at(cx, window, point(px(width - 40.0), px(400.0)));
}
