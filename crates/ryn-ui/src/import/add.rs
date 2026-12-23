//! "Add books" and the import from calibre: `impl LibraryWindow` methods.

use ryn_api::AddReport;
use ryn_view::import::AddThen;

use crate::window::prelude::*;

impl LibraryWindow {
    pub fn add_books(&mut self, cx: &mut Context<Self>) {
        if !self.state.server.connection.can_add_books() {
            return;
        }
        let Some(library) = self.library() else {
            return;
        };
        // The chooser of the system takes some seconds to open: a screen reader hears that
        // it opens.
        self.say_chooser_opens(cx);
        let folder = crate::start_folder::chooser_start_folder(
            crate::start_folder::Chooser::Books,
            self.desk.books_folder.as_deref(),
        );
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(ryn_text::text!("import-add-prompt").into()),
            directory: Some(folder),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(files))) = paths.await else {
                return;
            };
            let _ = this.update(cx, |view, cx| {
                view.desk.books_folder = crate::start_folder::folder_of(&files);
                view.add_files(library, files, cx)
            });
        })
        .detach();
    }

    pub fn add_files(&mut self, library: LibraryId, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.add_files_then(library, files, false, 0, cx);
    }

    /// Adds book files. The toasts are the same for "Add books" and a drop
    /// (`LibraryAdded.dc.html`). After a drop (`dropped`), the library shows the dropped
    /// books; `skipped` counts the dropped files that "Add books" does not read.
    pub(crate) fn add_files_then(
        &mut self,
        library: LibraryId,
        files: Vec<PathBuf>,
        dropped: bool,
        skipped: usize,
        cx: &mut Context<Self>,
    ) {
        let asked = library.clone();
        let target = library.clone();
        self.add_call(
            &target,
            ryn_text::text!("import-adding-books"),
            cx,
            move |backend| ryn_view::import::actions::add_files_then(backend, &library, &files),
            move |view, report, cx| {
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

    /// Runs a call of "Add books", of a drop, or of the review of "Add books" in `library`
    /// (`work`). The busy toast shows `busy`, then the count and the meter of the run
    /// (`LibraryAddProgress.dc.html`): the first run starts the poll of the progress
    /// ([`Self::follow_add`]). `done` takes the report. The run ends also if the call
    /// fails, and the error goes to the toast, as for [`Self::call`].
    pub(crate) fn add_call(
        &mut self,
        library: &LibraryId,
        busy: &str,
        cx: &mut Context<Self>,
        work: impl FnOnce(&dyn Backend) -> ApiResult<AddReport> + Send + 'static,
        done: impl FnOnce(&mut Self, AddReport, &mut Context<Self>) + 'static,
    ) {
        // A loop asks already while another run goes on.
        let polls = self.state.add_poll().is_some();
        self.state.begin_add(library);
        if !polls {
            self.follow_add(cx);
        }
        self.call(
            Some(busy),
            cx,
            move |backend| Ok(work(backend)),
            move |view, result, cx| {
                view.state.end_add();
                match result {
                    Ok(report) => done(view, report, cx),
                    Err(error) => view.state.notices.error(error.message),
                }
            },
        );
    }

    /// Opens the sheet "Import from calibre" (`Import.dc.html`) on the calibre library at
    /// `source`, or at the default location.
    pub fn import_calibre(&mut self, source: Option<PathBuf>, cx: &mut Context<Self>) {
        self.open_import(source, cx);
    }
}
