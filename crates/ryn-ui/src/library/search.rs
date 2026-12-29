use super::grid::{SEARCH_WIDTH, SEARCH_WIDTH_FOCUSED};
use crate::window::prelude::*;
use ryn_text::text;

impl LibraryWindow {
    pub(crate) fn search_box(&self, t: &Theme, width: f32, focused: bool) -> Div {
        crate::chrome::claim(ui::field(t, focused))
            .relative()
            .flex_shrink()
            .min_w(px(160.))
            .w(px(width))
            .child(icon(Icon::Search, 14., c(t.colors.icon)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(c(t.colors.ink))
                    .child(self.inputs.search.clone()),
            )
            .child(ui::kbd(t, "⌘K"))
    }

    pub(crate) fn library_search(
        &mut self,
        t: &Theme,
        least: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let focused = self.inputs.search.focus_handle(cx).is_focused(window);
        if !focused {
            self.state.library.extras.return_waits_for = None;
        }
        let query = self.state.library.query.filter.text.clone();
        let width = if focused {
            SEARCH_WIDTH_FOCUSED
        } else {
            SEARCH_WIDTH
        }
        .max(least);
        let mut field = crate::chrome::claim(ui::field(t, focused))
            .debug_selector(|| "library-search".into())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    this.focus_search(window, cx);
                    window.prevent_default();
                }),
            )
            .relative()
            .w_full()
            .child(icon(Icon::Search, 14., c(colors.icon)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(c(colors.ink))
                    .child(self.inputs.search.clone()),
            );
        field = match &query {
            Some(_) => field
                .child(
                    ui::sm(t)
                        .flex_none()
                        .whitespace_nowrap()
                        .child(state::books_text(self.state.visible_books())),
                )
                .child(
                    div()
                        .id("search-clear")
                        .a11y(gpui::A11y::labeled(
                            gpui::Role::Button,
                            text!("library-clear-search"),
                        ))
                        .flex_none()
                        // The least click target.
                        .size(px(24.))
                        .mr(px(-5.))
                        .my(px(-1.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(7.))
                        .cursor_pointer()
                        .hover({
                            let hover = colors.hover;
                            move |s| s.bg(c(hover))
                        })
                        .tooltip(|_, cx| {
                            cx.new(|_| ui::Tooltip(text!("library-clear-search").into()))
                                .into()
                        })
                        .child(icon(Icon::Close, 12., c(colors.icon)))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.clear_search(cx);
                            this.focus_search(window, cx);
                        })),
                ),
            None => field.child(ui::kbd(t, "⌘K")),
        };
        let open = focused && self.state.library.extras.search_open && query.is_some();
        let menu = open
            .then(|| self.search_menu(t, query.as_deref().unwrap_or(""), cx))
            .flatten();
        self.anchor_below(field, menu, 4.)
            .flex()
            .w(px(width))
            .flex_shrink()
            .min_w_0()
            .on_action(cx.listener(|this, _: &crate::input::Up, _, cx| this.move_search(-1, cx)))
            .on_action(cx.listener(|this, _: &crate::input::Down, window, cx| {
                if this.state.library.search_down_leaves() {
                    this.search_to_books(window, cx);
                } else {
                    this.move_search(1, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &crate::input::CloseMenu, _, cx| {
                if this.state.library.extras.search_open {
                    this.state.library.extras.search_open = false;
                    cx.notify();
                } else {
                    cx.propagate();
                }
            }))
    }

    fn search_menu(&self, t: &Theme, query: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = &t.colors;
        let results = ryn_view::library::search_results(
            &self.state.library.rows,
            &self.state.library.facets,
            query,
        );
        if results.is_empty() {
            return None;
        }
        let chosen = self
            .state
            .library
            .extras
            .search_index
            .min(results.len() - 1);
        // The status waits for the books of the letters and for a pause in the typing. Otherwise
        // Orca reads the results of the letters before while the user types.
        let fresh = self.state.library.rows_answer_search() && self.desk.search_settled();
        let mut menu = ui::menu_list(t, "search-results")
            .debug_selector(|| "search-results".into())
            .w(px(SEARCH_WIDTH_FOCUSED))
            .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.state.library.extras.search_open = false;
                cx.notify();
            }))
            .when(fresh, |d| {
                d.child(
                    div().a11y(
                        gpui::A11y::new(gpui::Role::Status)
                            .label(results.said(chosen, self.state.sees()))
                            .live(gpui::Live::Polite),
                    ),
                )
            });
        let mut index = 0;
        if !results.books.is_empty() {
            menu = menu.child(ui::menu_heading(t, text!("library-search-books")));
            for book in &results.books {
                let thumb = div()
                    .relative()
                    .flex_none()
                    .child(ui::cover_in(
                        t,
                        book.thumb.as_ref(),
                        24.,
                        true,
                        &self.covers,
                    ))
                    .when(book.thumb.is_none(), |d| {
                        d.child(ui::blank_cover_words(t, 24., &book.title, ""))
                    });
                menu = menu.child(self.search_row(
                    t,
                    index,
                    index == chosen,
                    thumb,
                    marked(t, &book.title, &book.title_marks),
                    marked(t, &book.sub, &book.sub_marks),
                    cx,
                ));
                index += 1;
            }
        }
        for (heading, names, kind) in [
            (text!("library-search-authors"), &results.authors, "book"),
            (text!("library-search-series"), &results.series, "series"),
        ] {
            if names.is_empty() {
                continue;
            }
            if index > 0 {
                menu = menu.child(ui::menu_rule(t));
            }
            menu = menu.child(ui::menu_heading(t, heading));
            for name in names {
                let lead = div()
                    .size(px(24.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(kind == "book", |d| d.rounded_full())
                    .when(kind != "book", |d| d.rounded(px(6.)))
                    .bg(c(colors.cover_blank))
                    .text_size(px(11.))
                    .font_weight(FontWeight(600.))
                    .text_color(c(colors.ink_2))
                    .child(state::initials(&name.name));
                menu = menu.child(self.search_row(
                    t,
                    index,
                    index == chosen,
                    lead,
                    marked(t, &name.name, &name.marks),
                    div().child(ryn_view::library::search_name_line(name.books)),
                    cx,
                ));
                index += 1;
            }
        }
        Some(
            menu.child(ui::menu_rule(t))
                .child(
                    div()
                        .px(px(10.))
                        .pt(px(4.))
                        .pb(px(6.))
                        .type_style(&crate::theme::ty::XS)
                        .text_color(c(colors.ink_2))
                        .child(text!("library-search-hint")),
                )
                .into_any_element(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn search_row(
        &self,
        t: &Theme,
        index: usize,
        chosen: bool,
        lead: impl IntoElement,
        title: impl IntoElement,
        sub: impl IntoElement,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = &t.colors;
        let wash = colors.accent_wash;
        div()
            .id(("search-result", index))
            .debug_selector(move || format!("search-result {index}"))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(7.))
            .cursor_pointer()
            .when(chosen, |d| d.bg(c(wash)))
            .hover(move |s| s.bg(c(wash)))
            .child(lead)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().font_weight(FontWeight(500.)).truncate().child(title))
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(20.))
                            .text_color(c(colors.ink_2))
                            .truncate()
                            .child(sub),
                    ),
            )
            .when(chosen, |d| {
                d.child(
                    div()
                        .flex_none()
                        .text_size(px(11.5))
                        .text_color(c(colors.ink_2))
                        .child(text!("library-key-return")),
                )
            })
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.open_search_result(Some(index), cx)
            }))
    }

    fn search_to_books(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.visible_rows().is_empty() {
            cx.notify();
            return;
        }
        let chosen = self.state.library.chosen_search_book();
        self.desk.book_cursor =
            chosen.filter(|book| self.state.visible_rows().iter().any(|row| row.id == *book));
        self.book.focus_books = true;
        window.set_focus_visible(true);
        cx.notify();
    }

    pub(crate) fn search_typed(&mut self, cx: &mut Context<Self>) {
        self.desk.search_pause = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SEARCH_PAUSE).await;
            this.update(cx, |view, cx| {
                view.desk.search_pause = None;
                cx.notify();
            })
            .ok();
        }));
    }

    fn move_search(&mut self, step: isize, cx: &mut Context<Self>) {
        let paused = self.desk.search_pause.take().is_some();
        if self.state.library.move_search(step) || paused {
            cx.notify();
        }
    }

    pub(crate) fn open_search_result(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        match self.state.apply_search_entry(index) {
            None => {}
            Some(ryn_view::library::SearchPicked::Book(book)) => match self.state.book_open(book) {
                state::BookOpen::Away => self.book_not_available(book, cx),
                state::BookOpen::Open => self.select_book(book, cx),
            },
            Some(ryn_view::library::SearchPicked::Filter) => {
                self.empty_search_field(cx);
                self.desk.book_cursor = None;
                self.book.focus_books = true;
                self.refresh(cx);
            }
        }
    }

    pub(crate) fn empty_search_field(&mut self, cx: &mut Context<Self>) {
        self.inputs
            .search
            .update(cx, |input, cx| input.set_text("", cx));
    }

    pub(crate) fn follow_search(&mut self, cx: &mut Context<Self>) {
        let applied = self.state.library.query.filter.text.as_deref();
        let field = self.inputs.search.read(cx).text();
        if field.trim() != applied.unwrap_or_default() {
            self.empty_search_field(cx);
            self.state.library.clear_search();
        }
    }

    fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.empty_search_field(cx);
        self.state.library.clear_search();
        self.refresh(cx);
    }
}

