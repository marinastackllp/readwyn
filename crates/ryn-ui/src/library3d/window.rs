//! The 3D library in the library window: entering and leaving it, and what its view asks
//! for.
//!
//! The view of the 3D library stays alive while the book screen or the reader shows a
//! book that the user took out, so that "‹ Back" comes back to the same place. Leaving
//! the 3D library keeps its place for the next visit in this session.

use std::time::{Duration, Instant};

use gpui::{AppContext, Context, Entity, Task, Window};
use ryn_api::{BookId, LibraryId};
use ryn_view::book::BookTarget;
use ryn_view::library3d::{PrepareReply, PrepareStart, ReadEnd, actions, state};
use ryn_view::state::Screen;

use crate::background;
use crate::library3d::pages::ReadPages;
use crate::library3d::{Library3dEvent, Library3dView, run};
use crate::reader::ReaderView;
use crate::reader::print::{Print, PrintedSpread};
use crate::window::LibraryWindow;

/// The layout of the reader that a frame of the 3D library does at most while the reader
/// opens in the background.
const PREPARE_BUDGET: Duration = Duration::from_millis(2);

/// A reader that opens while the user carries the book to a table: the window opens the
/// book in the background, lays out the spread that the reader shows first, and paints
/// its pages for the open book. The main button at the end of the read shows this reader.
pub struct PreparedReader {
    book: BookId,
    /// The size of a leaf of the book in millimetres.
    leaf: [f32; 2],
    reader: Option<Entity<ReaderView>>,
    /// The pages are painting or painted.
    printed: bool,
    /// The read ended before the book was open: the reader shows when it is.
    show: bool,
    /// The click, and the longest step of the layout in a frame, for the log.
    started: Instant,
    longest_step: Duration,
    _task: Task<()>,
}

pub type Places =
    std::collections::HashMap<LibraryId, (ryn_library3d::Tier, ryn_library3d::movement::Pose)>;

impl LibraryWindow {
    /// True if the current library has books: the entry button and ⇧⌘L work. Never on a
    /// system without the 3D library (`AVAILABLE`).
    pub fn can_enter_library_3d(&self) -> bool {
        crate::library3d::AVAILABLE
            && self.state.library.current.is_some()
            && state::can_enter(self.state.library.library_total())
    }

    pub fn enter_library_3d(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_enter_library_3d() {
            return;
        }
        let Some(library) = self.state.library.current.clone() else {
            return;
        };
        // The page of a book keeps its view for "Back". Only a new view reads the books again.
        if self.library3d.is_some() && self.state.screen != Screen::Library3d {
            self.leave_library_3d(cx);
        }
        if self.library3d.is_none() {
            let backend = self.backend.clone();
            let level = self.state.level();
            let count = self.state.library.library_total() as usize;
            let restore = self.library3d_host.places.get(&library).copied();
            let view = cx
                .new(|cx| Library3dView::new(backend, library, level, count, restore, window, cx));
            self.library3d_host._subscription =
                Some(cx.subscribe(&view, |this, _, event: &Library3dEvent, cx| {
                    this.on_library_3d(event, cx)
                }));
            self.library3d = Some(view);
            // The new view has the focus: a focus that waits for the next frame would take it.
            self.focus.focus_window = false;
        }
        self.nav(cx, |s| s.go(Screen::Library3d));
        cx.notify();
    }

