//! The pictures of the slides of the introduction (`design/quire/Introduction.dc.html`, and
//! slides 2 to 5 in `design/quire/IntroductionSlides.dc.html`):
//! crops of the screens of the app, drawn with the widgets of the app over sample data,
//! with a soft highlight of the accent on the control that the sentence names (`.pic-mark`
//! of `design/quire/quire.css`), not the focus ring, so that a reader does not take a
//! picture for a live control. A screen reader skips them: the sentence says what they
//! show.

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
};
use ryn_text::text;
use ryn_view::intro::Picture;

use crate::assets::{Icon, icon};
use crate::theme::{Theme, shadows};
use crate::ui::{self, Check, Kind, TextStyled, c};

/// The height of the picture area (`.pic`) and of the crop in it (`.shot`).
const MIDDLEMARCH: &str = "Middlemarch"; // Not UI text: a title of a book.
const STUDY: &str = "A study"; // Not UI text: a subtitle of a book.
const ELIOT: &str = "George Eliot"; // Not UI text: an author.
const PERSUASION: &str = "Persuasion"; // Not UI text: a title of a book.
const AUSTEN: &str = "Jane Austen"; // Not UI text: an author.
const PIRANESI: &str = "Piranesi"; // Not UI text: a title of a book.

const PIC_HEIGHT: f32 = 262.;
const SHOT_HEIGHT: f32 = 260.;
/// The soft shadow of the crop: `rgba(13,16,23,.3)`, light and dark.
const SHOT_SHADOW: crate::theme::Rgba = 0x0d10174d;

/// The picture area of a slide: the crop of `picture` on `well`, cut at the bottom.
pub fn picture(t: &Theme, picture: Picture) -> Div {
    let shot = match picture {
        Picture::Search => search(t),
        Picture::BookMenu => book_menu(t),
        Picture::ReaderText => reader_text(t),
        Picture::GoBack => go_back(t),
        Picture::SyncReview => sync_review(t),
        Picture::Start => start(t),
    };
    div()
        .a11y_hidden()
        .flex_none()
        .h(px(PIC_HEIGHT))
        // GPUI clips to a rectangle: the fill takes the corners of the sheet itself.
        .rounded_t(px(t.shape.sheet))
        .overflow_hidden()
        .flex()
        .justify_center()
        .pt(px(28.))
        .px(px(32.))
        .bg(c(t.colors.well))
        .border_b_1()
        .border_color(c(t.colors.line))
        .child(
            div()
                .w_full()
                .h(px(SHOT_HEIGHT))
                .overflow_hidden()
                .rounded_t(px(12.))
                .bg(c(t.colors.win))
                // GPUI draws the last shadow on top, CSS the first (`.shot`).
                .shadow(shadows(&[
                    crate::theme::Shadow::new(0., 12., 30., -14., SHOT_SHADOW),
                    crate::theme::Shadow::new(0., 0., 0., 1., t.colors.line),
                ]))
                .text_color(c(t.colors.ink))
                .face(t.text.body.family, 13.5, 400.)
                .child(shot),
        )
}

/// The width of the soft highlight round a control of a picture (`.pic-mark`).
const MARK_WIDTH: f32 = 5.;

/// The soft highlight round a control of a picture whose corners have `radius`: `sel`
/// (the accent, see through), 5 px wide, right against the edge of the control.
fn mark(t: &Theme, radius: f32) -> Div {
    div()
        .debug_selector(|| "intro-picture-mark".into())
        .absolute()
        .top(px(-MARK_WIDTH))
        .left(px(-MARK_WIDTH))
        .right(px(-MARK_WIDTH))
        .bottom(px(-MARK_WIDTH))
        .rounded(px(if radius > 0. { radius + MARK_WIDTH } else { 0. }))
        .border(px(MARK_WIDTH))
        .border_color(c(t.colors.sel))
}

/// A box with the soft highlight round `child`.
fn marked(t: &Theme, radius: f32, child: impl IntoElement) -> Div {
    div()
        .debug_selector(|| "intro-picture-marked".into())
        .relative()
        .flex_none()
        .child(child)
        .child(mark(t, radius))
}

/// A blank cover with its title and author, as the grid draws a book without a cover.
fn blank_cover(t: &Theme, width: f32, title: &str, author: &str) -> Div {
    div()
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(width * 1.5))
        .rounded(px(t.shape.cover))
        .shadow(shadows(t.shadow.cover))
        .bg(c(t.colors.cover_blank))
        .overflow_hidden()
        .child(ui::blank_cover_words(t, width, title, author))
}

