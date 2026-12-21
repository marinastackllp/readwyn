//! The window checks of the selection and of the highlights in the reader.

use super::*;

pub(crate) async fn selection_checks(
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
    let clipboard = |cx: &mut AsyncApp| {
        cx.update(|cx| cx.read_from_clipboard().and_then(|item| item.text()))
            .unwrap()
    };
    with_reader(cx, window, |r, cx| r.go_to(0, 0, cx));
    wait_reader(cx, window, "the first spread", |r| {
        r.model.place.spread.page == 0 && r.layout(0).is_some()
    })
    .await;
    let (from, start) = fragment_point(cx, window, width, 2, 1, false);
    let (to, end) = fragment_point(cx, window, width, 2, 3, true);
    let before = creates();

    drag(cx, window, from, to);
    let text = with_reader(cx, window, |r, _| r.acted_text()).expect("the selected text");
    assert!(!text.is_empty() && !text.contains('\n'), "{text:?}");
    cx.background_executor()
        .timer(Duration::from_millis(100))
        .await;
    keys(cx, window, &["cmd-c"]);
    assert_eq!(clipboard(cx).as_deref(), Some(text.as_str()));
    let (selection, open) = with_reader(cx, window, |r, _| {
        (r.model.marks.selection.clone(), r.popovers.selection_open)
    });
    assert_eq!(selection, None);
    assert!(!open);

    drag(cx, window, from, to);
    let page = with_reader(cx, window, |r, _| r.model.place.spread);
    click_at(cx, window, point(px(width - 40.0), px(400.0)));
    let (selection, open, after) = with_reader(cx, window, |r, _| {
        (
            r.model.marks.selection.clone(),
            r.popovers.selection_open,
            r.model.place.spread,
        )
    });
    assert_eq!(selection, None);
    assert!(!open);
    assert_eq!(
        after, page,
        "the click that drops the selection turns no page"
    );

    drag(cx, window, from, to);
    keys(cx, window, &["escape"]);
    let (selection, open) = with_reader(cx, window, |r, _| {
        (r.model.marks.selection.clone(), r.popovers.selection_open)
    });
    assert_eq!(selection, None);
    assert!(!open);
    assert_eq!(creates(), before, "no highlight was made");

    drag(cx, window, from, to);
    with_reader(cx, window, |r, cx| r.find_selection(cx));
    wait_reader(cx, window, "the find of the selection", |r| {
        r.find_done(&text)
    })
    .await;
    with_reader(cx, window, |r, cx| {
        let find = r.model.find.as_ref().unwrap();
        assert!(find.list_open);
        let current = &find.matches[find.current.expect("a current match")];
        assert_eq!((current.chapter, current.start), (0, start));
        assert_eq!(r.model.marks.selection, None);
        r.close_find(cx);
    });
    assert_eq!(creates(), before);

    drag(cx, window, from, to);
    with_reader(cx, window, |r, cx| r.pick_color(HighlightColor::Green, cx));
    wait_reader(cx, window, "the green highlight", |r| {
        r.model.marks.popover.is_some()
    })
    .await;
    let id = with_reader(cx, window, |r, _| {
        r.model.marks.popover.as_ref().unwrap().id.clone()
    });
    keys(cx, window, &["escape"]);
    let inside = point(from.x + px(3.0), from.y);
    mouse(cx, window, |r, w, cx| r.secondary_down(inside, w, cx));
    wait_reader(cx, window, "the menu of the highlight", |r| {
        r.popovers.word_menu.is_some()
    })
    .await;
    let (target, items, selection) = with_reader(cx, window, |r, _| {
        let menu = r.popovers.word_menu.as_ref().unwrap();
        (
            menu.target.clone(),
            menu.items(),
            r.model.marks.selection.clone(),
        )
    });
    assert_eq!(
        target,
        MenuTarget::Highlight {
            id: id.clone(),
            range: start..end,
            has_note: false
        }
    );
    assert_eq!(items.last(), Some(&Some(MenuItem::DeleteHighlight)));
    assert_eq!(selection, None, "a highlight's menu selects nothing");
    mouse(cx, window, |r, w, cx| {
        r.choose_menu_item(MenuItem::Copy, w, cx)
    });
    assert_eq!(clipboard(cx).as_deref(), Some(text.as_str()));
    assert!(!with_reader(cx, window, |r, _| r
        .popovers
        .word_menu
        .is_some()));
    mouse(cx, window, |r, w, cx| r.secondary_down(inside, w, cx));
    wait_reader(cx, window, "the menu again", |r| {
        r.popovers.word_menu.is_some()
    })
    .await;
    mouse(cx, window, |r, w, cx| {
        r.choose_menu_item(MenuItem::DeleteHighlight, w, cx)
    });
    wait_reader(cx, window, "the deletion from the menu", |r| {
        !r.visible_highlights().contains(&id)
    })
    .await;
    assert!(calls.count(&format!("delete {id}")) == 1);
}

