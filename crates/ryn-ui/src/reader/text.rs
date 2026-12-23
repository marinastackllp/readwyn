//! The Text panel of the reader (`ReaderTextSimple`): the popover under "Text" in the top
//! bar. Its first level has the size, the page colour, and the styles; "Customize" opens
//! the second level with the rows Font, Spacing, and Layout (`ReaderFonts`,
//! `ReaderSpacing`). The settings apply to every book on this Mac.

use std::path::PathBuf;

use gpui::{AnyElement, ElementId, PathPromptOptions, Stateful, deferred};
use ryn_api::{ReaderStyle, TextSpacing};
use ryn_view::reader::text::{
    customize_summary, layout_summary, reset_label, size_text, spacing_summary, stepped_size,
};

use super::*;
use crate::fit::fit_text;
use crate::ui::{Kind, Size};

/// The width of the Text panel (`.ap`).
pub const TEXT_PANEL_WIDTH: f32 = 360.0;
const PAD: f32 = 14.0;
/// The gap between the tiles of a row of the panel (`.fonts`, `.four`).
const TILE_GAP: f32 = 6.0;
/// The padding at each side of the name of a style (`.st`): a longer name wraps inside it.
const STYLE_NAME_PAD: f32 = 4.0;
/// The least size of the name in a tile (a style, a page colour, "Add font…"): a word
/// wider than the tile gets smaller, down to this size, before it breaks.
const TILE_NAME_LEAST: f32 = 10.0;
/// The room that the second level keeps for all but the font tiles: the header, the
/// three rows, the help line, and the top of the panel.
const CUSTOMIZE_CHROME: f32 = 300.0;

/// The choices of the Text panel whose chosen item holds a focus handle of its own
/// (`ReaderPanels::text_focus`): each is one tab stop, and the arrow keys choose in it, as
/// in a radio group, and do not turn the page.
pub const CHOICES: usize = 8;
const PAGE_CHOICE: usize = 0;
const VIEW_CHOICE: usize = 1;
const MARGINS_CHOICE: usize = 2;
const LINE_CHOICE: usize = 3;
const LETTERS_CHOICE: usize = 4;
const WORDS_CHOICE: usize = 5;
const STYLE_CHOICE: usize = 6;
const FONT_CHOICE: usize = 7;

/// The label column of a row of the panel (`.ar`), and the gap after it.
const LABEL_COLUMN: f32 = 88.0;
const LABEL_GAP: f32 = 10.0;
/// The side padding of an item of a segmented control (`.seg button`).
const SEG_ITEM_PAD: f32 = 11.0;
/// The padding and the edge of a segmented control, on each side, and the gap between two
/// of its items (`.seg`).
const SEG_EDGE: f32 = 2.0;
const SEG_GAP: f32 = 2.0;

/// True if the items `values` of a segmented control fit beside the label of their row at
/// equal widths, each label on one line in the face of the chosen item (`.seg .on`).
fn seg_fits<T>(t: &Theme, window: &Window, values: &[(T, &str)]) -> bool {
    let count = values.len().max(1) as f32;
    let room = TEXT_PANEL_WIDTH - 2.0 * PAD - LABEL_COLUMN - LABEL_GAP;
    let item = (room - 2.0 * SEG_EDGE - (count - 1.0) * SEG_GAP) / count;
    values.iter().all(|(_, label)| {
        ui::text_width(window, label, t.text.body.family, 13.5, 600.) + 2.0 * SEG_ITEM_PAD <= item
    })
}

/// True if the head of the second level holds its title in the middle of the panel, with
/// the way back (`back`) at its left and the reset link (`reset`) at its right. Each button
/// is a small button with its padding; the way back has its icon too.
fn head_fits(t: &Theme, window: &Window, title: &str, back: &str, reset: &str) -> bool {
    let label = |text: &str| ui::text_width(window, text, t.text.body.family, 12.5, 500.);
    let title = ui::text_width(window, title, t.text.body.family, 13.5, 600.);
    // The back button: 4 px of padding, its icon of 13 px and the gap after it, and 10 px.
    let back = label(back) + 4.0 + 13.0 + 6.0 + 10.0;
    let reset = label(reset) + 2.0 * 10.0;
    let half = (TEXT_PANEL_WIDTH - 2.0 * PAD) / 2.0;
    title / 2.0 + back.max(reset) + HEAD_GAP <= half
}

