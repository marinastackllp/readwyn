//! "Import from Goodreads" (`ImportGoodreads.dc.html`, `ImportGoodreadsNotExport.dc.html`):
//! the start of the sheet, with the steps to get the library export of Goodreads and
//! "Choose file…", and the parts that the review of an import adds to the review of a sync
//! (`ImportGoodreadsReview.dc.html`): the books that are not imported, and the books that
//! are the same. The review itself is the sheet of `service_review.rs`.

use std::ops::Range;

use ryn_view::sync::ServiceReview;

use crate::start_folder::{Chooser, chooser_start_folder, folder_of};
use crate::window::prelude::*;

/// The width of the sheet before a file (`.sheet`, `width: 560px`).
pub(crate) const START_WIDTH: f32 = 560.0;
/// The column of the title of a book that is not imported (`.miss`): half the row.
const MISS_GAP: f32 = 16.0;

impl LibraryWindow {
    /// "Import from Goodreads…" of the menu of "Add books": the sheet opens at its start.
    pub fn open_goodreads_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(library) = self.state.library.current_library() else {
            return;
        };
        let (id, name) = (library.id.clone(), library.name.clone());
        self.state.sync.open_goodreads_import(id, name);
        self.desk.menu = None;
        window.focus(&self.focus.sync_focus);
        cx.notify();
    }

    /// "Choose file…": the file chooser, then the plan of the chosen export. The chooser
    /// opens in Downloads, or in the folder of the last chosen export.
    pub(crate) fn choose_goodreads_export(&mut self, cx: &mut Context<Self>) {
        let folder =
            chooser_start_folder(Chooser::Downloaded, self.desk.goodreads_folder.as_deref());
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(ryn_text::text!("import-goodreads-prompt").into()),
            directory: Some(folder),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut files))) = paths.await else {
                return;
            };
            let folder = folder_of(&files);
            let Some(file) = files.pop() else { return };
            let _ = this.update(cx, |view, cx| {
                view.desk.goodreads_folder = folder;
                view.read_goodreads_export(file, cx);
            });
        })
        .detach();
    }

    pub fn read_goodreads_export(&mut self, file: std::path::PathBuf, cx: &mut Context<Self>) {
        let Some(request) = self.state.sync.goodreads_preview_request(file) else {
            return;
        };
        cx.notify();
        self.call(
            None,
            cx,
            move |backend| ryn_view::sync::actions::preview_goodreads_import(backend, &request),
            |view, reply, _| view.state.apply_goodreads_preview(reply),
        );
    }

    /// "Import": the ticked changes go to the backend. The review stays with "Importing…",
    /// then the sheet shows what the import did.
    pub fn import_goodreads_review(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.state.sync.goodreads_import_request() else {
            return;
        };
        cx.notify();
        self.call(
            None,
            cx,
            move |backend| ryn_view::sync::actions::import_goodreads(backend, &request),
            |view, outcome, cx| match outcome {
                Ok(report) => {
                    if view.state.apply_goodreads_import(report).refresh {
                        view.refresh(cx);
                    }
                }
                Err(message) => view.state.apply_service_sync_failed(message),
            },
        );
    }
}

