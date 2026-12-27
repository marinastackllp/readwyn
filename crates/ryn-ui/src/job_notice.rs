use gpui::{
    App, ClickEvent, Div, FontWeight, InteractiveElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use crate::assets::{Icon, icon};
use ryn_view::download_line::DownloadLine;

use crate::theme::Theme;
use crate::ui::{self, Kind, Size, TextStyled, c};

const METER_WIDTH: f32 = 520.0;

pub fn shell(t: &Theme, glyph: Icon) -> Div {
    let colors = &t.colors;
    shell_in(glyph, colors.accent_wash, colors.accent_ink)
}

pub fn warning_shell(t: &Theme, glyph: Icon) -> Div {
    let colors = &t.colors;
    shell_in(glyph, colors.warn_wash, colors.warn)
}

fn shell_in(glyph: Icon, fill: crate::theme::Rgba, ink: crate::theme::Rgba) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .px(px(14.))
        .py(px(12.))
        .rounded(px(12.))
        .bg(c(fill))
        .child(div().flex_none().mt(px(1.)).child(icon(glyph, 16., c(ink))))
}

pub fn text_column(gap: f32) -> Div {
    div().flex_1().min_w_0().flex().flex_col().gap(px(gap))
}

pub struct Running {
    pub glyph: Icon,
    pub headline: String,
    pub now: Option<String>,
    pub percent: f32,
    pub note: SharedString,
    pub stop: (&'static str, &'static str),
}

pub fn running(
    t: &Theme,
    job: Running,
    on_stop: Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
) -> Div {
    let bar = ui::meter(t, job.percent, 4., job.headline.clone());
    let (text, headline) = running_line(&job.headline, job.now.as_deref());
    let now = headline.end..text.len();
    let line = div().child(gpui::StyledText::new(text).with_highlights([
        (
            headline,
            gpui::HighlightStyle {
                font_weight: Some(FontWeight(600.)),
                ..Default::default()
            },
        ),
        (
            now,
            gpui::HighlightStyle {
                color: Some(c(t.colors.ink_2)),
                ..Default::default()
            },
        ),
    ]));
    let (stop_id, stop_label) = job.stop;
    shell(t, job.glyph)
        .child(
            text_column(8.)
                .child(line)
                .child(bar.max_w(px(METER_WIDTH)))
                .child(ui::sm(t).child(job.note)),
        )
        .when_some(on_stop, |d, on_stop| {
            d.child(
                ui::button(stop_id, Kind::Normal)
                    .size(Size::Small)
                    .label(stop_label)
                    .build(t)
                    .flex_none()
                    .on_click(on_stop),
            )
        })
}

/// The headline and the present book, and the place of the headline.
pub fn running_line(headline: &str, now: Option<&str>) -> (String, std::ops::Range<usize>) {
    use ryn_api::text_units::dots_after_words;
    let range = 0..dots_after_words(headline).len();
    match now {
        Some(now) => (dots_after_words(&format!("{headline} {now}")), range),
        None => (dots_after_words(headline), range),
    }
}

pub struct Found {
    pub glyph: Icon,
    pub headline: String,
    pub detail: String,
    pub review: (&'static str, &'static str),
    pub dismiss: &'static str,
}

pub fn found(
    t: &Theme,
    job: Found,
    on_review: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_dismiss: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let (review_id, review_label) = job.review;
    shell(t, job.glyph)
        .child(
            text_column(2.)
                .child(div().font_weight(FontWeight(600.)).child(job.headline))
                .child(ui::sm(t).child(job.detail)),
        )
        .child(
            ui::button(review_id, Kind::Primary)
                .size(Size::Small)
                .label(review_label)
                .build(t)
                .flex_none()
                .on_click(on_review),
        )
        .child(dismiss_button(t, job.dismiss, on_dismiss))
}

fn dismiss_button(
    t: &Theme,
    id: &'static str,
    on_dismiss: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui::Stateful<Div> {
    let (size, ink) = dismiss_icon(t);
    ui::button(id, Kind::Ghost)
        .size(Size::Small)
        .icon(Icon::Close)
        .icon_px(size)
        .icon_ink(ink)
        .tooltip(ryn_text::text!("ui-job-dismiss"))
        .build(t)
        .flex_none()
        .on_click(on_dismiss)
}

fn dismiss_icon(t: &Theme) -> (f32, crate::theme::Rgba) {
    (14., t.colors.accent_ink)
}

pub struct Ended {
    pub glyph: Icon,
    pub headline: String,
    pub detail: String,
    pub dismiss: &'static str,
}

pub fn ended(
    t: &Theme,
    job: Ended,
    on_dismiss: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    shell(t, job.glyph)
        .child(
            text_column(2.)
                .child(div().font_weight(FontWeight(600.)).child(job.headline))
                .child(ui::sm(t).child(job.detail)),
        )
        .child(dismiss_button(t, job.dismiss, on_dismiss))
}

pub fn download_line(
    t: &Theme,
    line: &DownloadLine,
    progress: impl FnOnce(f32, &str) -> Div,
) -> Div {
    match line {
        DownloadLine::Plain(text) => ui::sm(t).tnum().child(text.clone()),
        DownloadLine::Progress(share, text) => progress(share * 100., text),
        DownloadLine::Error(text) => ui::sm(t)
            .text_color(c(t.colors.negative))
            .child(text.clone()),
    }
}

pub fn progress_line(
    t: &Theme,
    bar_width: f32,
    percent: f32,
    name: impl Into<SharedString>,
    text: impl gpui::IntoElement,
) -> Div {
    progress_line_fitted(t, bar_width, percent, name, text, LabelWidths::default())
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LabelWidths {
    pub whole: f32,
    pub widest: f32,
}

impl LabelWidths {
    pub fn of(t: &Theme, window: &Window, text: &str) -> LabelWidths {
        LabelWidths {
            whole: ui::tabular_width(window, text, t.text.body.family, 12.5, 400.).ceil(),
            widest: widest_word(t, window, text),
        }
    }
}

pub fn progress_line_fitted(
    t: &Theme,
    bar_width: f32,
    percent: f32,
    name: impl Into<SharedString>,
    text: impl gpui::IntoElement,
    label: LabelWidths,
) -> Div {
    ui::sm(t)
        .tnum()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .debug_selector(|| "progress-line-bar".into())
                .w(px(bar_width))
                .when(label.whole > 0., |d| d.flex_shrink().min_w_0())
                .when(label.whole <= 0., |d| d.flex_none())
                .child(ui::meter(t, percent, 4., name)),
        )
        // Text alone in a flex row keeps the width of one line and runs past its column.
        .child(
            div()
                .debug_selector(|| "progress-line-label".into())
                .flex_basis(px(label.whole))
                .flex_grow()
                .flex_shrink()
                .when(label.widest > 0., |d| d.min_w(px(label.widest)))
                .when(label.widest <= 0., |d| d.min_w_0())
                .child(text),
        )
}

pub fn progress_line_measured(
    t: &Theme,
    window: &Window,
    bar_width: f32,
    percent: f32,
    name: impl Into<SharedString>,
    text: &str,
) -> Div {
    progress_line_fitted(
        t,
        bar_width,
        percent,
        name,
        div().flex_1().min_w_0().child(text.to_owned()),
        LabelWidths::of(t, window, text),
    )
}

pub fn widest_word(t: &Theme, window: &Window, text: &str) -> f32 {
    ui::widest_word_width(window, text, t.text.body.family, 12.5, 400.).ceil()
}

#[cfg(test)]
#[path = "job_notice_tests.rs"]
mod tests;
