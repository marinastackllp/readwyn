//! The window checks of the library: drag and drop, the edit sheet, the shelves menu, and
//! the screens.

use super::*;

async fn drag_over(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    names: &[&str],
) -> ryn_view::import::drop::DropView {
    let paths: Vec<PathBuf> = names
        .iter()
        .map(|n| PathBuf::from("/Users/admin/Downloads").join(n))
        .collect();
    window
        .update(cx, |view, _, cx| view.drag_files(paths, cx))
        .unwrap();
    wait_for(cx, window, "the drop overlay", |v| v.drop_view().is_some()).await;
    window
        .update(cx, |view, _, _| view.drop_view().unwrap())
        .unwrap()
}

/// Drops the dragged files, then ends the drag, as GPUI reports a drop from Finder.
/// (The real drag from Finder runs in the VM through `tools/readwyn-vm`.)
fn drop_dragged(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>) {
    window
        .update(cx, |view, window, cx| {
            view.drop_files(window, cx);
            view.drag_exited(cx);
        })
        .unwrap();
}

pub(crate) async fn drop_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let adds = || {
        calls
            .calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("add "))
            .cloned()
            .collect::<Vec<_>>()
    };
    // The large library: the new books come last, far below the first line.
    let before = calls.books.lock().unwrap().len();
    assert!(before > 100);
    let last_id = calls
        .books
        .lock()
        .unwrap()
        .iter()
        .map(|b| b.id.0)
        .max()
        .unwrap();
    let new_book = |n: u64| BookId(last_id + n);

    window
        .update(cx, |view, _, cx| view.go(Screen::Notebook, cx))
        .unwrap();
    drag_over(cx, window, &["Persuasion.epub"]).await;
    window
        .update(cx, |view, _, cx| {
            view.drag_exited(cx);
            assert!(view.drop_view().is_none());
        })
        .unwrap();

    // Escape closes the overlay, also when the end of the drag never comes.
    drag_over(cx, window, &["Reading notes.docx"]).await;
    keys(cx, window, &["escape"]);
    wait_for(cx, window, "Escape to close the drop overlay", |v| {
        v.drop_view().is_none()
    })
    .await;

    let refused = drag_over(cx, window, &["Reading notes.docx", "Cover photo.heic"]).await;
    assert!(refused.refused);
    assert_eq!(refused.title, "Readwyn can't add these files");
    assert_eq!(refused.rows[0].kind, "DOCX");
    drop_dragged(cx, window);
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;
    window
        .update(cx, |view, _, _| {
            assert!(view.drop_view().is_none());
            assert_eq!(view.state.screen, Screen::Notebook);
            assert_eq!(view.state.library.rows.len(), before);
        })
        .unwrap();
    assert!(
        adds().is_empty(),
        "a refused drop added books: {:?}",
        adds()
    );

    window
        .update(cx, |view, window, cx| {
            view.go(Screen::Library, cx);
            view.focus_search(window, cx);
            window.refresh();
        })
        .unwrap();
    cx.background_executor()
        .timer(Duration::from_millis(100))
        .await;
    // The field still holds an earlier search: Cmd+A selects it, so typing replaces it.
    keys(
        cx,
        window,
        &["cmd-a", "b", "o", "o", "k", "space", "1", "2", "3"],
    );
    wait_for(cx, window, "the search", |v| {
        v.state.library.query.filter.text.as_deref() == Some("book 123")
            && v.state.library.rows.len() == 1
    })
    .await;
    window
        .update(cx, |view, _, cx| view.select_book(BookId(1123), cx))
        .unwrap();
    wait_for(cx, window, "the book", |v| v.state.screen == Screen::Book).await;
    let files = [
        "Persuasion.epub",
        "Great Expectations.mobi",
        "The Count of Monte Cristo.azw3",
        "Reading notes.docx",
        "Book 7.epub",
    ];
    let shown = drag_over(cx, window, &files).await;
    assert!(!shown.refused);
    assert_eq!(shown.title, "Drop to add 4 books to Main");
    assert_eq!(shown.rows.len(), 5);
    assert_eq!(shown.rows[3].name, "Reading notes.docx");
    assert_eq!(shown.rows[3].kind, "Skipped");
    assert!(shown.rows[3].skipped);
    assert_eq!(shown.rows[1].kind, "MOBI");
    assert_eq!(shown.rows[2].kind, "AZW3");

    drop_dragged(cx, window);
    window
        .update(cx, |view, _, _| {
            assert!(view.drop_view().is_none());
            assert_eq!(view.state.screen, Screen::Library);
        })
        .unwrap();
    wait_for(cx, window, "the dropped books", |v| !v.pulsing().is_empty()).await;
    assert_eq!(
        adds(),
        [
            "add Persuasion.epub, Great Expectations.mobi, The Count of Monte Cristo.azw3, Book 7.epub"
        ]
    );
    let (new, duplicate) = (new_book(1), BookId(1007));
    window
        .update(cx, |view, _, cx| {
            assert_eq!(
                view.state.notices.message.as_deref(),
                Some("Added 3 books to Main. 1 file skipped. 1 already in the library.")
            );
            assert_eq!(view.state.library.query.filter.text, None);
            assert_eq!(view.search_text(cx), "");
            assert_eq!(view.state.library.rows.len(), before + 3);
            let mut pulsing = view.pulsing();
            pulsing.sort();
            assert_eq!(pulsing, [duplicate, new, new_book(2), new_book(3)]);
        })
        .unwrap();
    wait_for(cx, window, "the first new book in view", |v| {
        v.book_in_view(new)
    })
    .await;
    // Three pulses of 1.2 s, then the rings are gone.
    cx.background_executor()
        .timer(Duration::from_millis(3800))
        .await;
    window
        .update(cx, |view, _, cx| {
            assert!(view.pulsing().is_empty());
            view.select_book(new, cx);
        })
        .unwrap();

    window
        .update(cx, |view, window, cx| view.open_reader(window, cx))
        .unwrap();
    wait_for(cx, window, "the reader", |v| v.reader.is_some()).await;
    let over_reader = drag_over(cx, window, &["Emma Again.epub"]).await;
    assert_eq!(over_reader.title, "Drop to add 1 book to Main");
    drop_dragged(cx, window);
    wait_for(cx, window, "the reader to close for the drop", |v| {
        v.reader.is_none() && !v.pulsing().is_empty()
    })
    .await;
    window
        .update(cx, |view, _, _| {
            assert_eq!(view.state.screen, Screen::Library);
            assert_eq!(view.pulsing(), [new_book(4)]);
        })
        .unwrap();
    wait_for(cx, window, "the reader's drop in view", |v| {
        v.book_in_view(new_book(4))
    })
    .await;
    // The pulse draws frames for 3.6 s; the window is idle after it.
    wait_for(cx, window, "the end of the pulse", |v| {
        v.pulsing().is_empty()
    })
    .await;
}