/// The least gap between the title of the head and a button beside it.
const HEAD_GAP: f32 = 6.0;

/// The item `at` (or none) of `count` items after one step `step` of an arrow key, round.
fn stepped(at: Option<usize>, step: isize, count: usize) -> usize {
    let count = count.max(1) as isize;
    let from = match at {
        Some(at) => at as isize,
        // No item is chosen: → takes the first, ← the last.
        None if step > 0 => -1,
        None => 0,
    };
    (from + step).rem_euclid(count) as usize
}

/// The control of the Text panel that takes the focus when its level changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFocus {
    /// The button "Text" of the second level, the way back.
    Back,
    /// The row "Customize" of the first level.
    Customize,
}

/// A row of the second level of the Text panel. Only one is open at a time.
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
    /// A change by the user in the book: the reader stores it and publishes it. The Settings
    /// window and the first-run sheet store all the reader settings at a change of one of
    /// them, so they need each change of the reader.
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

    /// Opens the second level of the Text panel with `row` open. Its button "Text" takes
    /// the focus: the row "Customize" that had it is gone.
    pub fn open_customize(&mut self, row: Option<TextRow>, cx: &mut Context<Self>) {
        self.panels.customize = true;
        self.panels.text_row = row;
        self.panels.focus_text = Some(TextFocus::Back);
        cx.notify();
    }

    /// Goes back to the first level of the Text panel. Its row "Customize" takes the focus.
    pub fn close_customize(&mut self, cx: &mut Context<Self>) {
        self.reset_text_panel();
        self.panels.focus_text = Some(TextFocus::Customize);
        cx.notify();
    }

    /// The first level, with no menu and no message, for the next time that it opens.
    pub(super) fn reset_text_panel(&mut self) {
        self.panels.customize = false;
        self.panels.text_row = None;
        self.panels.turn_menu = false;
        self.model.doc.clear_font_error();
    }

    fn pick_font_files(&mut self, cx: &mut Context<Self>) {
        let folder = crate::start_folder::chooser_start_folder(
            crate::start_folder::Chooser::Fonts,
            self.panels.fonts_folder.as_deref(),
        );
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(text!("reader-text-add-font-prompt").into()),
            directory: Some(folder),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(files))) = paths.await else {
                return;
            };
            let _ = this.update(cx, |view, cx| {
                view.panels.fonts_folder = crate::start_folder::folder_of(&files);
                view.add_font_files(files, cx)
            });
        })
        .detach();
    }

    /// Adds font files of the reader. The last font that loads becomes the font of the
    /// page. A file that fails changes nothing and shows its message in the row Font.
    pub fn add_font_files(&mut self, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.model.doc.clear_font_error();
        self.call(
            cx,
            move |backend| ryn_view::reader::text::add_font_files(backend, files),
            |view, added, cx| {
                let applied = view
                    .model
                    .doc
                    .apply_add_font_files(added, |font| crate::fonts::load_added(vec![font], cx));
                for id in applied.forget {
                    view.forget_font(id, cx);
                }
                if let Some(font) = applied.chosen {
                    view.change_settings(|s| s.font = font, cx);
                }
            },
        );
    }

    /// Removes the file of a font that did not load.
    fn forget_font(&mut self, id: u64, cx: &mut Context<Self>) {
        self.call(
            cx,
            move |backend| ryn_view::reader::text::forget_font(backend, id),
            |_, (), _| {},
        );
    }

    /// Removes a font of the reader. If it is the font of the page, the page goes back
    /// to the font of the style.
    fn remove_font(&mut self, id: u64, cx: &mut Context<Self>) {
        self.model.doc.clear_font_error();
        self.call(
            cx,
            move |backend| ryn_view::reader::text::remove_font(backend, id),
            move |view, (), cx| {
                crate::fonts::hide_added(id);
                if let Some(font) = view.model.doc.font_after_removal(id) {
                    view.change_settings(|s| s.font = font, cx);
                }
            },
        );
    }

    /// A row of the panel (`.ar`): the label in an 88 px column, then the control.
    fn text_row(&self, label: &'static str, control: impl IntoElement) -> Div {
        let t = self.theme;
        div()
            .flex()
            .items_center()
            .gap(px(LABEL_GAP))
            .child(
                div()
                    .debug_selector(move || format!("reader-label {label}"))
                    // The control says the label as its name: the text is not a node of its
                    // own, which Orca read with the dialog.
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

    /// A row with a segmented control of [`Self::text_seg`]. If the items of the control
    /// fit beside the label at equal widths (`fits`, [`seg_fits`]), the row is a
    /// [`Self::text_row`]. Else (a translation) the control goes under its label, at the
    /// full width of the panel.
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

    /// A segmented control as wide as its row, its items of equal width. For a screen
    /// reader it is a radio group with the name `label`: the chosen item is the one tab stop
    /// (`ReaderPanels::text_focus` number `focus`), and the arrow keys choose at once. As
    /// tabs, its items made Orca move its focus to the chosen tab when the row opened.
    ///
    /// With `even` false (a control under its label, [`Self::seg_row`]), the items take the
    /// widths of their labels, and share the rest of the row evenly. A label wider than the
    /// room of its item wraps.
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
                    // The place of the item, as for the other choices ([`choice_place`]).
                    .a11y(
                        gpui::A11y::labeled(gpui::Role::RadioButton, text)
                            .toggled(on)
                            .position(n + 1, count)
                            .description(choice_place(n, count)),
                    )
                    .when(on, |d| d.track_focus(&self.panels.text_focus[focus]))
                    .debug_selector(move || format!("reader-choice {name} {n}"))
                    .when(even, |d| d.flex_1().min_w_0())
                    // Under its label, an item takes the width of its label, and a label
                    // wider than its share of the row wraps to a second line.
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

    /// A tile with "Aa" in a font over a name (`.fo`, `.st`). The chosen tile has an
    /// `accent` edge and ring on `accent-wash`. Without a `family` (a font that the
    /// computer lacks, `.fo.miss`), the tile has no "Aa": the caller puts its line there.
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
        // The tile is at least `height` high, and grows with a longer text (a translation
        // of the line of a missing font); the tiles of a row take the height of the tallest.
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
                    // "Aa" is a picture of the font: the tile says its name. Otherwise a
                    // screen reader hears a string of "Aa".
                    .a11y_hidden()
                    .font_family(family)
                    .text_size(px(18.))
                    .line_height(px(aa_height))
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(color(t.colors.ink))
                    .child(text!("reader-aa"))
            }))
    }

    /// A font tile (`.fo`): "Aa" in the font over its name. The tile of a font of the
    /// reader has a remove button in its corner (`ReaderFontsAdded`).
    fn font_tile(
        &self,
        index: usize,
        font: ReaderFont,
        width: f32,
        fonts: &[ReaderFont],
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme;
        let on = self.model.doc.settings.font == font;
        let chosen = fonts
            .iter()
            .position(|f| *f == self.model.doc.settings.font);
        // The chosen font holds the tab stop of the fonts, or the first font if none of
        // them is chosen.
        let holder = on || (chosen.is_none() && index == 0);
        let count = fonts.len();
        let order = fonts.to_vec();
        let remove = match font {
            ReaderFont::Added(id) => Some(
                div()
                    .id(("font-remove", index))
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
                    })),
            ),
            _ => None,
        };
        // A font that the computer lacks shows in another font: its tile says so in place
        // of "Aa" (`LinuxReaderFonts.dc.html`, `.fo.miss`).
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
        // A screen reader hears that the font is missing before the place of the font: the
        // note on the tile is hidden from it.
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
            // A radio button with the name of the font, its state, and its place.
            .a11y(
                gpui::A11y::labeled(gpui::Role::RadioButton, crate::fonts::label_of(font))
                    .toggled(on)
                    .position(index + 1, count)
                    .description(description),
            )
            .w(px(width))
            // The padding keeps the line of a missing font off the edge when the tile grows
            // with it (three lines of Tamil). An English tile has this room already.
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
            // The fonts are one tab stop, and the arrow keys choose the font before or
            // after at once, as in a radio group.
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

    /// The tile "Add font…" (`.fo.add`): a dashed edge and no fill.
    fn add_font_tile(&self, width: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let hover = t.colors.ink_2;
        // A text longer than the tile (a translation) wraps at its spaces, its lines in the
        // middle, 6 px from the edges. A word wider than that gets smaller and does not
        // break ("எழுத்துருவைச்" in Nirmala UI).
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

    /// The size stepper (`.bigstp`): a small "A", the size, and a large "A". Each step is
    /// one point.
    fn size_stepper(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let size = self.screen_font_size();
        let ctrl = t.colors.ctrl;
        let hover = t.colors.hover;
        // "Smaller text" holds a focus handle of the reader: the panel opens with the focus
        // on its first control, not on the first choice after it (`Window::settle_traps`
        // prefers a handle of the app).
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
                // The glyph "A" is a picture of the size: a screen reader hears the tooltip.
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

    /// The label over a group of tiles (`.lb`).
    fn group_label(&self, label: &'static str) -> Div {
        div()
            .debug_selector(move || format!("reader-label {label}"))
            .mb(px(8.))
            .text_size(px(12.5))
            .line_height(px(17.))
            .text_color(color(self.theme.colors.ink_2))
            .child(label)
    }

    /// A page colour (`.pg`): a sample of the page over its name, with an `accent` ring
    /// for the chosen one. "App" shows the light and the dark page, half and half.
    fn page_tile(&self, n: usize, page: PageTheme, cx: &mut Context<Self>) -> Stateful<Div> {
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
        let ring = if on {
            theme::shadows(&[
                // GPUI paints the last shadow on top: the opposite of CSS.
                theme::Shadow::new(0., 0., 0., 4., t.colors.accent),
                theme::Shadow::new(0., 0., 0., 2., t.colors.panel),
            ])
        } else {
            theme::shadows(&[theme::Shadow::new(0., 0., 0., 1., t.colors.ctrl_line)])
        };
        let mut sample = div()
            .relative()
            .w_full()
            .h(px(44.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(9.))
            .when(page != PageTheme::App, |d| d.bg(color(paper)))
            .shadow(ring)
            // High contrast: "Aa" in semibold, inside a 2 px ring of its ink.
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
            // The sample of the language ("Aa", Korean "가가"): its first letter on the light
            // half, the rest on the dark half.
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
                        .rounded_l(px(9.))
                        .bg(color(paper)),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(gpui::relative(0.5))
                        .rounded_r(px(9.))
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
                // The radio button says the name: the sample and the text are not nodes.
                .child(sample.a11y_hidden())
                // A name of two words wraps at its space under the sample. A word wider than
                // the tile gets smaller and does not break ("மாறுபாடு" in Nirmala UI).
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
                // "App" alone does not say what it does.
                .when(page == PageTheme::App, |d| {
                    d.tooltip(|_, cx| {
                        cx.new(|_| ui::Tooltip(text!("reader-text-page-app-tip").into()))
                            .into()
                    })
                })
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.change_settings(|s| s.page_theme = pick, cx)
                }));
        // The page colours are one tab stop: the chosen colour holds the focus, and the
        // arrow keys of the group choose.
        ui::roving(tile, on, &self.panels.text_focus[PAGE_CHOICE])
    }

    /// A style (`.st`): "Aa" in its font over its name, which wraps inside the padding of
    /// the tile (`padding: 0 4px`).
    fn style_tile(&self, n: usize, style: ReaderStyle, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self.model.doc.settings.selected_style();
        let on = selected == Some(style);
        let tile = self
            .aa_tile(
                ("style", n).into(),
                Some(style.look().font.family()),
                58.,
                24.,
                on,
            )
            .debug_selector(move || format!("reader-choice Style {n}"))
            // A radio button with the name of the style, its state, and its place. Without
            // its own place, Orca gives Compact, the fourth style, as "1 of 4".
            .a11y(
                gpui::A11y::labeled(gpui::Role::RadioButton, style.label())
                    .toggled(on)
                    .position(n + 1, ReaderStyle::ALL.len())
                    .description(choice_place(n, ReaderStyle::ALL.len())),
            )
            .flex_1()
            .min_w_0()
            .line_height(px(15.))
            // A longer name wraps at its spaces inside the edges of the tile, and the tile
            // grows ("Goed leesbaar" in Dutch). A word wider than the tile gets smaller, and
            // does not break ("Kompaktowy" in Polish). A short name keeps the width of its
            // text, which the tile centres.
            .child(
                div()
                    .debug_selector(move || format!("reader-style-name {n}"))
                    .a11y_hidden()
                    .max_w_full()
                    .px(px(STYLE_NAME_PAD))
                    // A name of one line keeps its place: a centred line starts at a whole
                    // pixel (`FitText::centres_lines`).
                    .child(
                        crate::fit::fit_text(style.label(), usize::MAX)
                            .shrinks_long_words(TILE_NAME_LEAST)
                            .centres_lines(),
                    ),
            )
            .on_click(cx.listener(move |view, _, _, cx| {
                view.change_settings(|s| s.choose_style(style), cx)
            }));
        // The styles are one tab stop: the chosen style holds the focus, or the first style
        // if the settings are no style. The arrow keys of the group choose.
        ui::roving(
            tile,
            on || (selected.is_none() && n == 0),
            &self.panels.text_focus[STYLE_CHOICE],
        )
    }

    /// The select of the page turn (`.inp.sel`): the current turn and a chevron. Its
    /// menu lists the turns, with a check on the current one.
    fn turn_select(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let current = self.model.doc.settings.page_turn;
        let hover = t.colors.ink_2;
        // The view Scroll has no page turn: the select shows its value and is off.
        let off = self.scrolls();
        let select = div()
            .id("reader-turn")
            .debug_selector(|| "reader-turn".into())
            // A screen reader hears the setting and its value, whether its menu is open, and
            // that it is off in the view Scroll: the value alone did not say what it chooses.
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
            // The menu has no heading to take its name from: it says its row.
            let mut menu = ui::menu(t, "reader-turn-menu")
                .a11y(gpui::A11y::labeled(
                    gpui::Role::Menu,
                    text!("reader-text-page-turn"),
                ))
                .debug_selector(|| "reader-turn-menu".into())
                .w_full();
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
            // Deferred: the menu reaches past the note under the rows.
            deferred(div().absolute().top(px(36.)).left_0().right_0().child(menu)).with_priority(1)
        });
        div().relative().child(select).children(menu)
    }

    /// The first level (`ReaderTextSimple`): the size, the page colour, the styles, and
    /// the row "Customize" with its summary.
    fn first_level(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let current = crate::a11y::page_colour(&self.model.doc.settings, cx);
        let mut pages = div()
            .a11y(gpui::A11y::labeled(
                gpui::Role::RadioGroup,
                text!("reader-text-page-colour"),
            ))
            // The keys of a radio group choose a colour at once.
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
            // The arrow keys choose the style before or after at once, as in a radio group:
            // the styles are one tab stop.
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
            // A screen reader hears the row with each value and what it is, once: its texts
            // are not nodes of their own. The drawn summary "Literata · Pages" gives values
            // without their names, and does not say what Customize holds.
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
            // The groups say their names: the labels over them are not nodes of their own.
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

    /// The summary at the right of a row (`.sm.muted`, with `margin-left: auto`). The box
    /// takes the room of the row, so that a long name of a font ends with "…".
    fn summary(&self, text: String) -> Div {
        ui::sm(self.theme)
            .flex_1()
            .min_w_0()
            .flex()
            .justify_end()
            .child(fit_text(text, 1))
    }

    /// The head of a row of the second level (`.dh`): its name, its summary, and a
    /// chevron. A click opens the row, or closes it if it is open.
    fn row_head(&self, row: TextRow, summary: String, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let open = self.panels.text_row == Some(row);
        div()
            .id(row.label())
            .debug_selector(move || format!("reader-row {}", row.label()))
            // A screen reader hears the row with its value, and whether it is open.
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

    /// The row Font (`ReaderFonts`): the tiles and the help line, or the message of a font
    /// file that failed (`ReaderFontsAdded`).
    fn font_rows(&self, room: f32, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let tile = ((TEXT_PANEL_WIDTH - 2.0 * PAD - 2.0 * TILE_GAP) / 3.0).floor();
        let mut tiles = div()
            .id("reader-fonts")
            // The fonts are a radio group with the name of the row.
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
            // The fonts that the note names say it as their description
            // ([`font_description`]): as a loose text, Orca reads the note as the
            // description of the dialog when the level opens.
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

    /// The row Spacing (`ReaderSpacing`): the space between the lines, the letters, and
    /// the words.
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

    /// The row Layout (`ReaderScroll`): the view, the margins, and the page turn. The
    /// view Scroll has no page turn: its control is off.
    fn layout_rows(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let less_motion = crate::a11y::less_motion(cx);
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
            // With Less motion, the reader turns each page with a fade, whatever the page
            // turn (`ReaderPageTurnLessMotion.dc.html`).
            .when(less_motion && !self.scrolls(), |d| {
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

    /// The second level (`ReaderFonts`, `ReaderSpacing`): the head with the way back and
    /// "Reset", and the rows Font, Spacing, and Layout.
    fn customize_level(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let settings = &self.model.doc.settings;
        // If the title and the buttons beside it do not fit one row (a translation), the
        // reset link goes to a line of its own under the head, at the right.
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
            // `.btn-sm` follows `.btn-link` in `quire.css`, so its padding wins.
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
                    // The way back names the level that it goes back to: "Text" alone is
                    // also the name of the button of the top bar.
                    .a11y(gpui::A11y::labeled(
                        gpui::Role::Button,
                        text!("reader-text-back-spoken"),
                    ))
                    .track_focus(&self.panels.back_focus)
                    .pl(px(4.))
                    .on_click(cx.listener(|view, _, _, cx| view.close_customize(cx))),
            )
            .child(
                // The description of the dialog says the title (`text_dialog`).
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
        // The description of the dialog says the note (`text_dialog`).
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

    /// The Text panel (`.pop.ap`): under the "Text" button at the right of the top bar.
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
            // A popover over the pages: for a screen reader a dialog with the name of the
            // Text button's tooltip. It is a trap, so it takes the focus when it opens, and
            // Tab stays in it until Escape. Otherwise its controls come after the footer in
            // the Tab order, and Orca says nothing when it opens.
            .a11y(text_dialog(self.panels.customize))
            .tab_trap()
            // Its controls take the arrow keys and Space: the page behind it does not turn.
            .key_context(super::PANEL_CONTEXT)
            // A wheel over the panel does not turn the page under it.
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

/// The two halves of the sample of the page colour App: the first letter of the sample of
/// the language (`reader-aa`: "Aa", Korean "가가") on the light half, and the rest on the
/// dark half.
fn app_sample_halves(sample: &str) -> (&str, &str) {
    use unicode_segmentation::UnicodeSegmentation;
    let first = sample.graphemes(true).next().map_or(0, str::len);
    sample.split_at(first)
}

/// The Text panel for a screen reader: a dialog with the name of the Text button's tooltip.
/// The first level says that a choice applies to every book: the page colour says only its
/// state. The second level says its title, what it holds, and that line. Without a
/// description, Orca reads the loose texts of the level as the description of the dialog,
/// the note under the fonts first.
fn text_dialog(customize: bool) -> gpui::A11y {
    let dialog = gpui::A11y::labeled(gpui::Role::Dialog, text!("reader-text-tip"));
    if customize {
        dialog.description(text!("reader-text-customize-dialog-spoken"))
    } else {
        dialog.description(text!("reader-text-applies"))
    }
}

/// The description of page colour `n` for a screen reader: its place ([`choice_place`]).
/// "App" first says that it follows the theme of the app: its name alone does not say it.
fn page_description(n: usize, page: PageTheme) -> String {
    let count = PageTheme::ALL.len();
    if page == PageTheme::App {
        text!("reader-text-page-app-spoken", index = n + 1, count = count)
    } else {
        choice_place(n, count)
    }
}

/// The description of font `index` of `count` for a screen reader: its place
/// ([`choice_place`]). The fonts that the note under the fonts names first say what they are
/// made for: the note is hidden from the tree.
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

/// The place of a choice of the panel for a screen reader, "2 of 5": the description of its
/// radio button. Orca 46 says the place of a radio button only for Where Am I, and there
/// not for these: without the description, "Sepia" has no place, while the radio buttons of
/// Settings say theirs (`crate::settings`).
fn choice_place(index: usize, count: usize) -> String {
    text!(
        "reader-text-choice-place-spoken",
        index = index + 1,
        count = count
    )
}

impl ReaderView {
    /// View › Bigger Text in Books (⌘+, or ⌘=) and Smaller Text in Books (⌘−): one step of
    /// the size stepper of the Text panel, one point from `ReaderSettings::MIN_FONT_SIZE` to
    /// `ReaderSettings::MAX_FONT_SIZE` (`ryn_view::reader::text::stepped_size`).
    pub(super) fn step_text_size(&mut self, smaller: bool, cx: &mut Context<Self>) {
        let size = ryn_view::reader::text::stepped_size(self.screen_font_size(), smaller);
        let zoom = self.model.doc.zoom;
        self.change_settings(
            |s| s.font_size = ReaderSettings::chosen_size_at(size, zoom),
            cx,
        );
    }

    /// View › Default Text Size in Books (⌘0): the default size, which follows Larger text.
    pub(super) fn default_text_size(&mut self, cx: &mut Context<Self>) {
        self.change_settings(|s| s.font_size = None, cx);
    }
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
