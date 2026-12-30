use ryn_api::BookRow;
use ryn_view::library::ProgressCell;
use ryn_view::library::device::DeviceMarks;

use super::grid::{
    CELL_LINE, CELL_PAD_X, CELL_SIZE, MENU_AT_ROW, STAR_SIZE, STATUS_DOT_GAP, STATUS_SHAPE_GAP,
    TableColumn, kept_title, table_columns,
};
use crate::library::book_menu::control_click;
use crate::window::prelude::*;

const KEPT_ICON_TOP: f32 = 3.5;

impl LibraryWindow {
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
        let by_author = self.state.shown_sort() == SortKey::Author;
        let first_author = row.authors.first().cloned().unwrap_or_default();
        let series = row.series_group.as_deref();
        let title = series.map_or(row.title.clone(), |g| g.name.clone());
        let second_line = match series {
            Some(group) => Some(ryn_view::library::series_tile_line(group)),
            None => (!by_author).then(|| first_author.clone()),
        };
        let clicked = series.is_some().then(|| row.clone());
        let of_one_book = series.is_none();
        let cursor = self.desk.cursor_shown == Some(id);
        let spoken = ryn_view::library::book_name(&title, row, self.state.sees());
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
            .relative()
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
                .children(
                    self.library_menu_at_book(t, id, cx)
                        .map(|spot| spot.bottom_0().left(px(MENU_AT_ROW))),
                )
            })
            .child(self.list_title_cell(t, row, title, second_line, picked));
        let line = match marks {
            Some(marks) => {
                let device = self.list_device_cell(t, id, marks, series.is_none(), window, cx);
                line.on_hover(
                    cx.listener(move |this, on: &bool, _, cx| this.hover_book(id, *on, cx)),
                )
                .child(device)
            }
            None => line,
        };
        let rest = self.table_rest(marks.is_some());
        let mut status = status;
        let mut progress = Some(progress);
        let mut rating = Some(rating);
        line.children(
            table_columns(by_author, self.state.sees())
                .zip(rest.iter().copied())
                .map(|((column, _), width)| match column {
                    TableColumn::Author => list_cell(width)
                        .overflow_hidden()
                        .child(crate::fit::fit_text(first_author.clone(), 1)),
                    TableColumn::Status => list_cell(width).children(status.take()),
                    TableColumn::Progress => list_cell(width).children(progress.take()),
                    TableColumn::Rating => list_cell(width).children(rating.take()),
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
        .when(self.state.row_away(row), |d| {
            d.child(ui::away_wash(t).inset_0())
        })
    }

    fn list_title_cell(
        &self,
        t: &Theme,
        row: &BookRow,
        title: String,
        second_line: Option<String>,
        picked: bool,
    ) -> Div {
        let id = row.id;
        let colors = &t.colors;
        let series = row.series_group.as_deref();
        let kept = series.is_none() && self.state.book_kept(id);
        let title = crate::fit::fit_text(title, 1);
        div()
            .flex_1()
            .min_w_0()
            .px(px(10.))
            .py(px(8.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                match series {
                    Some(group) => self.series_stack(t, group, 30., true),
                    None => div()
                        .debug_selector(move || format!("list-cover {}", id.0))
                        .relative()
                        .child(ui::cover_in(
                            t,
                            row.thumb_path.as_ref(),
                            30.,
                            true,
                            &self.covers,
                        ))
                        .when(row.thumb_path.is_none(), |d| {
                            d.child(ui::blank_cover_words(t, 30., &row.title, ""))
                        }),
                }
                .when(self.state.row_is_new(row), |d| {
                    d.child(ui::cover_rings(t, colors.accent))
                })
                .children(self.tile_rings(t, row)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .max_w(px(260.))
                    .child(
                        div()
                            .debug_selector(move || format!("list-title {}", id.0))
                            .font_weight(FontWeight(500.))
                            .text_size(px(CELL_SIZE))
                            .line_height(px(CELL_LINE))
                            .overflow_hidden()
                            .child(if kept {
                                kept_title(t, id, title, KEPT_ICON_TOP).into_any_element()
                            } else {
                                title.into_any_element()
                            }),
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
            .when(picked, |d| {
                d.child(div().flex_none().ml_auto().child(icon(
                    Icon::Check,
                    14.,
                    c(colors.accent_ink),
                )))
            })
    }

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
            } else if self.send_shown(id, window, cx) {
                device = device.child(self.send_in_row(t, id, cx));
            }
        }
        device
    }
}

fn list_cell(width: f32) -> Div {
    div()
        .w(px(width))
        .flex_none()
        .px(px(CELL_PAD_X))
        .py(px(8.))
        .text_size(px(CELL_SIZE))
        .line_height(px(CELL_LINE))
}

fn list_muted(t: &Theme, text: String) -> Div {
    div()
        .tnum()
        .text_color(c(t.colors.ink_2))
        .whitespace_nowrap()
        .child(text)
}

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
        .child(div().min_w_0().child(state::status_label(Some(status))))
}

fn list_progress(t: &Theme, progress: ProgressCell) -> Div {
    match progress {
        ProgressCell::Bar { percent, text } => div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(ui::meter_hidden(t, percent, 4.).w(px(80.)))
            .child(list_muted(t, text)),
        ProgressCell::Text(text) => list_muted(t, text),
    }
}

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
