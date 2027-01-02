use std::collections::BTreeSet;

use ryn_api::AddReport;
use ryn_view::import::AddThen;

use crate::window::prelude::*;

fn add_step(place: Place, files: &[PathBuf]) -> Step {
    let files: BTreeSet<_> = files.iter().collect();
    Step::of(ryn_text::text!("import-adding-books"), place, files)
}

impl LibraryWindow {
    pub fn add_books(&mut self, cx: &mut Context<Self>) {
        if !self.state.server.connection.can_add_books() {
            return;
        }
        let Some(library) = self.library() else {
            return;
        };
        self.say_chooser_opens(cx);
        crate::start_folder::in_start_folder(
            crate::start_folder::Chooser::Books,
            self.desk.books_folder.as_deref(),
            cx,
            |view, folder, cx| {
                let paths = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: true,
                    prompt: Some(ryn_text::text!("import-add-prompt").into()),
                    directory: Some(folder),
                });
                view.when_chosen(paths, cx, move |view, files, cx| {
                    view.desk.books_folder = crate::start_folder::folder_of(&files);
                    view.add_files(library, files, cx)
                });
            },
        );
    }

    pub fn add_files(&mut self, library: LibraryId, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        let step = add_step(self.state.place_of(&library), &files);
        self.add_with(library, step, false, cx, move |backend, library| {
            ryn_view::import::actions::add_chosen_files(backend, library, &files)
        });
    }

    pub(crate) fn add_dropped_files(
        &mut self,
        library: LibraryId,
        files: Vec<PathBuf>,
        skipped: usize,
        cx: &mut Context<Self>,
    ) {
        let step = add_step(self.state.place_of(&library), &files);
        self.add_with(library, step, true, cx, move |backend, library| {
            let report = ryn_view::import::actions::add_files_then(backend, library, &files)?;
            Ok((report, skipped))
        });
    }

    fn add_with(
        &mut self,
        library: LibraryId,
        step: Step,
        dropped: bool,
        cx: &mut Context<Self>,
        add: impl FnOnce(&dyn Backend, &LibraryId) -> ApiResult<(AddReport, usize)> + Send + 'static,
    ) {
        let asked = library.clone();
        let target = library.clone();
        self.add_call(
            &target,
            step,
            cx,
            move |backend| add(backend, &library),
            move |view, (report, skipped), cx| {
                let applied = view
                    .state
                    .apply_add_report(&report, &asked, skipped, dropped);
                if applied.clear_search {
                    view.inputs
                        .search
                        .update(cx, |input, cx| input.set_text("", cx));
                }
                match applied.then {
                    AddThen::Refresh => view.refresh(cx),
                    AddThen::RevealDropped => view.show_dropped(report, cx),
                }
            },
        );
    }

    pub(crate) fn add_call<T: Send + 'static>(
        &mut self,
        library: &LibraryId,
        step: Step,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let polls = self.state.add_poll().is_some();
        self.state.begin_add(library);
        if !polls {
            self.follow_add(cx);
        }
        let held = self.held_before_add(library, cx);
        let work = long_tasks(cx).during(
            LongTask::AddBooks,
            self.state.server.computer(),
            move |backend| Ok(held.run_then(backend, work)),
        );
        self.call(
            Some(step),
            |reason| ryn_text::text!("library-books-not-added", reason = reason),
            cx,
            work,
            move |view, result, cx| {
                view.state.end_add();
                match result {
                    Ok(report) => done(view, report, cx),
                    Err(error) => view.state.notices.failure(error, |reason| {
                        ryn_text::text!("library-books-not-added", reason = reason)
                    }),
                }
            },
        );
    }

    pub fn import_calibre(&mut self, source: Option<PathBuf>, cx: &mut Context<Self>) {
        self.open_import(source, cx);
    }
}
