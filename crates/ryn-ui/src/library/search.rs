//! The search of the library (`LibrarySearch.dc.html`): the search field of the toolbar,
//! the results under it, and the keys that move in the results.

use super::grid::{SEARCH_WIDTH, SEARCH_WIDTH_FOCUSED};
use crate::window::prelude::*;
use ryn_text::text;

impl LibraryWindow {
    /// The search field (`.field`): the search icon, the text, and ⌘K.
    /// The field takes its presses: a double click on it does not maximize the window
    /// (`crate::chrome::claim`).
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

    /// The search field of the library (`LibrarySearch.dc.html`): 360 px wide while it
    /// has the keyboard focus, and at least `least` px, the width that holds its whole
    /// placeholder. With a search, it counts the books and has a clear button; while the
    /// user types, the results show under it.
    pub(crate) fn library_search(
        &mut self,
        t: &Theme,
        least: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let focused = self.inputs.search.focus_handle(cx).is_focused(window);
        let query = self.state.library.query.filter.text.clone();
        let width = if focused {
            SEARCH_WIDTH_FOCUSED
        } else {
            SEARCH_WIDTH
        }
        .max(least);
        // The whole field takes its presses: a double or triple click on its frame does
        // not maximize the window (`crate::chrome::claim`), and a press anywhere on it
        // puts the focus in the text.
        let mut field = crate::chrome::claim(ui::field(t, focused))
            .debug_selector(|| "library-search".into())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| this.focus_search(window, cx)),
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
                        // 24 px: the least click target (`docs/ui/accessibility.md`).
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
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.clear_search(cx))),
                ),
            None => field.child(ui::kbd(t, "⌘K")),
        };
        let open = focused && self.state.library.extras.search_open && query.is_some();
        let menu = open
            .then(|| self.search_menu(t, query.as_deref().unwrap_or(""), cx))
            .flatten();
        // The wrapper has the width: it shrinks to 160 px when the toolbar is narrow (Larger
        // text), and the field fills it.
        self.anchor_below(field, menu, 4.)
            .flex()
            .w(px(width))
            .min_w(px(160.))
            .flex_shrink()
            // The field shrinks to its least width when the toolbar has no room (the caption
            // buttons of Windows under Larger text): without it, the wrapper keeps the width
            // of the field.
            .min_w(px(160.))
            .on_action(cx.listener(|this, _: &crate::input::Up, _, cx| this.move_search(-1, cx)))
            .on_action(cx.listener(|this, _: &crate::input::Down, _, cx| {
                if this.state.library.search_down_leaves() {
                    this.search_to_books(cx);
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

    /// The search results (`.menu.res`): books, authors, and series, with the part that
    /// matches marked, and the keys at the foot. `None` if nothing matches.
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
        // The focus stays in the field: a screen reader hears the chosen result from this
        // live status, after a pause in the typing and after each arrow key. While the
        // books of the new letters have not come, the results are those of the letters
        // before: the status waits, so that it does not say a book that does not match. It
        // waits for the pause too: with a status after each letter, Orca read the results
        // of the letters before in the middle of the typing (`docs/ui/accessibility.md`, "The
        // robots"). The first result also says the keys of the foot of the results: "result
        // 1 of 1" alone leaves the reader to guess the way to the result.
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
                            .label(results.said(chosen))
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

    /// A search result (`.rr`): 6 px by 10 px in, radius 7; the result that Return opens
    /// is on `accent-wash` and says "Return".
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
                    // `.rr small` keeps the 20 px line of the window, as the title does.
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

    /// Down after the last search result, or with no result: the books take the focus, on
    /// the book of the chosen result if it shows. The introduction says that the arrow keys
    /// move through the books from the search (`docs/ui/accessibility.md`, "The robots").
    fn search_to_books(&mut self, cx: &mut Context<Self>) {
        if self.state.visible_rows().is_empty() {
            cx.notify();
            return;
        }
        let chosen = self.state.library.chosen_search_book();
        self.desk.book_cursor =
            chosen.filter(|book| self.state.visible_rows().iter().any(|row| row.id == *book));
        self.book.focus_books = true;
        cx.notify();
    }

    /// A letter of the search: the status of the results waits until no letter came for
    /// `SEARCH_PAUSE`. Each new letter starts the pause again.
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

    /// An arrow key in the results. It ends the pause of the typing: the chosen result
    /// is said at once.
    fn move_search(&mut self, step: isize, cx: &mut Context<Self>) {
        let paused = self.desk.search_pause.take().is_some();
        if self.state.library.move_search(step) || paused {
            cx.notify();
        }
    }

    pub(crate) fn open_search_result(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        match self.state.library.apply_search_entry(index) {
            None => {}
            Some(ryn_view::library::SearchPicked::Book(book)) => self.select_book(book, cx),
            // An author or a series: its books show, and the first of them takes the focus,
            // not the emptied search field, eight tabs from the books
            // (`docs/ui/accessibility.md`, "The robots").
            Some(ryn_view::library::SearchPicked::Filter) => {
                self.inputs
                    .search
                    .update(cx, |input, cx| input.set_text("", cx));
                self.desk.book_cursor = None;
                self.book.focus_books = true;
                self.refresh(cx);
            }
        }
    }

    fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.inputs
            .search
            .update(cx, |input, cx| input.set_text("", cx));
        self.state.library.clear_search();
        self.refresh(cx);
    }
}

/// The height of the box of a mark, in parts of the text size: the letters of Geist from the
/// ascent to the descent, as the box of an inline `u`.
const MARK_HEIGHT: f32 = 1.3;

/// Text with each part that matches the search on `mark-yellow` (`.rr u`): a box as high as
/// the letters, with round corners. The background of a text run has square corners and the
/// height of the line. The marks are in the order of the text and do not overlap
/// ([`ryn_api::search_marks`]).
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

/// The boxes of `marks` in a text of one line, each `height` high in the middle of the line.
/// A mark behind the "…" of a cut text has no box.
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

/// The left and the right edge of each part of a line that shows the letters of `mark`.
/// `glyphs` gives the index and the x of each glyph from the left to the right, so the
/// indices of a right-to-left text go down. `width` is the width of the line.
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
