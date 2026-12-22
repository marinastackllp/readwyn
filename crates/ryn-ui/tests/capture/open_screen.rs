//! The steps that open a capture screen after the library shows, as the screen match of
//! `main` goes on: the book and the windows over the library ([`open_book_screen`]), the
//! menus, the sheets, and find ([`open_menu_screen`]), and the reader
//! ([`open_reader_screen`]). A screen that no arm names opens nothing more.

use super::*;

/// The screens of the book, of the windows over the library (About, the shortcuts, the
/// scripts, Settings), of the 3D library, of the states of the library (offline, search,
/// import, pairing), of the bookmarks, of private reading, and of listening. A window over
/// the library goes into `overlay`. Any other screen goes on to [`open_menu_screen`].
pub(crate) async fn open_book_screen(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    screen: &str,
    book_end: bool,
    overlay: &mut Option<gpui::AnyWindowHandle>,
) {
    match screen {
        "book" | "book-guest" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
        }
        // The Details tab on a Guest Mac, scrolled to its end: "In the 3D library"
        // without "Change…". The scroll waits for the book of the other Mac to
        // load again.
        "book-guest-details" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.set_book_tab(BookTab::Details, window, cx)
                })
                .unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(2500))
                .await;
            window
                .update(cx, |view, _, cx| {
                    view.scroll_book_to_end();
                    cx.notify();
                })
                .unwrap();
        }
        // The tabs and the states of the book screen: `BookReview`, `BookDetails`,
        // `BookStatus`, and the remove alert of `Alerts`.
        "book-review"
        | "book-details"
        | "book-status"
        | "book-remove"
        | "book-accessibility"
        | "book-accessibility-none" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| match screen {
                    // The review box has the keyboard focus, as the user types.
                    "book-review" => view.focus_review(window, cx),
                    "book-details" => view.set_book_tab(BookTab::Details, window, cx),
                    "book-accessibility" | "book-accessibility-none" => {
                        view.set_book_tab(BookTab::Accessibility, window, cx)
                    }
                    "book-status" => view.toggle_menu(Menu::Status, cx),
                    _ => {
                        view.state.book.confirm_remove = true;
                        cx.notify();
                    }
                })
                .unwrap();
            if (screen == "book-details" || screen == "book-accessibility") && book_end {
                // `book-details-end`: the end of the tab, with "In the 3D library".
                // `book-accessibility-end`: the last groups of `BookAccessibility`.
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                window
                    .update(cx, |view, _, cx| {
                        view.scroll_book_to_end();
                        cx.notify();
                    })
                    .unwrap();
            }
        }
        // `BookRemoveFromDevice`: the alert of "Remove from device" over the Details tab of
        // Middlemarch, whose copy is on the Kobo Clara 2E.
        "book-remove-device" => {
            wait_for(cx, window, "the book and its copy on the Kobo", |v, _| {
                v.state.book.detail.is_some() && v.state.book_device_file(BookId(1)).is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| {
                    view.set_book_tab(BookTab::Details, window, cx);
                    if let Some(file) = view.state.book_device_file(BookId(1)).cloned() {
                        view.ask_remove_from_device(file, false, window, cx);
                    }
                })
                .unwrap();
        }
        // `BookSendAgain`: the alert of "Send to device again" over the Details tab of
        // Middlemarch, whose copy is on the Kobo Clara 2E.
        "book-send-again" => {
            wait_for(cx, window, "the book and its copy on the Kobo", |v, _| {
                v.state.book.detail.is_some() && v.state.book_device_file(BookId(1)).is_some()
            })
            .await;
            window
                .update(cx, |view, window, cx| {
                    view.set_book_tab(BookTab::Details, window, cx);
                    view.ask_send_again(false, window, cx);
                })
                .unwrap();
        }
        // `EditDetailsFetched`: a fetch from Open Library filled the page count, two
        // genres, and the description. `edit-discard`: the discard alert of
        // `Alerts` over the sheet with two changes.
        "edit-fetched" | "edit-fetched-end" | "edit-discard" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.open_edit(window, cx);
                    if screen.starts_with("edit-fetched") {
                        // The new cover from Open Library comes with the fetch.
                        let cover = cover_of("Middlemarch").map(|path| CoverImage {
                            bytes: std::fs::read(path).unwrap(),
                            extension: "jpg".into(),
                            width: 288,
                            height: 475,
                            origin: CoverOrigin::Fetched("openlibrary".into()),
                            replaces: None,
                        });
                        let lookup = MetadataLookup {
                            sources_used: vec!["openlibrary".into(), "google".into()],
                            page_count: Some(880),
                            genres: vec!["Victorian".into(), "Romance".into()],
                            cover: cover.clone(),
                            field_sources: BTreeMap::from([
                                ("pages".into(), "Open Library".into()),
                                ("genres".into(), "Open Library".into()),
                                ("description".into(), "Open Library".into()),
                                ("cover".into(), "Open Library".into()),
                            ]),
                            ..MetadataLookup::default()
                        };
                        let description = "Middlemarch follows the lives of the people of a Midlands town as their hopes for marriage, work and reform meet the slow weight of ordinary life. At its centre are Dorothea Brooke and the young doctor Tertius Lydgate.";
                        view.edit_form_mut()
                            .unwrap()
                            .apply_lookup(&lookup, Some(description.into()));
                        // As the fetch of the sheet does: the sheet shows the cover.
                        view.set_cover(cover, Some("Open Library".into()), cx);
                        if screen == "edit-fetched" {
                            view.toggle_menu(Menu::Cover, cx);
                        } else {
                            // `edit-fetched-end`: the rest of the form, with the
                            // fetched genres and description.
                            let input = view.edit_input("description").unwrap();
                            window.focus(&input.focus_handle(cx));
                        }
                    } else {
                        let form = view.edit_form_mut().unwrap();
                        form.values.title = "Middlemarch".into();
                        form.values.published = "1871".into();
                    }
                    view.edit_changed(cx);
                    if screen == "edit-discard" {
                        view.cancel_edit(window, cx);
                    }
                })
                .unwrap();
            if screen == "edit-fetched-end" {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                window
                    .update(cx, |_, window, cx| {
                        window.dispatch_action(Box::new(ryn_ui::input::DocumentEnd), cx)
                    })
                    .unwrap();
            }
        }
        // "Fetch a cover" with both sizes (`CoversFetch.dc.html`), and a
        // smaller cover (`CoversFetchSmaller.dc.html`), over the two changes of
        // `EditDetails.dc.html`.
        "covers-fetch" | "covers-fetch-smaller" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.open_edit(window, cx);
                    let form = view.edit_form_mut().unwrap();
                    form.values.title = "Middlemarch".into();
                    form.values.published = "1871".into();
                    let (size, now) = if screen == "covers-fetch" {
                        ((882, 1200), (320, 500))
                    } else {
                        ((320, 500), (882, 1200))
                    };
                    let cover = cover_of("Middlemarch").map(|path| CoverImage {
                        bytes: std::fs::read(path).unwrap(),
                        extension: "jpg".into(),
                        width: size.0,
                        height: size.1,
                        origin: CoverOrigin::Fetched("openlibrary".into()),
                        replaces: Some(CoverSize {
                            width: now.0,
                            height: now.1,
                        }),
                    });
                    view.set_cover(cover, Some("Open Library".into()), cx);
                    view.edit_changed(cx);
                })
                .unwrap();
        }
        "covers-running" => {
            wait_for(cx, window, "the search for covers", |v, _| {
                !v.state.library.extras.jobs.is_empty()
            })
            .await;
        }
        "book-menu-reading" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, _, cx| view.toggle_menu(Menu::More, cx))
                .unwrap();
        }
        "about" => {
            let about = cx
                .update(ryn_ui::about::open)
                .unwrap()
                .expect("About Readwyn opens");
            *overlay = Some(about.into());
        }
        // The window "Keyboard shortcuts" (`LinuxKeyboardShortcuts.dc.html`).
        "shortcuts" => {
            let shortcuts = cx
                .update(ryn_ui::shortcuts::open)
                .unwrap()
                .expect("Keyboard shortcuts opens");
            *overlay = Some(shortcuts.into());
        }
        // Every letter of the Latin languages in each face of the UI
        // (`docs/ui/components.md`, "The fonts of the scripts"; no board).
        "latin-letters" => {
            let letters = cx
                .update(|cx| {
                    let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
                    cx.open_window(
                        WindowOptions {
                            window_bounds: Some(WindowBounds::Windowed(bounds)),
                            ..WindowOptions::default()
                        },
                        |_, cx| cx.new(|_| LatinLetters),
                    )
                })
                .unwrap()
                .expect("the window of the letters opens");
            *overlay = Some(letters.into());
        }
        // The forms of the Han characters in each language (`docs/ui/components.md`, "The
        // fonts of the scripts"; no board).
        "han-forms" => {
            let forms = cx
                .update(|cx| {
                    let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
                    cx.open_window(
                        WindowOptions {
                            window_bounds: Some(WindowBounds::Windowed(bounds)),
                            ..WindowOptions::default()
                        },
                        |_, cx| cx.new(|_| HanForms),
                    )
                })
                .unwrap()
                .expect("the window of the forms opens");
            *overlay = Some(forms.into());
        }
        other if settings_tab(other).is_some() => {
            let settings = open_settings(cx, other).await;
            *overlay = Some(settings.into());
        }
        // `Library3dFailed.dc.html`: the VM can draw the scene, so the capture gives the
        // renderer an error (`docs/library/3d.md`, "When the 3D library cannot open").
        "library-3d-failed" => {
            wait_for(cx, window, "the 3D library", |v, _| v.library3d.is_some()).await;
            let l3d = window
                .update(cx, |v, _, _| v.library3d.clone().unwrap())
                .unwrap();
            cx.update(|cx| {
                l3d.update(cx, |l, cx| {
                    l.fail_renderer("the capture of the state failed", cx)
                })
            })
            .unwrap();
            wait_for(cx, window, "the state failed", |v, cx| {
                v.library3d
                    .as_ref()
                    .is_some_and(|l| l.read(cx).failed().is_some())
            })
            .await;
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
        }
        other if other.starts_with("library-3d") && other != "library-3d-off" => {
            wait_for(cx, window, "the 3D library", |v, cx| {
                v.library3d.as_ref().is_some_and(|l| l.read(cx).shown())
            })
            .await;
            let l3d = window
                .update(cx, |v, _, _| v.library3d.clone().unwrap())
                .unwrap();
            let slot = |cx: &mut AsyncApp, id: u64| {
                cx.update(|cx| {
                    l3d.read(cx)
                        .library
                        .as_ref()
                        .unwrap()
                        .slot_of(BookId(id))
                        .unwrap()
                })
                .unwrap()
            };
            match other {
                "library-3d-walk" => {
                    cx.update(|cx| l3d.update(cx, |l, cx| l.lock_pointer(cx)))
                        .unwrap();
                }
                "library-3d-search" => {
                    window
                        .update(cx, |_, window, cx| {
                            l3d.update(cx, |l, cx| {
                                l.open_search(window, cx);
                                l.set_search_text("ostr", cx);
                            })
                        })
                        .unwrap();
                }
                // The shelf navigation (`Library3dKeyboard.dc.html`): the caption and
                // the outline of the book in front.
                "library-3d-keyboard" | "library-3d-keyboard-strong" => {
                    let slot = slot(cx, 1);
                    cx.update(|cx| l3d.update(cx, |l, cx| l.walk_to_book(slot, cx)))
                        .unwrap();
                    wait_for(cx, window, "the walk to the book", |v, cx| {
                        v.library3d
                            .as_ref()
                            .is_some_and(|l| !l.read(cx).is_moving())
                    })
                    .await;
                }
                "library-3d-book" | "library-3d-book-guest" => {
                    let id = if other == "library-3d-book" { 1 } else { 2 };
                    let slot = slot(cx, id);
                    // The camera in front of the book, then the book in the hand.
                    cx.update(|cx| l3d.update(cx, |l, cx| l.glide_to(slot, true, cx)))
                        .unwrap();
                    cx.background_executor()
                        .timer(Duration::from_millis(2500))
                        .await;
                }
                _ => {}
            }
            cx.background_executor()
                .timer(Duration::from_millis(1500))
                .await;
        }
        // `LibraryOffline.dc.html`: a click on Persuasion, which is not available
        // offline, gave the toast.
        "offline" => {
            wait_for(cx, window, "the offline books", |v, _| {
                !v.state.library.offline.is_empty() && !v.state.library.extras.pending.is_empty()
            })
            .await;
            window
                .update(cx, |view, _, cx| {
                    view.state.note_book_away(BookId(4));
                    cx.notify();
                })
                .unwrap();
        }
        "search" => {
            wait_for(cx, window, "the search", |v, _| {
                v.state.library.rows.len() == 2
            })
            .await;
        }
        "import" | "import-sandbox" => {
            wait_for(cx, window, "the scan", |v, _| !v.is_busy()).await;
        }
        // The last book of `ImportDevice.dc.html` that can come in has no tick.
        "import-device" => {
            wait_for(cx, window, "the books of the e-reader", |v, _| !v.is_busy()).await;
            window
                .update(cx, |view, _, cx| {
                    if let Some(form) = view.device_import_form_mut() {
                        form.press(3);
                    }
                    cx.notify();
                })
                .unwrap();
        }
        "import-progress" | "import-device-running" => {
            wait_for(cx, window, "the import", |v, _| {
                !v.state.library.extras.jobs.is_empty()
            })
            .await;
        }
        "status-stack" => {
            wait_for(cx, window, "the import and the changes", |v, _| {
                !v.state.library.extras.jobs.is_empty()
                    && !v.state.library.extras.pending.is_empty()
            })
            .await;
        }
        "pair-request" => {
            wait_for(cx, window, "the request", |v, _| {
                !v.state.server.macs.requests.is_empty()
            })
            .await;
        }
        "switcher-remote" => {
            wait_for(cx, window, "the libraries", |v, _| {
                v.state.library.extras.this_mac_libraries.is_some()
            })
            .await;
        }
        // The bookmarks of the reader (`ReaderBookmarks*`, `ReaderBookmarkSpread`,
        // `ReaderPrivateBookmarks`, `ReaderScrollBookmark`).
        other if bookmark_screen(other) => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            let private = screen == "reader-bookmarks-private";
            window
                .update(cx, |view, _, cx| view.open_reader_as(private, cx))
                .unwrap();
            wait_for(cx, window, "the reader", |v, cx| {
                v.reader
                    .as_ref()
                    .is_some_and(|r| r.read(cx).layout(0).is_some())
            })
            .await;
            let reader = window
                .update(cx, |v, _, _| v.reader.clone().unwrap())
                .unwrap();
            cx.update(|cx| {
                reader.update(cx, |r, cx| match screen {
                    "reader-scroll-bookmark" => {
                        r.set_settings(
                            ReaderSettings {
                                view: ReadingView::Scroll,
                                ..r.model.doc.settings
                            },
                            cx,
                        );
                        r.go_to(SCROLL_XX, 0, cx);
                    }
                    "reader-bookmark-spread" => r.go_to(2, 0, cx),
                    _ => {
                        r.go_to(2, chapter().highlights[0].start, cx);
                        r.toggle_contents(cx);
                        r.show_contents_tab(ContentsTab::Bookmarks, cx);
                        if screen == "reader-bookmarks-remove" {
                            r.panels.bookmark_hover = Some("brooke".into());
                        }
                    }
                })
            })
            .unwrap();
        }
        // The reader in private reading, with a released selection: its popover
        // offers Copy and Find only.
        "reader-private" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, _, cx| view.open_reader_as(true, cx))
                .unwrap();
            wait_for(cx, window, "the reader", |v, cx| {
                v.reader
                    .as_ref()
                    .is_some_and(|r| r.read(cx).layout(0).is_some())
            })
            .await;
            let reader = window
                .update(cx, |v, _, _| v.reader.clone().unwrap())
                .unwrap();
            cx.update(|cx| {
                reader.update(cx, |r, cx| {
                    let start = chapter().highlights[0].start;
                    r.go_to(0, start, cx);
                })
            })
            .unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            cx.update(|cx| {
                reader.update(cx, |r, cx| {
                    let h = &chapter().highlights[1];
                    r.model.marks.selection = Some(h.end + 1..h.end + 40);
                    r.popovers.selection_open = true;
                    cx.notify();
                })
            })
            .unwrap();
        }
        // `BookAudiobook*.dc.html`: the … menu with Create audiobook, then the
        // audiobook under the cover.
        other if listen_samples::is_book_screen(other) => {
            wait_for(cx, window, "the audiobook", |v, _| {
                v.state.book.audiobook_of(BookId(1)).is_some()
            })
            .await;
            if other == "book-audiobook" {
                window
                    .update(cx, |view, _, cx| view.toggle_menu(Menu::More, cx))
                    .unwrap();
            }
            // `BookAudiobookVoice.dc.html`: the sheet of the voice over the book.
            if other == "book-audiobook-voice" {
                window
                    .update(cx, |view, _, cx| {
                        view.state.book.ask_audiobook_voice(BookId(1));
                        cx.notify();
                    })
                    .unwrap();
            }
        }
        // `ReaderListen*.dc.html`: the offer of a voice, then the player bar.
        other if listen_samples::is_reader_screen(other) => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| view.open_reader(window, cx))
                .unwrap();
            wait_for(cx, window, "the reader", |v, cx| {
                v.reader
                    .as_ref()
                    .is_some_and(|r| r.read(cx).layout(0).is_some())
            })
            .await;
            let reader = window
                .update(cx, |v, _, _| v.reader.clone().unwrap())
                .unwrap();
            let screen = other.to_owned();
            let (at, _) = reading_place(&screen);
            let place = chapter_at(&screen, at);
            window
                .update(cx, |_, _, cx| {
                    reader.update(cx, |r, cx| {
                        if mid_book(&screen) {
                            r.go_to(at, place.highlights[0].start, cx);
                        }
                        listen_samples::set_reader(&screen, &place, r, cx);
                        cx.notify();
                    })
                })
                .unwrap();
        }
        // The menu of a book over the library waits for the details of the book, its
        // audiobook ("Create audiobook…"), and its file on the Kobo ("Remove from
        // device").
        _ => open_menu_screen(cx, window, screen).await,
    }
}

