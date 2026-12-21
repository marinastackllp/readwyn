//! The column of the view Scroll (`ReaderScroll`): the pages of the chapters near the
//! view, put edge to edge (`docs/reading/reader.md`, "The view Scroll").
//!
//! The column has no coordinates for the whole book: a place is a page of a chapter and a
//! distance under the top of that page. The reader lays out only the chapters near the
//! place, so a very long book costs what a short one costs, and a chapter that is laid
//! out later moves nothing that shows.

use ryn_view::reader::flow::{self, COLUMN_MARGIN, EDGE_TICK, Place, edge_speed};

use super::*;

impl ReaderView {
    /// The distance from the top of the page at the top of the view to the top of the
    /// view, in the view Scroll.
    pub fn scroll_offset(&self) -> f32 {
        self.model.place.scroll_y
    }

    /// The pages in the view of the view Scroll: each chapter and page, and the top of its
    /// text in the window.
    pub fn column_pages(&self) -> Vec<(u32, usize, f32)> {
        let Some(geometry) = self.model.pages.geometry else {
            return Vec::new();
        };
        let top = self.bars_room().0;
        self.model
            .column()
            .shown(self.model.column_place(), geometry.view_height, 0.0)
            .into_iter()
            .map(|s| (s.chapter, s.page, top + s.text_top()))
            .collect()
    }

    fn drag_speed(&self) -> f32 {
        match (self.pointer.press, self.model.pages.geometry) {
            (Some(press), Some(geometry)) if press.moved && geometry.scroll => {
                let y = f32::from(press.pointer.y) - self.bars_room().0;
                edge_speed(y, geometry.view_height)
            }
            _ => 0.0,
        }
    }

