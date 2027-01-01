use std::path::PathBuf;

use gpui::{AnyElement, Corner, ElementId, PathPromptOptions, Stateful, anchored, deferred};
use ryn_api::{ReaderStyle, TextSpacing};
use ryn_view::reader::text::{
    customize_summary, layout_summary, reset_label, size_text, spacing_summary, stepped_size,
};

use super::*;
use crate::fit::fit_text;
use crate::ui::{Kind, Size};

pub const TEXT_PANEL_WIDTH: f32 = 360.0;
const PAD: f32 = 14.0;
const TILE_GAP: f32 = 6.0;
const STYLE_NAME_PAD: f32 = 4.0;
const TILE_NAME_LEAST: f32 = 10.0;
/// The height of all but the font tiles: the header, the three rows, the help line, and the top of
/// the panel.
const CUSTOMIZE_CHROME: f32 = 300.0;

pub const CHOICES: usize = 8;
const PAGE_CHOICE: usize = 0;
const VIEW_CHOICE: usize = 1;
const MARGINS_CHOICE: usize = 2;
const LINE_CHOICE: usize = 3;
const LETTERS_CHOICE: usize = 4;
const WORDS_CHOICE: usize = 5;
const STYLE_CHOICE: usize = 6;
const FONT_CHOICE: usize = 7;

const LABEL_COLUMN: f32 = 88.0;
const LABEL_GAP: f32 = 10.0;
const CONTROL_WIDTH: f32 = TEXT_PANEL_WIDTH - 2.0 * PAD - LABEL_COLUMN - LABEL_GAP;
const SEG_ITEM_PAD: f32 = 11.0;
const SEG_EDGE: f32 = 2.0;
const SEG_GAP: f32 = 2.0;

fn seg_fits<T>(t: &Theme, window: &Window, values: &[(T, &str)]) -> bool {
    let count = values.len().max(1) as f32;
    let item = (CONTROL_WIDTH - 2.0 * SEG_EDGE - (count - 1.0) * SEG_GAP) / count;
    values.iter().all(|(_, label)| {
        ui::text_width(window, label, t.text.body.family, 13.5, 600.) + 2.0 * SEG_ITEM_PAD <= item
    })
}

fn head_fits(t: &Theme, window: &Window, title: &str, back: &str, reset: &str) -> bool {
    let label = |text: &str| ui::text_width(window, text, t.text.body.family, 12.5, 500.);
    let title = ui::text_width(window, title, t.text.body.family, 13.5, 600.);
    let back = label(back) + 4.0 + 13.0 + 6.0 + 10.0;
    let reset = label(reset) + 2.0 * 10.0;
    let half = (TEXT_PANEL_WIDTH - 2.0 * PAD) / 2.0;
    title / 2.0 + back.max(reset) + HEAD_GAP <= half
}

const HEAD_GAP: f32 = 6.0;

