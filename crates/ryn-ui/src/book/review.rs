//! The Review tab of the book screen (`BookReview.dc.html`): the rating, the review that
//! saves as the user types, the spoiler flag, "Share review…", and when the review goes to
//! a reading service. The state is in `ryn_view::book` (`ReviewField`, `ReviewSave`).

use ryn_text::text;
use ryn_view::book::{self as view, ReviewSave};

use super::screen::{REVIEW_DELAY, REVIEW_RETRY, big_star};
use crate::window::prelude::*;

impl LibraryWindow {
    /// The Review tab (`BookReview.dc.html`): the rating, the review that saves as the
    /// user types, the spoiler flag, and when the review goes to a reading service.
    pub(crate) fn render_review_tab(
        &self,
        t: &Theme,
        detail: &BookDetail,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let rating = detail.row.rating;
        // The rating under the pointer shows its fill and its words until the pointer
        // leaves the stars (`BookReviewHover.dc.html`).
        let shown = self.book.rating_hover.or(rating);
        let rating_row = self.review_rating_row(t, rating, shown, cx);
        // Which read the rating rates: the reading history shows the rating of each
        // finished read (`BookReview.dc.html`).
        let read_line = self
            .state
            .shows_reading_history()
            .then(|| view::rating_read_line(detail.row.status, &detail.reads))
            .flatten();
        let text = self.inputs.review.read(cx).text();
        let field = self.review_field(t, focused, cx);
        let footer = self.review_footer(t, detail, &text, cx);
        let mut section = div()
            .debug_selector(|| "book-review-tab".into())
            .mt(px(22.))
            .flex()
            .flex_col()
            .gap(px(20.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(rating_row)
                    .when_some(read_line, |d, line| {
                        d.child(
                            ui::sm(t)
                                .debug_selector(|| "book-rating-read".into())
                                .pl(px(112.))
                                .child(line),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(ui::lbl(t, text!("book-your-review"), false))
                    .child(field)
                    .child(footer),
            );
        if let Some(notice) = view::review_notice(detail, &self.state.sync.services) {
            section =
                section.child(
                    ui::notice(t, Icon::Sync, &notice.title, &notice.text)
                        .debug_selector(|| "book-review-notice".into())
                        .child(
                            ui::button("review-sync", Kind::Normal)
                                .size(Size::Small)
                                .label(text!("book-sync-now"))
                                .build(t)
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.go(Screen::Sync, cx)
                                })),
                        ),
                );
        }
        section
    }

    /// The stars of the rating. They are one slider for the keyboard and a screen reader:
    /// the arrow keys move the rating a quarter of a star; a click on a part of a star sets
    /// it.
    fn review_stars(
        &self,
        t: &Theme,
        rating: Option<u8>,
        shown: Option<u8>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = &t.colors;
        let quarters = f64::from(ryn_api::rating::QUARTERS);
        let mut stars = div()
            .id("review-rating")
            .track_focus(&self.book.rating_focus)
            .a11y(
                gpui::A11y::labeled(gpui::Role::Slider, text!("book-your-rating-spoken"))
                    .number(gpui::A11yNumber {
                        value: f64::from(rating.unwrap_or(0)) / quarters,
                        min: 0.0,
                        max: 5.0,
                        step: Some(1.0 / quarters),
                    })
                    .value(ryn_view::format::rating_words(rating)),
            )
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                // The step starts from the rating that the page shows now, which a key
                // before this one can have changed since this frame.
                let shown = this.state.book.detail.as_ref().and_then(|d| d.row.rating);
                let now = i16::from(shown.unwrap_or(0));
                let next = match event.keystroke.key.as_str() {
                    "right" | "up" => now + 1,
                    "left" | "down" => now - 1,
                    "home" => 0,
                    "end" => i16::from(ryn_api::rating::MAX),
                    _ => return,
                };
                cx.stop_propagation();
                let next =
                    u8::try_from(next.clamp(0, i16::from(ryn_api::rating::MAX))).unwrap_or(0);
                this.set_rating((next > 0).then_some(next), cx);
            }))
            .flex()
            .gap(px(2.));
        for (index, fill) in state::stars(shown).into_iter().enumerate() {
            let star = index as u8 + 1;
            let hover = colors.hover;
            let mut cell = div()
                .id(("review-star", star as usize))
                .no_tab()
                // The slider says the rating: five "★" say nothing more.
                .a11y_hidden()
                .debug_selector(move || format!("review-star-{star}"))
                .relative()
                .size(px(32.))
                .rounded(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(c(hover)))
                .child(big_star(t, fill));
            // Four parts of the same width across the star: the pointer over a part shows
            // the rating of that quarter, and a click sets it (`BookReviewHover.dc.html`).
            let part_width = 32. / f32::from(ryn_api::rating::QUARTERS);
            for part in 1..=ryn_api::rating::QUARTERS {
                let value = view::rating_for_part(star, part);
                cell = cell.child(
                    div()
                        .id(("review-star-part", usize::from(value)))
                        .debug_selector(move || format!("review-star-part-{value}"))
                        .absolute()
                        .top_0()
                        .left(px(part_width * f32::from(part - 1)))
                        .w(px(part_width))
                        .h_full()
                        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                            if *hovered {
                                this.book.rating_hover = Some(value);
                            } else if this.book.rating_hover == Some(value) {
                                this.book.rating_hover = None;
                            }
                            cx.notify();
                        }))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.set_rating(Some(value), cx)
                        })),
                );
            }
            stars = stars.child(cell);
        }
        stars
    }

    /// The row of the rating: the heading, the stars, the words of the rating, and "Clear
    /// rating".
    fn review_rating_row(
        &self,
        t: &Theme,
        rating: Option<u8>,
        shown: Option<u8>,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(16.))
            .child(ui::h3(t, text!("book-your-rating")).w(px(96.)))
            .child(self.review_stars(t, rating, shown, cx))
            .child(
                ui::sm(t)
                    .debug_selector(|| "review-rating-text".into())
                    .child(view::rating_text(shown)),
            )
            .child(div().flex_1())
            .child(
                ui::button("clear-rating", Kind::Ghost)
                    .size(Size::Small)
                    .label(text!("book-clear-rating"))
                    .disabled(rating.is_none())
                    // In `ink`: `.btn` comes after `.muted` in `quire.css`, so the board
                    // draws "Clear rating" in the ink of a plain button (`BookReview.dc.html`).
                    .build(t)
                    // Without a rating it does nothing, and it is no Tab stop: a screen
                    // reader does not spend a key on "Clear rating grayed".
                    .when(rating.is_none(), |d| d.no_tab())
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_rating(None, cx))),
            )
    }

    /// The field of the review.
    fn review_field(&self, t: &Theme, focused: bool, cx: &mut Context<Self>) -> Div {
        let focus = self.inputs.review.focus_handle(cx);
        ui::inp(t, false, focused)
            .debug_selector(|| "book-review".into())
            .items_start()
            .min_h(px(180.))
            .px(px(14.))
            .py(px(12.))
            // `.inp.area`: `.inp` sets `font: inherit` after `.serif` in `quire.css`, so
            // the review is in the UI face, at the size of `BookReview.dc.html`.
            .text_size(px(16.))
            .line_height(px(27.))
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, _| window.focus(&focus))
            .child(div().flex_1().min_w_0().child(self.inputs.review.clone()))
    }

    /// The line under the field: whether the review is saved, its word count, the spoiler
    /// flag, and "Share review…".
    fn review_footer(
        &self,
        t: &Theme,
        detail: &BookDetail,
        text: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let saving = self.state.book.review.dirty;
        // A screen reader hears that the review is saved once each save ends, from the
        // status of the page (`LibraryWindow::send_review`). The line is no live status: it
        // shows with the tab, and a live status would say "Saved as you type" at each visit
        // of the tab, without a save.
        let saved = div()
            .id(("review-saved", usize::from(saving)))
            .flex()
            .items_center()
            .gap(px(6.))
            .when(!saving, |d| {
                d.child(icon(Icon::Check, 13., c(colors.positive)))
            })
            .child(ui::sm(t).child(if saving {
                text!("book-review-saving")
            } else {
                text!("book-review-saved")
            }));
        let spoilers = detail.review_spoilers;
        let spoiler = div()
            .id("review-spoilers")
            .flex()
            .items_center()
            .gap(px(10.))
            .cursor_pointer()
            .child(ui::check(
                t,
                if spoilers {
                    ui::Check::On
                } else {
                    ui::Check::Off
                },
            ))
            .child(text!("book-spoilers"))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.set_review_spoilers(!spoilers, cx)
            }));
        // "Share review…" (`BookReview.dc.html`): the card shows the text of the field, also
        // before its save ends.
        let typed = {
            let mut typed = detail.clone();
            typed.review = Some(text.to_owned());
            typed
        };
        let can_share = view::share::can_share_review(&typed);
        let share = ui::button("review-share", Kind::Normal)
            .size(Size::Small)
            .icon(Icon::Upload)
            .label(text!("book-share-review"))
            .disabled(!can_share)
            .build(t)
            .debug_selector(|| "book-review-share".into())
            .when(!can_share, |d| d.no_tab())
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.open_review_share(&typed, false, window, cx)
            }));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.))
            .mt(px(8.))
            .child(saved)
            .child(ui::sm(t).tnum().child(view::word_count(text)))
            .child(div().flex_1())
            .child(spoiler)
            .child(share)
    }

    fn set_review_spoilers(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(target) = self.state.book_target() else {
            return;
        };
        let book = target.book;
        self.state.book.apply_review_spoilers(book, on);
        cx.notify();
        self.call(
            None,
            cx,
            move |backend| ryn_view::book::actions::set_review_spoilers(backend, &target, on),
            move |view, (), cx| view.load_detail(book, cx),
        );
    }

    /// The review field changed: the save waits a second for more typing.
    pub(crate) fn review_changed(&mut self, cx: &mut Context<Self>) {
        let text = self.inputs.review.read(cx).text();
        if !self.state.book.review.edited(&text) {
            self.book.review_timer = Task::ready(());
            cx.notify();
            return;
        }
        self.book.review_timer = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REVIEW_DELAY).await;
            let _ = this.update(cx, |view, cx| view.flush_review(cx));
        });
        cx.notify();
    }

    pub(crate) fn flush_review(&mut self, cx: &mut Context<Self>) {
        self.book.review_timer = Task::ready(());
        let text = self.inputs.review.read(cx).text();
        let Some(save) = self.state.book.review.save_request(&text) else {
            return;
        };
        self.send_review(save, false, cx);
    }

    /// Sends `save`. If it fails, the text of the review stays
    /// ([`ryn_view::book::ReviewDraft`]), and it goes again after [`REVIEW_RETRY`]. `again`
    /// is true for such a try: an error then gives no toast, because the first one said it.
    pub(crate) fn send_review(&mut self, save: ReviewSave, again: bool, cx: &mut Context<Self>) {
        let ReviewSave {
            target,
            text: save,
            review,
        } = save;
        let saved = target.clone();
        self.call_result(
            None,
            cx,
            move |backend| ryn_view::book::actions::flush_review(backend, &target, review),
            move |view, result, cx| {
                if let Err(error) = result {
                    if !again {
                        view.state.notices.error(error.message);
                    }
                    view.retry_reviews_later(cx);
                    return;
                }
                let current = view.inputs.review.read(cx).text();
                view.state.book.apply_review_saved(&saved, &save, &current);
                // The page of the book says the save, once: nothing else said it.
                if view.state.book.selected == Some(saved.book) {
                    view.say_on_page(text!("book-review-saved").to_owned());
                }
                cx.notify();
            },
        );
    }

    /// The window closes or the app quits: each review that is not saved goes to the library
    /// at once, on this thread. No window is left to show an error.
    pub(crate) fn store_reviews_at_end(&mut self, cx: &App) {
        let field = self.inputs.review.read(cx).text();
        for save in self.state.book.review.take_unsaved(&field) {
            let _ = ryn_view::book::actions::flush_review(
                self.backend.as_ref(),
                &save.target,
                save.review,
            );
        }
    }

    /// Sends each review that is not saved again after [`REVIEW_RETRY`], also the reviews
    /// of books that the window left. While the app is hidden, the wait goes on, as for each
    /// timer of the window ([`crate::presence`]).
    fn retry_reviews_later(&mut self, cx: &mut Context<Self>) {
        self.book.review_retry = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REVIEW_RETRY).await;
            crate::presence::shown(cx).await;
            let _ = this.update(cx, |view, cx| {
                let field = view.inputs.review.read(cx).text();
                for save in view.state.book.review.unsaved_saves(&field) {
                    view.send_review(save, true, cx);
                }
            });
        });
    }
}
