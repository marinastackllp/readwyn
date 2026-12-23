//! A book file from the desktop: what the window does with a file that the system gave it,
//! and the add of a file that the reader shows. The backend decides which library has the
//! file.

use std::path::PathBuf;

use ryn_api::{AddReport, BookLink, FileContent, FileId, OpenFile, ReaderSettings};
use ryn_view::book::BookTarget;
use ryn_view::opened::{
    AttachRequest, Attached, FileAdded, FileOpened, FoundBookStep, OpenFileAnswer, OpenFileStart,
    ReviewDone,
};

use crate::reader::source::{AddTarget, Notice, OutsideFile};
use crate::window::prelude::*;

impl LibraryWindow {
    pub(crate) fn take_file_urls(urls: &mut Vec<String>) -> Vec<PathBuf> {
        ryn_view::opened::take_file_urls(urls)
    }

    /// Says `text` in the toast of what shows: the reader, the comic, or the window.
    pub(crate) fn say(&mut self, text: String, error: bool, cx: &mut Context<Self>) {
        let notice = if error {
            Notice::failure(text.clone())
        } else {
            Notice::info(text.clone())
        };
        if let Some(reader) = &self.reader {
            reader.update(cx, |reader, cx| reader.show_notice(notice, cx));
        } else if let Some(comic) = &self.comic {
            comic.update(cx, |comic, cx| comic.show_notice(notice, cx));
        } else if error {
            self.error(text, cx);
        } else {
            self.info(text, cx);
        }
        cx.notify();
    }

    /// Opens the first of `paths`: a double click in Finder or in the file manager. The
    /// other files stay closed, and the toast says so. Until the answer comes, the window
    /// stays as it is, so a file that does not read changes nothing.
    pub fn open_book_files(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let Some(start) = self.state.open_file_start(&paths) else {
            return;
        };
        cx.activate(true);
        // Every sheet except a review of matching books stays under the reader.
        let (request, more) = match start {
            OpenFileStart::Refused(text) => {
                self.say(text, true, cx);
                return;
            }
            OpenFileStart::Open { request, more } => (request, more),
        };
        let seq = self.state.book.opens.ask_file(&request.path);
        self.call(
            Some(ryn_text::text!("opened-opening")),
            cx,
            move |backend| ryn_view::opened::actions::open_book_files(backend, &request),
            move |view, answer: OpenFileAnswer, cx| {
                let opened = answer.step(|file| view.shows_file(file, cx));
                let late = !view.state.book.opens.answer(seq);
                match opened {
                    FileOpened::InLibrary { .. } if late => {}
                    FileOpened::Outside { file, .. } if late => view.close_copy(file.id, cx),
                    FileOpened::Failed(message) => view.say(message, true, cx),
                    FileOpened::InLibrary { library, book } => {
                        view.open_found_book(library, book, more, cx)
                    }
                    FileOpened::Outside {
                        file,
                        targets,
                        settings,
                    } => view.show_outside_file(*file, targets, settings, more, cx),
                    FileOpened::AlreadyOpen { close_copy } => {
                        if let Some(file) = close_copy {
                            view.close_copy(file, cx);
                        }
                        if let Some(more) = more {
                            view.say(more, false, cx);
                        }
                    }
                }
            },
        );
    }

    /// Opens the book of `link` in its own library, also if the current library has the same
    /// file.
    pub(crate) fn open_book_link(&mut self, link: BookLink, cx: &mut Context<Self>) {
        cx.activate(true);
        if let Some(text) = self.state.open_refused() {
            self.say(text, true, cx);
            return;
        }
        let BookLink { library, book } = link;
        let asked = library.clone();
        let seq = self.state.book.opens.ask(BookTarget {
            library: library.clone(),
            book,
        });
        self.call_result(
            Some(ryn_text::text!("opened-opening")),
            cx,
            move |backend| ryn_view::opened::actions::check_link_library(backend, &asked),
            move |view, checked, cx| {
                let late = !view.state.book.opens.answer(seq);
                match checked {
                    Err(error) => view.say(error.message, true, cx),
                    Ok(()) if late => {}
                    Ok(()) => view.open_found_book(library, book, None, cx),
                }
            },
        );
    }

