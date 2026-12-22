//! The sheet "Import from <e-reader>" (`ImportDevice.dc.html`, and `ImportDeviceEmpty.dc.html`
//! for a library that has every book): the books of a connected e-reader that the library
//! does not have, each with a tick. The state is in `ryn_view::import::device`.
//!
//! The welcome page, the menu of the arrow of "Add books", and the Sync screen open it. The
//! files of the books are read only for the rows that the list shows, a few at a time.

use std::ops::Range;
use std::path::Path;

use gpui::{ScrollStrategy, UniformListScrollHandle, uniform_list};
use ryn_view::import::{AllTicked, DeviceImportForm, DeviceImportItem, DeviceImportRow};
use ryn_view::import::{ImportSource, actions};

use crate::fit::fit_text;
use crate::window::prelude::*;
use ryn_text::text;

const SHEET_WIDTH: f32 = 600.0;
/// The space above the sheet (`.scrim` padding).
const SHEET_TOP: f32 = 52.0;
/// The height of a row of the list (`.books .bk`).
const ROW_HEIGHT: f32 = 56.0;
/// The most height of the list (`.books`).
const LIST_HEIGHT: f32 = 350.0;
/// The rows that Page Up and Page Down go.
const PAGE: usize = 6;
/// The width of the cover of a row (`.books .bk .cv`).
const THUMB: f32 = 30.0;
/// The room of the facts of a row, or of the reason why a book cannot come in (`.rt`).
const FACTS_WIDTH: f32 = 230.0;

pub(crate) struct DeviceImportSheet {
    form: DeviceImportForm,
    focus: FocusHandle,
    /// The books: one tab stop, on the row under the cursor.
    rows: FocusHandle,
    list: UniformListScrollHandle,
}

impl LibraryWindow {
    /// Opens the sheet for the e-reader at `mount`, or for the first one that the app can
    /// read.
    pub fn open_device_import(&mut self, mount: Option<&Path>, cx: &mut Context<Self>) {
        let Some(form) = self.state.device_import_form(mount) else {
            return;
        };
        self.desk.menu = None;
        let request = form.request();
        self.device_import = Some(DeviceImportSheet {
            form,
            focus: cx.focus_handle(),
            rows: cx.focus_handle().tab_stop(true),
            list: UniformListScrollHandle::new(),
        });
        let asked = request.clone();
        self.call(
            None,
            cx,
            move |backend| actions::list_device_books(backend, &request),
            move |view, reply, _| {
                if let Some(sheet) = &mut view.device_import
                    && sheet.form.request() == asked
                {
                    sheet.form.apply_list(reply);
                }
            },
        );
    }

    /// The state of the open sheet, for the captures.
    pub fn device_import_form_mut(&mut self) -> Option<&mut DeviceImportForm> {
        self.device_import.as_mut().map(|sheet| &mut sheet.form)
    }

    fn close_device_import(&mut self, cx: &mut Context<Self>) {
        if self.device_import.take().is_some() {
            self.focus.focus_window = true;
            cx.notify();
        }
    }

    /// Reads the files of the books `shown` that the app has not read, a few at a time. The
    /// reply draws the list again, which asks for the next ones.
    fn look_at_device_books(&mut self, shown: Range<usize>, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.device_import else {
            return;
        };
        let keys = sheet.form.looks_request(shown);
        if keys.is_empty() {
            return;
        }
        let asked = sheet.form.request();
        let mount = asked.mount.clone();
        crate::background::run(
            &self.backend,
            cx,
            move |backend| {
                let reply = actions::look_at_device_books(backend, &mount, &keys);
                (keys, reply)
            },
            move |view, (keys, reply), cx| {
                if let Some(sheet) = &mut view.device_import
                    && sheet.form.request() == asked
                {
                    sheet.form.apply_looks(&keys, reply.and_then(|reply| reply));
                    cx.notify();
                }
            },
        )
        .detach();
    }

