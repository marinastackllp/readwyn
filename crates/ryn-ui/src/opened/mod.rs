use std::path::PathBuf;

use ryn_api::{AddReport, BookLink, FileContent, FileId, FileOpening, ReaderSettings};
use ryn_view::book::BookTarget;
use ryn_view::opened::actions::AddedFile;
use ryn_view::opened::{
    AttachAnswer, AttachRequest, Attached, FileAdded, FileOpened, FoundBookStep, OpenFileAnswer,
    OpenFileStart, ReviewDone, RunningAdd,
};

use crate::reader::open::AfterOpen;
use crate::reader::source::{Notice, OutsideFile};
use crate::window::prelude::*;

impl LibraryWindow {
    pub(crate) fn take_file_urls(urls: &mut Vec<String>) -> Vec<PathBuf> {
        ryn_view::opened::take_file_urls(urls)
    }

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

    pub fn open_book_files(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let Some(start) = self.state.open_file_start(&paths) else {
            return;
        };
        cx.activate(true);
        let (request, more) = match start {
            OpenFileStart::Refused(text) => {
                self.say(text, true, cx);
                return;
            }
            OpenFileStart::Open { request, more } => (request, more),
        };
        let seq = self.state.book.opens.ask_file(&request.path);
        let read = crate::shared::store_orders(cx).reader.begin_read();
        self.call_result(
            Some(Step::of(
                ryn_text::text!("opened-opening"),
                Place::App,
                &request.path,
            )),
            cx,
            move |backend| ryn_view::opened::actions::open_book_files(backend, &request),
            move |view, answer, cx| {
                let answer: OpenFileAnswer = match answer {
                    Ok(answer) => answer,
                    Err(error) => {
                        view.state.book.opens.answer(seq);
                        view.say(error.message, true, cx);
                        return;
                    }
                };
                let shown = matches!(
                    answer.opening,
                    Ok(FileOpening::AlreadyOpen(file)) if view.shows_file(file, cx)
                );
                match answer.step(seq, &mut view.state.book.opens, shown) {
                    FileOpened::Late { close_copy } => {
                        if let Some(file) = close_copy {
                            view.close_copy(file, cx);
                        }
                    }
                    FileOpened::Failed(message) => view.say(message, true, cx),
                    FileOpened::InLibrary { library, book } => {
                        view.open_found_book(library, book, more, cx)
                    }
                    FileOpened::Outside {
                        file,
                        targets,
                        settings,
                        adding,
                    } => {
                        let settings = crate::shared::settings_of_open(&read, settings, cx);
                        let mut bar = OutsideFile::new(file.id, file.copy, targets);
                        if adding && let Some(add) = view.state.book.opens.running_add(file.id) {
                            bar = bar.during(add);
                        }
                        view.show_outside_file(bar, file.content, settings, more, cx)
                    }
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
            Some(Step::of(
                ryn_text::text!("opened-opening"),
                self.state.place_of(&library),
                book,
            )),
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
                self.open_reader_with(false, AfterOpen::Read, notice, cx);
            }
        }
    }

    fn show_outside_file(
        &mut self,
        bar: OutsideFile,
        content: FileContent,
        settings: ReaderSettings,
        more: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.close_open_reader(cx);
        self.state.health.end_file_reviews();
        if self.state.leave_3d_for_file() {
            self.desk.menu = None;
        }
        self.session.after_open = more;
        let backend = self.backend.clone();
        match content {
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

    pub(crate) fn shown_file(&self, cx: &App) -> Option<FileId> {
        Some(self.shown_add(cx)?.file.id)
    }

    fn shown_add(&self, cx: &App) -> Option<RunningAdd> {
        match (&self.reader, &self.comic) {
            (Some(reader), _) => reader.read(cx).model.doc.running_add(),
            (_, Some(comic)) => comic.read(cx).state.running_add(),
            _ => None,
        }
    }

    fn set_adding(&mut self, adding: bool, cx: &mut Context<Self>) {
        if let Some(reader) = self.reader.clone() {
            reader.update(cx, |reader, cx| reader.set_adding(adding, cx));
        }
        if let Some(comic) = self.comic.clone() {
            comic.update(cx, |comic, cx| comic.set_adding(adding, cx));
        }
    }

    pub(crate) fn begin_file_add(&mut self, cx: &mut Context<Self>) -> Option<RunningAdd> {
        let add = self.shown_add(cx)?;
        add.place.begin(self.state.can_save());
        self.set_adding(true, cx);
        self.state.book.opens.begin_add(add.clone());
        Some(add)
    }

    fn end_file_add(&mut self, file: FileId, cx: &mut Context<Self>) -> Option<RunningAdd> {
        let add = self.state.book.opens.end_add(file);
        if self.shows_file(file, cx) {
            self.set_adding(false, cx);
        } else {
            self.close_copy(file, cx);
        }
        add
    }

    pub(crate) fn add_reader_file(&mut self, library: LibraryId, cx: &mut Context<Self>) {
        if self.state.is_other_library(&library) && self.asks_before_switch(cx) {
            self.set_adding(false, cx);
            return;
        }
        let Some(RunningAdd { file, place, .. }) = self.begin_file_add(cx) else {
            return;
        };
        let target = library.clone();
        let held = self.held_before_add(&library, cx);
        let stores = open_stores(cx);
        let (file, copy) = (file.id, file.copy);
        let work = long_tasks(cx).during(
            LongTask::AddBooks,
            self.state.server.computer(),
            move |backend| {
                held.run_then(backend, |backend| {
                    ryn_view::opened::actions::add_reader_file(
                        backend, &target, copy, &stores, &place,
                    )
                })
            },
        );
        self.call(
            None,
            |reason| ryn_text::text!("opened-add-failed", reason = reason),
            cx,
            work,
            move |view, added, cx| match added {
                Ok(AddedFile { report, place }) => {
                    view.reader_file_added(file, library, report, cx);
                    view.say_place_not_stored(place, cx);
                }
                Err(message) => view.add_failed(file, &message, cx),
            },
        );
    }

    pub(crate) fn add_failed(&mut self, file: FileId, reason: &str, cx: &mut Context<Self>) {
        let shown = self.shows_file(file, cx);
        let text = match self.end_file_add(file, cx) {
            Some(add) if !shown => add.failed_text(reason),
            _ => ryn_view::opened::add_failed_text(reason),
        };
        self.say(text, true, cx);
    }

    fn reader_file_added(
        &mut self,
        file: FileId,
        library: LibraryId,
        report: AddReport,
        cx: &mut Context<Self>,
    ) {
        let shown = self.shows_file(file, cx);
        match self.state.apply_file_added(library.clone(), &report, shown) {
            FileAdded::Failed(reason) => self.add_failed(file, &reason, cx),
            FileAdded::Review => {
                self.end_file_add(file, cx);
                cx.notify();
            }
            FileAdded::Attach(book) => self.attach_reader(file, library, book, cx),
        }
    }

    pub(crate) fn reader_review_done(
        &mut self,
        file: FileId,
        library: LibraryId,
        report: Option<&AddReport>,
        cx: &mut Context<Self>,
    ) {
        match ryn_view::opened::review_done(report) {
            ReviewDone::Failed(reason) => self.add_failed(file, &reason, cx),
            ReviewDone::Attach(book) => self.attach_reader(file, library, book, cx),
            ReviewDone::Stop => {
                self.end_file_add(file, cx);
            }
        }
    }

    fn attach_reader(
        &mut self,
        file: FileId,
        library: LibraryId,
        book: BookId,
        cx: &mut Context<Self>,
    ) {
        if !self.shows_file(file, cx) {
            self.added_without_reader(file, &library, cx);
            return;
        }
        let add = self.state.book.opens.running_add(file);
        let request = AttachRequest {
            library: library.clone(),
            book,
            comic: self.comic.is_some(),
            place: add.map(|add| add.place.clone()).unwrap_or_default(),
        };
        self.call(
            None,
            |reason| ryn_text::text!("opened-add-failed", reason = reason),
            cx,
            move |backend| ryn_view::opened::actions::attach_reader(backend, &request),
            move |view, opened, cx| match opened {
                Ok(answer) if view.shows_file(file, cx) => {
                    view.attached(library, book, file, answer, cx)
                }
                Err(message) if view.shows_file(file, cx) => {
                    view.end_file_add(file, cx);
                    view.reload_libraries(cx);
                    view.say(view.state.added_not_open(&library, &message), true, cx);
                }
                _ => {
                    let target = BookTarget { library, book };
                    view.release_open(&target, cx);
                    view.added_without_reader(file, &target.library, cx);
                }
            },
        );
    }

    fn added_without_reader(&mut self, file: FileId, library: &LibraryId, cx: &mut Context<Self>) {
        self.end_file_add(file, cx);
        self.reload_libraries(cx);
        if self.reader.is_none() && self.comic.is_none() {
            // The close can say that it did not store the place: this message must not cover it.
            let added = self.state.attached_notice(library);
            if self.state.notices.info_after(added) {
                self.message_shown(cx);
            }
            cx.notify();
        }
    }

    fn attached(
        &mut self,
        library: LibraryId,
        book: BookId,
        file: FileId,
        answer: AttachAnswer,
        cx: &mut Context<Self>,
    ) {
        self.state.book.opens.end_add(file);
        let private = self.state.attached_private();
        let added = self.state.attached_notice(&library);
        let AttachAnswer {
            opened,
            has_progress,
        } = answer;
        let in_place = match (&opened, self.reader.clone(), self.comic.clone()) {
            _ if has_progress => false,
            (Attached::Book(found), Some(reader), _) => reader.update(cx, |reader, cx| {
                reader.attach(library.clone(), found.clone(), private, cx)
            }),
            (Attached::Comic(found), _, Some(comic)) => comic.update(cx, |comic, cx| {
                comic.attach(library.clone(), found.clone(), private, cx)
            }),
            _ => false,
        };
        if !in_place {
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
            |reason| ryn_text::text!("opened-not-closed", reason = reason),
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
