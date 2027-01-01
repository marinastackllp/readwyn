use ryn_text::text;
use ryn_view::book::BookTarget;
use ryn_view::reader::open::{OpenReaderStart, Opened};
use ryn_view::reader::source::Source;

use crate::reader::PendingClose;
use crate::window::prelude::*;

pub(crate) enum AfterOpen {
    Read,
    Listen { voice: Option<String> },
}

impl LibraryWindow {
    pub fn open_reader(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        super::canvas::warm_up(
            window.text_system().clone(),
            crate::fonts::family_of(ryn_api::ReaderFont::default()),
            cx,
        );
        self.open_reader_as(false, cx);
    }

    pub fn open_reader_as(&mut self, private: bool, cx: &mut Context<Self>) {
        self.open_reader_with(private, AfterOpen::Read, None, cx);
    }

    pub(crate) fn open_reader_to_listen(&mut self, voice: Option<String>, cx: &mut Context<Self>) {
        self.open_reader_with(false, AfterOpen::Listen { voice }, None, cx);
    }

    pub(crate) fn open_reader_with(
        &mut self,
        private: bool,
        after: AfterOpen,
        notice: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let (target, private) = match self.state.begin_open_reader(private) {
            OpenReaderStart::NoBook => return,
            OpenReaderStart::Away => {
                cx.notify();
                return;
            }
            OpenReaderStart::Open { target, private } => (target, private),
        };
        self.stop_word_speech(cx);
        self.drop_late_edits();
        let asked = target.clone();
        let seq = self.state.book.opens.ask(target.clone());
        let read = crate::shared::store_orders(cx).reader.begin_read();
        self.call(
            Some(Step::of(text!("reader-opening"), &target)),
            |reason| text!("book-not-opened", reason = reason),
            cx,
            move |backend| ryn_view::reader::open::open_reader_with(backend, &target, private),
            move |view, (opened, settings), cx| {
                if !view.takes_open(seq, &asked, cx) {
                    return;
                }
                let settings = crate::shared::settings_of_open(&read, settings, cx);
                let reader_library = asked.library;
                let backend = view.backend.clone();
                let private = view.state.apply_prepared_reader(private);
                view.session.after_open = notice;
                match opened {
                    Opened::Book(book, first) => {
                        let reader = cx.new(|cx| {
                            ReaderView::with_first_chapter(
                                backend,
                                reader_library,
                                book,
                                first,
                                settings,
                                private,
                                cx,
                            )
                        });
                        if let AfterOpen::Listen { voice } = after {
                            reader.update(cx, |reader, cx| {
                                reader.model.listen.voice = voice.map_or(
                                    ryn_api::ListenVoice::OfBook,
                                    ryn_api::ListenVoice::Voice,
                                );
                                reader.toggle_listen(cx);
                            });
                        }
                        view.show_reader(reader, cx);
                    }
                    Opened::Comic(comic) => {
                        let reader = cx.new(|cx| {
                            ComicView::new_as(backend, reader_library, comic, settings, private, cx)
                        });
                        view.show_comic(reader, cx);
                    }
                }
            },
        );
    }

    pub(crate) fn takes_open(
        &mut self,
        seq: u64,
        target: &BookTarget,
        cx: &mut Context<Self>,
    ) -> bool {
        let takes = self.state.book.opens.answer(seq);
        if !takes {
            self.release_open(target, cx);
        }
        takes
    }

    /// The backend has one session for a book: if another open has the same book, a release would
    /// end its session.
    pub(crate) fn release_open(&self, target: &BookTarget, cx: &mut Context<Self>) {
        if self.state.book.opens.waits_for(target)
            || self.prepares_book(target)
            || self.shows_book(&target.library, target.book, cx)
        {
            return;
        }
        let BookTarget { library, book } = target.clone();
        background::send(&self.backend, cx, move |backend| {
            ryn_view::reader::place::discard(backend, &Source::Library(library), book)
        });
    }

