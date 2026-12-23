//! The window side of opening a book: `impl LibraryWindow` methods that open the reader
//! or the page reader and show it.

use ryn_text::text;
use ryn_view::book::BookTarget;
use ryn_view::reader::open::{OpenReaderStart, Opened};
use ryn_view::reader::source::Source;

use crate::reader::PendingClose;
use crate::window::prelude::*;

impl LibraryWindow {
    pub fn open_reader(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The font of the reader warms up while the backend opens the book.
        super::canvas::warm_up(
            window.text_system().clone(),
            crate::fonts::family_of(ryn_api::ReaderFont::default()),
            cx,
        );
        self.open_reader_as(false, cx);
    }

    /// Opens the selected book in the reader. A private reading saves nothing; on a
    /// Guest Mac every reading is private.
    pub fn open_reader_as(&mut self, private: bool, cx: &mut Context<Self>) {
        self.open_reader_with(private, None, cx);
    }

    /// [`Self::open_reader_as`] with a toast over the reader once it shows.
    pub(crate) fn open_reader_with(
        &mut self,
        private: bool,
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
        let asked = target.clone();
        let seq = self.state.book.opens.ask(target.clone());
        self.call(
            Some(text!("reader-opening")),
            cx,
            move |backend| ryn_view::reader::open::open_reader_with(backend, &target, private),
            move |view, (opened, settings), cx| {
                if !view.takes_open(seq, &asked, cx) {
                    return;
                }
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

    /// False if the answer of the open `seq` came too late: the backend then releases the
    /// book.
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

    /// Releases a book that opened too late. The backend has one session for a book: if another
    /// open has the same book, a release would end its session.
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

    /// Runs what follows the close of a reader or a page reader. `close` is what the close
    /// stores: it runs before the list of the library and the markers of the 3D library.
    fn reader_closed(&mut self, close: &PendingClose, cx: &mut Context<Self>) {
        let closed = self.state.close_reader();
        if closed.back_to_3d {
            self.back_from_reader_3d(cx);
        }
        let close = close.lock().take();
        match close {
            Some(close) => self.refresh_after_close(close, closed.notebook_books, cx),
            None => {
                self.refresh(cx);
                if closed.notebook_books {
                    self.load_notebook_books(cx);
                }
            }
        }
        if let Some(book) = closed.detail {
            // The focus goes back to the action that opened the reader.
            self.book.focus_action = true;
            self.load_detail(book, cx);
        }
        cx.notify();
    }

    pub(crate) fn show_comic(&mut self, comic: Entity<ComicView>, cx: &mut Context<Self>) {
        self.watches._comic_subscription =
            Some(cx.subscribe(&comic, |view, _, event, cx| match event {
                ComicEvent::AddFile(library) => view.add_reader_file(library.clone(), cx),
                ComicEvent::Closed(close) => {
                    view.comic = None;
                    view.watches._comic_subscription = None;
                    view.reader_closed(close, cx);
                    view.show_waiting_undo(cx);
                }
            }));
        self.session.listen_after_open = false;
        self.comic = Some(comic);
        self.hold_undo_under_reader(cx);
        self.focus.focus_reader = true;
        self.say_after_open(cx);
        cx.notify();
    }

    /// Shows `reader`, also in the place of a reader that shows.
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
                    // The toast of the reader goes with it.
                    view.take_reader_undos(&reader, cx);
                    view.show_waiting_undo(cx);
                    // A comic from the desktop shows before this event of the book comes.
                    view.hold_undo_under_reader(cx);
                }
            },
        ));
        if std::mem::take(&mut self.session.listen_after_open) {
            reader.update(cx, |reader, cx| reader.toggle_listen(cx));
        }
        // The window takes the Undos of a reader that this one replaces: no `Closed` comes from
        // it, because its subscription is gone.
        if let Some(replaced) = self.reader.replace(reader) {
            self.take_reader_undos(&replaced, cx);
        }
        self.hold_undo_under_reader(cx);
        self.focus.focus_reader = true;
        self.say_after_open(cx);
        cx.notify();
    }
}