/// The screens of the menus of a book, of the split, of the edit sheet, of find, of a file
/// that opens, and of the offers of a language. Any other screen goes on to
/// [`open_reader_screen`].
async fn open_menu_screen(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>, screen: &str) {
    match screen {
        "library-book-menu" => {
            wait_for(cx, window, "the book and its menu", |v, _| {
                v.state.book.detail.is_some()
                    && v.state.book.audiobook_of(BookId(1)).is_some()
                    && !v.state.book.device_files_of(BookId(1)).is_empty()
            })
            .await;
        }
        "book-menu" | "split-menu" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, _, cx| view.toggle_menu(Menu::More, cx))
                .unwrap();
        }
        // The submenus of "More actions" (`BookMenuShelf`, `BookMenuRating`).
        "book-menu-shelf" | "book-menu-rating" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, _, cx| view.toggle_menu(Menu::More, cx))
                .unwrap();
            // The submenu opens beside its item, where the menu drew it.
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            let shelf = screen == "book-menu-shelf";
            window
                .update(cx, |view, _, cx| {
                    if shelf {
                        view.open_more_shelves(cx)
                    } else {
                        view.open_more_rating(cx)
                    }
                })
                .unwrap();
        }
        // The submenus that open on a rest of the pointer (`BookMenu`, `BookMenuRating`,
        // `BookMenuShelf`, `docs/ui/components.md`, "ui::menu").
        screen if screen.starts_with("book-menu-rest-") => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, _, cx| view.toggle_menu(Menu::More, cx))
                .unwrap();
            pause(cx, 300).await;
            rest_steps(cx, window, screen.trim_start_matches("book-menu-rest-")).await;
        }
        // `BookMenuSendProgress`, `BookMenuSendProgressOff`: the menu with "Send progress
        // to Goodreads"; `BookSendProgress`: its alert.
        "book-menu-send-progress" | "book-menu-send-progress-off" | "book-send-progress" => {
            wait_for(cx, window, "the book and the services", |v, _| {
                v.state.book.detail.is_some() && !v.state.sync.services.is_empty()
            })
            .await;
            window
                .update(cx, |view, _, cx| {
                    if screen == "book-send-progress" {
                        view.state.ask_send_progress("goodreads");
                        cx.notify();
                    } else {
                        view.toggle_menu(Menu::More, cx);
                    }
                })
                .unwrap();
        }
        // Five stars for Middlemarch, which the library refuses: the four stars come back,
        // and the error toast says why (`BookRatingRefused`).
        "book-rating-refused" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, _, cx| view.set_rating(Some(10), cx))
                .unwrap();
            wait_for(cx, window, "the error toast", |v, _| {
                v.state.notices.is_error && v.state.notices.message.is_some()
            })
            .await;
        }
        // The poll of the server takes two books whose offline changes Sid’s iMac
        // refused: one error toast names them (`LibraryOfflineRefused`).
        "library-offline-refused" => {
            wait_for(cx, window, "the books", |v, _| v.state.library.loaded).await;
            wait_for(cx, window, "the error toast", |v, _| {
                v.state.notices.is_error && v.state.notices.message.is_some()
            })
            .await;
        }
        // A finished Middlemarch: its status menu (`BookStatusReread`), and the page
        // after Reading, with the toast and the new read (`BookReread`).
        "book-status-reread" | "book-reread" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            let reread = screen == "book-reread";
            window
                .update(cx, |view, _, cx| {
                    let at = |text: &str| {
                        Timestamp::parse_rfc3339(&format!("{text}T12:00:00Z")).unwrap()
                    };
                    let read = |number, started, finished| ReadRecord {
                        number,
                        started: Some(at(started)),
                        finished: Some(at(finished)),
                        outcome: ReadOutcome::Finished,
                        rating: Some(16),
                    };
                    let mut said = None;
                    if let Some(detail) = view.state.book.detail.as_mut() {
                        detail.row.percent_read = Some(100.0);
                        detail.row.status = Some(ReadingStatus::Read);
                        detail.reads = vec![
                            read(1, "2019-03-12", "2019-05-30"),
                            read(2, "2026-10-02", "2026-10-12"),
                        ];
                        if reread {
                            said = ryn_view::book::reread_said(
                                detail,
                                Some(ReadingStatus::Read),
                                Some(ReadingStatus::CurrentlyReading),
                            );
                            detail.row.status = Some(ReadingStatus::CurrentlyReading);
                            detail.reads.push(ReadRecord {
                                number: 3,
                                started: Some(at("2026-10-17")),
                                finished: None,
                                outcome: ReadOutcome::InProgress,
                                rating: None,
                            });
                        }
                    }
                    match said {
                        Some(words) => view.state.checked(words),
                        None => view.toggle_menu(Menu::Status, cx),
                    }
                    cx.notify();
                })
                .unwrap();
        }
        // "More actions" of Middlemarch over the grid and over the list
        // (`LibraryBookMenuKey`, `LibraryListBookMenu`).
        "library-book-menu-key" | "library-list-book-menu" => {
            wait_for(cx, window, "the books", |v, _| v.state.library.loaded).await;
            window
                .update(cx, |view, _, cx| {
                    view.open_book_menu_over_library(BookId(1), cx)
                })
                .unwrap();
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
        }
        // The split sheet of Middlemarch (`EpubSplit.dc.html`).
        "split" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, _, cx| {
                    view.open_split_with(split_form(), cx);
                })
                .unwrap();
        }
        // No entry has entries under it (`EpubSplitNone.dc.html`).
        "split-none" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, _, cx| {
                    view.open_split_with(split_none_form(), cx);
                })
                .unwrap();
        }
        // The preview: the title and the published date changed, with "More details"
        // closed. `edit-more` (`EditDetailsMore.dc.html`): "More details" open, at the end of
        // the scroll. `edit-voice` (`EditDetailsVoice.dc.html`): "More details" open and the
        // Voice menu open over its field. `edit-section` (`EditDetailsSection.dc.html`): the
        // sheet at its end with the section menu open; `edit-section-closed`: the same with
        // the menu closed.
        "edit"
        | "edit-more"
        | "edit-cover"
        | "edit-voice"
        | "edit-section"
        | "edit-section-closed" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.open_edit(window, cx);
                    let form = view.edit_form_mut().unwrap();
                    form.values.title = "Middlemarch".into();
                    form.values.published = "1871".into();
                    view.edit_changed(cx);
                    if screen == "edit-cover" {
                        view.toggle_menu(Menu::Cover, cx);
                    }
                    if screen == "edit-more" {
                        view.toggle_edit_more(window, cx);
                        view.scroll_edit_to_end();
                    }
                    if screen == "edit-voice" {
                        view.toggle_edit_more(window, cx);
                        // The Voice field low in the body, as on the board: its menu
                        // opens over it.
                        view.scroll_edit_to(263.);
                        view.toggle_menu(Menu::Voice, cx);
                    }
                    if screen == "edit-section" {
                        view.show_section_menu(cx);
                    }
                    if screen == "edit-section-closed" {
                        view.toggle_edit_more(window, cx);
                        view.scroll_edit_to_end();
                    }
                })
                .unwrap();
        }
        // `EditDetailsSpine.dc.html`: the changes of the preview, a chosen spine image,
        // and the "Change spine" menu open.
        "edit-spine" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.open_edit(window, cx);
                    let form = view.edit_form_mut().unwrap();
                    form.values.title = "Middlemarch".into();
                    form.values.published = "1871".into();
                    view.edit_changed(cx);
                    // The spine is in "More details", at the end of the scroll.
                    view.toggle_edit_more(window, cx);
                    view.scroll_edit_to_end();
                    view.load_spine(SpineSource::File("/Users/me/Pictures/spine.png".into()), cx);
                })
                .unwrap();
            wait_for(cx, window, "the spine", |v, _| {
                v.edit_form().is_some_and(|f| f.spine.is_some())
            })
            .await;
            window
                .update(cx, |view, _, cx| view.toggle_menu(Menu::Spine, cx))
                .unwrap();
        }
        // The preview: the title in Tamil, Tamil as the language, and "Kal"
        // typed in Authors.
        "edit-authors" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| {
                    view.open_edit(window, cx);
                    let form = view.edit_form_mut().unwrap();
                    form.values.title = "பொன்னியின் செல்வன்".into();
                    form.values.authors.clear();
                    form.values.language = Some("tam".into());
                    view.edit_changed(cx);
                    let authors = view.edit_input("authors").unwrap();
                    authors.update(cx, |input, cx| input.set_text("Kal", cx));
                    window.focus(&authors.focus_handle(cx));
                })
                .unwrap();
        }
        // The reader with the find bar on "heart": the current match is the one in
        // "faintness of heart", as in the `ReaderFind` preview. "find" opens the list.
        // "find-back" reads at the last match before the search, so the bottom
        // line offers the way back to it (`BackToReading`).
        "find" | "find-closed" | "find-back" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| view.open_reader(window, cx))
                .unwrap();
            wait_for(cx, window, "the reader", |v, cx| {
                v.reader
                    .as_ref()
                    .is_some_and(|r| r.read(cx).layout(0).is_some())
            })
            .await;
            let reader = window
                .update(cx, |v, _, _| v.reader.clone().unwrap())
                .unwrap();
            // `ReaderFind.dc.html`: the match on the spread of the place.
            let (chapter_index, round) = reading_place(screen);
            let place = chapter_for(screen);
            let round_start = match &place.blocks[round] {
                RenderBlock::Text(text) => match &text.inlines[0] {
                    Inline::Text(run) => run.start,
                    _ => 0,
                },
                _ => 0,
            };
            // `ReaderFind.dc.html`: the current match is the second, in "the
            // squirrel’s heart".
            let current = if screen == "find" {
                "squirrel’s "
            } else {
                "faintness of "
            };
            let at = spread_matches(screen, "heart")
                .into_iter()
                .find(|m| {
                    m.start >= round_start && chapter_context(screen, m).before.ends_with(current)
                })
                .map(|m| (m.chapter, m.start));
            let list = screen == "find";
            // `ReaderFind.dc.html` read elsewhere before the search: the bar of the
            // reader offers "Back to" the page of the reading.
            // "find": the reading was some chapters before the match ("Back to
            // p. 143": the third page of the eleventh chapter).
            let (reading_chapter, reading) = match screen {
                "find" => (
                    MID_CHAPTER - 3,
                    chapter_at(screen, MID_CHAPTER - 3).length / 7,
                ),
                "find-back" => (
                    chapter_index,
                    chapter_matches(screen, "heart").last().unwrap().start,
                ),
                _ => (chapter_index, chapter().highlights[0].start),
            };
            cx.update(|cx| {
                reader.update(cx, |r, cx| {
                    r.go_to(reading_chapter, reading, cx);
                    r.start_find("heart", at, list, cx);
                })
            })
            .unwrap();
            // `ReaderFind.dc.html`: each row names a page ("p. 262"), also the row
            // of a match in a chapter that is not laid out. Its page is the estimate
            // of the page counts of the chapters (`ReaderModel::page_of`), so the
            // list waits for the count of every chapter.
            if list {
                wait_for(cx, window, "the page counts", |v, cx| {
                    v.reader
                        .as_ref()
                        .is_some_and(|r| !r.read(cx).model.counts_missing())
                })
                .await;
            }
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
        }
        // A book file from the desktop: the file arrives as the system gives it.
        "reader-opened-file"
        | "reader-opened-libraries"
        | "reader-opened-noadd"
        | "reader-opened-select"
        | "reader-opened-bookmarks"
        | "reader-opened-other"
        | "comic-opened-file"
        | "comic-opened-bookmarks"
        | "library-file-error" => {
            wait_for(cx, window, "the libraries", |v, _| v.state.library.loaded).await;
            let file = PathBuf::from("/Users/admin/Downloads/Frankenstein.epub");
            window
                .update(cx, |view, _, cx| view.open_book_files(vec![file], cx))
                .unwrap();
            if screen == "library-file-error" {
                wait_for(cx, window, "the toast", |v, _| {
                    v.state.notices.message.is_some()
                })
                .await;
            } else if screen.starts_with("comic-opened") {
                wait_for(cx, window, "the comic", |v, _| v.comic.is_some()).await;
                if screen == "comic-opened-bookmarks" {
                    window
                        .update(cx, |view, _, cx| {
                            let comic = view.comic.clone().unwrap();
                            comic.update(cx, |comic, cx| comic.toggle_bookmarks(cx));
                        })
                        .unwrap();
                }
            } else {
                wait_for(cx, window, "the reader", |v, cx| {
                    v.reader
                        .as_ref()
                        .is_some_and(|r| r.read(cx).layout(0).is_some())
                })
                .await;
                let reader = window
                    .update(cx, |v, _, _| v.reader.clone().unwrap())
                    .unwrap();
                let screen = screen.to_owned();
                cx.update(|cx| {
                    reader.update(cx, |r, cx| {
                        match screen.as_str() {
                            "reader-opened-libraries" => {
                                r.model.doc.file.as_mut().unwrap().menu = true;
                            }
                            "reader-opened-select" => {
                                r.model.marks.selection = Some(40..120);
                                r.popovers.selection_open = true;
                            }
                            "reader-opened-bookmarks" => {
                                r.panels.panel = Some(ryn_ui::reader::ReaderPanel::Contents);
                                r.panels.contents_tab = ContentsTab::Bookmarks;
                            }
                            _ => {}
                        }
                        cx.notify();
                    })
                })
                .unwrap();
            }
        }
        other if other.starts_with("library-language-offer") => {
            wait_for(cx, window, "the offer of a language", |v, _| {
                v.state.languages.setting.is_some()
            })
            .await;
        }
        "reader-script-offer" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| view.open_reader(window, cx))
                .unwrap();
            wait_for(cx, window, "the reader", |v, cx| {
                v.reader
                    .as_ref()
                    .is_some_and(|r| r.read(cx).layout(0).is_some())
            })
            .await;
        }
        _ => open_reader_screen(cx, window, screen).await,
    }
}