pub(crate) async fn highlight_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
    width: f32,
) {
    let calls_contain = |prefix: &str| {
        calls
            .calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.starts_with(prefix))
    };
    with_reader(cx, window, |r, cx| r.go_to(0, 0, cx));
    wait_reader(cx, window, "the first spread", |r| {
        r.model.place.spread.page == 0 && r.layout(0).is_some()
    })
    .await;
    let (from, start) = fragment_point(cx, window, width, 2, 1, false);
    let (to, end) = fragment_point(cx, window, width, 2, 4, true);
    drag(cx, window, from, to);
    let (selection, open) = with_reader(cx, window, |r, _| {
        (r.model.marks.selection.clone(), r.popovers.selection_open)
    });
    assert_eq!(selection, Some(start..end));
    assert!(open, "the selection popover opens");
    assert!(!calls_contain("create "), "the release makes no highlight");
    with_reader(cx, window, |r, cx| r.pick_color(HighlightColor::Pink, cx));
    wait_reader(cx, window, "the pink highlight", |r| {
        r.visible_highlights().contains(&"mac-1".to_owned()) && r.model.marks.popover.is_some()
    })
    .await;
    assert!(calls_contain(&format!("create 0 {start}..{end} Pink None")));
    let (selection, popover) = with_reader(cx, window, |r, _| {
        (
            r.model.marks.selection.clone(),
            r.model.marks.popover.clone(),
        )
    });
    assert_eq!(selection, None);
    assert_eq!(
        popover,
        Some(popover_of("mac-1", HighlightColor::Pink, None))
    );

    with_reader(cx, window, |r, cx| r.pick_color(HighlightColor::Blue, cx));
    wait_for(cx, window, "the recolour", |_| {
        calls_contain("update mac-1 None Blue")
    })
    .await;
    let (color, popover) = with_reader(cx, window, |r, _| {
        (r.model.marks.new_color, r.model.marks.popover.clone())
    });
    assert_eq!(color, HighlightColor::Blue);
    assert_eq!(
        popover,
        Some(popover_of("mac-1", HighlightColor::Blue, None))
    );

    let edit_note = |cx: &mut AsyncApp| {
        cx.update_window(window.into(), |view, window, cx| {
            let reader = view
                .downcast::<LibraryWindow>()
                .unwrap()
                .read(cx)
                .reader
                .clone()
                .unwrap();
            reader.update(cx, |r, cx| r.edit_note(window, cx));
        })
        .unwrap();
    };
    for (i, color) in HighlightColor::ALL.into_iter().enumerate() {
        let id = format!("mac-{}", i + 2);
        let (from, start) = fragment_point(cx, window, width, 4 + i, 0, false);
        let (to, end) = fragment_point(cx, window, width, 4 + i, 2, true);
        let previous = with_reader(cx, window, |r, _| r.model.marks.new_color);
        drag(cx, window, from, to);
        assert!(with_reader(cx, window, |r, _| r.popovers.selection_open));
        if i == 0 {
            edit_note(cx);
            wait_reader(cx, window, "the new highlight with its editor", |r| {
                r.model
                    .marks
                    .popover
                    .as_ref()
                    .is_some_and(|p| p.id == id && p.editing)
            })
            .await;
            assert!(calls_contain(&format!(
                "create 0 {start}..{end} {previous:?} None"
            )));
            with_reader(cx, window, |r, cx| r.pick_color(color, cx));
        } else {
            with_reader(cx, window, |r, cx| r.pick_color(color, cx));
            wait_reader(cx, window, "the new highlight", |r| {
                r.model.marks.popover.as_ref().is_some_and(|p| p.id == id)
            })
            .await;
            assert!(calls_contain(&format!(
                "create 0 {start}..{end} {color:?} None"
            )));
            edit_note(cx);
        }
        let editing = with_reader(cx, window, |r, _| {
            r.model.marks.popover.as_ref().map(|p| p.editing)
        });
        assert_eq!(editing, Some(true));
        if i == 0 {
            cx.background_executor()
                .timer(Duration::from_millis(150))
                .await;
            let page = with_reader(cx, window, |r, _| r.model.place.spread);
            for key in ["a", "space", "b", "left", "right"] {
                cx.update_window(window.into(), |_, window, cx| {
                    window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                })
                .unwrap();
            }
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            let (text, after) = window
                .update(cx, |view, _, cx| {
                    let reader = view.reader.clone().unwrap();
                    let reader = reader.read(cx);
                    (reader.note_text(cx), reader.model.place.spread)
                })
                .unwrap();
            assert_eq!(text, "a b");
            assert_eq!(after, page);
            let note_text = |cx: &mut AsyncApp| {
                window
                    .update(cx, |view, _, cx| {
                        view.reader.clone().unwrap().read(cx).note_text(cx)
                    })
                    .unwrap()
            };
            with_reader(cx, window, |r, cx| r.set_note_text("one two three", cx));
            keys(cx, window, &["alt-backspace"]);
            assert_eq!(note_text(cx), "one two ");
            keys(cx, window, &["alt-left", "alt-left", "x", "cmd-right", "y"]);
            assert_eq!(note_text(cx), "xone two y");
            keys(cx, window, &["cmd-backspace"]);
            assert_eq!(note_text(cx), "");
            keys(cx, window, &["a", "shift-enter", "b", "cmd-backspace"]);
            assert_eq!(note_text(cx), "a\n");
            keys(cx, window, &["cmd-backspace", "cmd-left", "z"]);
            assert_eq!(note_text(cx), "za");
            assert_eq!(
                with_reader(cx, window, |r, _| r
                    .model
                    .marks
                    .popover
                    .as_ref()
                    .map(|p| p.editing)),
                Some(true)
            );
        }
        if i == 0 {
            with_reader(cx, window, |r, cx| {
                r.set_note_text("A note on the Mac.", cx)
            });
            keys(cx, window, &["enter"]);
        } else {
            with_reader(cx, window, |r, cx| {
                r.set_note_text("A note on the Mac.", cx);
                r.save_note(cx);
            });
        }
        wait_for(cx, window, "the note", |_| {
            calls_contain(&format!(
                "update {id} Some(\"A note on the Mac.\") {color:?}"
            ))
        })
        .await;
        let popover = with_reader(cx, window, |r, _| r.model.marks.popover.clone());
        assert_eq!(popover, None);
    }

    // Escape closes the editor of a new note as Cancel does: the highlight that "Add
    // note" made for it goes too.
    let (from, _) = fragment_point(cx, window, width, 3, 0, false);
    let (to, _) = fragment_point(cx, window, width, 3, 2, true);
    drag(cx, window, from, to);
    assert!(with_reader(cx, window, |r, _| r.popovers.selection_open));
    edit_note(cx);
    wait_reader(cx, window, "the editor of a new note", |r| {
        r.model
            .marks
            .popover
            .as_ref()
            .is_some_and(|p| p.id == "mac-6" && p.editing)
    })
    .await;
    cx.background_executor()
        .timer(Duration::from_millis(150))
        .await;
    keys(cx, window, &["escape"]);
    wait_for(cx, window, "the deletion of the new highlight", |_| {
        calls_contain("delete mac-6")
    })
    .await;
    let popover = with_reader(cx, window, |r, _| r.model.marks.popover.clone());
    assert_eq!(popover, None);

    wait_reader(cx, window, "the note marks", |r| {
        let marks = r.visible_note_marks();
        (2..6).all(|i| marks.contains(&format!("mac-{i}")))
    })
    .await;
    let marks = with_reader(cx, window, |r, _| r.visible_note_marks());
    assert!(!marks.contains(&"mac-1".to_owned()), "{marks:?}");
    let (on_noted, _) = fragment_point(cx, window, width, 4, 1, false);
    click_at(cx, window, on_noted);
    let popover = with_reader(cx, window, |r, _| r.model.marks.popover.clone());
    assert_eq!(
        popover,
        Some(popover_of(
            "mac-2",
            HighlightColor::ALL[0],
            Some("A note on the Mac.")
        ))
    );
    keys(cx, window, &["escape"]);
    let popover = with_reader(cx, window, |r, _| r.model.marks.popover.clone());
    assert_eq!(popover, None);
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;

    let (on_first, _) = fragment_point(cx, window, width, 2, 2, false);
    click_at(cx, window, on_first);
    let popover = with_reader(cx, window, |r, _| r.model.marks.popover.clone());
    assert_eq!(
        popover,
        Some(popover_of("mac-1", HighlightColor::Blue, None))
    );
    let page = with_reader(cx, window, |r, _| r.model.place.spread);
    click_at(cx, window, point(px(width - 40.0), px(400.0)));
    let (popover, after) = with_reader(cx, window, |r, _| {
        (r.model.marks.popover.clone(), r.model.place.spread)
    });
    assert_eq!(popover, None);
    assert_eq!(after, page);
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;
    click_at(cx, window, on_first);
    with_reader(cx, window, |r, cx| r.delete_highlight(cx));
    wait_reader(cx, window, "the deletion", |r| {
        !r.visible_highlights().contains(&"mac-1".to_owned())
    })
    .await;
    assert!(calls_contain("delete mac-1"));

    for _ in 0..3 {
        window
            .update(cx, |view, _, cx| {
                if let Some(reader) = view.reader.clone() {
                    reader.update(cx, |r, cx| r.close(cx));
                }
            })
            .unwrap();
    }
    wait_for(cx, window, "the reader to close", |v| v.reader.is_none()).await;
    window
        .update(cx, |view, window, cx| {
            view.open_annotations(window, cx);
            view.edit_annotation(0, window, cx);
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| {
            let editor = view.annotation_editor(0).expect("the note editor is open");
            editor.update(cx, |input, cx| input.set_text("Edited in the dialog.", cx));
            window.refresh();
        })
        .unwrap();
    cx.background_executor()
        .timer(Duration::from_millis(150))
        .await;
    keys(cx, window, &["enter"]);
    wait_for(cx, window, "the dialog edit", |_| {
        calls_contain("update n1 Some(\"Edited in the dialog.\")")
    })
    .await;
    window
        .update(cx, |view, _, cx| view.delete_annotation(0, cx))
        .unwrap();
    wait_for(cx, window, "the dialog deletion", |_| {
        calls_contain("delete n1")
    })
    .await;

    window
        .update(cx, |view, window, cx| {
            view.close_annotations(window, cx);
            view.open_reader(window, cx);
        })
        .unwrap();
    wait_reader(cx, window, "the reader again", |r| r.layout(0).is_some()).await;
}
