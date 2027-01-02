use ryn_text::text;
use ryn_view::book::{self as view, BookChange, OtherReview, ReviewLine, ReviewSave, ReviewSaved};
use ryn_view::open_stores::Touched;
use ryn_view::reader::unsaved::{ReviewOutcome, UnsavedNotes};

use super::screen::{REVIEW_DELAY, REVIEW_RETRY, big_star};
use crate::window::prelude::*;

impl LibraryWindow {
    pub(crate) fn render_review_tab(
        &self,
        t: &Theme,
        detail: &BookDetail,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let rating = detail.row.rating;
        let shown = self.book.rating_hover.or(rating);
        let rating_row = self.review_rating_row(t, rating, shown, cx);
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
                // Not `rating`: a key before this one can have changed the rating since this frame.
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
                .a11y_hidden()
                .debug_selector(move || format!("review-star-{star}"))
                .relative()
                .size(px(32.))
                .rounded(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(c(hover)))
                .child(big_star(t, fill));
            let part_width = 32. / f32::from(ryn_api::rating::QUARTERS);
            for part in 1..=ryn_api::rating::QUARTERS {
                let value = view::rating_for_part(star, part);
                cell = cell.child(
                    div()
                        .id(("review-star-part", usize::from(value)))
                        .no_tab()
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
                    .build(t)
                    .when(rating.is_none(), |d| d.no_tab())
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_rating(None, cx))),
            )
    }

    pub fn review_input(&self) -> Entity<TextInput> {
        self.inputs.review.clone()
    }

    fn review_field(&self, t: &Theme, focused: bool, cx: &mut Context<Self>) -> Div {
        let focus = self.inputs.review.focus_handle(cx);
        ui::inp(t, false, focused)
            .debug_selector(|| "book-review".into())
            .items_start()
            .min_h(px(180.))
            .px(px(14.))
            .py(px(12.))
            .text_size(px(16.))
            .line_height(px(27.))
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, _| {
                window.focus(&focus);
                window.prevent_default();
            })
            .child(div().flex_1().min_w_0().child(self.inputs.review.clone()))
    }

    fn review_footer(
        &self,
        t: &Theme,
        detail: &BookDetail,
        text: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = &t.colors;
        let line = self.state.book.review.line();
        let (mark, words) = match line {
            ReviewLine::Saved => (
                Some((Icon::Check, colors.positive)),
                text!("book-review-saved"),
            ),
            ReviewLine::Saving => (None, text!("book-review-saving")),
            ReviewLine::NotSaved => (
                Some((Icon::Alert, colors.warn)),
                text!("book-review-not-saved"),
            ),
        };
        // No live status: it would say "Saved as you type" at each visit of the tab. `send_review`
        // says each save.
        let saved = div()
            .id(("review-saved", line as usize))
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .when_some(mark, |d, (glyph, color)| {
                d.child(icon(glyph, 13., c(color)))
            })
            .child(ui::sm(t).min_w_0().child(words));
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
        self.change_field(BookChange::Spoilers(on), cx);
    }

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

    pub(crate) fn send_review(&mut self, save: ReviewSave, again: bool, cx: &mut Context<Self>) {
        if self.state.place_of(&save.target.library) != save.place {
            // The user can connect to its computer again. Until then, the text waits.
            self.state.book.review.save_waits(&save);
            self.retry_reviews_later(cx);
            return;
        }
        if !self.state.book.review.begin_save(&save) {
            return;
        }
        let store = crate::shared::unsaved_notes(cx).review(save.clone());
        // Not a plain call: the user can connect to another computer before the store runs.
        let store = crate::shared::open_stores(cx)
            .begin_change(Touched::default(), move |backend| store.run(backend));
        self.store_result(None, cx, store, move |view, result, cx| match result {
            Ok(ReviewOutcome::Stored) => view.review_stored(&save, cx),
            Ok(ReviewOutcome::NotSent) => view.review_not_sent(&save, cx),
            Ok(ReviewOutcome::Other { review, waiting }) => {
                let current = view.inputs.review.read(cx).text();
                let book = &mut view.state.book;
                let next = book.apply_other_review(&save, review, waiting, &current);
                view.review_refused(&save, next, cx);
            }
            Err(error) => {
                view.state.book.review.save_failed(&save);
                if !again {
                    view.state.notices.failure(error, |reason| {
                        ryn_text::text!("book-review-not-stored", reason = reason)
                    });
                }
                view.retry_reviews_later(cx);
            }
        });
    }

    fn review_not_sent(&mut self, save: &ReviewSave, cx: &mut Context<Self>) {
        let current = self.inputs.review.read(cx).text();
        if self.state.book.review.save_not_sent(save, &current) {
            self.review_changed(cx);
        } else {
            self.retry_reviews_later(cx);
        }
        cx.notify();
    }

    fn review_refused(&mut self, save: &ReviewSave, next: OtherReview, cx: &mut Context<Self>) {
        match next {
            OtherReview::Edited => self.review_changed(cx),
            OtherReview::Next(next) => self.send_review(next, false, cx),
            OtherReview::Waits { field, waiting } => {
                if let Some(text) = field {
                    let input = &self.inputs.review;
                    input.update(cx, |input, cx| input.sync_text(&text, cx));
                }
                let unsaved = crate::shared::unsaved_notes(cx);
                let undecided = unsaved.take_back(save, &waiting);
                self.call_result(
                    None,
                    cx,
                    move |backend| unsaved.keep_undecided(backend, &undecided),
                    |_, (), _| {},
                );
            }
        }
        cx.notify();
    }

    fn review_stored(&mut self, saved: &ReviewSave, cx: &mut Context<Self>) {
        let current = self.inputs.review.read(cx).text();
        let ended = (self.state.book).apply_review_saved(saved, &current);
        self.review_ended(saved, ended, cx);
    }

    pub(crate) fn review_ended(
        &mut self,
        saved: &ReviewSave,
        ended: ReviewSaved,
        cx: &mut Context<Self>,
    ) {
        match ended {
            ReviewSaved::Edited => self.review_changed(cx),
            ReviewSaved::Next(next) => self.send_review(*next, false, cx),
            ReviewSaved::Done if self.state.book.review.waits_for_decision() => {}
            ReviewSaved::Done
                if self.state.book.selected == Some(saved.target.book)
                    && self.state.place_of(&saved.target.library) == saved.place =>
            {
                self.say_on_page(text!("book-review-saved").to_owned());
            }
            ReviewSaved::Done => {}
        }
        cx.notify();
    }

    pub(crate) fn end_reviews_at_end(&mut self, cx: &mut App) {
        let unsaved = crate::shared::unsaved_notes(cx);
        self.add_typed_reviews(&unsaved, cx);
        let field = self.inputs.review.read(cx).text();
        self.state.book.review.take_unsaved(&field);
    }

    pub(crate) fn add_typed_reviews(&self, texts: &UnsavedNotes, cx: &App) -> Vec<ReviewSave> {
        let field = self.inputs.review.read(cx).text();
        let saves = self.state.book.review.unsaved_saves(&field);
        for save in &saves {
            texts.review(save.clone());
        }
        saves
    }

    pub(super) fn retry_reviews_later(&mut self, cx: &mut Context<Self>) {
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
