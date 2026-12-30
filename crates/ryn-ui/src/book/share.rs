use ryn_text::text;
use ryn_view::book::share::{self as view, ReviewShape};
use ryn_view::stats::ImageCover;

use crate::book::review_image::{self, CardColors, ReviewCard};
use crate::card_image::CardWords;
use crate::window::prelude::*;

const WIDTH: f32 = 460.;
const PICTURE: f32 = 400.;

pub(crate) struct ShareSheet {
    card: ReviewCard,
    pictures: Vec<(ReviewShape, Arc<gpui::RenderImage>)>,
    in_place: bool,
    shape_focus: FocusHandle,
    _painting: Task<()>,
}

fn shape(cx: &App) -> ReviewShape {
    if theme::appearance(cx).review_image_wide {
        ReviewShape::Wide
    } else {
        ReviewShape::Portrait
    }
}

/// The card is white in each scheme.
fn card(detail: &BookDetail, text: view::ReviewCardText, cx: &App) -> ReviewCard {
    let t = Theme::of(false, theme::appearance(cx).accent);
    let colors = &t.colors;
    ReviewCard {
        cover: ImageCover {
            picture: detail
                .row
                .cover_path
                .clone()
                .or_else(|| detail.row.thumb_path.clone()),
            title: text.title.clone(),
        },
        text,
        colors: CardColors {
            panel: c(colors.panel),
            ink: c(colors.ink),
            ink_2: c(colors.ink_2),
            line: c(colors.line),
            accent: c(colors.accent),
            accent_ink: c(colors.accent_ink),
            on_accent: c(colors.on_accent),
            star: c(colors.star),
            star_empty: gpui::Hsla {
                a: 0.4,
                ..c(colors.ctrl_line)
            },
            cover_blank: c(colors.cover_blank),
            warn: c(colors.warn),
        },
        ui_face: t.text.body.family.to_owned(),
        title_face: theme::HEADLINE_FACE.to_owned(),
        book_face: theme::BOOK_FACE.to_owned(),
    }
}

const CARD_WORDS: CardWords = CardWords {
    copied: || text!("book-share-copied"),
    not_copied: || text!("book-share-not-copied"),
    saved: || text!("book-share-saved"),
    not_saved: |reason| text!("book-share-not-saved", reason = reason),
};

impl LibraryWindow {
    pub(crate) fn open_review_share(
        &mut self,
        detail: &BookDetail,
        in_place: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(text) = view::review_card(detail) else {
            return;
        };
        let card = card(detail, text, cx);
        let painted = card.clone();
        let painting = cx.spawn(async move |this, cx| {
            let pictures = cx
                .background_executor()
                .spawn(async move {
                    ReviewShape::ALL.map(|shape| {
                        let picture = review_image::paint(&painted, shape);
                        (shape, crate::picture::shown(picture))
                    })
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                let Some(sheet) = view.book.share.as_mut() else {
                    return;
                };
                sheet.pictures.extend(pictures);
                cx.notify();
            });
        });
        self.take_review_share(cx);
        self.book.share = Some(ShareSheet {
            card,
            pictures: Vec::new(),
            in_place,
            shape_focus: cx.focus_handle(),
            _painting: painting,
        });
        window.focus(&self.book.alert_focus);
        cx.notify();
    }

    /// GPUI keeps the pictures in the memory of the graphics device until the app drops them. The
    /// window that this update holds gets the drop after the update.
    pub(crate) fn take_review_share(&mut self, cx: &mut Context<Self>) -> Option<ShareSheet> {
        let mut sheet = self.book.share.take()?;
        let pictures = std::mem::take(&mut sheet.pictures);
        cx.defer(move |cx| {
            for (_, picture) in pictures {
                cx.drop_image(picture, None);
            }
        });
        Some(sheet)
    }

    fn close_review_share(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = self.take_review_share(cx) else {
            return;
        };
        window.focus(&self.focus.main);
        if sheet.in_place {
            self.focus_book_of_menu(true, cx);
        }
        cx.notify();
    }

    fn choose_review_shape(&mut self, chosen: ReviewShape, cx: &mut Context<Self>) {
        let appearance = theme::appearance(cx);
        self.set_appearance(
            Appearance {
                review_image_wide: chosen == ReviewShape::Wide,
                ..appearance
            },
            cx,
        );
        cx.notify();
    }