fn stepped(at: Option<usize>, step: isize, count: usize) -> usize {
    let count = count.max(1) as isize;
    let from = match at {
        Some(at) => at as isize,
        None if step > 0 => -1,
        None => 0,
    };
    (from + step).rem_euclid(count) as usize
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFocus {
    Back,
    Customize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextRow {
    Font,
    Spacing,
    Layout,
}

impl TextRow {
    fn label(self) -> &'static str {
        match self {
            TextRow::Font => text!("reader-text-font"),
            TextRow::Spacing => text!("reader-text-spacing"),
            TextRow::Layout => text!("reader-text-layout"),
        }
    }
}

impl ReaderView {
    /// Settings and the first-run sheet store all the reader settings at each change, so they need
    /// each change of the reader.
    fn change_settings(
        &mut self,
        change: impl FnOnce(&mut ReaderSettings),
        cx: &mut Context<Self>,
    ) {
        let mut settings = self.model.doc.settings;
        change(&mut settings);
        self.set_settings(settings, cx);
        crate::shared::publish(crate::shared::Change::Reader(settings), cx);
    }

    pub fn open_customize(&mut self, row: Option<TextRow>, cx: &mut Context<Self>) {
        self.panels.customize = true;
        self.panels.text_row = row;
        self.panels.focus_text = Some(TextFocus::Back);
        cx.notify();
    }

    pub fn close_customize(&mut self, cx: &mut Context<Self>) {
        self.reset_text_panel();
        self.panels.focus_text = Some(TextFocus::Customize);
        cx.notify();
    }

    pub(super) fn reset_text_panel(&mut self) {
        self.panels.customize = false;
        self.panels.text_row = None;
        self.panels.turn_menu = false;
        self.model.doc.clear_font_error();
    }

    fn pick_font_files(&mut self, cx: &mut Context<Self>) {
        self.model.doc.clear_font_error();
        cx.notify();
        crate::start_folder::in_start_folder(
            crate::start_folder::Chooser::Fonts,
            self.panels.fonts_folder.as_deref(),
            cx,
            |_, folder, cx| Self::choose_font_files(folder, cx),
        );
    }

    fn choose_font_files(folder: PathBuf, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(text!("reader-text-add-font-prompt").into()),
            directory: Some(folder),
        });
        crate::chooser_answer::when_answered(paths, cx, |view, files, cx| match files {
            Ok(files) => {
                view.panels.fonts_folder = crate::start_folder::folder_of(&files);
                view.add_font_files(files, cx)
            }
            Err(message) => {
                view.model.doc.show_font_error(message.to_owned());
                view.model.say(message);
                cx.notify();
            }
        });
    }

    pub fn add_font_files(&mut self, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.model.doc.clear_font_error();
        let store = open_stores(cx).begin_change(Touched::fonts(), move |backend| {
            ryn_view::reader::text::add_font_files(backend, files)
        });
        self.store_past_close(
            cx,
            store,
            |view, added, cx| {
                let families = crate::fonts::system_families(cx);
                let applied = view
                    .model
                    .doc
                    .apply_add_font_files(added, families, |font| {
                        crate::fonts::load_added(vec![font], cx)
                    });
                if view.panels.text_row != Some(TextRow::Font)
                    && let Some(why) = view.model.doc.font_error.take()
                {
                    view.model.doc.notices.show(source::Notice::failure(why));
                }
                for (id, new_files) in applied.forget {
                    view.forget_font(id, new_files, cx);
                }
                if let Some(font) = applied.chosen.map(crate::fonts::place_of) {
                    view.change_settings(|s| s.font = font, cx);
                }
                cx.notify();
            },
            |added| {
                let why = ryn_view::reader::text::add_failure(&added)?;
                Some(Change::SettingNotStored(why))
            },
        );
    }

    fn forget_font(&mut self, id: u64, new_files: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.store(
            already_said,
            cx,
            Touched::fonts(),
            move |backend| ryn_view::reader::text::forget_font(backend, id, &new_files),
            |_, (), _| {},
        );
    }

    fn remove_font(&mut self, id: u64, cx: &mut Context<Self>) {
        self.model.doc.clear_font_error();
        self.store(
            already_said,
            cx,
            Touched::fonts(),
            move |backend| ryn_view::reader::text::remove_font(backend, id),
            move |view, (), cx| {
                let place = crate::fonts::place_of(ReaderFont::Added(id));
                crate::fonts::hide_added(id);
                if let Some(font) = view.model.doc.font_after_removal(id, place) {
                    view.change_settings(|s| s.font = font, cx);
                }
            },
        );
    }

    fn text_row(&self, label: &'static str, control: impl IntoElement) -> Div {
        let t = self.theme;
        div()
            .flex()
            .items_center()
            .gap(px(LABEL_GAP))
            .child(
                div()
                    .debug_selector(move || format!("reader-label {label}"))
                    // The control says the label as its name. As a node of its own, Orca read it
                    // with the dialog.
                    .a11y_hidden()
                    .w(px(LABEL_COLUMN))
                    .flex_none()
                    .text_size(px(12.5))
                    .line_height(px(17.))
                    .text_color(color(t.colors.ink_2))
                    .child(label),
            )
            .child(div().flex_1().min_w_0().child(control))
    }

    fn seg_row(&self, label: &'static str, fits: bool, control: impl IntoElement) -> Div {
        if fits {
            return self.text_row(label, control);
        }
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .debug_selector(move || format!("reader-label {label}"))
                    .a11y_hidden()
                    .text_size(px(12.5))
                    .line_height(px(17.))
                    .text_color(color(self.theme.colors.ink_2))
                    .child(label),
            )
            .child(control)
    }

    /// A radio group, not tabs: with tabs, Orca moved its focus to the chosen tab when the row
    /// opened.
    #[allow(clippy::too_many_arguments)]
    fn text_seg<T: Copy + PartialEq + 'static>(
        &self,
        name: &'static str,
        label: &'static str,
        focus: usize,
        values: &[(T, &'static str)],
        current: T,
        set: fn(&mut ReaderSettings, T),
        even: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let order: Vec<T> = values.iter().map(|(value, _)| *value).collect();
        let count = order.len();
        let at = order.iter().position(|v| *v == current).unwrap_or(0);
        let mut seg = ui::seg_choice(t, label).w_full().on_key_down(cx.listener(
            move |view, event: &gpui::KeyDownEvent, _, cx| {
                let Some(next) = ui::choice_move(event, at, order.len()) else {
                    return;
                };
                let value = order[next];
                view.change_settings(|s| set(s, value), cx);
                cx.stop_propagation();
            },
        ));
        for (n, (value, text)) in values.iter().copied().enumerate() {
            let on = value == current;
            seg = seg.child(
                ui::seg_option(t, (name, n), text, on, n, count)
                    .a11y(
                        gpui::A11y::labeled(gpui::Role::RadioButton, text)
                            .toggled(on)
                            .position(n + 1, count)
                            .description(choice_place(n, count)),
                    )
                    .when(on, |d| d.track_focus(&self.panels.text_focus[focus]))
                    .debug_selector(move || format!("reader-choice {name} {n}"))
                    .when(even, |d| d.flex_1().min_w_0())
                    .when(!even, |d| {
                        d.flex_auto()
                            .min_w_0()
                            .h_auto()
                            .min_h(px(28.))
                            .py(px(4.))
                            .whitespace_normal()
                            .text_center()
                    })
                    .justify_center()
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.change_settings(|s| set(s, value), cx)
                    })),
            );
        }
        seg
    }

    fn aa_tile(
        &self,
        id: ElementId,
        family: Option<&'static str>,
        height: f32,
        aa_height: f32,
        on: bool,
    ) -> Stateful<Div> {
        let t = self.theme;
        let (edge, fill, ink) = if on {
            (t.colors.accent, t.colors.accent_wash, t.colors.accent_ink)
        } else {
            (t.colors.ctrl_line, t.colors.ctrl, t.colors.ink_2)
        };
        let hover = t.colors.ink_2;
        div()
            .id(id)
            .relative()
            .min_h(px(height))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .rounded(px(9.))
            .border_1()
            .border_color(color(edge))
            .bg(color(fill))
            .cursor_pointer()
            .text_size(px(11.5))
            .text_color(color(ink))
            .when(on, |d| {
                d.shadow(theme::shadows(&[theme::Shadow::new(
                    0.,
                    0.,
                    0.,
                    1.,
                    t.colors.accent,
                )]))
            })
            .when(!on, |d| d.hover(move |s| s.border_color(color(hover))))
            .children(family.map(|family| {
                div()
                    .a11y_hidden()
                    .font_family(family)
                    .text_size(px(18.))
                    .line_height(px(aa_height))
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(color(t.colors.ink))
                    .child(text!("reader-aa"))
            }))
    }

    fn font_tile(
        &self,
        index: usize,
        font: ReaderFont,
        width: f32,
        fonts: &[ReaderFont],
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let now = crate::fonts::place_of(self.model.doc.settings.font);
        let on = now == font;
        let chosen = fonts.iter().position(|f| *f == now);
        let holder = on || (chosen.is_none() && index == 0);
        let count = fonts.len();
        let order = fonts.to_vec();
        let remove = crate::fonts::added_id(font).map(|id| {
            div()
                .id(("font-remove", id))
                .debug_selector(move || format!("reader-font-remove {index}"))
                .absolute()
                .top(px(3.))
                .right(px(3.))
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(5.))
                .cursor_pointer()
                .hover({
                    let hover = t.colors.hover;
                    move |s| s.bg(color(hover))
                })
                .child(icon(Icon::Close, 10., color(t.colors.icon)))
                .tooltip(|_, cx| {
                    cx.new(|_| ui::Tooltip(text!("reader-text-remove-font").into()))
                        .into()
                })
                .on_click(cx.listener(move |view, event, _, cx| {
                    cx.stop_propagation();
                    if !ui::repeats(event) {
                        view.remove_font(id, cx)
                    }
                }))
        });
        let present = crate::fonts::on_this_computer(font, cx);
        let missing = (!present).then(|| {
            div()
                .debug_selector(move || format!("reader-font-missing {index}"))
                .a11y_hidden()
                .max_w_full()
                .px(px(6.))
                .mb(px(2.))
                .text_size(px(10.5))
                .line_height(px(12.))
                .text_center()
                .text_color(color(t.colors.ink_2))
                .child(text!("reader-text-font-missing"))
        });
        let description = if present {
            font_description(index, count, font)
        } else {
            format!(
                "{}, {}",
                text!("reader-text-font-missing"),
                font_description(index, count, font)
            )
        };
        let tile = self
            .aa_tile(
                ("font", index).into(),
                present.then(|| crate::fonts::family_of(font)),
                52.,
                22.,
                on,
            )
            .debug_selector(move || format!("reader-choice Font {index}"))
            .a11y(
                gpui::A11y::labeled(gpui::Role::RadioButton, crate::fonts::label_of(font))
                    .toggled(on)
                    .position(index + 1, count)
                    .description(description),
            )
            .w(px(width))
            .py(px(4.))
            .line_height(px(16.))
            .children(missing)
            .child(
                div()
                    .a11y_hidden()
                    .max_w_full()
                    .min_w_0()
                    .px(px(6.))
                    .child(fit_text(crate::fonts::label_of(font), 1)),
            )
            .children(remove)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.model.doc.clear_font_error();
                view.change_settings(|s| s.font = font, cx)
            }))
            .on_key_down(cx.listener(move |view, event: &gpui::KeyDownEvent, _, cx| {
                let Some(step) = ui::choice_step(event) else {
                    return;
                };
                let Some(next) = order.get(stepped(chosen, step, order.len())).copied() else {
                    return;
                };
                view.model.doc.clear_font_error();
                view.change_settings(|s| s.font = next, cx);
                cx.stop_propagation();
            }));
        ui::roving(tile, holder, &self.panels.text_focus[FONT_CHOICE])
    }

    fn add_font_tile(&self, width: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let hover = t.colors.ink_2;
        let words = text!("reader-text-add-font");
        let room = width - 2.0 - 12.0;
        div()
            .id("font-add")
            .debug_selector(|| "reader-font-add".into())
            .w(px(width))
            .min_h(px(52.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .rounded(px(9.))
            .border_1()
            .border_dashed()
            .border_color(color(t.colors.ctrl_line))
            .cursor_pointer()
            .hover(move |s| s.border_color(color(hover)))
            .text_size(px(11.5))
            .line_height(px(16.))
            .text_color(color(t.colors.ink_2))
            .child(div().h(px(22.)).flex().items_center().child(icon(
                Icon::Plus,
                13.,
                color(t.colors.icon),
            )))
            .child(
                div()
                    .debug_selector(|| "reader-font-add-name".into())
                    .max_w(px(room))
                    .child(
                        fit_text(words, usize::MAX)
                            .shrinks_long_words(TILE_NAME_LEAST)
                            .centres_lines(),
                    ),
            )
            .on_click(cx.listener(|view, _, _, cx| view.pick_font_files(cx)))
    }

    fn size_stepper(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let size = self.screen_font_size();
        let ctrl = t.colors.ctrl;
        let hover = t.colors.hover;
        // The panel opens with the focus on its first control only if that control has a focus
        // handle of the app (`Window::settle_traps`).
        let first = self.panels.size_focus.clone();
        let step = |id: &'static str, glyph: f32, smaller: bool, tip: &'static str| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .when(smaller, |d| d.track_focus(&first))
                .flex_none()
                .w(px(72.))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(color(ctrl))
                .cursor_pointer()
                .hover(move |s| s.bg(color(hover)))
                .font_family(crate::theme::ty::PROSE.family)
                .text_size(px(glyph))
                .text_color(color(t.colors.ink))
                .a11y(gpui::A11y::labeled(gpui::Role::Button, tip))
                .child("A")
                .tooltip(move |_, cx| cx.new(|_| ui::Tooltip(tip.into())).into())
                .on_click(cx.listener(move |view, _, _, cx| {
                    let size = stepped_size(view.screen_font_size(), smaller);
                    let zoom = view.model.doc.zoom;
                    view.change_settings(
                        |s| s.font_size = ReaderSettings::chosen_size_at(size, zoom),
                        cx,
                    )
                }))
        };
        div()
            .h(px(40.))
            .flex()
            .items_center()
            .rounded(px(9.))
            .border_1()
            .border_color(color(t.colors.ctrl_line))
            .overflow_hidden()
            .child(step("size-down", 13., true, text!("reader-text-smaller")))
            .child(
                div()
                    .debug_selector(|| "reader-size".into())
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_l_1()
                    .border_r_1()
                    .border_color(color(t.colors.line))
                    .bg(color(ctrl))
                    .text_size(px(13.))
                    .text_color(color(t.colors.ink_2))
                    .tnum()
                    .child(size_text(size)),
            )
            .child(step("size-up", 20., false, text!("reader-text-larger")))
    }

    fn group_label(&self, label: &'static str) -> Div {
        div()
            .debug_selector(move || format!("reader-label {label}"))
            .mb(px(8.))
            .text_size(px(12.5))
            .line_height(px(17.))
            .text_color(color(self.theme.colors.ink_2))
            .child(label)
    }

    fn page_tile(&self, n: usize, page: PageTheme, cx: &mut Context<Self>) -> Stateful<Div> {
        const RADIUS: f32 = 9.;
        let t = self.theme;
        let on = crate::a11y::page_colour(&self.model.doc.settings, cx) == page;
        let pick = Some(page);
        let (light, dark) = (Theme::of(false, t.accent), Theme::of(true, t.accent));
        let sepia = Theme::sepia(t.accent);
        let (paper, ink) = match page {
            PageTheme::App | PageTheme::Light => {
                (light.colors.reader_page, light.colors.reader_ink)
            }
            PageTheme::Sepia => (sepia.colors.reader_page, sepia.colors.reader_ink),
            PageTheme::Dark => (dark.colors.win, dark.colors.ink),
            PageTheme::HighContrast => {
                let hc = Theme::high_contrast(t.dark, t.accent);
                (hc.colors.reader_page, hc.colors.reader_ink)
            }
        };
        let high_contrast = page == PageTheme::HighContrast;
        let mut sample = div()
            .relative()
            .w_full()
            .h(px(44.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS))
            .when(page != PageTheme::App, |d| d.bg(color(paper)))
            .when(!on, |d| {
                d.shadow(theme::shadows(&[theme::Shadow::new(
                    0.,
                    0.,
                    0.,
                    1.,
                    t.colors.ctrl_line,
                )]))
            })
            .when(high_contrast, |d| d.border_2().border_color(color(ink)))
            .font_family(crate::theme::ty::PROSE.family)
            .text_size(px(17.))
            .font_weight(if high_contrast {
                gpui::FontWeight::SEMIBOLD
            } else {
                gpui::FontWeight::NORMAL
            })
            .text_color(color(ink));
        sample = if page == PageTheme::App {
            let (light_letter, dark_letter) = app_sample_halves(text!("reader-aa"));
            // Two halves on no fill: a fill under the dark half would show at its corners.
            sample
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left_0()
                        .w(gpui::relative(0.5))
                        .rounded_l(px(RADIUS))
                        .bg(color(paper)),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(gpui::relative(0.5))
                        .rounded_r(px(RADIUS))
                        .bg(color(dark.colors.win)),
                )
                .child(div().relative().mr(px(1.)).child(light_letter))
                .child(
                    div()
                        .relative()
                        .ml(px(1.))
                        .text_color(color(dark.colors.ink))
                        .child(dark_letter),
                )
        } else {
            sample.child(text!("reader-aa"))
        };
        let sample = div()
            .debug_selector(move || format!("reader-page-sample {n}"))
            .relative()
            .w_full()
            .child(sample)
            .when(on, |d| {
                d.child(ui::gap_rings(RADIUS, t.colors.panel, t.colors.accent))
            });
        let tile =
            div()
                .id(("page", n))
                .a11y(
                    gpui::A11y::labeled(gpui::Role::RadioButton, page.label())
                        .toggled(on)
                        .position(n + 1, PageTheme::ALL.len())
                        .description(page_description(n, page)),
                )
                .debug_selector(move || format!("reader-choice Page {n}"))
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(5.))
                .cursor_pointer()
                .text_size(px(11.5))
                .line_height(px(15.))
                .text_color(color(if on {
                    t.colors.accent_ink
                } else {
                    t.colors.ink_2
                }))
                .when(on, |d| d.font_weight(gpui::FontWeight(600.)))
                .child(sample.a11y_hidden())
                .child(
                    div()
                        .debug_selector(move || format!("reader-page-name {n}"))
                        .a11y_hidden()
                        .max_w_full()
                        .child(
                            fit_text(page.label(), usize::MAX)
                                .shrinks_long_words(TILE_NAME_LEAST)
                                .centres_lines(),
                        ),
                )
                .when(page == PageTheme::App, |d| {
                    d.tooltip(|_, cx| {
                        cx.new(|_| ui::Tooltip(text!("reader-text-page-app-tip").into()))
                            .into()
                    })
                })
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.change_settings(|s| s.page_theme = pick, cx)
                }));
        ui::roving(tile, on, &self.panels.text_focus[PAGE_CHOICE])
    }

    fn style_tile(&self, n: usize, style: ReaderStyle, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self.model.doc.settings.selected_style();
        let on = selected == Some(style);
        let tile = self
            .aa_tile(
                ("style", n).into(),
                Some(crate::fonts::family_of(style.look().font)),
                58.,
                24.,
                on,
            )
            .debug_selector(move || format!("reader-choice Style {n}"))
            .a11y(
                gpui::A11y::labeled(gpui::Role::RadioButton, style.label())
                    .toggled(on)
                    .position(n + 1, ReaderStyle::ALL.len())
                    .description(choice_place(n, ReaderStyle::ALL.len())),
            )
            .flex_1()
            .min_w_0()
            .line_height(px(15.))
            .child(
                div()
                    .debug_selector(move || format!("reader-style-name {n}"))
                    .a11y_hidden()
                    .max_w_full()
                    .px(px(STYLE_NAME_PAD))
                    .child(
                        crate::fit::fit_text(style.label(), usize::MAX)
                            .shrinks_long_words(TILE_NAME_LEAST)
                            .centres_lines(),
                    ),
            )
            .on_click(cx.listener(move |view, _, _, cx| {
                view.change_settings(|s| s.choose_style(style), cx)
            }));
        ui::roving(
            tile,
            on || (selected.is_none() && n == 0),
            &self.panels.text_focus[STYLE_CHOICE],
        )
    }

    fn turn_select(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let current = self.model.doc.settings.page_turn;
        let hover = t.colors.ink_2;
        let off = self.scrolls();
        let select = div()
            .id("reader-turn")
            .debug_selector(|| "reader-turn".into())
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    text!("reader-text-turn-spoken", turn = current.label()),
                )
                .expanded(self.panels.turn_menu)
                .disabled(off),
            )
            .w_full()
            .h(px(32.))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(color(if self.panels.turn_menu {
                t.colors.accent
            } else {
                t.colors.ctrl_line
            }))
            .bg(color(t.colors.ctrl))
            .child(div().flex_1().child(current.label()))
            .child(icon(Icon::Caret, 12., color(t.colors.icon)))
            .when(!off, |select| {
                select
                    .cursor_pointer()
                    .hover(move |s| s.border_color(color(hover)))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.panels.turn_menu = !view.panels.turn_menu;
                        cx.notify();
                    }))
            });
        let menu = self.panels.turn_menu.then(|| {
            let mut menu = ui::menu(t, "reader-turn-menu")
                .a11y(gpui::A11y::labeled(
                    gpui::Role::Menu,
                    text!("reader-text-page-turn"),
                ))
                .debug_selector(|| "reader-turn-menu".into())
                .w(px(CONTROL_WIDTH));
            for page_turn in PageTurn::ALL {
                menu = menu.child(
                    ui::menu_item(
                        t,
                        ("turn", page_turn as usize),
                        page_turn.label(),
                        page_turn == current,
                    )
                    .debug_selector(move || {
                        format!("reader-choice Page turn {}", page_turn as usize)
                    })
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.panels.turn_menu = false;
                        view.change_settings(|s| s.page_turn = page_turn, cx)
                    })),
                );
            }
            div().absolute().top(px(36.)).left_0().size_0().child(
                deferred(
                    anchored()
                        .anchor(Corner::TopLeft)
                        .snap_to_window_with_margin(px(8.))
                        .child(menu),
                )
                .with_priority(1),
            )
        });
        div().relative().child(select).children(menu)
    }

    fn first_level(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let current = crate::a11y::page_colour(&self.model.doc.settings, cx);
        let mut pages = div()
            .a11y(gpui::A11y::labeled(
                gpui::Role::RadioGroup,
                text!("reader-text-page-colour"),
            ))
            .on_key_down(cx.listener(move |view, event: &gpui::KeyDownEvent, _, cx| {
                let all = PageTheme::ALL;
                let at = all.iter().position(|p| *p == current).unwrap_or(0);
                let Some(next) = ui::choice_move(event, at, all.len()) else {
                    return;
                };
                view.change_settings(|s| s.page_theme = Some(all[next]), cx);
                cx.stop_propagation();
            }))
            .flex()
            .gap(px(TILE_GAP));
        for (n, page) in PageTheme::ALL.into_iter().enumerate() {
            pages = pages.child(self.page_tile(n, page, cx));
        }
        let chosen_style = self.model.doc.settings.selected_style();
        let mut styles = div()
            .a11y(gpui::A11y::labeled(
                gpui::Role::RadioGroup,
                text!("reader-text-style"),
            ))
            .on_key_down(cx.listener(move |view, event: &gpui::KeyDownEvent, _, cx| {
                let Some(step) = ui::choice_step(event) else {
                    return;
                };
                let all = ReaderStyle::ALL;
                let at = chosen_style.and_then(|s| all.iter().position(|a| *a == s));
                let next = all[stepped(at, step, all.len())];
                view.change_settings(|s| s.choose_style(next), cx);
                cx.stop_propagation();
            }))
            .flex()
            .gap(px(TILE_GAP));
        for (n, style) in ReaderStyle::ALL.into_iter().enumerate() {
            styles = styles.child(self.style_tile(n, style, cx));
        }
        let font = crate::fonts::label_of(self.model.doc.settings.font);
        let summary = customize_summary(font, &self.model.doc.settings);
        let customize = div()
            .id("reader-customize")
            .debug_selector(|| "reader-customize".into())
            .track_focus(&self.panels.customize_focus)
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    text!(
                        "reader-text-customize-spoken",
                        font = font,
                        view = layout_summary(&self.model.doc.settings)
                    ),
                )
                .description(text!("reader-text-customize-tip")),
            )
            .flex()
            .items_center()
            .gap(px(8.))
            .mt(px(-2.))
            .mb(px(-4.))
            .mx(px(-6.))
            .py(px(8.))
            .px(px(6.))
            .border_t_1()
            .border_color(color(t.colors.line))
            .cursor_pointer()
            .child(
                div()
                    .a11y_hidden()
                    .child(text!("reader-text-customize-row")),
            )
            .child(
                self.summary(summary)
                    .a11y_hidden()
                    .debug_selector(|| "reader-customize-summary".into()),
            )
            .child(icon(Icon::ChevronRight, 12., color(t.colors.icon)))
            .on_click(cx.listener(|view, _, _, cx| view.open_customize(Some(TextRow::Font), cx)));
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(self.size_stepper(cx))
            .child(
                div()
                    .child(self.group_label(text!("reader-text-page")).a11y_hidden())
                    .child(pages),
            )
            .child(
                div()
                    .child(self.group_label(text!("reader-text-style")).a11y_hidden())
                    .child(styles),
            )
            .child(customize)
    }

    fn summary(&self, text: String) -> Div {
        ui::sm(self.theme)
            .flex_1()
            .min_w_0()
            .flex()
            .justify_end()
            .child(fit_text(text, 1))
    }

    fn row_head(&self, row: TextRow, summary: String, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let open = self.panels.text_row == Some(row);
        div()
            .id(row.label())
            .debug_selector(move || format!("reader-row {}", row.label()))
            .a11y(
                gpui::A11y::labeled(
                    gpui::Role::Button,
                    text!(
                        "reader-text-row-spoken",
                        row = row.label(),
                        summary = summary.as_str()
                    ),
                )
                .expanded(open),
            )
            .h(px(40.))
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .font_weight(gpui::FontWeight(500.))
            .child(row.label())
            .child(
                self.summary(summary)
                    .debug_selector(move || format!("reader-summary {}", row.label()))
                    .font_weight(gpui::FontWeight::NORMAL),
            )
            .child(icon(
                if open { Icon::CaretUp } else { Icon::Caret },
                12.,
                color(t.colors.icon),
            ))
            .on_click(cx.listener(move |view, _, _, cx| {
                view.panels.turn_menu = false;
                view.panels.text_row = (view.panels.text_row != Some(row)).then_some(row);
                cx.notify();
            }))
    }

    fn font_rows(&self, room: f32, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let tile = ((TEXT_PANEL_WIDTH - 2.0 * PAD - 2.0 * TILE_GAP) / 3.0).floor();
        let mut tiles = div()
            .id("reader-fonts")
            .a11y(gpui::A11y::labeled(
                gpui::Role::RadioGroup,
                text!("reader-text-font"),
            ))
            .flex()
            .flex_wrap()
            .gap(px(TILE_GAP))
            .max_h(px(room))
            .overflow_y_scroll();
        let fonts: Vec<ReaderFont> = ReaderFont::ALL
            .into_iter()
            .chain(crate::fonts::added())
            .collect();
        for (n, font) in fonts.iter().copied().enumerate() {
            tiles = tiles.child(self.font_tile(n, font, tile, &fonts, cx));
        }
        let line = div()
            .debug_selector(|| "reader-font-help".into())
            .text_size(px(11.5))
            .line_height(px(16.));
        let line = match &self.model.doc.font_error {
            Some(message) => line
                .text_color(color(t.colors.negative))
                .child(message.clone()),
            // Hidden: Orca reads a loose text as the description of the dialog when the level
            // opens. The fonts say the note ([`font_description`]).
            None => line
                .a11y_hidden()
                .text_color(color(t.colors.ink_2))
                .child(text!("reader-text-fonts-note")),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(tiles.child(self.add_font_tile(tile, cx)))
            .child(line)
    }

    fn spacing_rows(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let settings = self.model.doc.settings;
        let lines: Vec<_> = ryn_api::LineSpacing::ALL
            .into_iter()
            .map(|v| (v, v.label()))
            .collect();
        let spacing: Vec<_> = TextSpacing::ALL
            .into_iter()
            .map(|v| (v, v.label()))
            .collect();
        let lines_fit = seg_fits(self.theme, window, &lines);
        let spacing_fits = seg_fits(self.theme, window, &spacing);
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(self.seg_row(
                text!("reader-text-line"),
                lines_fit,
                self.text_seg(
                    "Line", // Not UI text: the id of the control.
                    text!("reader-text-line-spoken"),
                    LINE_CHOICE,
                    &lines,
                    settings.line_spacing,
                    |s, v| s.line_spacing = v,
                    lines_fit,
                    cx,
                ),
            ))
            .child(self.seg_row(
                text!("reader-text-letters"),
                spacing_fits,
                self.text_seg(
                    "Letters", // Not UI text: the id of the control.
                    text!("reader-text-letters-spoken"),
                    LETTERS_CHOICE,
                    &spacing,
                    settings.letter_spacing,
                    |s, v| s.letter_spacing = v,
                    spacing_fits,
                    cx,
                ),
            ))
            .child(self.seg_row(
                text!("reader-text-words"),
                spacing_fits,
                self.text_seg(
                    "Words", // Not UI text: the id of the control.
                    text!("reader-text-words-spoken"),
                    WORDS_CHOICE,
                    &spacing,
                    settings.word_spacing,
                    |s, v| s.word_spacing = v,
                    spacing_fits,
                    cx,
                ),
            ))
    }

    fn layout_rows(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let fades = turn::less_motion_fades(
            crate::a11y::less_motion(cx),
            self.model.doc.settings.page_turn,
        );
        let views: Vec<_> = ReadingView::ALL
            .into_iter()
            .map(|v| (v, v.label()))
            .collect();
        let margins: Vec<_> = ReaderMargins::ALL
            .into_iter()
            .map(|v| (v, v.label()))
            .collect();
        let views_fit = seg_fits(self.theme, window, &views);
        let margins_fit = seg_fits(self.theme, window, &margins);
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(self.seg_row(
                text!("reader-text-view"),
                views_fit,
                self.text_seg(
                    "View", // Not UI text: the id of the control.
                    text!("reader-text-view"),
                    VIEW_CHOICE,
                    &views,
                    self.model.doc.settings.view,
                    |s, v| s.view = v,
                    views_fit,
                    cx,
                ),
            ))
            .child(self.seg_row(
                text!("reader-text-margins"),
                margins_fit,
                self.text_seg(
                    "Margins", // Not UI text: the id of the control.
                    text!("reader-text-margins"),
                    MARGINS_CHOICE,
                    &margins,
                    self.model.doc.settings.margins,
                    |s, v| s.margins = v,
                    margins_fit,
                    cx,
                ),
            ))
            .child(
                self.text_row(text!("reader-text-page-turn"), self.turn_select(cx))
                    .when(self.scrolls(), |row| row.opacity(0.42)),
            )
            .when(fades && !self.scrolls(), |d| {
                d.child(
                    div()
                        .debug_selector(|| "reader-less-motion-fades".into())
                        .text_size(px(11.5))
                        .line_height(px(16.))
                        .text_color(color(self.theme.colors.ink_2))
                        .child(text!("reader-text-less-motion-fades")),
                )
            })
    }

    fn customize_level(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let settings = &self.model.doc.settings;
        let reset_beside = head_fits(
            t,
            window,
            text!("reader-text-customize-title"),
            text!("reader-text-back"),
            &reset_label(settings),
        );
        let reset = ui::button("reader-reset", Kind::Link)
            .size(Size::Small)
            .label(reset_label(settings))
            .build(t)
            .debug_selector(|| "reader-reset".into())
            .px(px(10.))
            .on_click(cx.listener(|view, _, _, cx| {
                view.change_settings(ReaderSettings::reset_to_style, cx)
            }));
        let (reset, reset_under) = if reset_beside {
            (Some(reset), None)
        } else {
            (None, Some(div().flex().justify_end().child(reset)))
        };
        let head = div()
            .relative()
            .min_h(px(28.))
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                ui::button("reader-back", Kind::Ghost)
                    .size(Size::Small)
                    .icon(Icon::Back)
                    .label(text!("reader-text-back"))
                    .build(t)
                    .debug_selector(|| "reader-back".into())
                    .a11y(gpui::A11y::labeled(
                        gpui::Role::Button,
                        text!("reader-text-back-spoken"),
                    ))
                    .track_focus(&self.panels.back_focus)
                    .pl(px(4.))
                    .on_click(cx.listener(|view, _, _, cx| view.close_customize(cx))),
            )
            .child(
                div()
                    .a11y_hidden()
                    .absolute()
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .font_weight(gpui::FontWeight(600.))
                    .child(
                        div()
                            .debug_selector(|| "reader-text-title".into())
                            .child(text!("reader-text-customize-title")),
                    ),
            )
            .child(div().flex_1())
            .children(reset);
        let rows = [
            (
                TextRow::Font,
                crate::fonts::label_of(settings.font).to_owned(),
            ),
            (TextRow::Spacing, spacing_summary(settings).to_owned()),
            (TextRow::Layout, layout_summary(settings).to_owned()),
        ];
        let room = (f32::from(window.viewport_size().height) - CUSTOMIZE_CHROME).max(120.);
        let mut list = div().border_b_1().border_color(color(t.colors.line));
        for (row, summary) in rows {
            let body = (self.panels.text_row == Some(row)).then(|| {
                let body = match row {
                    TextRow::Font => self.font_rows(room, cx),
                    TextRow::Spacing => self.spacing_rows(window, cx),
                    TextRow::Layout => self.layout_rows(window, cx),
                };
                body.pt(px(2.)).pb(px(14.))
            });
            list = list.child(
                div()
                    .border_t_1()
                    .border_color(color(t.colors.line))
                    .child(self.row_head(row, summary, cx))
                    .children(body),
            );
        }
        let note = div()
            .a11y_hidden()
            .text_size(px(11.5))
            .line_height(px(16.))
            .text_color(color(t.colors.ink_2))
            .child(text!("reader-text-applies"));
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(head)
            .children(reset_under)
            .child(list)
            .child(note)
    }

    pub(super) fn render_text_panel(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.panels.panel != Some(ReaderPanel::Settings) {
            return None;
        }
        let t = self.theme;
        let level = if self.panels.customize {
            self.customize_level(window, cx)
        } else {
            self.first_level(cx)
        };
        let panel = div()
            .id("reader-panel")
            .debug_selector(|| "reader-panel".into())
            // A trap, so that it takes the focus when it opens. Otherwise its controls come after
            // the footer in the Tab order, and Orca says nothing.
            .a11y(text_dialog(self.panels.customize))
            .tab_trap()
            .key_context(super::PANEL_CONTEXT)
            .occlude()
            .absolute()
            .top(px(TOOLBAR_HEIGHT - 4.0))
            .right(px(12.))
            .w(px(TEXT_PANEL_WIDTH))
            .p(px(PAD))
            .rounded(px(12.))
            .bg(color(t.colors.panel))
            .shadow(theme::shadows(t.shadow.pop))
            .face(t.text.body.family, 13.5, 400.)
            .line_height(px(20.))
            .text_color(color(t.colors.ink))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
            .child(level);
        Some(panel.into_any_element())
    }
}

