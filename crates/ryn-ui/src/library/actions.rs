use crate::window::prelude::*;
use ryn_view::reader::place::{ClosingBook, close_failures};
use ryn_view::reader::unsaved::NoteStore;

impl LibraryWindow {
    pub fn toggle_only_on_device(&mut self, cx: &mut Context<Self>) {
        if self.state.toggle_only_on_device() {
            self.refresh(cx);
        }
        cx.notify();
    }

    pub fn reload_libraries(&mut self, cx: &mut Context<Self>) {
        let defaults = self.begin_options_read(None, cx);
        self.call(
            None,
            |reason| ryn_text::text!("library-libraries-not-loaded", reason = reason),
            cx,
            ryn_view::library::actions::reload_libraries,
            move |view, reply, cx| {
                let reply = match reply {
                    Ok(reply) => reply,
                    Err(why) => {
                        view.state.apply_connection_unread(why);
                        view.message_shown(cx);
                        cx.notify();
                        return;
                    }
                };
                let next = reply.connection.clone();
                let connection = view
                    .take_connection(&next, cx, |state| state.apply_connection(reply.connection));
                if connection.changed {
                    crate::shared::publish(
                        crate::shared::Change::Connection(view.state.server.connection.clone()),
                        cx,
                    );
                }
                if connection.open_pairing {
                    view.open_settings_at(Some(ryn_view::settings::state::Tab::Devices), cx);
                }
                let gone =
                    |id: &LibraryId| !reply.libraries.iter().any(|library| &library.id == id);
                if view.state.library.current.as_ref().is_some_and(gone) {
                    view.close_library_sheets(cx);
                }
                view.close_books_of(gone, cx);
                let options = view
                    .takes_options(&defaults, cx)
                    .then_some(reply.device_options);
                let loads = view
                    .state
                    .apply_libraries(reply.libraries, reply.services, options);
                crate::shared::publish(
                    crate::shared::Change::CurrentLibrary(view.state.library.current.clone()),
                    cx,
                );
                view.run_library_loads(loads, cx);
                // Not earlier: the version of the server is known only after a call opened the
                // connection.
                view.load_updates(cx);
            },
        );
    }