    fn copy_review_image(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = self.book.share.as_ref() else {
            return;
        };
        let chosen = shape(cx);
        let card = sheet.card.clone();
        self.copy_card(move || review_image::paint(&card, chosen), CARD_WORDS, cx);
    }

    fn save_review_image(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = self.book.share.as_ref() else {
            return;
        };
        let chosen = shape(cx);
        let card = sheet.card.clone();
        let name = view::review_image_name(&card.text.title);
        self.save_card(
            name,
            move || review_image::paint(&card, chosen),
            CARD_WORDS,
            cx,
        );
    }

    pub(crate) fn render_share_sheet(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.book.share.as_ref()?;
        let chosen = shape(cx);
        let title = text!("book-share-title");
        let close = ui::button("share-close", Kind::Ghost)
            .icon(Icon::Close)
            .icon_px(14.)
            .tooltip(text!("book-share-close"))
            .build(t)
            .on_click(
                cx.listener(|this, _: &ClickEvent, window, cx| this.close_review_share(window, cx)),
            );
        let head = sheet::head_shell(t)
            .flex_row()
            .items_center()
            .justify_between()
            .child(sheet::title(title))
            .child(close);
        let count = ReviewShape::ALL.len();
        let now = ReviewShape::ALL
            .iter()
            .position(|s| *s == chosen)
            .unwrap_or(0);
        let mut choice = ui::seg_choice(t, text!("book-share-shape-spoken"))
            .debug_selector(|| "share-shape".into())
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                if let Some(next) = ui::choice_move(event, now, count) {
                    cx.stop_propagation();
                    this.choose_review_shape(ReviewShape::ALL[next], cx);
                }
            }));
        for (i, option) in ReviewShape::ALL.into_iter().enumerate() {
            let on = option == chosen;
            let focus = sheet.shape_focus.clone();
            choice = choice.child(ui::roving(
                ui::seg_option(t, ("share-shape", i), option.label(), on, i, count)
                    .px(px(18.))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.choose_review_shape(option, cx);
                        window.focus(&focus);
                    })),
                on,
                &sheet.shape_focus,
            ));
        }
        let (w, h) = review_image::size(chosen);
        let scale = PICTURE / w.max(h);
        let picture = sheet
            .pictures
            .iter()
            .find(|(s, _)| *s == chosen)
            .map(|(_, image)| image.clone());
        let spoken = text!(
            "book-share-preview-spoken",
            title = sheet.card.text.title.as_str()
        );
        let frame = div()
            .debug_selector(|| "share-picture".into())
            .w(px(w * scale))
            .h(px(h * scale))
            .rounded(px(20. * scale))
            .shadow(theme::shadows(t.shadow.cover))
            .bg(c(t.colors.cover_blank))
            .a11y(gpui::A11y::labeled(gpui::Role::Image, spoken))
            .when_some(picture, |d, image| {
                d.child(gpui::img(image).w(px(w * scale)).h(px(h * scale)))
            });
        let body = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.))
            .px(px(24.))
            .py(px(20.))
            .child(choice)
            .child(
                div()
                    .h(px(PICTURE))
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(frame),
            );
        let copy = ui::button("share-copy", Kind::Normal)
            .icon(Icon::Copy)
            .label(text!("book-share-copy"))
            .build(t)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.copy_review_image(cx)));
        let save = ui::button("share-save", Kind::Primary)
            .icon(Icon::Download)
            .label(text!("book-share-save"))
            .build(t)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_review_image(cx)));
        let foot = sheet::foot(t).justify_end().child(copy).child(save);
        let panel = sheet::panel(t, "share-sheet", || "share-sheet".into(), WIDTH)
            .a11y(gpui::A11y::labeled(gpui::Role::Dialog, title.to_owned()).modal())
            .child(head)
            .child(body)
            .child(foot);
        Some(
            sheet::backdrop(t, "share-scrim", 48.)
                .key_context(sheet::ALERT_CONTEXT)
                .track_focus(&self.book.alert_focus)
                .on_action(cx.listener(|this, _: &CloseDialog, window, cx| {
                    this.close_review_share(window, cx)
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseDownEvent, window, cx| {
                        this.close_review_share(window, cx)
                    }),
                )
                .child(panel)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
#[path = "share_tests.rs"]
mod tests;