pub(crate) async fn edit_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let edits = || {
        calls
            .calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("edit "))
            .cloned()
            .collect::<Vec<_>>()
    };
    let pause = |cx: &mut AsyncApp| cx.background_executor().timer(Duration::from_millis(150));
    window
        .update(cx, |view, _, cx| view.select_book(BookId(1), cx))
        .unwrap();
    wait_for(cx, window, "Dune", |v| {
        v.state
            .book
            .detail
            .as_ref()
            .is_some_and(|d| d.row.id == BookId(1))
    })
    .await;
    keys(cx, window, &["cmd-e"]);
    wait_for(cx, window, "the sheet", |v| v.edit_open()).await;
    window
        .update(cx, |view, window, cx| {
            let form = view.edit_form().unwrap();
            assert_eq!(form.heading, "Dune · Frank Herbert");
            assert_eq!(form.summary(), "No changes");
            let title = view.edit_input("title").unwrap();
            window.focus(&gpui::Focusable::focus_handle(&title, cx));
            window.refresh();
        })
        .unwrap();
    pause(cx).await;
    keys(cx, window, &["cmd-a", "a", "r", "r", "a", "k", "i", "s"]);
    pause(cx).await;
    window
        .update(cx, |view, _, _| {
            let form = view.edit_form().unwrap();
            assert_eq!(form.values.title, "arrakis");
            assert_eq!(form.save_label(), "Save 1 change");
        })
        .unwrap();
    keys(cx, window, &["escape"]);
    wait_for(cx, window, "the discard alert", |v| v.discard_open()).await;
    window
        .update(cx, |view, window, cx| view.close_edit(window, cx))
        .unwrap();
    wait_for(cx, window, "the closed sheet", |v| !v.edit_open()).await;
    assert!(edits().is_empty(), "{:?}", edits());

    keys(cx, window, &["cmd-e"]);
    wait_for(cx, window, "the voice of the book", |v| {
        v.edit_form().is_some_and(|f| f.listen.is_some())
    })
    .await;
    window
        .update(cx, |view, window, cx| {
            let form = view.edit_form().unwrap();
            // An Australian book: Automatic picks the British voice.
            assert_eq!(form.voice_text(), "Fable");
            assert_eq!(
                form.voice_note().as_deref(),
                Some("Automatic · from the place of the story")
            );
            view.toggle_menu(Menu::Voice, cx);
            assert_eq!(view.desk.menu, Some(Menu::Voice));
            view.toggle_menu(Menu::Voice, cx);
            view.edit_form_mut()
                .unwrap()
                .set_voice(Some("natural-heart".into()));
            view.edit_changed(cx);
            assert_eq!(view.edit_form().unwrap().save_label(), "Save 1 change");
            view.save_edit(window, cx);
        })
        .unwrap();
    wait_for(cx, window, "the saved voice", |v| !v.edit_open()).await;
    assert!(
        calls
            .calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c == "voice Some(\"natural-heart\")"),
        "{:?}",
        calls.calls.lock().unwrap()
    );
    calls
        .calls
        .lock()
        .unwrap()
        .retain(|c| !c.starts_with("edit ") && !c.starts_with("voice "));

    keys(cx, window, &["cmd-e"]);
    wait_for(cx, window, "the sheet again", |v| v.edit_open()).await;
    window
        .update(cx, |view, window, cx| {
            assert_eq!(view.edit_form().unwrap().values.title, "Dune");
            let authors = view.edit_input("authors").unwrap();
            window.focus(&gpui::Focusable::focus_handle(&authors, cx));
            window.refresh();
        })
        .unwrap();
    pause(cx).await;
    keys(cx, window, &["f", "r", "a", "down", "up", "enter"]);
    pause(cx).await;
    window
        .update(cx, |view, _, cx| {
            let form = view.edit_form().unwrap();
            assert_eq!(form.values.authors, ["Frank Herbert", "Frances Hardinge"]);
            assert_eq!(view.edit_input("authors").unwrap().read(cx).text(), "");
        })
        .unwrap();
    keys(cx, window, &["x", "escape"]);
    pause(cx).await;
    window
        .update(cx, |view, window, cx| {
            assert!(view.edit_open());
            assert_eq!(view.edit_input("authors").unwrap().read(cx).text(), "");
            let title = view.edit_input("title").unwrap();
            window.focus(&gpui::Focusable::focus_handle(&title, cx));
            window.refresh();
        })
        .unwrap();
    pause(cx).await;
    keys(
        cx,
        window,
        &["cmd-a", "a", "r", "r", "a", "k", "i", "s", "enter"],
    );
    wait_for(cx, window, "the saved title", |v| {
        !v.edit_open()
            && v.state
                .book
                .detail
                .as_ref()
                .is_some_and(|d| d.row.title == "arrakis")
    })
    .await;
    assert_eq!(
        edits(),
        ["edit Some(\"arrakis\") Some([\"Frank Herbert\", \"Frances Hardinge\"])"]
    );
    // Put the book back for the checks after this one.
    calls.books.lock().unwrap()[0].title = "Dune".into();
    calls.books.lock().unwrap()[0].authors = vec!["Frank Herbert".into()];
    window.update(cx, |view, _, cx| view.refresh(cx)).unwrap();
    wait_for(cx, window, "Dune again", |v| {
        v.state
            .book
            .detail
            .as_ref()
            .is_some_and(|d| d.row.title == "Dune")
    })
    .await;

    // In the description, Return starts a new line and Cmd+Return saves. Option and
    // Command with Backspace delete a word and a line. After a save with Return, the
    // window has the keyboard focus again, so Cmd+E opens the sheet.
    keys(cx, window, &["cmd-e"]);
    wait_for(cx, window, "the sheet for the description", |v| {
        v.edit_open()
    })
    .await;
    window
        .update(cx, |view, window, cx| {
            let description = view.edit_input("description").unwrap();
            description.update(cx, |input, cx| input.set_text("Text.", cx));
            window.focus(&gpui::Focusable::focus_handle(&description, cx));
            window.refresh();
        })
        .unwrap();
    pause(cx).await;
    keys(
        cx,
        window,
        &[
            "enter",
            "s",
            "a",
            "n",
            "d",
            "space",
            "w",
            "o",
            "r",
            "m",
            "alt-backspace",
        ],
    );
    pause(cx).await;
    window
        .update(cx, |view, _, _| {
            assert!(view.edit_open(), "Return in the description does not save");
            assert_eq!(view.edit_form().unwrap().values.description, "Text.\nsand ");
        })
        .unwrap();
    keys(cx, window, &["cmd-backspace", "cmd-backspace"]);
    pause(cx).await;
    window
        .update(cx, |view, _, _| {
            assert_eq!(view.edit_form().unwrap().values.description, "Text.");
        })
        .unwrap();
    keys(cx, window, &["space", "x", "cmd-enter"]);
    wait_for(cx, window, "the saved description", |v| !v.edit_open()).await;
    assert_eq!(edits().last().map(String::as_str), Some("edit None None"));
}