/// The body of the sheet before a file: the three steps, the reason why the last file does
/// not import, and the notice that the import adds no book.
pub(crate) fn start_body(t: &Theme, review: &ServiceReview) -> Div {
    let colors = &t.colors;
    let import = review.import.as_ref();
    let library = import.map_or("", |i| i.library_name.as_str());
    let books = ryn_text::text!("import-goodreads-my-books");
    let export = ryn_text::text!("import-goodreads-import-and-export");
    let button = ryn_text::text!("import-goodreads-export-library");
    // Not UI text: the name of the file that Goodreads gives.
    let file = "goodreads_library_export.csv";
    let steps = [
        (
            ryn_text::text!("import-goodreads-step-open", books = books, export = export),
            vec![books, export],
        ),
        (
            ryn_text::text!("import-goodreads-step-export", button = button),
            vec![button],
        ),
        (
            ryn_text::text!("import-goodreads-step-choose", file = file),
            Vec::new(),
        ),
    ];
    let mut list = div().flex().flex_col().gap(px(10.));
    for (n, (line, bold)) in steps.into_iter().enumerate() {
        let ranges = bold_ranges(&line, &bold);
        list = list.child(
            div()
                .flex()
                .items_start()
                .gap(px(12.))
                .text_size(px(13.5))
                .line_height(px(20.))
                .text_color(c(colors.ink))
                .child(
                    div()
                        .flex_none()
                        .size(px(22.))
                        .mt(px(-1.))
                        .rounded_full()
                        .bg(c(colors.well))
                        .border_1()
                        .border_color(c(colors.line))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(12.))
                        .font_weight(FontWeight(600.))
                        .text_color(c(colors.ink_2))
                        .child((n + 1).to_string()),
                )
                .child(div().flex_1().min_w_0().child(
                    gpui::StyledText::new(line).with_highlights(ranges.into_iter().map(|range| {
                        (
                            range,
                            gpui::HighlightStyle {
                                font_weight: Some(FontWeight(600.)),
                                ..Default::default()
                            },
                        )
                    })),
                )),
        );
    }
    let error = import.and_then(|i| i.error.clone()).map(|error| {
        div()
            .debug_selector(|| "goodreads-import-error".into())
            .flex()
            .items_start()
            .gap(px(6.))
            .text_size(px(12.5))
            .line_height(px(18.))
            .text_color(c(colors.negative))
            .child(
                div()
                    .flex_none()
                    .mt(px(2.))
                    .child(icon(Icon::Error, 13., c(colors.negative))),
            )
            .child(div().flex_1().min_w_0().child(error))
    });
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .px(px(24.))
        .py(px(20.))
        .child(list)
        .children(error)
        .child(ui::notice(
            t,
            Icon::Info,
            &ryn_text::text!("import-goodreads-notice", library = library),
            ryn_text::text!("import-goodreads-notice-note"),
        ))
}

/// The ranges of `words` in `line`, each at its first place: the names that the steps show
/// in bold.
fn bold_ranges(line: &str, words: &[&str]) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = words
        .iter()
        .filter_map(|w| line.find(w).map(|at| at..at + w.len()))
        .collect();
    ranges.sort_by_key(|r| r.start);
    ranges
}

/// The group "Not imported" (`.miss`): each row of the export that found no book, with
/// the reason. Empty if each row found its book.
pub(crate) fn not_imported_group(t: &Theme, review: &ServiceReview, first: bool) -> Option<Div> {
    let rows = review.not_imported();
    if rows.is_empty() {
        return None;
    }
    let colors = &t.colors;
    let mut group = sheet::group(t, !first)
        .debug_selector(|| "goodreads-not-imported".into())
        .child(
            ui::sm(t)
                .flex()
                .py(px(4.))
                .child(
                    div()
                        .font_weight(FontWeight(600.))
                        .text_color(c(colors.ink))
                        .child(ryn_text::text!("import-goodreads-not-imported")),
                )
                .child(review.not_imported_tail()),
        );
    for (title, author, reason) in rows {
        // "Dune · Frank Herbert": the author in `ink-2`.
        let tail = if author.is_empty() {
            String::new()
        } else {
            format!(" · {author}")
        };
        let book = format!("{title}{tail}");
        let muted = title.len()..book.len();
        group =
            group.child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(MISS_GAP))
                    .py(px(5.))
                    .text_size(px(13.))
                    .line_height(px(19.))
                    .child(div().flex_1().min_w_0().child(
                        gpui::StyledText::new(book).with_highlights([(
                            muted,
                            gpui::HighlightStyle {
                                color: Some(c(colors.ink_2)),
                                ..Default::default()
                            },
                        )]),
                    ))
                    .child(ui::sm(t).flex_1().min_w_0().child(reason)),
            );
    }
    Some(group)
}

/// The line under the changes: the books of the export that are the same.
pub(crate) fn same_group(t: &Theme, review: &ServiceReview, first: bool) -> Option<Div> {
    let line = review.same_line()?;
    Some(sheet::group(t, !first).child(ui::sm(t).py(px(4.)).child(line)))
}

#[cfg(test)]
#[path = "goodreads_import_tests.rs"]
mod tests;