fn search(t: &Theme) -> AnyElement {
    let field = ui::field(t, false)
        .w(px(300.))
        .text_color(c(t.colors.ink))
        .child(icon(Icon::Search, 14., c(t.colors.ink)))
        .child(MIDDLEMARCH);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(52.))
                .flex()
                .items_center()
                .px(px(20.))
                .gap(px(10.))
                .child(marked(t, 8., field)),
        )
        .child(
            div()
                .flex()
                .gap(px(24.))
                .px(px(20.))
                .pt(px(14.))
                .child(marked(
                    t,
                    t.shape.cover,
                    blank_cover(t, 120., MIDDLEMARCH, ELIOT),
                ))
                .child(blank_cover(t, 120., MIDDLEMARCH, STUDY))
                .child(blank_cover(t, 120., PERSUASION, AUSTEN)),
        )
        .into_any_element()
}

fn book_menu(t: &Theme) -> AnyElement {
    // The menu of the board is 230 px wide; a longer item widens it, so that each item
    // shows whole (`.menu.grows`): a font of another system can be wider ("தனிப்பட்ட
    // முறையில் படி" in Nirmala UI of Windows).
    let menu = ui::menu_list(t, "intro-book-menu")
        .min_w(px(230.))
        .child(
            ui::menu_item(t, "intro-send", text!("intro-picture-send"), false)
                .bg(c(t.colors.accent))
                .text_color(c(t.colors.on_accent)),
        )
        .child(ui::menu_item(
            t,
            "intro-private",
            text!("intro-picture-private"),
            false,
        ))
        .child(ui::menu_item(
            t,
            "intro-edit",
            text!("intro-picture-edit"),
            false,
        ));
    div()
        .flex()
        .gap(px(24.))
        .p(px(24.))
        .child(blank_cover(t, 110., MIDDLEMARCH, ELIOT))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(ui::h2(t, MIDDLEMARCH))
                .child(ui::sm(t).child(ELIOT))
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(
                            ui::button("intro-read", Kind::Primary)
                                .label(text!("intro-picture-read"))
                                .build(t),
                        )
                        // The page of a book draws "More actions" as the icon button
                        // "…", without a label (`Book.dc.html`).
                        .child(marked(
                            t,
                            8.,
                            ui::button("intro-more", Kind::Normal)
                                .icon(Icon::More)
                                .pressed(true)
                                .build(t),
                        )),
                )
                .child(menu),
        )
        .into_any_element()
}

fn reader_text(t: &Theme) -> AnyElement {
    let colors = &t.colors;
    let size = |text: &'static str, size: f32| {
        div()
            .size(px(32.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .border_1()
            .border_color(c(colors.ctrl_line))
            .bg(c(colors.ctrl))
            .font_family(crate::theme::ty::PROSE.family)
            .text_size(px(size))
            .child(text)
    };
    // The button "Aa" of the reader with its panel open, without the label "Text": the
    // reader shows the label only in a wide window (`reader::bars::LABELS_WIDTH`).
    let text_button = div()
        .size(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .bg(c(colors.hover))
        .child(
            div()
                .font_family(crate::theme::ty::PROSE.family)
                .text_size(px(15.))
                .text_color(c(colors.icon))
                .child(text!("reader-aa")),
        );
    let panel = div()
        .w(px(200.))
        .p(px(14.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .rounded(px(12.))
        .bg(c(colors.panel))
        .shadow(shadows(t.shadow.pop))
        .child(ui::sm(t).child(text!("intro-picture-size")))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(size("A", 13.))
                .child(
                    div()
                        .flex_1()
                        .text_center()
                        .child(text!("intro-picture-points")),
                )
                .child(marked(t, 8., size("A", 20.))),
        );
    let page = div()
        .w(px(270.))
        .p(px(20.))
        .font_family(crate::theme::ty::PROSE.family)
        .text_size(px(15.))
        .line_height(px(25.))
        .text_color(c(colors.reader_ink))
        .child(
            // Not UI text: the text of a sample book.
            "Some discouragement, some faintness of heart at the new real future which \
             replaces the imaginary, is not unusual.",
        );
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(48.))
                .flex()
                .items_center()
                .justify_end()
                .px(px(14.))
                .child(text_button),
        )
        .child(
            div()
                .relative()
                .flex()
                .child(page)
                .child(div().absolute().top(px(0.)).right(px(14.)).child(panel)),
        )
        .into_any_element()
}

fn go_back(t: &Theme) -> AnyElement {
    let colors = &t.colors;
    let back = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(32.))
        .pl(px(8.))
        .pr(px(12.))
        .rounded(px(8.))
        .font_weight(FontWeight(500.))
        .child(icon(Icon::ChevronLeft, 15., c(colors.ink)))
        .child(MIDDLEMARCH);
    let side = div()
        .w(px(200.))
        .h_full()
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .bg(c(colors.side))
        .border_r_1()
        .border_color(c(colors.line))
        .child(marked(
            t,
            8.,
            crate::window::sidebar::nav_item(
                t,
                "intro-library",
                Icon::Library,
                text!("intro-picture-library"),
                false,
            ),
        ))
        .child(crate::window::sidebar::nav_item(
            t,
            "intro-notebook",
            Icon::Notebook,
            text!("intro-picture-notebook"),
            false,
        ));
    div()
        .flex()
        .h_full()
        .child(side)
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(
                    div()
                        .h(px(48.))
                        .flex()
                        .items_center()
                        .px(px(14.))
                        .border_b_1()
                        .border_color(c(colors.line))
                        .child(marked(t, 8., back)),
                )
                .child(
                    div()
                        .p(px(20.))
                        .font_family(crate::theme::ty::PROSE.family)
                        .text_size(px(15.))
                        .line_height(px(25.))
                        .text_color(c(colors.reader_ink))
                        // Not UI text: the title of a chapter of a sample book.
                        .child("Chapter XX"),
                ),
        )
        .into_any_element()
}