    fn shows_file(&self, file: FileId, cx: &App) -> bool {
        self.reader
            .as_ref()
            .is_some_and(|r| r.read(cx).shows_file(file))
            || self
                .comic
                .as_ref()
                .is_some_and(|c| c.read(cx).shows_file(file))
    }

    pub(crate) fn shows_book(&self, library: &LibraryId, book: BookId, cx: &App) -> bool {
        self.reader
            .as_ref()
            .is_some_and(|r| r.read(cx).shows_book(library, book))
            || self
                .comic
                .as_ref()
                .is_some_and(|c| c.read(cx).shows_book(library, book))
    }

    /// The reader that shows closes as "Back" closes it: it saves its place.
    pub(crate) fn close_open_reader(&mut self, cx: &mut Context<Self>) {
        if let Some(reader) = self.reader.clone() {
            reader.update(cx, |reader, cx| reader.close_book(cx));
        }
        if let Some(comic) = self.comic.clone() {
            comic.update(cx, |comic, cx| comic.close(cx));
        }
    }

    fn open_found_book(
        &mut self,
        library: LibraryId,
        book: BookId,
        more: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let shown = self.shows_book(&library, book, cx);
        match self.state.found_book_step(library, more, shown) {
            FoundBookStep::Shown(more) => {
                if let Some(more) = more {
                    self.say(more, false, cx);
                }
            }
            FoundBookStep::Open { select, notice } => {
                if select.is_some() && self.asks_before_switch(cx) {
                    return;
                }
                self.close_open_reader(cx);
                if let Some(library) = select {
                    self.select_library(library, cx);
                }
                self.nav(cx, |s| s.apply_found_book(book));
                self.load_detail(book, cx);
                self.open_reader_with(false, notice, cx);
            }
        }
    }

    fn show_outside_file(
        &mut self,
        file: OpenFile,
        targets: Vec<AddTarget>,
        settings: ReaderSettings,
        more: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.close_open_reader(cx);
        if self.state.leave_3d_for_file() {
            self.desk.menu = None;
        }
        self.session.after_open = more;
        let backend = self.backend.clone();
        let bar = OutsideFile::new(file.id, file.copy, targets);
        match file.content {
            FileContent::Book(book) => {
                let reader = cx.new(|cx| ReaderView::for_file(backend, bar, book, settings, cx));
                self.show_reader(reader, cx);
            }
            FileContent::Comic(comic) => {
                let reader = cx.new(|cx| ComicView::for_file(backend, bar, comic, settings, cx));
                self.show_comic(reader, cx);
            }
        }
    }

    pub(crate) fn say_after_open(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.session.after_open.take() {
            self.say(text, false, cx);
        }
    }

    fn reader_file(&self, cx: &App) -> Option<(FileId, PathBuf)> {
        let file = match (&self.reader, &self.comic) {
            (Some(reader), _) => reader.read(cx).model.doc.file.clone(),
            (_, Some(comic)) => comic.read(cx).state.file.clone(),
            _ => None,
        }?;
        Some((file.id, file.copy))
    }

    fn stop_adding(&mut self, cx: &mut Context<Self>) {
        if let Some(reader) = self.reader.clone() {
            reader.update(cx, |reader, cx| reader.set_adding(false, cx));
        }
        if let Some(comic) = self.comic.clone() {
            comic.update(cx, |comic, cx| comic.set_adding(false, cx));
        }
    }

    pub(crate) fn add_reader_file(&mut self, library: LibraryId, cx: &mut Context<Self>) {
        let Some((_, copy)) = self.reader_file(cx) else {
            return;
        };
        // The window shows the library of the added book.
        if self.state.is_other_library(&library) && self.asks_before_switch(cx) {
            return;
        }
        let target = library.clone();
        self.call(
            None,
            cx,
            move |backend| ryn_view::opened::actions::add_reader_file(backend, &target, copy),
            move |view, report, cx| match report {
                Ok(report) => view.reader_file_added(library, report, cx),
                Err(message) => view.add_failed(&message, cx),
            },
        );
    }