    /// "Import 3 books": the sheet closes, and the library shows the progress. The call
    /// returns at the end of the import, so it does not count as a call that the window
    /// waits for.
    fn start_device_import(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self
            .device_import
            .as_ref()
            .and_then(|s| s.form.start_request())
        else {
            return;
        };
        self.device_import = None;
        self.focus.focus_window = true;
        self.state.begin_device_import();
        let asked = request.clone();
        crate::background::run(
            &self.backend,
            cx,
            move |backend| actions::import_device_books(backend, &request),
            move |view, reply, cx| {
                match reply {
                    Ok(report) => view.state.apply_device_import(&asked, &report),
                    Err(error) => {
                        view.state.notices.error(error.message);
                        view.message_shown(cx);
                    }
                }
                view.reload_libraries(cx);
                view.load_device_contents(cx);
                cx.notify();
            },
        )
        .detach();
        self.watches._jobs_watch = self.watch_jobs(cx);
        cx.notify();
    }

    /// "Show the new books" of the notice of the end.
    pub(crate) fn show_imported_books(&mut self, cx: &mut Context<Self>) {
        self.state.show_imported();
        self.inputs
            .search
            .update(cx, |input, cx| input.set_text("", cx));
        self.refresh(cx);
        self.message_shown(cx);
        cx.notify();
    }

