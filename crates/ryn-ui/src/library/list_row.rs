//! A row of the table of the library (`LibraryList.dc.html`, `.tbl td`): the thumbnail,
//! the title and the first author, the status, the progress, the rating, the last read, the
//! date added, and the column of the device.

use ryn_api::BookRow;
use ryn_view::library::ProgressCell;
use ryn_view::library::device::DeviceMarks;

use super::grid::{
    CELL_LINE, CELL_PAD_X, CELL_SIZE, MENU_AT_ROW, STAR_SIZE, STATUS_DOT_GAP, STATUS_SHAPE_GAP,
    TableColumn, table_columns,
};
use crate::library::book_menu::control_click;
use crate::window::prelude::*;

impl LibraryWindow {
    /// A row of the table (`.tbl td`): a thumbnail, the title and the first author, the
    /// status, the progress, the rating, the last read and the date added.
    pub(super) fn render_list_row(
        &self,
        t: &Theme,
        row: &BookRow,
        marks: Option<&DeviceMarks>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id = row.id;
        let picked = self.state.row_selected(row);
        let colors = &t.colors;
        let hover = colors.hover;
        let now = ryn_api::Timestamp::now();
        let muted = |text: String| list_muted(t, text);
        let shapes = crate::a11y::shapes(cx);
        let status = row.status.map(|status| list_status(t, status, shapes));
        let cells = ryn_view::library::list_cells(row);
        let progress = list_progress(t, cells.progress);
        let rating = list_rating(t, id, cells.rating);
        let by_author = self.state.library.query.sort == SortKey::Author;
        let first_author = row.authors.first().cloned().unwrap_or_default();
        // The row of a series shows the name and the stack of the series, and the values
        // of the book that gives it its place (`LibraryGroupSeriesList.dc.html`).
        let series = row.series_group.as_deref();
        let title = series.map_or(row.title.clone(), |g| g.name.clone());
        let second_line = match series {
            Some(group) => Some(ryn_view::library::series_tile_line(group)),
            None => (!by_author).then(|| first_author.clone()),
        };
        let clicked = series.is_some().then(|| row.clone());
        let of_one_book = series.is_none();
        let cursor = self.desk.cursor_shown == Some(id);
        let spoken = ryn_view::library::book_name(&title, row);
        let line = div()
            .id(("row", id.0 as usize))
            .a11y(gpui::A11y::labeled(gpui::Role::Button, spoken).selected(picked))
            .when(cursor, |d| {
                d.track_focus(&self.focus.books).focus_ring_inset()
            })
            .when(!cursor, |d| d.no_tab())
            .flex()
            .items_center()
            .border_b_1()
            .border_color(c(colors.line))
            .cursor_pointer()
            .when(picked, |d| {
                d.debug_selector(move || format!("picked-row {}", id.0))
                    .bg(c(colors.sel))
            })
            .when(!picked, |d| d.hover(move |s| s.bg(c(hover))))
            .on_click(
                cx.listener(move |this, event: &ClickEvent, _, cx| match &clicked {
                    Some(series) => this.click_series(series, event.modifiers(), cx),
                    None if control_click(event.modifiers()) => {}
                    None => this.click_library_book(id, event.modifiers(), cx),
                }),
            )
            // A right click, or a Control-click on a Mac, on a book opens its menu at the
            // pointer; ⌃Return opens it under the row, at the title.
            .when(of_one_book, |d| {
                d.on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        this.book_menu_at(id, event.position, cx)
                    }),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        if control_click(event.modifiers) {
                            this.book_menu_at(id, event.position, cx)
                        }
                    }),
                )
                .relative()
                .children(
                    self.library_menu_at_book(t, id, cx)
                        .map(|spot| spot.bottom_0().left(px(MENU_AT_ROW))),
                )
            })
            .child(self.list_title_cell(t, row, title, second_line, picked, cx));
        // The column of the device (`LibraryListOnDevice.dc.html`): the check of a book on
        // the device, else the send button under the pointer or the keyboard focus. The row
        // of a series leaves it empty.
        let line = match marks {
            Some(marks) => {
                let device = self.list_device_cell(t, id, marks, series.is_none(), window, cx);
                line.on_hover(
                    cx.listener(move |this, on: &bool, _, cx| this.hover_book(id, *on, cx)),
                )
                .when(cursor, |d| {
                    d.on_focus_within(
                        cx.listener(move |this, on: &bool, _, cx| this.focus_book(id, *on, cx)),
                    )
                })
                .child(device)
            }
            None => line,
        };
        // The columns have the widths that `measure_table` measured; with Larger text the
        // last columns go first.
        let rest = self.table_rest(marks.is_some());
        let mut status = status;
        let mut progress = Some(progress);
        let mut rating = Some(rating);
        line.children(
            table_columns(by_author)
                .into_iter()
                .zip(rest.iter().copied())
                .map(|(column, width)| match column {
                    TableColumn::Author => list_cell(width)
                        .overflow_hidden()
                        .child(crate::fit::fit_text(first_author.clone(), 1)),
                    TableColumn::Status => list_cell(width).children(status.take()),
                    TableColumn::Progress => list_cell(width).children(progress.take()),
                    TableColumn::Rating => list_cell(width).children(rating.take()),
                    // A date is one unit: its column has the width of its widest date.
                    TableColumn::LastRead => list_cell(width).child(
                        muted(state::short_date(row.last_read, now))
                            .debug_selector(move || format!("list-last-read {}", id.0)),
                    ),
                    TableColumn::Added => list_cell(width).child(
                        muted(state::short_date(Some(row.date_added), now))
                            .debug_selector(move || format!("list-added {}", id.0)),
                    ),
                }),
        )
    }

    /// The first cell of a row of the table: the cover or the stack of a series, the title,
    /// the second line, and the check of a picked row.
    fn list_title_cell(
        &self,
        t: &Theme,
        row: &BookRow,
        title: String,
        second_line: Option<String>,
        picked: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let id = row.id;
        let colors = &t.colors;
        let series = row.series_group.as_deref();
        div()
            .flex_1()
            .min_w_0()
            .px(px(10.))
            .py(px(8.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(match series {
                Some(group) => self.series_stack(t, group, 30., true, cx),
                None => div()
                    .relative()
                    .child(ui::cover_in(
                        t,
                        row.thumb_path.as_ref(),
                        30.,
                        true,
                        &self.covers,
                        cx,
                    ))
                    .when(row.thumb_path.is_none(), |d| {
                        d.child(ui::blank_cover_words(t, 30., &row.title, ""))
                    }),
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .max_w(px(260.))
                    // `fit_text` cuts only a line that does not fit, also in a
                    // script that GPUI's own cut measures too wide (Tamil).
                    .child(
                        div()
                            .debug_selector(move || format!("list-title {}", id.0))
                            .font_weight(FontWeight(500.))
                            .text_size(px(CELL_SIZE))
                            .line_height(px(CELL_LINE))
                            .overflow_hidden()
                            .child(crate::fit::fit_text(title, 1)),
                    )
                    .children(second_line.map(|line| {
                        div()
                            .debug_selector(move || format!("list-second {}", id.0))
                            .text_size(px(12.))
                            .line_height(px(CELL_LINE))
                            .text_color(c(colors.ink_2))
                            .overflow_hidden()
                            .child(crate::fit::fit_text(line, 1))
                    })),
            )
            // The check stands at the right of the cell; the title keeps the
            // room before it.
            .when(picked, |d| {
                d.child(div().flex_none().ml_auto().child(icon(
                    Icon::Check,
                    14.,
                    c(colors.accent_ink),
                )))
            })
    }

    /// The cell of the device of a row: the check of a book on the device, else the send
    /// button under the pointer or the keyboard focus. The row of a series leaves it empty.
    fn list_device_cell(
        &self,
        t: &Theme,
        id: BookId,
        marks: &DeviceMarks,
        of_one_book: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let mut device = list_cell(self.device_column()).flex().items_center();
        if of_one_book {
            if self.state.sync.on_device(id) {
                device = device.child(
                    div()
                        .debug_selector(move || format!("row-on-device {}", id.0))
                        .a11y(gpui::A11y::labeled(
                            gpui::Role::Image,
                            marks.on_label.clone(),
                        ))
                        .child(icon(Icon::Check, 14., c(colors.positive))),
                );
            } else if self.send_shown(id, window) {
                device = device.child(self.send_in_row(t, id, cx));
            }
        }
        device
    }
}

/// A cell of the table (`.tbl td`) of the width that `measure_table` measured.
fn list_cell(width: f32) -> Div {
    div()
        .w(px(width))
        .flex_none()
        .px(px(CELL_PAD_X))
        .py(px(8.))
        .text_size(px(CELL_SIZE))
        .line_height(px(CELL_LINE))
}

/// A muted text of a cell, on one line.
fn list_muted(t: &Theme, text: String) -> Div {
    div()
        .text_color(c(t.colors.ink_2))
        .whitespace_nowrap()
        .child(text)
}

/// The status of a row: its words after its dot, or after its shape with "Shapes, not
/// only colours".
fn list_status(t: &Theme, status: ReadingStatus, shapes: bool) -> Div {
    let mark = if shapes {
        ui::status_shape(t, status).into_any_element()
    } else {
        div()
            .flex_none()
            .size(px(7.))
            .rounded_full()
            .bg(c(ui::status_dot(t, status)))
            .into_any_element()
    };
    div()
        .flex()
        .items_center()
        .gap(px(if shapes {
            STATUS_SHAPE_GAP
        } else {
            STATUS_DOT_GAP
        }))
        .child(mark)
        // A status wider than `STATUS_MAX` wraps to a second line.
        .child(div().min_w_0().child(state::status_label(Some(status))))
}

/// The progress of a row: a bar with its text, or a text.
fn list_progress(t: &Theme, progress: ProgressCell) -> Div {
    match progress {
        ProgressCell::Bar { percent, text } => div()
            .flex()
            .items_center()
            .gap(px(8.))
            // The name of the row says the progress.
            .child(ui::meter_hidden(t, percent, 4.).w(px(80.)))
            .child(list_muted(t, text)),
        ProgressCell::Text(text) => list_muted(t, text),
    }
}

/// The rating of a row. The stars are in a row of their own, so that they keep their
/// width and the cell does not stretch them.
fn list_rating(t: &Theme, id: BookId, rating: Option<u8>) -> AnyElement {
    match rating {
        Some(r) => div()
            .flex()
            .child(
                ui::stars_text(t, Some(r), STAR_SIZE)
                    .debug_selector(move || format!("list-stars {}", id.0)),
            )
            .into_any_element(),
        None => list_muted(t, "–".into()).into_any_element(),
    }
}