    pub(crate) fn add_failed(&mut self, reason: &str, cx: &mut Context<Self>) {
        self.stop_adding(cx);
        self.say(ryn_view::opened::add_failed_text(reason), true, cx);
    }

    fn reader_file_added(&mut self, library: LibraryId, report: AddReport, cx: &mut Context<Self>) {
        match self.state.apply_file_added(library.clone(), &report) {
            FileAdded::Failed(reason) => self.add_failed(&reason, cx),
            FileAdded::Review => cx.notify(),
            FileAdded::Attach(book) => self.attach_reader(library, book, cx),
        }
    }

    pub(crate) fn reader_review_done(
        &mut self,
        library: LibraryId,
        report: Option<&AddReport>,
        cx: &mut Context<Self>,
    ) {
        match ryn_view::opened::review_done(report) {
            ReviewDone::Failed(reason) => self.add_failed(&reason, cx),
            ReviewDone::Attach(book) => self.attach_reader(library, book, cx),
            ReviewDone::Stop => self.stop_adding(cx),
        }
    }

    fn attach_reader(&mut self, library: LibraryId, book: BookId, cx: &mut Context<Self>) {
        let Some((file, _)) = self.reader_file(cx) else {
            return;
        };
        let request = AttachRequest {
            library: library.clone(),
            book,
            comic: self.comic.is_some(),
        };
        self.call(
            None,
            cx,
            move |backend| ryn_view::opened::actions::attach_reader(backend, &request),
            move |view, opened, cx| match opened {
                Ok(opened) => view.attached(library, book, file, opened, cx),
                Err(message) => view.add_failed(&message, cx),
            },
        );
    }

    fn attached(
        &mut self,
        library: LibraryId,
        book: BookId,
        file: FileId,
        opened: Attached,
        cx: &mut Context<Self>,
    ) {
        let private = self.state.attached_private();
        let added = self.state.attached_notice(&library);
        let in_place = match (&opened, self.reader.clone(), self.comic.clone()) {
            (Attached::Book(found), Some(reader), _) => reader.update(cx, |reader, cx| {
                reader.attach(library.clone(), found.clone(), private, cx)
            }),
            (Attached::Comic(found), _, Some(comic)) => comic.update(cx, |comic, cx| {
                comic.attach(library.clone(), found.clone(), private, cx)
            }),
            _ => false,
        };
        if !in_place {
            // "Add to that book" of the review: the book reads a file of its own. The reader
            // opens that book at its saved place.
            let backend = self.backend.clone();
            let settings = self.reader_settings(cx);
            let keep = library.clone();
            match opened {
                Attached::Book(found) => {
                    let reader = cx
                        .new(|cx| ReaderView::new_as(backend, keep, found, settings, private, cx));
                    self.show_reader(reader, cx);
                }
                Attached::Comic(found) => {
                    self.comic = None;
                    let reader =
                        cx.new(|cx| ComicView::new_as(backend, keep, found, settings, private, cx));
                    self.show_comic(reader, cx);
                }
            }
        }
        let follow_up = self.state.attached_follow_up(&library, in_place);
        if follow_up.close_copy {
            self.close_copy(file, cx);
        }
        if follow_up.select_library {
            self.select_library(library, cx);
        } else {
            self.reload_libraries(cx);
        }
        let shown = self.state.apply_attached(book);
        self.desk.menu = None;
        self.load_detail(shown.load_detail, cx);
        self.say(added, false, cx);
    }

    fn close_copy(&mut self, file: FileId, cx: &mut Context<Self>) {
        self.call(
            None,
            cx,
            move |backend| ryn_view::opened::actions::close_copy(backend, file),
            |_, (), _| {},
        );
    }

    fn reader_settings(&self, cx: &App) -> ReaderSettings {
        match (&self.reader, &self.comic) {
            (Some(reader), _) => reader.read(cx).model.doc.settings,
            (_, Some(comic)) => comic.read(cx).state.settings,
            _ => ReaderSettings::default(),
        }
    }
}