fn sync_review(t: &Theme) -> AnyElement {
    let row = |title: &'static str, change: &'static str, on: bool, first: bool| {
        ui::list_row(t, first)
            .child(ui::check(t, if on { Check::On } else { Check::Off }))
            .child(
                ui::row_text()
                    .child(div().font_weight(FontWeight(500.)).child(title))
                    .child(ui::sm(t).child(change)),
            )
    };
    div()
        .p(px(20.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(ui::h3(t, text!("intro-picture-review")))
        .child(
            ui::list(t)
                .child(row(
                    MIDDLEMARCH,
                    text!("intro-picture-add-highlight"),
                    true,
                    true,
                ))
                .child(row(
                    PERSUASION,
                    text!("intro-picture-reading-place"),
                    true,
                    false,
                ))
                .child(row(
                    PIRANESI,
                    text!("intro-picture-update-progress"),
                    false,
                    false,
                )),
        )
        .into_any_element()
}

fn start(t: &Theme) -> AnyElement {
    let colors = &t.colors;
    let way = |glyph: Icon, title: &'static str, line: &'static str, lit: bool| {
        let (card_selector, line_selector) = if lit {
            // Not UI text: the selectors of the tests.
            ("intro-picture-way add", "intro-picture-way-line add")
        } else {
            // Not UI text: the selectors of the tests.
            ("intro-picture-way import", "intro-picture-way-line import")
        };
        let card = div()
            .debug_selector(move || card_selector.into())
            .flex()
            .items_center()
            .gap(px(16.))
            .px(px(18.))
            .py(px(14.))
            .rounded(px(14.))
            .border_1()
            .border_color(c(colors.line))
            .bg(c(colors.win))
            .child(
                div()
                    .size(px(40.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(10.))
                    .bg(c(if lit { colors.accent } else { colors.well }))
                    .child(icon(
                        glyph,
                        18.,
                        c(if lit { colors.on_accent } else { colors.ink_2 }),
                    )),
            )
            .child(
                // The text wraps inside the card (`.way .tx`: `min-width: 0`).
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().font_weight(FontWeight(600.)).child(title))
                    .child(
                        ui::sm(t)
                            .debug_selector(move || line_selector.into())
                            .child(line),
                    ),
            );
        div()
            .relative()
            .child(card)
            .when(lit, |d| d.child(mark(t, 14.)))
    };
    div()
        .p(px(24.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(ui::h1(t, text!("intro-picture-welcome")).mb(px(6.)))
        .child(way(
            Icon::Plus,
            text!("intro-picture-add-books"),
            text!("intro-picture-add-books-line"),
            true,
        ))
        .child(way(
            Icon::Import,
            text!("intro-picture-import"),
            text!("intro-picture-import-line"),
            false,
        ))
        .into_any_element()
}