fn app_sample_halves(sample: &str) -> (&str, &str) {
    use unicode_segmentation::UnicodeSegmentation;
    let first = sample.graphemes(true).next().map_or(0, str::len);
    sample.split_at(first)
}

/// Without a description, Orca reads the loose texts of the level as the description of the dialog.
fn text_dialog(customize: bool) -> gpui::A11y {
    let dialog = gpui::A11y::labeled(gpui::Role::Dialog, text!("reader-text-tip"));
    if customize {
        dialog.description(text!("reader-text-customize-dialog-spoken"))
    } else {
        dialog.description(text!("reader-text-applies"))
    }
}

fn page_description(n: usize, page: PageTheme) -> String {
    let count = PageTheme::ALL.len();
    if page == PageTheme::App {
        text!("reader-text-page-app-spoken", index = n + 1, count = count)
    } else {
        choice_place(n, count)
    }
}

fn font_description(index: usize, count: usize, font: ReaderFont) -> String {
    match font {
        ReaderFont::Atkinson => text!(
            "reader-text-font-low-vision-spoken",
            index = index + 1,
            count = count
        ),
        ReaderFont::Lexend => text!(
            "reader-text-font-easier-reading-spoken",
            index = index + 1,
            count = count
        ),
        _ => choice_place(index, count),
    }
}

/// The description of a radio button: Orca 46 does not say the `position` of these buttons.
fn choice_place(index: usize, count: usize) -> String {
    text!(
        "reader-text-choice-place-spoken",
        index = index + 1,
        count = count
    )
}

impl ReaderView {
    pub(super) fn step_text_size(&mut self, smaller: bool, cx: &mut Context<Self>) {
        let size = ryn_view::reader::text::stepped_size(self.screen_font_size(), smaller);
        let zoom = self.model.doc.zoom;
        self.change_settings(
            |s| s.font_size = ReaderSettings::chosen_size_at(size, zoom),
            cx,
        );
    }

    pub(super) fn default_text_size(&mut self, cx: &mut Context<Self>) {
        self.change_settings(|s| s.font_size = None, cx);
    }
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