/// `ReaderFullScreen*.dc.html`: the bars hide, and on `-top` and `-bottom` the pointer at
/// that edge shows one bar. The window keeps its size, as the boards (1280 × 800): the
/// mode starts as if the window became full screen.
fn full_screen(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    reader: gpui::Entity<ryn_ui::reader::ReaderView>,
    screen: &str,
) {
    use ryn_view::reader::geometry::{FOOTER_HEIGHT, TOOLBAR_HEIGHT};
    window
        .update(cx, |_, window, cx| {
            reader.update(cx, |r, cx| {
                let _ = r.full_screen.state.toggle(false);
                let height = f32::from(window.viewport_size().height);
                let edge = match screen {
                    "reader-full-screen-top" => Some(0.),
                    "reader-full-screen-bottom" => Some(height - 1.),
                    _ => None,
                };
                if let Some(y) = edge {
                    r.full_screen.state.pointer(
                        y,
                        height,
                        (TOOLBAR_HEIGHT, FOOTER_HEIGHT),
                        std::time::Instant::now(),
                    );
                }
                cx.notify();
            })
        })
        .unwrap();
}

/// The screens of the reader and of the lookup.
async fn open_reader_screen(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>, screen: &str) {
    match screen {
        "reader"
        | "reader-note"
        | "reader-full-screen"
        | "reader-full-screen-top"
        | "reader-full-screen-bottom" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| view.open_reader(window, cx))
                .unwrap();
            wait_for(cx, window, "the reader", |v, cx| {
                v.reader
                    .as_ref()
                    .is_some_and(|r| r.read(cx).layout(0).is_some())
            })
            .await;
            // The spread with the highlights, and the popover of the second one.
            let reader = window
                .update(cx, |v, _, _| v.reader.clone().unwrap())
                .unwrap();
            let (at, _) = reading_place(screen);
            let place = chapter_for(screen);
            cx.update(|cx| {
                reader.update(cx, |r, cx| {
                    r.go_to(at, place.highlights[0].start, cx);
                })
            })
            .unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            if screen.starts_with("reader-full-screen") {
                full_screen(cx, window, reader, screen);
                return;
            }
            cx.update(|cx| {
                reader.update(cx, |r, cx| {
                    // `Reader.dc.html`: the popover of the pink highlight; `ReaderNote`:
                    // the note of the blue one.
                    let h = place.highlights.get(2).unwrap_or(&place.highlights[1]);
                    r.model.marks.popover = Some(HighlightPopover {
                        id: h.id.clone(),
                        color: h.color,
                        note: h.note.clone(),
                        editing: false,
                    });
                    cx.notify();
                })
            })
            .unwrap();
            if screen == "reader-note" {
                window
                    .update(cx, |_, window, cx| {
                        reader.update(cx, |r, cx| r.edit_note(window, cx));
                    })
                    .unwrap();
            }
        }
        "footnote-long"
        | "footnote-long-end"
        | "reader-note-long"
        | "reader-head-long"
        | "reader-title-long"
        | "reader-settings"
        | "reader-text-sepia"
        | "reader-text-fonts"
        | "reader-text-spacing"
        | "reader-text-added"
        | "reader-text-layout"
        | "reader-error-long"
        | "reader-wide"
        | "reader-table"
        | "reader-poetry"
        | "reader-maths"
        | "reader-contents"
        | "reader-contents-narrow-margins"
        | "reader-contents-one-page"
        | "reader-contents-one-page-narrow-margins"
        | "reader-contents-curl"
        | "reader-contents-slide"
        | "reader-light"
        | "reader-link-focus"
        | "reader-web-link"
        | "reader-footnote-focus"
        | "reader-footnote-end"
        | "reader-select"
        | "reader-highlight-deleted"
        | "reader-back-after-jump"
        | "reader-scroll"
        | "reader-scroll-contents"
        | "reader-highlights" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| view.open_reader(window, cx))
                .unwrap();
            wait_for(cx, window, "the reader", |v, cx| {
                v.reader
                    .as_ref()
                    .is_some_and(|r| r.read(cx).layout(0).is_some())
            })
            .await;
            let reader = window
                .update(cx, |v, _, _| v.reader.clone().unwrap())
                .unwrap();
            let note = (1..=30)
                .map(|n| format!("Line {n} of a long note about this passage."))
                .collect::<Vec<_>>()
                .join("\n");
            window
                .update(cx, |_, window, cx| {
                    reader.update(cx, |r, cx| {
                        match screen {
                            "footnote-long" | "footnote-long-end" => {
                                r.popovers.footnote = Some(
                                    "This note is long, as the notes of a scholarly edition can be: it explains a word, quotes a letter, and names the sources. "
                                        .repeat(25),
                                );
                            }
                            "reader-note-long" => {
                                let h = &chapter().highlights[1];
                                r.go_to(0, chapter().highlights[0].start, cx);
                                r.model.marks.popover = Some(HighlightPopover {
                                    id: h.id.clone(),
                                    color: h.color,
                                    note: Some(note),
                                    editing: false,
                                });
                                r.edit_note(window, cx);
                            }
                            "reader-settings" | "reader-text-sepia"
                            | "reader-text-fonts" | "reader-text-spacing"
                            | "reader-text-added" | "reader-text-layout" => {
                                use ryn_ui::reader::text::TextRow;
                                r.go_to(0, chapter().highlights[0].start, cx);
                                let mut settings = r.model.doc.settings;
                                let row = match screen {
                                    "reader-text-sepia" => {
                                        settings.page_theme = PageTheme::Sepia;
                                        None
                                    }
                                    "reader-text-fonts" => {
                                        settings.font = ReaderFont::Atkinson;
                                        Some(TextRow::Font)
                                    }
                                    "reader-text-spacing" => {
                                        settings.letter_spacing = TextSpacing::Wide;
                                        settings.word_spacing = TextSpacing::Wide;
                                        Some(TextRow::Spacing)
                                    }
                                    "reader-text-added" => {
                                        settings.font = ReaderFont::Added(ADDED_FONT);
                                        Some(TextRow::Font)
                                    }
                                    "reader-text-layout" => Some(TextRow::Layout),
                                    _ => None,
                                };
                                r.set_settings(settings, cx);
                                r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
                                if row.is_some() {
                                    r.open_customize(row, cx);
                                }
                                if screen == "reader-text-added" {
                                    r.model.doc.font_error = Some(ryn_text::text!(
                                        "reader-font-failed",
                                        name = "notes.ttf",
                                        reason = ryn_text::text!("formats-font-not-a-font")
                                    ));
                                }
                            }
                            "reader-contents" => r.toggle_contents(cx),
                            // The contents panel with Narrow margins, with one page always,
                            // and with a turn of Curl or Slide (`docs/reading/reader.md`,
                            // "The pages and the turn buttons"): no text lies under the
                            // panel. These screens have no board: each is a manual look, at
                            // the width of its case (`contents_case_width`).
                            "reader-contents-narrow-margins"
                            | "reader-contents-one-page"
                            | "reader-contents-one-page-narrow-margins"
                            | "reader-contents-curl"
                            | "reader-contents-slide" => {
                                let mut settings = r.model.doc.settings;
                                if screen.ends_with("narrow-margins") {
                                    settings.margins = ReaderMargins::Narrow;
                                }
                                settings.always_one_page |= screen.contains("one-page");
                                match screen {
                                    "reader-contents-curl" => settings.page_turn = PageTurn::Curl,
                                    "reader-contents-slide" => {
                                        settings.page_turn = PageTurn::Slide;
                                    }
                                    _ => {}
                                }
                                r.set_settings(settings, cx);
                                r.toggle_contents(cx);
                            }
                            // `ReaderHighlights`: the tab Highlights, with the focus on
                            // the first highlight of Chapter XX.
                            "reader-highlights" => {
                                r.go_to(2, chapter().highlights[0].start, cx);
                                r.toggle_highlights(cx);
                            }
                            // `ReaderScroll`: Chapter XX at the top of the view, with
                            // Layout open in Customize.
                            "reader-scroll" => {
                                use ryn_ui::reader::text::TextRow;
                                r.set_settings(
                                    ReaderSettings {
                                        view: ReadingView::Scroll,
                                        ..r.model.doc.settings
                                    },
                                    cx,
                                );
                                r.go_to(SCROLL_XX, 0, cx);
                                r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
                                r.open_customize(Some(TextRow::Layout), cx);
                            }
                            // `ReaderScrollContents`: the end of Chapter XX and the
                            // start of Chapter XXI, with the contents open.
                            "reader-scroll-contents" => {
                                r.set_settings(
                                    ReaderSettings {
                                        view: ReadingView::Scroll,
                                        ..r.model.doc.settings
                                    },
                                    cx,
                                );
                                r.go_to(
                                    SCROLL_XX,
                                    scroll_offset(SCROLL_XX, SCROLL_TEXT[4]),
                                    cx,
                                );
                                r.toggle_contents(cx);
                            }
                            "reader-light" | "reader-link-focus" | "reader-web-link"
                            | "reader-footnote-focus" | "reader-footnote-end" => r.set_settings(
                                ReaderSettings {
                                    page_theme: PageTheme::Light,
                                    always_one_page: true,
                                    ..r.model.doc.settings
                                },
                                cx,
                            ),
                            // `ReaderSelect.dc.html`: "amazement" on the spread of
                            // the place, with pink as the colour of a new highlight.
                            "reader-select" => {
                                let (at, round) = reading_place(screen);
                                let place = chapter_for(screen);
                                r.go_to(at, place.highlights[0].start, cx);
                                let start = round_offset(&place, round + 1, "amazement");
                                r.model.marks.new_color = HighlightColor::Pink;
                                r.select(start..start + "amazement".chars().count() as u32, cx);
                            }
                            // `ReaderHighlightDeleted.dc.html`: the toast without its
                            // timer, which would take it away before the shot.
                            "reader-highlight-deleted" => {
                                let (at, _) = reading_place(screen);
                                r.set_settings(
                                    ReaderSettings {
                                        page_theme: PageTheme::Light,
                                        ..r.model.doc.settings
                                    },
                                    cx,
                                );
                                r.go_to(at, chapter_for(screen).highlights[0].start, cx);
                                let undo = r.model.highlight_target().map(|target| {
                                    ryn_view::book::UndoDelete {
                                        target,
                                        annotation: unplaced(
                                            "keen",
                                            "If we had a keen vision",
                                            HighlightColor::Yellow,
                                        ),
                                    }
                                });
                                r.model.doc.notice = Some(
                                    ryn_view::reader::source::Notice::highlight_deleted(undo, at),
                                );
                            }
                            // `ReaderBackAfterJump.dc.html`: a bookmark on the spread of
                            // the place, opened from an earlier chapter.
                            "reader-back-after-jump" => {
                                let (at, _) = reading_place(screen);
                                r.go_to(at - 4, 0, cx);
                                r.model.doc.book.bookmarks = vec![Bookmark {
                                    id: "far".into(),
                                    position: ReadingPosition {
                                        chapter: r.model.doc.book.chapters[at as usize].clone(),
                                        offset: chapter_for(screen).highlights[0].start,
                                    },
                                    title: Some("Chapter XX".into()),
                                    text: "Our moods are apt".into(),
                                    created: Timestamp::now(),
                                }];
                                r.open_bookmark("far", cx);
                            }
                            "reader-error-long" => {
                                // A real message of a fault after a long title.
                                r.model.doc.notice =
                                    Some(ryn_view::reader::source::Notice::failure(
                                        ryn_text::text!(
                                            "book-progress-not-saved",
                                            title = "Middlemarch: A Study of Provincial Life",
                                            reason = ryn_api::fault::Fault::NoAccess.message()
                                        ),
                                    ));
                            }
                            _ => {}
                        }
                        cx.notify();
                    })
                })
                .unwrap();
            // The percent of the footer and the page of each row of the contents are
            // estimates from the page counts of the chapters until the counting of the
            // whole book ends (`ReaderModel::page_of`). A shot during the counting took
            // other numbers ("21%", the page of "Finale") in 1 of 6 captures of
            // `reader-scroll-contents` (December 2026), so these screens wait for the
            // count of every chapter.
            if screen == "reader-scroll"
                || screen == "reader-scroll-contents"
                || screen.starts_with("reader-contents")
            {
                wait_for(cx, window, "the page counts", |v, cx| {
                    v.reader.as_ref().is_some_and(|r| {
                        let model = &r.read(cx).model;
                        !model.counts_missing() && !model.near_chapter_missing()
                    })
                })
                .await;
            }
            // `reader-contents-curl` and `reader-contents-slide`: a turn to the next page,
            // held near its end (90 %, for minutes), where the curl comes nearest to the
            // panel, so that the shot shows the pictures of the turn beside the panel. A curl
            // starts its clock again when its pictures arrive, so the hold comes after them.
            // A slide has no pictures: it does not wait.
            if matches!(screen, "reader-contents-curl" | "reader-contents-slide") {
                let hold = |cx: &mut gpui::AsyncApp, done: Duration| {
                    cx.update(|cx| {
                        reader.update(cx, |r, cx| {
                            if let (Some(turn), Some(started)) = (
                                r.model.place.turn.as_mut(),
                                std::time::Instant::now().checked_sub(done),
                            ) {
                                turn.started = started;
                                turn.duration = Duration::from_secs(600);
                            }
                            cx.notify();
                        })
                    })
                    .unwrap();
                };
                cx.update(|cx| reader.update(cx, |r, cx| r.next_page(cx)))
                    .unwrap();
                hold(cx, Duration::ZERO);
                wait_for(cx, window, "the pictures of the turn", |v, cx| {
                    v.reader
                        .as_ref()
                        .is_some_and(|r| !r.read(cx).turn_waits_for_pictures())
                })
                .await;
                hold(cx, Duration::from_secs(540));
            }
            if screen == "footnote-long-end" {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                cx.update(|cx| {
                    reader.update(cx, |r, cx| {
                        r.scroll_footnote_to_end();
                        cx.notify();
                    })
                })
                .unwrap();
            }
            // The footnote opens at its reference once the page is laid out in
            // the new settings.
            if screen == "reader-light" {
                let mut opened = false;
                for _ in 0..100 {
                    cx.background_executor()
                        .timer(Duration::from_millis(100))
                        .await;
                    opened = cx
                        .update(|cx| reader.update(cx, |r, cx| r.open_first_footnote(cx)))
                        .unwrap();
                    if opened {
                        break;
                    }
                }
                assert!(opened, "the footnote reference is on the page");
            }
            // "Go to the note" of the footnote of the first paragraph: the reader shows
            // the note that the chapter prints at its end, with the caret of the screen
            // reader on its first character (`ReaderFootnoteEnd.dc.html`).
            if screen == "reader-footnote-end" {
                let mut opened = false;
                for _ in 0..100 {
                    cx.background_executor()
                        .timer(Duration::from_millis(100))
                        .await;
                    opened = cx
                        .update(|cx| reader.update(cx, |r, cx| r.open_first_footnote(cx)))
                        .unwrap();
                    if opened {
                        break;
                    }
                }
                assert!(opened, "the footnote reference is on the page");
                cx.update(|cx| {
                    reader.update(cx, |r, cx| {
                        let note = r
                            .model
                            .pages
                            .chapters
                            .get(&0)
                            .and_then(|chapter| {
                                chapter.blocks.iter().rev().find_map(|block| match block {
                                    RenderBlock::Text(text) => text.start(),
                                    _ => None,
                                })
                            })
                            .expect("the printed note");
                        // What "Go to the note" does: also the wash of the note.
                        r.go_to_note(0, note, cx);
                        cx.notify();
                    })
                })
                .unwrap();
            }
            // The keyboard focus on a link (`ReaderLinkFocus.dc.html`), and the footnote
            // that Return on its reference opens (`ReaderLightFocus.dc.html`).
            if matches!(
                screen,
                "reader-link-focus" | "reader-web-link" | "reader-footnote-focus"
            ) {
                let mut focused = false;
                for _ in 0..100 {
                    cx.background_executor()
                        .timer(Duration::from_millis(100))
                        .await;
                    focused = window
                        .update(cx, |_, window, cx| {
                            reader.update(cx, |r, cx| r.focus_link(0, window, cx))
                        })
                        .unwrap();
                    if focused {
                        break;
                    }
                }
                assert!(focused, "the link is on the page");
                if screen == "reader-footnote-focus" {
                    cx.background_executor()
                        .timer(Duration::from_millis(200))
                        .await;
                    window
                        .update(cx, |_, window, cx| {
                            reader.update(cx, |r, cx| r.press_link(window, cx))
                        })
                        .unwrap();
                }
            }
        }
        "lookup"
        | "lookup-phrase"
        | "lookup-none"
        | "lookup-menu"
        | "lookup-cjk"
        | "lookup-end"
        | "lookup-source-long"
        | "lookup-no-dictionary"
        | "lookup-downloading"
        | "lookup-getting-ready"
        | "lookup-download-error"
        | "lookup-trying-again" => {
            wait_for(cx, window, "the book", |v, _| v.state.book.detail.is_some()).await;
            window
                .update(cx, |view, window, cx| view.open_reader(window, cx))
                .unwrap();
            wait_for(cx, window, "the reader", |v, cx| {
                v.reader
                    .as_ref()
                    .is_some_and(|r| r.read(cx).layout(0).is_some())
            })
            .await;
            // The spread of the reader preview, then a hold on the word, or a
            // right-click on "gave".
            let reader = window
                .update(cx, |v, _, _| v.reader.clone().unwrap())
                .unwrap();
            cx.update(|cx| {
                reader.update(cx, |r, cx| {
                    let start = chapter_for(screen).highlights[0].start;
                    r.go_to(0, start, cx);
                })
            })
            .unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            let word = match screen {
                "lookup" | "lookup-cjk" | "lookup-end" | "lookup-source-long" => "forlornness",
                // Linux without a dictionary (`LinuxReaderLookup.dc.html`,
                // `LinuxLookupDownload.dc.html`): the phrase "find their feet".
                s if no_dictionary_screen(s) => FIND_THEIR_FEET,
                "lookup-none" => "Casaubon",
                _ => "gave up",
            };
            let offset = offset_of(screen, word) + 1;
            window
                .update(cx, |view, window, cx| {
                    let width = f32::from(window.viewport_size().width);
                    let reader = view.reader.clone().unwrap();
                    reader.update(cx, |r, cx| {
                        if screen == "lookup-menu" {
                            let at = word_point(r, width, offset);
                            r.open_word_menu_at(offset, at, cx);
                        } else {
                            r.look_up_at(offset, cx);
                        }
                    })
                })
                .unwrap();
            wait_for(cx, window, "the lookup", |v, cx| {
                v.reader.as_ref().is_some_and(|r| {
                    let r = r.read(cx);
                    r.model.marks.lookup.is_some() || r.popovers.word_menu.is_some()
                })
            })
            .await;
            if screen == "lookup-trying-again" {
                // The press on "Try again" of `lookup-download-error`.
                cx.update(|cx| {
                    reader.update(cx, |r, cx| {
                        let offer = ryn_view::reader::lookup::Offer::TryAgain;
                        r.model.offer_acted(offer, "Open English WordNet");
                        cx.notify();
                    })
                })
                .unwrap();
            }
            if screen == "lookup-end" {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                cx.update(|cx| {
                    reader.update(cx, |r, cx| {
                        r.scroll_lookup_to_end();
                        cx.notify();
                    })
                })
                .unwrap();
            }
            if screen == "lookup-phrase" {
                // The preview shows the phrase while it is spoken.
                cx.update(|cx| reader.update(cx, |r, cx| r.toggle_speech(cx)))
                    .unwrap();
            }
            if screen == "lookup-menu" {
                // The preview shows the first item under the pointer.
                cx.update(|cx| {
                    reader.update(cx, |r, cx| {
                        if let Some(menu) = &mut r.popovers.word_menu {
                            menu.hovered = Some(0);
                        }
                        cx.notify();
                    })
                })
                .unwrap();
            }
        }
        _ => {}
    }
}