    /// The recorded runs of the checks (`library3d::run`): the window selects the library
    /// of the run and enters its 3D library as soon as its books show.
    pub(crate) fn follow_run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.session.run_entered {
            return;
        }
        let Some(config) = crate::library3d::run::config() else {
            return;
        };
        let wait = |this: &mut Self, why: &str| {
            let wait = format!(
                // Not UI text: a line of the log of a run.
                "3D run: waits for {why}: {} libraries, current {:?}, {} books, {:?}",
                this.state.library.libraries.len(),
                this.state.library.current,
                this.state.library.library_total(),
                this.state.server.connection,
            );
            if this.session.run_wait.as_ref() != Some(&wait) {
                eprintln!("{wait}");
                this.session.run_wait = Some(wait);
            }
        };
        if let Some(name) = &config.library {
            let Some(id) = self
                .state
                .library
                .libraries
                .iter()
                .find(|l| &l.name == name)
                .map(|l| l.id.clone())
            else {
                // Not UI text: a line of the log of a run.
                wait(self, "the library");
                return;
            };
            if self.state.library.current.as_ref() != Some(&id) {
                self.select_library(id, cx);
                return;
            }
        }
        if self.can_enter_library_3d() {
            self.session.run_entered = true;
            eprintln!("3D run: enters the 3D library");
            self.enter_library_3d(window, cx);
        } else {
            // Not UI text: a line of the log of a run.
            wait(self, "the books");
        }
    }

    pub fn leave_library_3d(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = self.library3d.take() {
            let view = view.read(cx);
            if let Some(place) = view.place() {
                self.library3d_host
                    .places
                    .insert(view.screen.library_id.clone(), place);
            }
        }
        self.library3d_host._subscription = None;
        if self.state.leave_library_3d() {
            self.desk.menu = None;
        }
        // The focus of the 3D library went with it: the window takes it back, so that
        // its keys and menu items work.
        self.focus.focus_window = true;
        cx.notify();
    }

    fn on_library_3d(&mut self, event: &Library3dEvent, cx: &mut Context<Self>) {
        match event {
            Library3dEvent::Leave => {
                self.leave_library_3d(cx);
                // Escape or "Back to the library": the books take the focus, and a screen
                // reader says the book, not the window alone.
                if self.state.screen == Screen::Library {
                    self.book.focus_books = true;
                }
            }
            Library3dEvent::Prepare {
                book,
                private,
                leaf,
            } => self.prepare_reader(*book, *private, *leaf, cx),
            Library3dEvent::Read { book, private } => {
                let prepared = self.library3d_host.prepared.as_ref().map(|p| p.book);
                match self.state.read_ends_3d(*book, prepared) {
                    ReadEnd::ShowPrepared => self.show_prepared(*private, cx),
                    ReadEnd::OpenReader { back } => {
                        self.open_reader_as(*private, cx);
                        if back {
                            self.back_to_library_3d(cx);
                        }
                    }
                }
            }
            Library3dEvent::Open(book) => {
                self.state.select_book_from_3d(*book);
                self.open_book(cx);
            }
            Library3dEvent::Details(book) => {
                let book = *book;
                self.nav(cx, |s| s.open_book_from_3d(book));
                self.focus.focus_window = true;
                self.load_detail(book, cx);
                cx.notify();
            }
            Library3dEvent::Settings(settings) => {
                crate::shared::publish(crate::shared::Change::Library3d(settings.clone()), cx);
            }
        }
    }

    pub(crate) fn back_from_reader_3d(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = &self.library3d {
            view.update(cx, |view, cx| view.back_from_reader(cx));
        }
    }

    pub(crate) fn refresh_reading_3d(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = &self.library3d {
            view.update(cx, |view, cx| view.refresh_reading(cx));
        }
    }

    /// Shows the 3D library again after the book screen, or after a reader that did not
    /// open: the book stands on its shelf, and the markers show a change of status or
    /// progress at once.
    pub(crate) fn back_to_library_3d(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = &self.library3d {
            view.update(cx, |view, cx| view.come_back(cx));
        }
    }
}

impl LibraryWindow {
    /// Opens `book` in the reader in the background, at the click on its main button in
    /// the 3D library (`Library3dEvent::Prepare`). A book of another Mac that is not on
    /// this Mac opens no reader: the open book shows its made-up first page.
    fn prepare_reader(
        &mut self,
        book: BookId,
        private: bool,
        leaf: [f32; 2],
        cx: &mut Context<Self>,
    ) {
        self.discard_prepared(cx);
        let request = match self.state.prepare_reader_request(book, private) {
            PrepareStart::NoLibrary => return,
            PrepareStart::Away => {
                self.no_read_pages(cx);
                return;
            }
            PrepareStart::Open(request) => request,
        };
        let private = request.private;
        let target = BookTarget {
            library: request.library.clone(),
            book,
        };
        let seq = self.state.book.opens.ask(target.clone());
        let reader_library = request.library.clone();
        let asked = request.clone();
        let task = background::run(
            &self.backend,
            cx,
            move |backend| actions::prepare_reader(backend, &asked),
            move |view, opened, cx| {
                if !view.state.book.opens.answer(seq) {
                    view.library3d_host.prepared = None;
                }
                let waiting = view
                    .library3d_host
                    .prepared
                    .as_ref()
                    .map(|p| (p.book, p.show));
                match (request.reply_step(waiting, opened.is_ok()), opened) {
                    (PrepareReply::Make { show }, Ok((reader_book, settings))) => {
                        let backend = view.backend.clone();
                        let reader = cx.new(|cx| {
                            ReaderView::new_as(
                                backend,
                                reader_library,
                                reader_book,
                                settings,
                                private,
                                cx,
                            )
                        });
                        if let Some(prepared) = view.library3d_host.prepared.as_mut() {
                            prepared.reader = Some(reader);
                        }
                        if show {
                            view.show_prepared(private, cx);
                        }
                    }
                    (PrepareReply::Release, _) => view.release_open(&target, cx),
                    (PrepareReply::Failed { open }, _) => {
                        view.library3d_host.prepared = None;
                        view.no_read_pages(cx);
                        if open {
                            view.open_reader_as(private, cx);
                        }
                    }
                    _ => {}
                }
                cx.notify();
            },
        );
        self.library3d_host.prepared = Some(PreparedReader {
            book,
            leaf,
            reader: None,
            printed: false,
            show: false,
            started: Instant::now(),
            longest_step: Duration::ZERO,
            _task: task,
        });
    }

