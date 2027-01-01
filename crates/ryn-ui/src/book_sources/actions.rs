use std::time::Instant;

use gpui::Modifiers;
use ryn_api::{ApiResult, BookEntry, BookQueue, BookQueueControl};
use ryn_text::text;
use ryn_view::book_sources::actions::{self, QueueRequest};
use ryn_view::book_sources::{EntryAction, ListLoad, ListPlace, NoticeAction};
use ryn_view::failure::already_said;
use ryn_view::open_stores::Touched;

use super::SourceFocus;
use crate::shared::open_stores;
use crate::window::prelude::*;

impl LibraryWindow {
    pub(crate) fn load_book_sources(&mut self, cx: &mut Context<Self>) {
        self.call(
            None,
            |reason| ryn_text::text!("book-sources-not-loaded", reason = reason),
            cx,
            actions::load_sources,
            |view, sources, _| view.state.book_sources.apply_sources(sources),
        );
    }

    pub fn open_book_source(&mut self, cx: &mut Context<Self>) {
        self.desk.sidebar_open = false;
        if !self.state.can_open_book_source() {
            return;
        }
        if self.state.screen == Screen::BookSources {
            self.close_source_book(cx);
            return;
        }
        self.stop_word_speech(cx);
        self.nav(cx, ViewState::open_book_source);
        // The notice of the page says the same.
        if self.state.shows_queue_notice() {
            let sources = &mut self.sources;
            let toasts = [sources.fault_toast.take(), sources.end_toast.take()];
            for toast in toasts.into_iter().flatten() {
                self.end_error(&toast, cx);
            }
        }
        self.sources.list_key = None;
        self.sources.cursor = None;
        self.sources.focus = Some(SourceFocus::Books);
        self.sources.opening = true;
        self.sources.said = None;
        self.wait_for_source_list(cx);
        self.load_source_list(true, cx);
        cx.notify();
    }

