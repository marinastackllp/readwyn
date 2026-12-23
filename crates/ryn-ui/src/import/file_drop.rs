//! Files dragged from Finder onto the window (`LibraryDrop.dc.html`): the overlay while they are
//! over the window, the drop, and the dropped books in the library after it.
//!
//! GPUI turns a drag from Finder into a drag of `ExternalPaths`: a mouse move for each
//! move over the window, a mouse up for the drop, and a `FileDropEvent::Exited` when
//! the files leave the window or after the drop.

use std::time::Instant;

use gpui::{
    DispatchPhase, DragMoveEvent, ExternalPaths, FileDropEvent, ListOffset, MouseUpEvent, canvas,
};
use ryn_api::{AddReport, FileCheck};
use ryn_view::import::RevealDropped;
use ryn_view::import::drop::{self as drops, DropView};

use crate::theme::{Rgba, shadows};
use crate::window::prelude::*;

pub(crate) struct FileDrag {
    paths: Vec<PathBuf>,
    checks: Option<Vec<FileCheck>>,
}

pub(crate) struct Pulse {
    books: Vec<BookId>,
    since: Instant,
    reduce_motion: bool,
}

impl Pulse {
    fn ring(&self) -> Option<(f32, f32)> {
        drops::pulse_ring(self.since.elapsed(), self.reduce_motion)
    }
}

fn faded(color: Rgba, opacity: f32) -> Rgba {
    let alpha = ((color & 0xff) as f32 * opacity.clamp(0., 1.)).round() as u32;
    (color & !0xff) | alpha
}

impl LibraryWindow {
    /// Files from Finder are over the window. The backend checks how "Add books" reads
    /// them; the overlay shows when it answers. A drag without files shows nothing.
    pub fn drag_files(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if paths.is_empty() || self.desk.drag.as_ref().is_some_and(|d| d.paths == paths) {
            return;
        }
        self.desk.drag = Some(FileDrag {
            paths: paths.clone(),
            checks: None,
        });
        let files = paths.clone();
        background::run(
            &self.backend,
            cx,
            move |backend| ryn_view::import::actions::check_files(backend, &files),
            move |view, checks, cx| {
                if let Some(drag) = &mut view.desk.drag
                    && drag.paths == paths
                {
                    drag.checks = Some(checks);
                    cx.notify();
                }
            },
        )
        .detach();
        cx.notify();
    }

    pub fn drag_exited(&mut self, cx: &mut Context<Self>) {
        if self.desk.drag.take().is_some() {
            cx.notify();
        }
    }

    /// True while the overlay shows: files are over the window, and their check answered.
    pub fn drop_open(&self) -> bool {
        self.desk.drag.as_ref().is_some_and(|d| d.checks.is_some())
    }

    /// What the overlay says now. It reads the edit sheet on each call: a fetched detail or
    /// a new cover can come into the sheet while the files are over the window, and the drop
    /// then adds nothing.
    pub fn drop_view(&self, cx: &App) -> Option<DropView> {
        let checks = self.desk.drag.as_ref()?.checks.as_ref()?;
        Some(self.state.drop_view(checks, self.unsaved_edit(cx)))
    }

