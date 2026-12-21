//! The save of an export of the highlights: the file chooser of the system, then the write
//! of the file. The Notebook, the Highlights tab of the page of a book, and the tab
//! Highlights of the reader save the same file in the same way (`ReaderHighlights.dc.html`,
//! `BookHighlightsExport.dc.html`).

use std::path::{Path, PathBuf};

use gpui::Context;
use ryn_api::HighlightExport;
use ryn_view::notebook as view;

/// A file that an export wrote.
pub(crate) struct Saved {
    /// What a screen reader hears: the name of the file and its folder. The toast of the
    /// Notebook names only the file (`NotebookExported.dc.html`).
    pub(crate) said: String,
    /// The folder of the file: the chooser of the next export opens there.
    pub(crate) folder: Option<PathBuf>,
    /// The file that the user chose: "Show in Finder" of the toast ("Show in folder" on
    /// Linux and Windows) shows it in the file manager.
    pub(crate) path: PathBuf,
}

/// What a screen reader hears before the chooser shows: the folder in which it opens. The
/// chooser of the system does not say it (`docs/ui/accessibility.md`, "The robots").
pub(crate) fn chooser_opens(folder: &Path) -> String {
    if folder.as_os_str().is_empty() {
        ryn_text::text!("window-chooser-opens").to_owned()
    } else {
        ryn_text::text!(
            "notebook-export-chooser-opens",
            folder = folder.display().to_string()
        )
    }
}

/// Asks for the file of `export` in the chooser of the system, which opens in `folder`, then
/// writes it and runs `done` with the file, or with the message of the error: a fault of the
/// computer gives its own message (`docs/storage.md`, "Faults of the computer"). A chooser
/// that the user cancels runs nothing.
pub(crate) fn save_export<V: 'static>(
    export: HighlightExport,
    folder: &Path,
    cx: &mut Context<V>,
    done: impl FnOnce(&mut V, Result<Saved, String>, &mut Context<V>) + 'static,
) {
    let path = cx.prompt_for_new_path(folder, Some(&export.file_name));
    cx.spawn(async move |this, cx| {
        let Ok(Ok(Some(path))) = path.await else {
            return;
        };
        // A screen reader also hears the folder of the file, so the reader knows what was
        // written and where (`docs/ui/accessibility.md`, "The robots").
        let file = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let parent = path.parent().map(Path::to_path_buf);
        let shown = parent
            .as_ref()
            .map(|folder| folder.display().to_string())
            .unwrap_or_default();
        let said = view::exported_said(&file, &shown);
        let chosen = path.clone();
        let written = cx
            .background_executor()
            .spawn(async move { ryn_api::save_export(&path, &export.text) })
            .await;
        let _ = this.update(cx, move |view, cx| {
            let saved = written.map(|()| Saved {
                said,
                folder: parent,
                path: chosen,
            });
            done(view, saved, cx);
        });
    })
    .detach();
}