    /// True if a drag has no more column in the chapter of its press in the direction
    /// `dy`.
    pub(super) fn follow_edge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tasks.edge_timer.is_some() || self.drag_speed() == 0.0 {
            return;
        }
        self.tasks.edge_timer = Some(cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(EDGE_TICK).await;
                let more = this.update_in(cx, |view, window, cx| view.edge_tick(window, cx));
                if !more.unwrap_or(false) {
                    break;
                }
            }
        }));
    }

    /// One move of a drag at an edge: the column moves, and the selection goes to the
    /// pointer again. The timer ends with the drag, away from the edges, and at the edge of
    /// the chapter of the press: a selection has one chapter.
    fn edge_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let step = self.drag_speed() * EDGE_TICK.as_secs_f32();
        let height = self.model.pages.geometry.map_or(0.0, |g| g.view_height);
        let chapter = self.text_chapter();
        let dy =
            self.model
                .column()
                .within_chapter(self.model.column_place(), chapter, step, height);
        if dy == 0.0 {
            self.tasks.edge_timer = None;
            return false;
        }
        self.scroll_by(dy, cx);
        if let Some(press) = self.pointer.press {
            self.select_to(press.pointer, window, cx);
        }
        true
    }

    /// Moves the column of the view Scroll by `dy`, down the book if positive. The
    /// selection and the popovers belong to the place that goes, as they do at a page
    /// turn. A drag keeps its selection.
    pub fn scroll_by(&mut self, dy: f32, cx: &mut Context<Self>) {
        if !self.model.scroll_by(dy) {
            return;
        }
        self.close_footnote();
        if self.pointer.press.is_none() {
            self.close_popovers(cx);
            self.model.leave_place();
        }
        self.wait_for_rest(cx);
        cx.notify();
    }

    /// Starts the wait for the column to come to rest, again if it runs. At the end of the
    /// wait the reader draws: that frame stores the place and asks for the time left.
    pub(super) fn wait_for_rest(&mut self, cx: &mut Context<Self>) {
        self.tasks.settling = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COLUMN_REST).await;
            this.update(cx, |view, cx| {
                view.tasks.settling = None;
                cx.notify();
            })
            .ok();
        }));
    }

    pub(super) fn line_height(&self) -> f32 {
        self.page_font_size() * self.line_spacing()
    }

    pub(super) fn scroll_page(&mut self, direction: Direction, cx: &mut Context<Self>) {
        let Some(geometry) = self.model.pages.geometry else {
            return;
        };
        let step = flow::page_step(geometry.view_height, self.line_height());
        match direction {
            Direction::Forward => self.scroll_by(step, cx),
            Direction::Backward => self.scroll_by(-step, cx),
        }
    }

    pub(super) fn scroll_lines(&mut self, direction: Direction, cx: &mut Context<Self>) {
        let step = flow::ARROW_LINES * self.line_height();
        match direction {
            Direction::Forward => self.scroll_by(step, cx),
            Direction::Backward => self.scroll_by(-step, cx),
        }
    }

    /// Home and End (Go › Start of the Book, End of the Book), in both views.
    pub(super) fn go_to_end_of_book(&mut self, end: bool, cx: &mut Context<Self>) {
        let (chapter, offset) = self.model.end_of_book(end);
        self.go_to(chapter, offset, cx);
    }

    /// ⌘↑ and ⌘↓ (Ctrl+Home and Ctrl+End on Linux): the start or the end of the text, in
    /// both views.
    pub(super) fn go_to_end_of_text(&mut self, end: bool, cx: &mut Context<Self>) {
        let (chapter, offset) = self.model.end_of_text(end);
        self.go_to(chapter, offset, cx);
    }

    /// The view Scroll: the pages of the column, on the sheet (`ReaderScroll`). The place
    /// is on a whole device pixel, so that each line keeps its position in the device
    /// pixels while the column moves, and the lines do not shake against each other.
    pub(super) fn render_column(
        &self,
        geometry: Geometry,
        measure: &dyn Measure,
        window: &Window,
    ) -> AnyElement {
        let palette = palette(self.theme);
        let scale = window.scale_factor();
        let place = Place {
            y: (self.model.place.scroll_y * scale).round() / scale,
            ..self.model.column_place()
        };
        let strips = self
            .model
            .column()
            .shown(place, geometry.view_height, COLUMN_MARGIN);
        let mut column = div()
            .debug_selector(|| "reader-column".into())
            .relative()
            .w(px(geometry.spread_width()))
            .h(px(geometry.view_height));
        if strips.is_empty() {
            return column
                .flex()
                .items_center()
                .justify_center()
                .text_color(color(palette.muted))
                .child(text!("reader-loading"))
                .into_any_element();
        }
        // Over the text of every page: a page can start under a ribbon.
        let mut ribbons = Vec::new();
        for (index, strip) in strips.iter().enumerate() {
            let Some(page) = self
                .model
                .pages
                .layouts
                .get(&strip.chapter)
                .and_then(|l| l.pages.get(strip.page))
            else {
                continue;
            };
            if strip.page == 0 {
                column = column.children(self.render_part_label(strip, geometry));
            }
            for top in self.ribbon_tops(strip.chapter, strip.page, page) {
                ribbons.push(self.column_ribbon(strip.text_top() + top, geometry));
            }
            column = column.child(
                self.page_text(
                    div()
                        .absolute()
                        .left(px(geometry.margin_x))
                        .top(px(strip.text_top()))
                        .w(px(geometry.text_width()))
                        .h(px(page.height)),
                    strip.chapter,
                    page,
                    index,
                    index == 0,
                    measure,
                ),
            );
        }
        column.children(ribbons).into_any_element()
    }

    /// The name of the part over a chapter (`.column .brk small`): 11.5 px in the reader
    /// face, in `reader-ink-2`, in the middle of the column.
    pub(super) fn render_part_label(&self, strip: &flow::Strip, geometry: Geometry) -> Option<Div> {
        let label = self
            .model
            .pages
            .part_labels
            .get(strip.chapter as usize)?
            .clone()?;
        Some(
            div()
                .debug_selector(|| "reader-part".into())
                .absolute()
                .left(px(geometry.margin_x))
                .top(px(strip.top + flow::CHAPTER_SPACE))
                .w(px(geometry.text_width()))
                .h(px(flow::PART_HEIGHT))
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .font_family(self.family())
                .text_size(px(snapshot::FOLIO_SIZE))
                .text_color(color(palette(self.theme).muted))
                .child(fit_text(theme::tracked(&label, 0.02), 1)),
        )
    }

    /// The scroll indicator of the view Scroll (`.sbar`): a 6 × 46 px thumb at the right of
    /// the window, at the share of the book before the place. It only shows the place and
    /// takes no press.
    pub(super) fn render_scroll_bar(&self, geometry: Geometry) -> Option<Div> {
        const INSET: f32 = 6.0;
        const THUMB: f32 = 46.0;
        if !geometry.scroll {
            return None;
        }
        let room = (geometry.view_height - 2.0 * INSET - THUMB).max(0.0);
        let share = self
            .pointer
            .scrub
            .unwrap_or_else(|| self.model.percent_share());
        Some(
            div()
                .absolute()
                .right(px(5.))
                .top(px(INSET))
                .bottom(px(INSET))
                .w(px(6.))
                .child(
                    div()
                        .debug_selector(|| "reader-scroll-bar".into())
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(share.clamp(0.0, 1.0) * room))
                        .h(px(THUMB))
                        .rounded(px(3.))
                        .bg(color(self.theme.colors.ctrl_line)),
                ),
        )
    }
}

#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;