    fn wait_for_source_list(&mut self, cx: &mut Context<Self>) {
        self.sources.skeleton = false;
        let delay = self.book.skeleton_delay;
        self.sources.skeleton_timer = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |view, cx| {
                view.sources.skeleton = true;
                cx.notify();
            });
        });
    }

    fn load_source_list(&mut self, opens: bool, cx: &mut Context<Self>) {
        let sources = &mut self.state.book_sources;
        let Some(source) = sources.source_id() else {
            return;
        };
        let seq = if opens {
            sources.list_request()
        } else {
            let Some(seq) = sources.try_again_request() else {
                return;
            };
            seq
        };
        if opens && self.state.book_sources.list.is_some() {
            self.load_source_files(cx);
        } else if opens {
            let source = source.clone();
            self.call_result(
                None,
                cx,
                move |backend| actions::load_kept_list(backend, &source),
                move |view, kept, cx| {
                    let kept = kept.ok().flatten();
                    if view.state.apply_kept_book_list(seq, kept) {
                        view.sources.version += 1;
                        view.load_source_files(cx);
                    }
                },
            );
        }
        self.call_result(
            None,
            cx,
            move |backend| actions::load_list(backend, &source),
            move |view, answer, cx| {
                let ListLoad::Shown { said, load_files } = view.state.apply_book_list(seq, answer)
                else {
                    return;
                };
                view.sources.version += 1;
                if let Some(said) = said.filter(|_| view.state.screen == Screen::BookSources) {
                    view.say_source(said);
                }
                if load_files {
                    view.load_source_files(cx);
                } else {
                    view.source_opened();
                }
            },
        );
        cx.notify();
    }

    pub(crate) fn load_source_files(&mut self, cx: &mut Context<Self>) {
        if self.state.screen != Screen::BookSources {
            return;
        }
        let Some(request) = self.state.source_files_request() else {
            self.source_opened();
            return;
        };
        let asked = request.clone();
        self.call_result(
            None,
            cx,
            move |backend| actions::load_files(backend, &request),
            move |view, files, _| {
                if let Ok(files) = files {
                    view.state.apply_source_files(&asked, files);
                }
                view.source_opened();
            },
        );
    }

    /// The first list is here, and the answer about the books of the library too.
    fn source_opened(&mut self) {
        if !self.sources.opening || self.state.screen != Screen::BookSources {
            return;
        }
        if let Some(words) = self.state.source_opened_spoken() {
            self.sources.opening = false;
            self.say_source(words);
        }
    }

    pub(super) fn say_source(&mut self, words: String) {
        self.desk.status_seq += 1;
        self.sources.said = Some((self.desk.status_seq, words));
    }

    /// Each frame gives the drawn tiles, so a cover that arrives brings the next requests.
    pub(super) fn load_source_covers(&mut self, cx: &mut Context<Self>) {
        let drawn = std::mem::take(&mut self.sources.drawn);
        let Some(source) = self.state.book_sources.source_id() else {
            return;
        };
        let now = Instant::now();
        let sources = &mut self.state.book_sources;
        let mut covers = std::mem::take(&mut sources.covers);
        let entries: Vec<&BookEntry> = drawn.iter().filter_map(|id| sources.entry(id)).collect();
        let files = covers.requests(entries.iter().copied(), now);
        let again = covers.next_try(entries.iter().copied(), now);
        sources.covers = covers;
        for file in files {
            let source = source.clone();
            let hash = file.sha256.clone();
            background::run(
                &self.backend,
                cx,
                move |backend| actions::load_cover(backend, &source, &file),
                move |view, cover, cx| {
                    let cover = cover.ok().flatten();
                    let covers = &mut view.state.book_sources.covers;
                    covers.apply(&hash, cover, Instant::now());
                    cx.notify();
                },
            )
            .detach();
        }
        self.sources.cover_timer = match again {
            Some(wait) => cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            }),
            None => Task::ready(()),
        };
    }

    pub(crate) fn watch_book_queue(&self, cx: &mut Context<Self>) -> Task<()> {
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let mut tick: u32 = 0;
            loop {
                crate::presence::shown(cx).await;
                let asked = this.update(cx, |view, _| {
                    (view.sources.sending == 0).then(|| view.state.book_sources.ask_queue())
                });
                let Ok(asked) = asked else {
                    break;
                };
                if let Some(seq) = asked {
                    let backend = backend.clone();
                    let queue = cx
                        .background_executor()
                        .spawn(async move { actions::load_queue(backend.as_ref()) })
                        .await;
                    let took = this.update(cx, |view, cx| {
                        if let Ok(queue) = queue {
                            view.queue_came(seq, queue, cx);
                        }
                    });
                    if took.is_err() {
                        break;
                    }
                }
                let refresh = ryn_view::import::jobs_refresh_at(tick);
                tick = tick.wrapping_add(1);
                let Ok(runs) = this.update(cx, |view, cx| view.show_arrived(refresh, cx)) else {
                    break;
                };
                let wait = ryn_view::import::jobs_wait(runs);
                cx.background_executor().timer(wait).await;
            }
        })
    }

    /// A refresh for each small book would load the whole library twice in a second.
    fn show_arrived(&mut self, refresh: bool, cx: &mut Context<Self>) -> bool {
        let runs = self.state.queue_runs();
        if self.sources.arrived && (refresh || !runs) {
            self.sources.arrived = false;
            self.refresh(cx);
        }
        runs
    }

    fn queue_came(&mut self, seq: u64, queue: BookQueue, cx: &mut Context<Self>) {
        // Under a reader and under the story of the year no toast shows: the words wait.
        let covered = self.under_reader() || self.state.stats.story.is_some();
        let applied = self.state.apply_book_queue(seq, queue, covered);
        if !self.state.queue_has_fault()
            && let Some(fault) = self.sources.fault_toast.take()
        {
            self.end_error(&fault, cx);
        }
        if let Some(fault) = applied
            .fault
            .filter(|_| self.sources.rail && !self.state.shows_queue_notice())
        {
            self.sources.fault_toast = Some(fault.clone());
            self.error(fault, cx);
        } else if let Some(said) = applied.said {
            self.say_source(said);
        }
        for end in applied.ends {
            if end.is_error {
                self.sources.end_toast = Some(end.message.clone());
                self.error(end.message, cx);
            } else if self.state.notices.info_after(end.message) {
                self.message_shown(cx);
            }
        }
        if applied.end_shown {
            let shown = QueueRequest::Control(BookQueueControl::EndShown);
            self.send_queue_request(shown, |_, _| {}, cx);
        }
        self.sources.arrived |= applied.arrived;
        if applied.changed {
            cx.notify();
        }
    }

    fn send_queue_request(
        &mut self,
        request: QueueRequest,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.sources.sending += 1;
        let Some(step) = request.start_step(&self.state.server.connection) else {
            let send = move |backend: &dyn Backend| actions::send_queue(backend, &request);
            return self.take_queue(send, then, cx);
        };
        // An answer that was asked before the start can have the queue without it.
        self.state.book_sources.ask_queue();
        let start = move |backend: &dyn Backend| actions::change_queue(backend, &request);
        let store = open_stores(cx).begin_change(Touched::default(), start);
        self.store_result_before_quit(step, cx, store, |view, started, cx| match started {
            Ok(()) => view.take_queue(actions::queue_after, then, cx),
            Err(error) => {
                view.sources.sending -= 1;
                view.failure(error, already_said, cx);
            }
        });
        self.limit_last_awaited();
    }

    fn take_queue(
        &mut self,
        queue: impl FnOnce(&dyn Backend) -> ApiResult<BookQueue> + Send + 'static,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let seq = self.state.book_sources.ask_queue();
        self.call_result(None, cx, queue, move |view, queue, cx| {
            view.sources.sending -= 1;
            match queue {
                Ok(queue) => {
                    view.queue_came(seq, queue, cx);
                    then(view, cx);
                }
                Err(error) => view.failure(error, already_said, cx),
            }
        });
    }

    pub(crate) fn notice_action(&mut self, action: NoticeAction, cx: &mut Context<Self>) {
        match action {
            NoticeAction::Show => self.open_book_source(cx),
            NoticeAction::TryAgainList => self.load_source_list(false, cx),
            NoticeAction::CancelDownload => {
                let request = self.state.dismiss_queue();
                self.send_queue_request(
                    request,
                    |view, _| {
                        view.sources.focus = Some(SourceFocus::Books);
                        view.say_source(text!("book-sources-cancelled").to_owned());
                    },
                    cx,
                );
            }
            NoticeAction::Stop | NoticeAction::Continue | NoticeAction::TryAgainFailed => {
                if let Some(request) = self.state.notice_request(action) {
                    self.send_queue_request(request, |_, _| {}, cx);
                }
            }
        }
    }

    pub(super) fn dismiss_failed_books(&mut self, cx: &mut Context<Self>) {
        let request = self.state.dismiss_queue();
        self.send_queue_request(
            request,
            |view, _| view.sources.focus = Some(SourceFocus::Books),
            cx,
        );
    }

    pub(super) fn act_on_entry(&mut self, id: &str, action: EntryAction, cx: &mut Context<Self>) {
        if let EntryAction::Read(book) = action {
            self.read_source_book(book, cx);
        } else if let Some(request) = self.state.entry_request(id, action) {
            self.send_queue_request(request, |_, _| {}, cx);
        }
    }

    fn read_source_book(&mut self, book: BookId, cx: &mut Context<Self>) {
        match self.state.book_open(book) {
            state::BookOpen::Away => self.book_not_available(book, cx),
            state::BookOpen::Open => {
                self.state.book.selected = Some(book);
                self.state.book.detail = None;
                self.open_reader_as(false, cx);
            }
        }
    }

    pub(super) fn download_selected(&mut self, cx: &mut Context<Self>) {
        let first = self.state.selected_entries().next();
        let first = first.map(|entry| entry.id.clone());
        let books = self.state.selected_to_download().cloned().collect();
        let Some(request) = self.state.start_request(books) else {
            return;
        };
        self.state.book_sources.selection.clear();
        self.sources.cursor = first;
        self.sources.focus = Some(SourceFocus::Books);
        self.send_queue_request(request, |_, _| {}, cx);
    }

    pub fn ask_download_shown(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.download_question().is_some() {
            self.desk.menu = None;
            self.sources.question = true;
            window.focus(&self.sources.handles.question);
            cx.notify();
        }
    }

    pub(super) fn cancel_download_question(&mut self, cx: &mut Context<Self>) {
        self.sources.question = false;
        self.sources.focus = Some(SourceFocus::Download);
        cx.notify();
    }

    pub(super) fn download_shown(&mut self, cx: &mut Context<Self>) {
        self.cancel_download_question(cx);
        let books = self.state.shown_to_download().cloned().collect();
        if let Some(request) = self.state.start_request(books) {
            self.send_queue_request(
                request,
                |view, _| view.sources.focus = Some(SourceFocus::Notice),
                cx,
            );
        }
    }

    pub fn choose_source_genre(&mut self, genre: Option<String>, cx: &mut Context<Self>) {
        self.desk.menu = None;
        if self.state.book_sources.open.is_some() {
            self.state.close_source_book();
        }
        if self.state.book_sources.genre != genre {
            self.state.book_sources.choose_genre(genre);
            self.sources.version += 1;
            self.sources.list_key = None;
            self.sources.cursor = None;
            self.say_source(self.state.book_sources.genre_spoken());
        }
        self.sources.focus = Some(SourceFocus::Genre);
        cx.notify();
    }

    pub fn open_source_entry(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.state.show_source_book(id) {
            self.desk.menu = None;
            self.sources.cursor = Some(id.to_owned());
            self.sources.hovered = None;
            self.sources.description_open = false;
            self.sources.book_scroll = ScrollHandle::new();
            self.sources.focus = Some(SourceFocus::PageAction);
            cx.notify();
        }
    }

    /// An item after the last one gives the end.
    pub fn scroll_source_to(&mut self, item: usize, cx: &mut Context<Self>) {
        self.sources.list.scroll_to(gpui::ListOffset {
            item_ix: item,
            offset_in_item: px(0.),
        });
        cx.notify();
    }

    pub fn scroll_source_book_to_end(&mut self, cx: &mut Context<Self>) {
        self.sources.book_scroll.scroll_to_bottom();
        cx.notify();
    }

    pub(crate) fn open_source_cursor(&mut self, cx: &mut Context<Self>) {
        if self.state.book_sources.open.is_none()
            && let Some(id) = self.sources.cursor_shown.clone()
        {
            self.open_source_entry(&id, cx);
        }
    }

    pub(crate) fn source_focus_home(&self) -> &FocusHandle {
        let handles = &self.sources.handles;
        if self.state.book_sources.open.is_some() {
            &handles.page_action
        } else if self.source_books_show() {
            &self.focus.books
        } else {
            &handles.back
        }
    }

    pub(super) fn close_source_book(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.state.close_source_book() {
            self.sources.cursor = Some(id);
            self.sources.focus = Some(SourceFocus::Books);
        }
        cx.notify();
    }

    pub(super) fn click_source_tile(
        &mut self,
        id: &str,
        modifiers: Modifiers,
        cx: &mut Context<Self>,
    ) {
        if modifiers.secondary() {
            self.toggle_source_book(id, cx);
        } else if modifiers.shift {
            let rows: Vec<Vec<String>> = self
                .state
                .book_sources
                .shown_ids()
                .into_iter()
                .map(|id| vec![id])
                .collect();
            let selection = &mut self.state.book_sources.selection;
            selection.extend_to(id.to_owned(), &rows);
            self.focus_source_book(id, cx);
        } else {
            self.open_source_entry(id, cx);
        }
    }

    pub fn toggle_source_book(&mut self, id: &str, cx: &mut Context<Self>) {
        self.state.book_sources.selection.toggle(id.to_owned());
        self.focus_source_book(id, cx);
    }

    /// After a click on a part of a tile. Without this focus, ⌘A and the arrow keys do nothing.
    pub(super) fn focus_source_book(&mut self, id: &str, cx: &mut Context<Self>) {
        self.desk.menu = None;
        self.sources.cursor = Some(id.to_owned());
        self.sources.focus = Some(SourceFocus::Books);
        cx.notify();
    }

    pub(crate) fn select_all_source_books(&mut self, cx: &mut Context<Self>) {
        let sources = &mut self.state.book_sources;
        if sources.open.is_some() || self.sources.question {
            return;
        }
        let shown = sources.shown_ids();
        sources.selection.select_all(&shown);
        self.sources.focus = Some(SourceFocus::Books);
        cx.notify();
    }

    pub(super) fn clear_source_selection(&mut self, cx: &mut Context<Self>) {
        self.state.book_sources.selection.clear();
        self.say_source(text!("many-selection-cleared").to_owned());
        self.sources.focus = Some(SourceFocus::Books);
        cx.notify();
    }

    pub(crate) fn escape_from_source(&mut self, cx: &mut Context<Self>) {
        if self.state.book_sources.open.is_some() {
            self.close_source_book(cx);
        } else if !self.state.book_sources.selection.is_empty() {
            self.clear_source_selection(cx);
        } else {
            self.leave_source(cx);
        }
    }

    pub(crate) fn back_from_source(&mut self, cx: &mut Context<Self>) {
        if self.state.book_sources.open.is_some() {
            self.close_source_book(cx);
        } else {
            self.leave_source(cx);
        }
    }

    fn leave_source(&mut self, cx: &mut Context<Self>) {
        self.go(Screen::Library, cx);
        self.book.focus_books = true;
        cx.notify();
    }

    pub(crate) fn focus_source_after_reader(&mut self) {
        self.sources.focus = Some(if self.state.book_sources.open.is_some() {
            SourceFocus::PageAction
        } else {
            SourceFocus::Books
        });
    }

    pub(super) fn source_books_show(&self) -> bool {
        self.state.book_sources.place() == ListPlace::Books
    }
}