    /// "Bring progress and highlights…" of the notice: the Sync screen, with the review of
    /// what the e-reader brings.
    pub(crate) fn bring_import_data(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mount) = self.state.import_sync_offer() else {
            return;
        };
        self.go(Screen::Sync, cx);
        self.preview_sync(mount, SyncDirection::FromDevice, window, cx);
    }

    /// The items of the menu of "Add books" for the connected e-readers: "Import from Kobo
    /// Clara 2E…".
    pub(crate) fn device_import_items(&self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let item = |(index, source): (usize, ImportSource)| {
            ui::menu_action(
                ("add-import-device", index),
                Icon::Device,
                text!("import-device-menu", device = source.name.as_str()),
            )
            .build(t)
            .debug_selector(move || format!("add-import-device {index}"))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.open_device_import(Some(&source.mount), cx)
            }))
            .into_any_element()
        };
        let sources = self.state.import_sources();
        sources.into_iter().enumerate().map(item).collect()
    }

    pub(crate) fn render_device_import(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.device_import.as_ref()?;
        let form = &sheet.form;
        let title = form.title();
        let subtitle = text!("import-device-subtitle");
        let body = div()
            .id("device-import-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(20.))
            .py(px(20.))
            .px(px(24.));
        let status = |id: &'static str| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .a11y(gpui::A11y::new(gpui::Role::Status).live(gpui::Live::Polite))
        };
        let body = if let Some(error) = &form.error {
            body.child(
                status("device-import-error")
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .text_color(c(t.colors.negative))
                    .child(icon(Icon::Alert, 14., c(t.colors.negative)))
                    .child(div().flex_1().min_w_0().child(error.clone())),
            )
        } else if form.reading() {
            body.child(
                status("device-import-reading")
                    .child(ui::sm(t).child(text!("import-device-reading"))),
            )
        } else if let Some(nothing) = form.nothing_text() {
            body.child(ui::notice(
                t,
                Icon::Check,
                &nothing,
                text!("import-device-sync"),
            ))
        } else {
            body.child(self.device_import_books(t, sheet, cx))
                .child(ui::notice(
                    t,
                    Icon::Info,
                    text!("import-device-sync"),
                    text!("import-device-sync-offer"),
                ))
        };
        let lists = form.lists_books();
        let close = if lists || form.reading() {
            text!("import-device-cancel")
        } else {
            text!("import-device-done")
        };
        let mut foot = sheet::foot(t).child(div().flex_1()).child(
            ui::button("device-import-cancel", Kind::Normal)
                .label(close)
                .build(t)
                .debug_selector(|| "device-import-cancel".into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_device_import(cx))),
        );
        if lists {
            foot = foot.child(
                ui::button("device-import-start", Kind::Primary)
                    .label(form.start_label())
                    .disabled(form.chosen().0 == 0)
                    .build(t)
                    .debug_selector(|| "device-import-start".into())
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.start_device_import(cx)),
                    ),
            );
        }
        let width = sheet::width(window, SHEET_WIDTH);
        let selector = || "device-import".into();
        // The first focus waits for the books: a screen reader then says the dialog with
        // them.
        let dialog = if form.reading() {
            sheet::waiting_panel(t, "device-import", selector, width)
        } else {
            sheet::panel(t, "device-import", selector, width)
        };
        let dialog = dialog
            .a11y(
                gpui::A11y::labeled(gpui::Role::Dialog, title.clone())
                    .description(subtitle)
                    .modal(),
            )
            .max_h(px(sheet::height(window, SHEET_TOP, 24.)))
            .key_context(crate::import::sheet::IMPORT_CONTEXT)
            .track_focus(&sheet.focus)
            .on_action(cx.listener(|this, _: &CloseDialog, _, cx| this.close_device_import(cx)))
            .type_style(&crate::theme::ty::BODY)
            .child(sheet::head(t, title, subtitle).a11y_hidden())
            .child(body)
            .child(foot);
        if form.reading() && !sheet.focus.is_focused(window) {
            // Escape closes the sheet also while the app reads the e-reader.
            window.focus(&sheet.focus);
        }
        Some(
            sheet::backdrop(t, "device-import-backdrop", SHEET_TOP)
                .child(dialog)
                .into_any_element(),
        )
    }

    /// The field "Books": what the library lacks, "All books", and the list.
    fn device_import_books(
        &self,
        t: &Theme,
        sheet: &DeviceImportSheet,
        cx: &mut Context<Self>,
    ) -> Div {
        let form = &sheet.form;
        let (_, can_come) = form.chosen();
        let all = (can_come > 0).then(|| {
            let (check, a11y) = {
                let a11y = gpui::A11y::labeled(gpui::Role::CheckBox, text!("import-device-all"))
                    .description(form.chosen_line());
                match form.all_ticked() {
                    AllTicked::All => (ui::Check::On, a11y.toggled(true)),
                    AllTicked::Some => (ui::Check::Mixed, a11y.mixed()),
                    AllTicked::None => (ui::Check::Off, a11y.toggled(false)),
                }
            };
            div()
                .id("device-import-all")
                .debug_selector(|| "device-import-all".into())
                .a11y(a11y)
                .mt(px(12.))
                .px(px(13.))
                .flex()
                .items_center()
                .gap(px(12.))
                .cursor_pointer()
                .child(ui::check(t, check).a11y_hidden())
                .child(
                    div()
                        .a11y_hidden()
                        .flex_1()
                        .min_w_0()
                        .child(text!("import-device-all")),
                )
                .child(
                    ui::sm(t)
                        .a11y_hidden()
                        .flex_none()
                        .child(form.chosen_line()),
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if let Some(sheet) = &mut this.device_import {
                        sheet.form.toggle_all();
                        cx.notify();
                    }
                }))
        });
        let count = form.item_count();
        let list = uniform_list(
            "device-import-list",
            count,
            cx.processor(move |view, range: Range<usize>, _, cx| {
                view.look_at_device_books(range.clone(), cx);
                let t = theme::active(cx);
                let Some(sheet) = &view.device_import else {
                    return Vec::new();
                };
                let cursor = sheet.form.cursor();
                sheet
                    .form
                    .items(range.clone())
                    .into_iter()
                    .zip(range)
                    .map(|(item, at)| match item {
                        DeviceImportItem::Cannot(count) => cannot_heading(t, count),
                        DeviceImportItem::Book(row) => {
                            ui::roving(book_row(t, at, count, row, cx), at == cursor, &sheet.rows)
                                .into_any_element()
                        }
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(sheet.list.clone())
        .h(px((count as f32 * ROW_HEIGHT).min(LIST_HEIGHT)));
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(ui::lbl(t, text!("import-device-books"), false))
            .child(ui::sm(t).child(form.count_line()))
            .children(all)
            .child(
                div()
                    .debug_selector(|| "device-import-list".into())
                    .a11y(gpui::A11y::labeled(
                        gpui::Role::List,
                        text!("import-device-books"),
                    ))
                    .mt(px(8.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(c(t.colors.line))
                    .overflow_hidden()
                    .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                        this.device_import_key(event, window, cx)
                    }))
                    .child(list),
            )
    }

    /// ↑, ↓, Page Up, Page Down, Home, and End move the cursor of the list, which scrolls to
    /// it.
    fn device_import_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(sheet) = &mut self.device_import else {
            return;
        };
        if event.keystroke.modifiers.modified()
            || !sheet.form.cursor_key(event.keystroke.key.as_str(), PAGE)
        {
            return;
        }
        sheet
            .list
            .scroll_to_item(sheet.form.cursor(), ScrollStrategy::Top);
        window.focus(&sheet.rows);
        window.set_focus_visible(true);
        cx.stop_propagation();
        cx.notify();
    }

    fn press_device_book(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.device_import {
            sheet.form.press(at);
            cx.notify();
        }
    }
}

/// The heading over the books that cannot come in (`.books .hd`).
fn cannot_heading(t: &Theme, count: usize) -> AnyElement {
    div()
        .debug_selector(|| "device-import-cannot".into())
        .w_full()
        .h(px(ROW_HEIGHT))
        .flex()
        .items_end()
        .px(px(12.))
        .pb(px(8.))
        .border_t_1()
        .border_color(c(t.colors.line))
        .font_weight(FontWeight(600.))
        .child(ui::sm(t).child(text!("import-device-cannot", count = count)))
        .into_any_element()
}

/// A book of the list (`.books .bk`): a check box with its title as its name. A book that
/// cannot come in is off, and says why.
fn book_row(
    t: &Theme,
    at: usize,
    count: usize,
    row: DeviceImportRow,
    cx: &mut Context<LibraryWindow>,
) -> Stateful<Div> {
    let colors = &t.colors;
    let can_come = row.ticked.is_some();
    let ticked = row.ticked == Some(true);
    let a11y = gpui::A11y::labeled(gpui::Role::CheckBox, row.title.clone())
        .description(row.spoken)
        .toggled(ticked)
        .position(at + 1, count);
    let check = ui::check(
        t,
        if ticked {
            ui::Check::On
        } else {
            ui::Check::Off
        },
    );
    let cover = match &row.cover {
        Some(path) => ui::cover(t, Some(path), THUMB, true),
        None => div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(THUMB))
            .h(px(44.))
            .rounded(px(3.))
            .bg(c(colors.well))
            .border_1()
            .border_color(c(colors.line))
            .text_size(px(11.))
            .font_weight(FontWeight(600.))
            .text_color(c(colors.ink_2))
            .child(ryn_view::sync::initial(&row.title)),
    };
    div()
        .id(("device-import-book", at))
        .debug_selector(move || format!("device-import-book {at}"))
        .a11y(if can_come { a11y } else { a11y.disabled(true) })
        .focus_ring_inset()
        .w_full()
        .h(px(ROW_HEIGHT))
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .when(at > 0, |d| d.border_t_1().border_color(c(colors.line)))
        .when(can_come, |d| d.cursor_pointer())
        .child(check.a11y_hidden().when(!can_come, |d| d.opacity(0.42)))
        .child(
            cover
                .a11y_hidden()
                .flex_none()
                .when(!can_come, |d| d.opacity(0.42)),
        )
        .child(
            div()
                .a11y_hidden()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .font_weight(FontWeight(500.))
                        .when(!can_come, |d| d.text_color(c(colors.ink_2)))
                        .child(fit_text(row.title, 1)),
                )
                .children(
                    row.author
                        .map(|author| ui::sm(t).child(fit_text(author, 1))),
                ),
        )
        .child(
            ui::sm(t)
                .a11y_hidden()
                .flex_none()
                .debug_selector(move || format!("device-import-facts {at}"))
                .max_w(px(FACTS_WIDTH))
                .text_right()
                .child(row.facts),
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.press_device_book(at, cx)))
}