    /// The files were dropped. The overlay goes at once. If a drop can add books, the
    /// window goes to the library and adds them as "Add books" does.
    pub fn drop_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.desk.drag.take() else {
            return;
        };
        cx.notify();
        if let Some(checks) = drag.checks {
            self.add_dropped(&checks, window, cx);
            return;
        }
        // A drop before the check answered: check, then add.
        background::run_in(
            &self.backend,
            window,
            cx,
            move |backend| ryn_view::import::actions::check_files(backend, &drag.paths),
            |view, checks, window, cx| view.add_dropped(&checks, window, cx),
        )
        .detach();
    }

    fn add_dropped(&mut self, checks: &[FileCheck], window: &mut Window, cx: &mut Context<Self>) {
        let Some(add) = self.state.drop_add(checks, self.unsaved_edit(cx)) else {
            return;
        };
        if add.close_reader
            && let Some(reader) = &self.reader
        {
            reader.update(cx, |reader, cx| reader.close_book(cx));
        }
        if add.close_comic
            && let Some(comic) = &self.comic
        {
            comic.update(cx, |comic, cx| comic.close(cx));
        }
        if add.close_edit {
            self.close_edit(window, cx);
        }
        if add.close_sync {
            self.close_sync(window, cx);
        }
        let screen = add.go;
        self.nav(cx, |s| s.go(screen));
        self.desk.pulse = None;
        window.focus(&self.focus.main);
        self.add_files_then(add.library, add.files, true, add.skipped, cx);
    }

    pub(crate) fn show_dropped(&mut self, report: AddReport, cx: &mut Context<Self>) {
        self.refresh_then(cx, move |view, cx| view.reveal_dropped(report, true, cx));
    }

    fn reveal_dropped(&mut self, report: AddReport, may_clear: bool, cx: &mut Context<Self>) {
        match self.state.apply_reveal_dropped(&report, may_clear) {
            RevealDropped::FilterCleared => {
                self.inputs
                    .search
                    .update(cx, |input, cx| input.set_text("", cx));
                self.refresh_then(cx, move |view, cx| view.reveal_dropped(report, false, cx));
            }
            RevealDropped::Reveal { books, first } => {
                self.lists.reveal = first;
                self.desk.pulse = Some(Pulse {
                    books,
                    since: Instant::now(),
                    reduce_motion: crate::motion::reduce_motion(),
                });
                cx.notify();
            }
        }
    }

    pub fn pulsing(&self) -> Vec<BookId> {
        match &self.desk.pulse {
            Some(pulse) if pulse.ring().is_some() => pulse.books.clone(),
            _ => Vec::new(),
        }
    }

    pub fn search_text(&self, cx: &App) -> String {
        self.inputs.search.read(cx).text()
    }

    pub fn type_search(&mut self, text: &str, cx: &mut Context<Self>) {
        self.inputs
            .search
            .update(cx, |input, cx| input.set_text(text, cx));
        self.state.library.set_search(text);
        self.refresh(cx);
    }

    fn line_of(&self, book: BookId) -> Option<usize> {
        let columns = self.lists.books_list_key.map(|k| k.columns())?;
        let index = self
            .state
            .visible_rows()
            .iter()
            .position(|r| r.id == book)?;
        Some(index / columns)
    }

    pub fn book_in_view(&self, book: BookId) -> bool {
        let Some(line) = self.line_of(book) else {
            return false;
        };
        let view = self.lists.books_list.viewport_bounds();
        self.lists
            .books_list
            .bounds_for_item(line)
            .is_some_and(|b| b.top() >= view.top() && b.bottom() <= view.bottom())
    }

    pub(crate) fn scroll_to_reveal(&mut self, measured: bool, window: &mut Window) {
        let Some(book) = self.lists.reveal else {
            return;
        };
        if !measured {
            window.request_animation_frame();
            return;
        }
        self.lists.reveal = None;
        let Some(line) = self.line_of(book) else {
            return;
        };
        if self.book_in_view(book) {
            return;
        }
        if self.lists.books_list.bounds_for_item(line).is_some() {
            self.lists.books_list.scroll_to_reveal_item(line);
        } else {
            // A line far from the view has no height yet: it goes to the top.
            self.lists.books_list.scroll_to(ListOffset {
                item_ix: line,
                offset_in_item: px(0.),
            });
        }
        window.request_animation_frame();
    }

    pub(crate) fn tick_pulse(&mut self, window: &mut Window) {
        if let Some(pulse) = &self.desk.pulse {
            if pulse.ring().is_some() {
                window.request_animation_frame();
            } else {
                self.desk.pulse = None;
            }
        }
    }

    /// The ring around the cover of a dropped book while it pulses (`.tile.new`).
    /// The cover's parent must be relative.
    pub(crate) fn tile_rings(&self, t: &Theme, book: BookId) -> Vec<Div> {
        let ring = |out: f32, border: crate::theme::Border| {
            div()
                .absolute()
                .top(px(-out))
                .left(px(-out))
                .right(px(-out))
                .bottom(px(-out))
                .rounded(px(if t.shape.cover > 0. {
                    t.shape.cover + out
                } else {
                    0.
                }))
                .border(px(border.width))
                .border_color(c(border.color))
        };
        let mut rings = Vec::new();
        if let Some(pulse) = &self.desk.pulse
            && pulse.books.contains(&book)
            && let Some((out, opacity)) = pulse.ring()
        {
            let color = faded(t.drop.pulse, opacity);
            rings.push(ring(out, crate::theme::Border::new(2., color)));
        }
        rings
    }

    /// Hears the drag of files from Finder: its moves over the window. The drop and
    /// the exit come to [`LibraryWindow::drop_listeners`].
    pub(crate) fn on_file_drag(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_drag_move::<ExternalPaths>(cx.listener(
            |this, event: &DragMoveEvent<ExternalPaths>, _, cx| {
                let paths = event.drag(cx).paths().to_vec();
                this.drag_files(paths, cx);
            },
        ))
    }

    /// Escape closes the overlay, also when the end of the drag never comes. The check runs
    /// before the key bindings of Escape (`ClearSelection`, `CloseMenu`), which would take
    /// the key first.
    pub(crate) fn drop_escape(window: &Window, cx: &mut Context<Self>) -> Subscription {
        let view = cx.entity().downgrade();
        let handle = window.window_handle();
        cx.intercept_keystrokes(move |event, window, cx| {
            if event.keystroke.key != "escape" || window.window_handle() != handle {
                return;
            }
            let _ = view.update(cx, |view, cx| {
                if view.desk.drag.is_some() {
                    cx.stop_propagation();
                    view.drag_exited(cx);
                }
            });
        })
    }

    /// Hears the drop and the exit of files from Finder, wherever the pointer is: also
    /// over a menu or a sheet. A drop is the mouse up of the drag.
    pub(crate) fn drop_listeners(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity().downgrade();
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let exit = view.clone();
                window.on_mouse_event(move |event: &FileDropEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && matches!(event, FileDropEvent::Exited) {
                        let _ = exit.update(cx, |view, cx| view.drag_exited(cx));
                    }
                });
                let drop = view.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    let Some(view) = drop.upgrade() else { return };
                    if view.read(cx).desk.drag.is_some() {
                        cx.stop_propagation();
                        view.update(cx, |view, cx| view.drop_files(window, cx));
                    }
                });
            },
        )
        .absolute()
        .size_0()
        .into_any_element()
    }

    /// The overlay while files are over the window (`.drop`): it covers the page, never
    /// the rail. Over the reader, it covers the window.
    /// `width` is the width of the layout of the window: the drop target leaves the sidebar
    /// or the rail clear.
    pub(crate) fn render_drop(&self, t: &Theme, width: f32, cx: &App) -> Option<AnyElement> {
        let view = self.drop_view(cx)?;
        let d = &t.drop;
        let (wash, edge, well_fill, well_ink) = if view.refused {
            (
                faded(t.colors.win, 0.9),
                d.refused_edge,
                d.refused_well_fill,
                t.colors.ink_2,
            )
        } else {
            (
                faded(t.colors.accent_wash, 0.88),
                d.edge.color,
                d.well_fill,
                d.well_ink,
            )
        };
        // `.dcard` (`LibraryDrop.dc.html`): the icon well, the title, the note, then the
        // files, each on a row with a line above it.
        let well = div()
            .size(px(40.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(10.))
            .bg(c(well_fill))
            .edge(d.well_edge)
            // The tray of the board, 20 px (`LibraryDrop.dc.html`).
            .child(icon(
                if view.refused {
                    Icon::Blocked
                } else {
                    Icon::Tray
                },
                20.,
                c(well_ink),
            ));
        let title = div()
            .mt(px(6.))
            .text_size(px(17.))
            .line_height(px(24.))
            .font_weight(FontWeight(600.))
            .child(view.title.clone());
        let note = view
            .note
            .clone()
            .map(|note| ui::sm(t).text_color(c(t.colors.ink_2)).child(note));
        let rows = view.rows.iter().map(|row| {
            let name = if row.skipped {
                ui::struck(t, &row.name).flex_1()
            } else {
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(row.name.clone())
            };
            div()
                .h(px(34.))
                .flex()
                .items_center()
                .gap(px(10.))
                .border_t_1()
                .border_color(c(t.colors.line))
                .text_size(px(13.))
                .when(row.skipped, |d| d.text_color(c(t.colors.ink_2)))
                .child(icon(Icon::File, 14., c(t.colors.icon)))
                .child(name)
                .child(ui::format_badge(t, &row.kind).mr_0())
        });
        let files = (!view.rows.is_empty()).then(|| {
            div()
                .mt(px(10.))
                .flex()
                .flex_col()
                .children(rows)
                .children(view.more.clone().map(|more| {
                    div()
                        .h(px(34.))
                        .flex()
                        .items_center()
                        .border_t_1()
                        .border_color(c(t.colors.line))
                        .text_size(px(13.))
                        .text_color(c(t.colors.ink_2))
                        .child(more)
                }))
        });
        let card = div()
            .debug_selector(|| "drop-card".into())
            .w(px(440.))
            .max_w_full()
            .pt(px(22.))
            .px(px(22.))
            .pb(px(14.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .bg(c(t.colors.panel))
            .text_color(c(t.colors.ink))
            .rounded(px(14.))
            .shadow(shadows(t.shadow.sheet))
            .type_style(&crate::theme::ty::BODY)
            .child(well)
            .child(title)
            .children(note)
            .children(files);
        let left = if self.reader.is_some() || self.comic.is_some() {
            0.
        } else {
            crate::window::sidebar_width(width)
        };
        Some(
            div()
                .id("drop")
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(left))
                .right_0()
                .occlude()
                .child(div().absolute().size_full().bg(c(wash)))
                .child(
                    div()
                        .absolute()
                        .top(px(16.))
                        .left(px(16.))
                        .right(px(16.))
                        .bottom(px(16.))
                        .rounded(px(16.))
                        .border(px(d.edge.width))
                        .border_dashed()
                        .border_color(c(edge)),
                )
                .child(
                    div()
                        .absolute()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(card),
                )
                .into_any_element(),
        )
    }
}