/// Return in the field "New shelf" of the shelves menu presses "Add": the book goes on
/// the new shelf (`docs/features.md`, "The keyboard").
pub(crate) async fn new_shelf_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let shelved = || {
        calls
            .calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.starts_with("shelf ") && c.ends_with(" winter true"))
    };
    window
        .update(cx, |view, window, cx| {
            assert_eq!(view.state.screen, Screen::Book);
            view.toggle_menu(Menu::Shelves, cx);
            let field = view.shelf_name_input();
            window.focus(&gpui::Focusable::focus_handle(&field, cx));
            window.refresh();
        })
        .unwrap();
    cx.background_executor()
        .timer(Duration::from_millis(150))
        .await;
    keys(cx, window, &["w", "i", "n", "t", "e", "r", "enter"]);
    wait_for(cx, window, "the new shelf after Return", |_| shelved()).await;
    window
        .update(cx, |view, _, cx| {
            assert_eq!(view.shelf_name_input().read(cx).text(), "");
            view.desk.menu = None;
            cx.notify();
        })
        .unwrap();
}

pub(crate) async fn screen_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let calls_contain = |text: &str| calls.calls.lock().unwrap().iter().any(|c| c == text);
    window
        .update(cx, |view, window, cx| {
            view.toggle_menu(Menu::Sort, cx);
            window.refresh();
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| {
            assert_eq!(view.desk.menu, Some(Menu::Sort));
            view.toggle_menu(Menu::Filter, cx);
            window.refresh();
        })
        .unwrap();
    window
        .update(cx, |view, _, cx| {
            assert_eq!(view.desk.menu, Some(Menu::Filter));
            view.close_menu(cx);
            assert_eq!(view.desk.menu, None);
        })
        .unwrap();
    window
        .update(cx, |view, _, cx| {
            view.set_status_tab(Some(StatusFilter::Is(ReadingStatus::Read)), cx)
        })
        .unwrap();
    wait_for(cx, window, "the Read tab", |v| {
        v.state.library.query.filter.status == Some(StatusFilter::Is(ReadingStatus::Read))
    })
    .await;
    window
        .update(cx, |view, _, cx| view.set_status_tab(None, cx))
        .unwrap();
    wait_for(cx, window, "the All tab", |v| {
        v.state.library.query.filter.status.is_none()
    })
    .await;
    window
        .update(cx, |view, _, cx| view.go(Screen::Notebook, cx))
        .unwrap();
    wait_for(cx, window, "the notebook", |v| {
        v.state.notebook.detail.is_some() && v.annotation_input(0).is_some()
    })
    .await;
    for screen in [Screen::Notebook, Screen::Sync, Screen::Library] {
        window
            .update(cx, |view, window, cx| {
                view.go(screen, cx);
                window.refresh();
            })
            .unwrap();
        for scheme in [Scheme::Light, Scheme::Dark] {
            for accent in Accent::ALL {
                let appearance = Appearance {
                    scheme,
                    accent,
                    ..Appearance::default()
                };
                window
                    .update(cx, |view, window, cx| {
                        view.set_appearance(appearance, cx);
                        window.refresh();
                    })
                    .unwrap();
                cx.background_executor()
                    .timer(Duration::from_millis(30))
                    .await;
                let active = cx
                    .update(|cx| {
                        let t = ryn_ui::theme::active(cx);
                        (t.dark, t.accent)
                    })
                    .unwrap();
                assert_eq!(active, (scheme == Scheme::Dark, accent));
            }
        }
    }
    wait_for(cx, window, "the stored accent", |_| {
        calls_contain("accent Magenta")
    })
    .await;
    window
        .update(cx, |view, _, cx| {
            view.set_appearance(Appearance::default(), cx)
        })
        .unwrap();
    wait_for(cx, window, "Light and Cobalt again", |v| {
        v.state.appearance == Appearance::default()
    })
    .await;
    settings_window_checks(cx, window).await;
}