    fn run_library_loads(&mut self, loads: state::LibraryLoads, cx: &mut Context<Self>) {
        self.follow_search(cx);
        if loads.device_contents {
            self.load_device_contents(cx);
        }
        // The list first: the card of the year in review reads the same store, and the first list
        // of a large library would wait for it.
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
            if loads.words {
                view.load_words(cx);
            } else {
                view.load_failed_words_again(cx);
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

    /// The close and the list are one call, so that the list reads what the close wrote.
    pub(crate) fn refresh_after_close(
        &mut self,
        close: ClosingBook,
        notebook_books: bool,
        cx: &mut Context<Self>,
    ) {
        self.refresh_with(Some(close), cx, move |view, cx| {
            if notebook_books {
                view.load_notebook_books(cx);
            }
        });
    }

    fn close_ended(
        &mut self,
        place: ApiResult<()>,
        note: Option<&NoteStore>,
        list: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let mut failures = close_failures(place, note).peekable();
        if failures.peek().is_some() {
            for failure in failures.chain(list) {
                self.say(failure, true, cx);
            }
        } else if let Some(list) = list {
            self.state.notices.error(list);
        }
        if let Some(note) = note.filter(|note| note.failure().is_none()) {
            self.highlight_stored_after_close(&note.target, cx);
        }
    }

    fn refresh_with(
        &mut self,
        close: Option<ClosingBook>,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        if close.is_none() {
            self.reload_stats(cx);
        }
        let (close, note) = close.map(|close| (close.store, close.note)).unzip();
        let note = note.flatten();
        let Some(request) = self.state.refresh_request() else {
            if let Some(close) = close {
                self.call_result(
                    None,
                    cx,
                    move |backend| close.store(backend),
                    move |view, place, cx| {
                        view.book.close_runs = false;
                        view.refresh_reading_3d(cx);
                        view.reload_stats(cx);
                        view.close_ended(place, note.as_ref(), None, cx);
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
            move |backend| match close {
                Some(close) => {
                    ryn_view::library::actions::refresh_after_close(backend, close, &request)
                }
                None => {
                    let list = ryn_view::library::actions::refresh_then(backend, &request);
                    (Ok(()), list)
                }
            },
            move |view, (place, reply), cx| {
                // The close ran also if the list failed.
                if closes {
                    view.book.close_runs = false;
                    view.refresh_reading_3d(cx);
                    view.reload_stats(cx);
                }
                let reply = match reply {
                    Ok(reply) => reply,
                    Err(error) => {
                        view.state.refresh_failed(generation);
                        let reason = error.message.as_str();
                        let list = ryn_text::text!("library-list-not-updated", reason = reason);
                        view.close_ended(place, note.as_ref(), Some(list), cx);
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
                view.load_source_files(cx);
                if follow_up.open_search_result {
                    view.open_search_result(None, cx);
                }
                view.close_ended(place, note.as_ref(), None, cx);
                then(view, cx);
            },
        );
    }

    pub(crate) fn say_place_not_stored(&mut self, place: ApiResult<()>, cx: &mut Context<Self>) {
        if let Err(error) = place {
            self.say(error.message, true, cx);
        }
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
        let query = self.notebook.search.read(cx).text();
        if switched && !query.trim().is_empty() {
            self.search_highlights(query, cx);
        }
    }

    pub(crate) fn close_library_sheets(&mut self, cx: &mut Context<Self>) {
        let open = self.state.shows_library_sheet()
            || self.annotations.is_some()
            || self.shows_window_sheet();
        self.typed_sheet_went(cx);
        self.clear_many_books();
        self.edit = None;
        self.smart = None;
        self.take_review_share(cx);
        self.sources.question = false;
        self.leave_highlights(cx);
        self.stop_audiobook_sample(cx);
        if self.library3d.is_some() {
            self.leave_library_3d(cx);
        }
        if open && self.state.health.review.is_none() {
            self.focus.focus_window = true;
        }
    }

    pub(crate) fn shows_window_sheet(&self) -> bool {
        self.edit.is_some()
            || self.smart.is_some()
            || self.book.share.is_some()
            || self.many.sheet.is_some()
            || self.many.remove
            || self.sources.question
            || self.omnibus.merge.is_some()
            || self.omnibus.split.is_some()
    }

    pub(crate) fn has_room_for_sheet(&self, library: &LibraryId) -> bool {
        self.library().as_ref() == Some(library)
            && self.reader.is_none()
            && self.comic.is_none()
            && self.imports.books.is_none()
            && self.intro.is_none()
            && !self.state.shows_sheet_over_screen()
            && !self.shows_window_sheet()
    }

    fn convert_library(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.state.convert_request() else {
            return;
        };
        let work = long_tasks(cx).during(
            LongTask::ConvertBooks,
            self.state.server.computer(),
            move |backend| ryn_view::library::actions::convert_library(backend, &library),
        );
        self.call_result(None, cx, work, |view, result, cx| {
            if view.state.apply_convert(result) {
                view.refresh(cx);
            }
        });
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
        self.state.choose_sort(key);
        self.refresh(cx);
    }

    pub fn sort_by(&mut self, key: SortKey, cx: &mut Context<Self>) {
        self.close_menu(cx);
        self.state.sort_by(key);
        self.refresh(cx);
    }

    pub fn set_descending(&mut self, descending: bool, cx: &mut Context<Self>) {
        self.close_menu(cx);
        self.state.library.query.descending = descending;
        self.refresh(cx);
    }

    pub(crate) fn load_library_books(&mut self, cx: &mut Context<Self>) {
        let request = self.state.library_books_request();
        self.call(
            None,
            |reason| ryn_text::text!("library-list-not-updated", reason = reason),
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