    /// The open book of the read shows the made-up first page.
    fn no_read_pages(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = &self.library3d {
            view.update(cx, |view, cx| view.no_read_pages(cx));
        }
    }

    /// The main button at the end of a read shows the prepared reader: the book opens once,
    /// and the reader shows the same spread as the open book. If the book is not open yet,
    /// the reader shows as soon as it is. A Guest Mac and "Read privately" (`private`) give a
    /// private reader.
    fn show_prepared(&mut self, private: bool, cx: &mut Context<Self>) {
        let Some(prepared) = self.library3d_host.prepared.as_mut() else {
            return;
        };
        let Some(reader) = prepared.reader.clone() else {
            prepared.show = true;
            return;
        };
        self.library3d_host.prepared = None;
        let private = self.state.apply_prepared_reader(private);
        reader.update(cx, |reader, _| reader.model.doc.private = private);
        self.stop_word_speech(cx);
        self.show_reader(reader, cx);
    }

    pub(crate) fn prepares_book(&self, target: &BookTarget) -> bool {
        self.library().as_ref() == Some(&target.library)
            && self
                .library3d_host
                .prepared
                .as_ref()
                .is_some_and(|prepared| prepared.book == target.book)
    }

    fn discard_prepared(&mut self, cx: &mut Context<Self>) {
        if let Some(prepared) = self.library3d_host.prepared.take()
            && let Some(reader) = prepared.reader
        {
            reader.update(cx, |reader, cx| reader.discard(cx));
        }
    }

    /// One step of the prepared reader in a frame: the layout of its first spread within
    /// [`PREPARE_BUDGET`], then the painting of its pages on a background thread. A read
    /// that stopped closes it.
    pub(crate) fn step_prepared(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(prepared) = &self.library3d_host.prepared else {
            return;
        };
        let book = prepared.book;
        let reading = self
            .library3d
            .as_ref()
            .and_then(|view| view.read(cx).reading_book());
        if reading != Some(book) && !prepared.show {
            self.discard_prepared(cx);
            return;
        }
        let (Some(reader), false) = (prepared.reader.clone(), prepared.printed) else {
            return;
        };
        let step = Instant::now();
        let ready = reader.update(cx, |reader, cx| reader.prepare(window, PREPARE_BUDGET, cx));
        let Some(prepared) = self.library3d_host.prepared.as_mut() else {
            return;
        };
        prepared.longest_step = prepared.longest_step.max(step.elapsed());
        if !ready {
            return;
        }
        let Some((spread, job)) = reader.read(cx).print(prepared.leaf, cx) else {
            return;
        };
        prepared.printed = true;
        let laid_out = prepared.started.elapsed();
        let longest = prepared.longest_step;
        cx.spawn(async move |this, cx| {
            let print = cx
                .background_executor()
                .spawn(async move { job.paint() })
                .await;
            let _ = this.update(cx, |view, cx| {
                let pages = read_pages(book, spread, print);
                eprintln!(
                    "3D library: the pages of the reader {} ms after the click (layout {} ms, \
                     its longest step in a frame {:.1} ms; painting {:.0} ms)",
                    laid_out.as_millis() + pages.paint_ms as u128,
                    laid_out.as_millis(),
                    longest.as_secs_f64() * 1000.0,
                    pages.paint_ms,
                );
                if let Some(l3d) = &view.library3d {
                    l3d.update(cx, |l3d, cx| l3d.set_read_pages(pages, cx));
                }
            });
        })
        .detach();
        if run::config().is_some() {
            eprintln!(
                "3D run: read: the reader laid out its spread in {} ms",
                laid_out.as_millis()
            );
        }
    }

    pub(crate) fn paint_back_pages(&mut self, reader: &Entity<ReaderView>, cx: &mut Context<Self>) {
        let Some(l3d) = self.library3d.clone() else {
            return;
        };
        let book = reader.read(cx).model.doc.book.book;
        let Some(leaf) = l3d.read(cx).leaf_of(book) else {
            return;
        };
        let Some((spread, job)) = reader.read(cx).print(leaf, cx) else {
            return;
        };
        cx.spawn(async move |_, cx| {
            let print = cx
                .background_executor()
                .spawn(async move { job.paint() })
                .await;
            let _ = l3d.update(cx, |l3d, cx| {
                l3d.set_back_pages(read_pages(book, spread, print), cx)
            });
        })
        .detach();
    }
}

fn read_pages(book: BookId, spread: PrintedSpread, print: Print) -> ReadPages {
    ReadPages {
        book,
        chapter: spread.spread.chapter,
        page: spread.spread.page,
        share: spread.share,
        width: print.width,
        height: print.height,
        rgba: print.rgba,
        left: spread.left,
        paint_ms: print.ms,
    }
}
