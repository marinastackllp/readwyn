//! The desktop adapters of the library: `impl LibraryWindow` methods that load the
//! libraries and the books, and that change the layout, the facets, and the sort.

use crate::window::prelude::*;
use ryn_view::reader::place::BookClose;

impl LibraryWindow {
    pub fn toggle_only_on_device(&mut self, cx: &mut Context<Self>) {
        if self.state.toggle_only_on_device() {
            self.refresh(cx);
        }
        cx.notify();
    }

    pub fn reload_libraries(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            cx,
            ryn_view::library::actions::reload_libraries,
            |view, reply, cx| {
                let connection = view.state.apply_connection(reply.connection);
                if connection.changed {
                    crate::shared::publish(
                        crate::shared::Change::Connection(view.state.server.connection.clone()),
                        cx,
                    );
                }
                if connection.open_pairing {
                    view.open_settings_at(Some(ryn_view::settings::state::Tab::Devices), cx);
                }
                // The current library can go: another window removed it.
                let goes = view.state.library.current.as_ref().is_some_and(|current| {
                    !reply.libraries.iter().any(|library| &library.id == current)
                });
                if goes {
                    view.close_library_sheets(cx);
                }
                let loads = view.state.apply_libraries(
                    reply.libraries,
                    reply.services,
                    reply.device_options,
                );
                crate::shared::publish(
                    crate::shared::Change::CurrentLibrary(view.state.library.current.clone()),
                    cx,
                );
                view.run_library_loads(loads, cx);
            },
        );
    }

    fn run_library_loads(&mut self, loads: state::LibraryLoads, cx: &mut Context<Self>) {
        if loads.device_contents {
            self.load_device_contents(cx);
        }
        if loads.stats {
            self.reload_stats(cx);
        }
        // The list first: the card of the year in review reads the same store, and the
        // first list of a large library waited for it (`docs/engine/performance.md`, "To
        // 10,000 books"). The card shows above the rows, and it came after them before too.
        self.refresh_then(cx, move |view, cx| {
            if loads.review_card {
                view.load_review_card(cx);
            }
            if loads.notebook_books {
                view.load_notebook_books(cx);
            }
            if loads.convert {
                view.convert_library(cx);
            }
            if loads.health {
                view.load_health(cx);
            }
            if loads.open_urls {
                view.open_urls(cx);
            }
        });
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.refresh_then(cx, |_, _| {});
    }

    pub(crate) fn refresh_then(
        &mut self,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        self.refresh_with(None, cx, then);
    }

    /// Stores what the close of a reader stores, then lists the library again, in one call:
    /// the list reads what the close wrote (`ryn_view::library::actions::refresh_after_close`).
    /// If the close stored a note, the highlights that the page or the Notebook loaded
    /// meanwhile can be older: they load again. If the store of the note failed, the toast
    /// says why.
    pub(crate) fn refresh_after_close(
        &mut self,
        close: BookClose,
        notebook_books: bool,
        cx: &mut Context<Self>,
    ) {
        let note = close.note.clone();
        self.refresh_with(Some(close), cx, move |view, cx| {
            if notebook_books {
                view.load_notebook_books(cx);
            }
            let Some(note) = note else { return };
            match note.failure() {
                Some(why) => view.say(why, true, cx),
                None => view.reload_annotations(cx),
            }
        });
    }

    fn refresh_with(
        &mut self,
        close: Option<BookClose>,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let Some(request) = self.state.refresh_request() else {
            if let Some(close) = close {
                self.call(
                    None,
                    cx,
                    move |backend| {
                        ryn_view::reader::place::finish_close(backend, &close);
                        Ok(())
                    },
                    move |view, (), cx| {
                        view.refresh_reading_3d(cx);
                        then(view, cx);
                    },
                );
            }
            cx.notify();
            return;
        };
        let generation = request.generation;
        let closes = close.is_some();
        self.call_result(
            None,
            cx,
            move |backend| match &close {
                Some(close) => {
                    ryn_view::library::actions::refresh_after_close(backend, close, &request)
                }
                None => ryn_view::library::actions::refresh_then(backend, &request),
            },
            move |view, reply, cx| {
                // The close stored its place also if the list failed.
                if closes {
                    view.refresh_reading_3d(cx);
                }
                let reply = match reply {
                    Ok(reply) => reply,
                    Err(error) => {
                        view.state.notices.error(error.message);
                        return;
                    }
                };
                let follow_up = view.state.apply_refresh(reply, generation);
                if follow_up.refresh_again {
                    view.refresh(cx);
                }
                if let Some(book) = follow_up.load_detail {
                    view.load_detail(book, cx);
                }
                if follow_up.load_series {
                    view.load_series(cx);
                }
                then(view, cx);
            },
        );
    }

    pub fn select_library(&mut self, id: LibraryId, cx: &mut Context<Self>) {
        let switched = self.state.library.current.as_ref() != Some(&id);
        if switched {
            self.close_library_sheets(cx);
        }
        self.clear_many_books();
        self.leave_highlights(cx);
        let loads = self.state.choose_library(id);
        crate::shared::publish(
            crate::shared::Change::CurrentLibrary(self.state.library.current.clone()),
            cx,
        );
        self.desk.menu = None;
        self.run_library_loads(loads, cx);
        // The switch ended the search of the highlights and notes: the query of the field
        // searches the new library.
        let query = self.notebook.search.read(cx).text();
        if switched && !query.trim().is_empty() {
            self.search_highlights(query, cx);
        }
    }

    /// The current library changes now: each sheet and alert of a book or of the library
    /// before closes. The view state closes its own at the switch
    /// (`ViewState::shows_library_sheet`); the window closes the sheets that it holds (the
    /// edit sheet, the sheets of many books, the smart shelf sheet, and the highlights
    /// dialog), stops the sample of the sheet "Create audiobook", and takes the keyboard
    /// focus back from a sheet that closed. The window also leaves the 3D library.
    pub(crate) fn close_library_sheets(&mut self, cx: &mut Context<Self>) {
        let open = self.state.shows_library_sheet()
            || self.annotations.is_some()
            || self.shows_window_sheet();
        self.clear_many_books();
        self.edit = None;
        self.smart = None;
        self.leave_highlights(cx);
        self.stop_audiobook_sample(cx);
        if self.library3d.is_some() {
            self.leave_library_3d(cx);
        }
        if open {
            self.focus.focus_window = true;
        }
    }

    /// True while a sheet or an alert of books that the window holds shows: the edit sheet,
    /// the sheets of many books, or the smart shelf sheet.
    fn shows_window_sheet(&self) -> bool {
        self.edit.is_some()
            || self.smart.is_some()
            || self.many.sheet.is_some()
            || self.many.remove
            || self.omnibus.merge.is_some()
            || self.omnibus.split.is_some()
    }

    /// True if a sheet on books of `library` can show now, without a step of the user: the
    /// window shows that library, no book is open in the reader, and no other sheet or alert
    /// shows.
    pub(crate) fn has_room_for_sheet(&self, library: &LibraryId) -> bool {
        self.library().as_ref() == Some(library)
            && self.reader.is_none()
            && self.comic.is_none()
            && self.import.is_none()
            && self.intro.is_none()
            && !self.state.shows_sheet_over_screen()
            && !self.shows_window_sheet()
    }

    /// Gives each book in an older format of the current library its converted EPUB 3,
    /// in the background, and shows the library again if a book changed.
    fn convert_library(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.state.convert_request() else {
            return;
        };
        self.call(
            None,
            cx,
            move |backend| ryn_view::library::actions::convert_library(backend, &library),
            |view, report, cx| {
                if view.state.apply_convert(&report) {
                    view.refresh(cx);
                }
            },
        );
    }

    pub fn set_layout(&mut self, layout: Layout, cx: &mut Context<Self>) {
        self.state.library.layout = layout;
        cx.notify();
    }

    pub fn toggle_facet(&mut self, kind: FacetKind, value: &str, cx: &mut Context<Self>) {
        self.state.library.toggle_facet(kind, value);
        self.refresh(cx);
    }

    pub fn choose_sort(&mut self, key: SortKey, cx: &mut Context<Self>) {
        self.state.library.choose_sort(key);
        self.refresh(cx);
    }

    pub fn sort_by(&mut self, key: SortKey, cx: &mut Context<Self>) {
        self.close_menu(cx);
        self.state.library.sort_by(key);
        self.refresh(cx);
    }

    pub fn set_descending(&mut self, descending: bool, cx: &mut Context<Self>) {
        self.close_menu(cx);
        self.state.library.query.descending = descending;
        self.refresh(cx);
    }

    /// Loads the books of each library for the library switcher menu. While the app
    /// shows another device, also the books available offline of each library and the
    /// libraries of this Mac (`LibrarySwitcherRemote.dc.html`).
    pub(crate) fn load_library_books(&mut self, cx: &mut Context<Self>) {
        let request = self.state.library_books_request();
        self.call(
            None,
            cx,
            move |backend| ryn_view::library::actions::load_library_books(backend, request),
            |view, reply, cx| {
                view.state.library.apply_library_books(reply);
                cx.notify();
            },
        );
    }

    pub fn set_status_tab(&mut self, status: Option<StatusFilter>, cx: &mut Context<Self>) {
        self.state.library.set_status_tab(status);
        self.refresh(cx);
    }
}