async fn pause(cx: &mut AsyncApp, ms: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(ms))
        .await;
}

/// Moves the pointer of GPUI to `at` in the library window, as the user moves the mouse.
fn point_at(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>, at: gpui::Point<gpui::Pixels>) {
    let _ = cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position: at,
                pressed_button: None,
                modifiers: gpui::Modifiers::default(),
            }),
            cx,
        );
    });
}

/// The steps of "What the user gets" of the submenus that open on a rest of the pointer,
/// up to `last`: `status` (a rest on Status), `aim` (a slow move from Status to the last
/// status, over Add to shelf and Your rating), `rating` (a rest on Your rating), `page` (the
/// pointer goes into the page), or `typing` (text in "New shelf", and the pointer drifts
/// over Your rating). A rest is longer than its 150 ms, a step of the move longer too.
pub(crate) async fn rest_steps(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>, last: &str) {
    let item = |cx: &mut AsyncApp, name: &str| {
        window
            .update(cx, |view, _, _| view.more_item_bounds(name))
            .unwrap()
            .unwrap_or_else(|| panic!("the item {name} of the menu"))
    };
    if last == "typing" {
        window
            .update(cx, |view, _, cx| view.open_more_shelves(cx))
            .unwrap();
        pause(cx, 300).await;
        let submenu = window
            .update(cx, |view, _, _| view.more_submenu_bounds())
            .unwrap()
            .expect("the shelf submenu");
        point_at(cx, window, submenu.center());
        pause(cx, 100).await;
        window
            .update(cx, |view, window, cx| {
                let field = view.shelf_name_input();
                field.update(cx, |input, cx| input.set_text("Sci-fi", cx));
                window.focus(&field.focus_handle(cx));
            })
            .unwrap();
        pause(cx, 100).await;
        let rating = item(cx, "rating");
        point_at(cx, window, rating.center());
        pause(cx, 500).await;
        return;
    }
    let status = item(cx, "status");
    point_at(cx, window, status.center());
    pause(cx, 500).await;
    if last == "status" {
        return;
    }
    let submenu = window
        .update(cx, |view, _, _| view.more_submenu_bounds())
        .unwrap()
        .expect("the status submenu");
    // From the inner side of Status to the last status ("No status"), in 12 steps of
    // 170 ms: each step is longer than the rest of 150 ms.
    let right = submenu.left() >= status.right();
    let start_x = if right {
        status.left() + status.size.width * 0.6
    } else {
        status.right() - status.size.width * 0.6
    };
    let start = gpui::point(start_x, status.center().y);
    let end = gpui::point(submenu.center().x, submenu.bottom() - px(20.));
    point_at(cx, window, start);
    pause(cx, 50).await;
    for step in 1..=12 {
        let k = step as f32 / 12.;
        let at = gpui::point(
            start.x + (end.x - start.x) * k,
            start.y + (end.y - start.y) * k,
        );
        point_at(cx, window, at);
        pause(cx, 170).await;
    }
    pause(cx, 400).await;
    if last == "aim" {
        return;
    }
    let rating = item(cx, "rating");
    point_at(cx, window, rating.center());
    pause(cx, 500).await;
    if last == "rating" {
        return;
    }
    // Into the page, away from the menus.
    point_at(cx, window, gpui::point(px(120.), px(700.)));
    pause(cx, 500).await;
}