    fn reader_closed(&mut self, close: &PendingClose, cx: &mut Context<Self>) {
        let closed = self.state.close_reader();
        self.book.rating_hover = None;
        if closed.back_to_3d {
            self.back_from_reader_3d(cx);
        }
        let close = close.lock().take();
        match close {
            Some(close) => {
                self.book.close_runs = true;
                self.refresh_after_close(close, closed.notebook_books, cx);
            }
            None => {
                self.refresh(cx);
                if closed.notebook_books {
                    self.load_notebook_books(cx);
                }
            }
        }
        if let Some(book) = closed.detail {
            if self.state.screen == Screen::BookSources {
                self.focus_source_after_reader();
            } else {
                self.book.focus_action = true;
                self.load_detail(book, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn close_books_of(
        &mut self,
        gone: impl Fn(&LibraryId) -> bool,
        cx: &mut Context<Self>,
    ) {
        self.state.book.opens.end_of_libraries(&gone);
        let shows = |source: &Source| source.library().is_some_and(&gone);
        let reader = self
            .reader
            .take_if(|reader| shows(&reader.read(cx).model.doc.source));
        if let Some(reader) = &reader {
            self.watches._reader_subscription = None;
            self.take_reader_failures(reader, cx);
            reader.update(cx, |reader, cx| reader.close_without_library(cx));
        }
        let comic = self
            .comic
            .take_if(|comic| shows(&comic.read(cx).state.source));
        if let Some(comic) = &comic {
            self.watches._comic_subscription = None;
            self.take_comic_failures(comic, cx);
            comic.update(cx, |comic, cx| comic.close_without_library(cx));
        }
        if reader.is_some() || comic.is_some() {
            self.focus.focus_window = true;
            self.show_messages_after_book(cx);
        }
    }

    fn show_messages_after_book(&mut self, cx: &mut Context<Self>) {
        self.show_waiting_undo(cx);
        self.show_hidden_message(cx);
    }

    fn take_reader_failures(&mut self, reader: &Entity<ReaderView>, cx: &mut Context<Self>) {
        let failures = reader.update(cx, |reader, _| reader.model.doc.notices.take_failures());
        self.state.notices.keep_failures(failures);
    }

    fn take_comic_failures(&mut self, comic: &Entity<ComicView>, cx: &mut Context<Self>) {
        let failures = comic.update(cx, |comic, _| comic.state.notices.take_failures());
        self.state.notices.keep_failures(failures);
    }

    pub(crate) fn show_comic(&mut self, comic: Entity<ComicView>, cx: &mut Context<Self>) {
        self.watches._comic_subscription =
            Some(cx.subscribe(&comic, |view, comic, event, cx| match event {
                ComicEvent::AddFile(library) => view.add_reader_file(library.clone(), cx),
                ComicEvent::Closed(close) => {
                    view.comic = None;
                    view.watches._comic_subscription = None;
                    view.reader_closed(close, cx);
                    view.take_comic_failures(&comic, cx);
                    view.show_messages_after_book(cx);
                }
            }));
        if let Some(replaced) = self.comic.replace(comic) {
            self.take_comic_failures(&replaced, cx);
        }
        self.end_story();
        self.hold_undo_under_reader(cx);
        self.focus.focus_reader = true;
        self.say_after_open(cx);
        cx.notify();
    }

    pub(crate) fn show_reader(&mut self, reader: Entity<ReaderView>, cx: &mut Context<Self>) {
        self.watches._reader_subscription = Some(cx.subscribe(
            &reader,
            |view, reader, event, cx| match event {
                ReaderEvent::AddFile(library) => view.add_reader_file(library.clone(), cx),
                ReaderEvent::Closed(close) => {
                    if view.state.screen == Screen::Library3d {
                        view.paint_back_pages(&reader, cx);
                    }
                    view.reader = None;
                    view.watches._reader_subscription = None;
                    view.reader_closed(close, cx);
                    view.take_reader_failures(&reader, cx);
                    view.take_reader_undos(&reader, cx);
                    view.show_messages_after_book(cx);
                    // A comic from the desktop shows before this event of the book comes.
                    view.hold_undo_under_reader(cx);
                }
            },
        ));
        // No `Closed` comes from the replaced reader: its subscription is gone.
        if let Some(replaced) = self.reader.replace(reader) {
            self.take_reader_failures(&replaced, cx);
            self.take_reader_undos(&replaced, cx);
        }
        self.end_story();
        self.hold_undo_under_reader(cx);
        self.focus.focus_reader = true;
        self.say_after_open(cx);
        cx.notify();
    }
}
