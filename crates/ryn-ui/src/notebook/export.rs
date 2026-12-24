use std::path::{Path, PathBuf};

use gpui::Context;
use ryn_api::HighlightExport;
use ryn_view::notebook as view;

use crate::start_folder::{Chooser, in_start_folder};

pub(crate) struct Saved {
    pub(crate) said: String,
    pub(crate) folder: Option<PathBuf>,
    pub(crate) path: PathBuf,
}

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

pub(crate) fn save_export<V: 'static>(
    export: HighlightExport,
    last: Option<PathBuf>,
    cx: &mut Context<V>,
    opens: impl FnOnce(&mut V, &Path, &mut Context<V>) + 'static,
    done: impl FnOnce(&mut V, Result<Saved, String>, &mut Context<V>) + 'static,
) {
    in_start_folder(Chooser::Export, last.as_deref(), cx, |view, folder, cx| {
        opens(view, &folder, cx);
        save_export_in(export, &folder, cx, done);
    });
}

fn save_export_in<V: 'static>(
    export: HighlightExport,
    folder: &Path,
    cx: &mut Context<V>,
    done: impl FnOnce(&mut V, Result<Saved, String>, &mut Context<V>) + 'static,
) {
    let path = cx.prompt_for_new_path(folder, Some(&export.file_name));
    crate::chooser_answer::when_answered(path, cx, move |view, path, cx| {
        let path = match path {
            Ok(path) => path,
            Err(message) => return done(view, Err(message.to_owned()), cx),
        };
        cx.spawn(async move |this, cx| {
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
    });
}