/// In parts of the text size: the letters of Geist from the ascent to the descent.
const MARK_HEIGHT: f32 = 1.3;

/// The background of a text run has square corners and the height of the line, so the marks are
/// boxes of their own.
fn marked(t: &Theme, text: &str, marks: &[std::ops::Range<usize>]) -> Div {
    let line = gpui::StyledText::new(text.to_owned());
    let (layout, marks) = (line.layout().clone(), marks.to_vec());
    let fill = c(t.colors.mark_yellow);
    // The boxes paint before the text, which has its place by then.
    let boxes = gpui::canvas(
        |_, _, _| (),
        move |_, _, window, _| {
            let size = window.text_style().font_size.to_pixels(window.rem_size());
            for bounds in mark_boxes(&layout, &marks, size * MARK_HEIGHT) {
                window.paint_quad(gpui::fill(bounds, fill).corner_radii(px(2.)));
            }
        },
    );
    div()
        .relative()
        .child(boxes.absolute().size_full())
        .child(line)
}

fn mark_boxes(
    layout: &gpui::TextLayout,
    marks: &[std::ops::Range<usize>],
    height: gpui::Pixels,
) -> Vec<gpui::Bounds<gpui::Pixels>> {
    let Some(line) = layout.line_layout_for_index(0) else {
        return Vec::new();
    };
    let glyphs: Vec<_> = line
        .runs()
        .iter()
        .flat_map(|run| &run.glyphs)
        .map(|glyph| (glyph.index, glyph.position.x))
        .collect();
    let origin = layout.bounds().origin;
    let top = origin.y + (layout.line_height() - height) / 2.;
    marks
        .iter()
        .flat_map(|mark| mark_spans(&glyphs, line.width(), mark))
        .map(|(left, right)| {
            gpui::Bounds::from_corners(
                gpui::point(origin.x + left, top),
                gpui::point(origin.x + right, top + height),
            )
        })
        .collect()
}

/// `glyphs` goes from the left to the right, so the indices of a right-to-left text go down.
fn mark_spans(
    glyphs: &[(usize, gpui::Pixels)],
    width: gpui::Pixels,
    mark: &std::ops::Range<usize>,
) -> Vec<(gpui::Pixels, gpui::Pixels)> {
    let mut spans: Vec<(gpui::Pixels, gpui::Pixels)> = Vec::new();
    let mut joins = false;
    for (at, (index, left)) in glyphs.iter().enumerate() {
        let marked = mark.contains(index);
        if marked {
            let right = glyphs.get(at + 1).map_or(width, |(_, x)| *x);
            match spans.last_mut().filter(|_| joins) {
                Some(span) => span.1 = right,
                None => spans.push((*left, right)),
            }
        }
        joins = marked;
    }
    spans
}

#[cfg(test)]
#[path = "search_mark_tests.rs"]
mod mark_tests;
