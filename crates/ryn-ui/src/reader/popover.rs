use gpui::AnyElement;

use ryn_view::reader::{highlights, note};

use super::*;

pub const NOTE_EDITOR_WIDTH: f32 = 380.0;
pub const NOTE_POPOVER_WIDTH: f32 = 352.0;
pub const FOOTNOTE_WIDTH: f32 = 340.0;
const FOOTNOTE_PAD: f32 = 16.0;
pub const NOTE_FIELD_MIN: f32 = 92.0;
const NOTE_FIELD_PAD_Y: f32 = 5.0;
const NOTE_FIELD_EDGE: f32 = 1.0;
pub const NOTE_INPUT_MIN: f32 = NOTE_FIELD_MIN - 2.0 * (NOTE_FIELD_PAD_Y + NOTE_FIELD_EDGE);
/// The padding, the colour row, two gaps, the button row, and the padding.
const EDITOR_CHROME: f32 = 12.0 + 28.0 + 10.0 + 10.0 + 28.0 + 12.0;
const GAP: f32 = 8.0;
pub const NOTE_EDITOR_GAP: f32 = 6.0;

/// An estimate: it only decides if the popover fits under the highlight.
fn note_height(note: &str) -> f32 {
    let lines: usize = note
        .lines()
        .map(|line| line.chars().count().div_ceil(40).max(1))
        .sum();
    (lines.max(1) as f32 * 20.0 + 20.0).min(128.0)
}

fn editor_note_height(note: &str) -> f32 {
    let lines: usize = note
        .split('\n')
        .map(|line| line.chars().count().div_ceil(46).max(1))
        .sum();
    (lines as f32 * 21.0 + 2.0 * (NOTE_FIELD_PAD_Y + NOTE_FIELD_EDGE)).max(NOTE_FIELD_MIN)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Start,
    End,
    Column,
}

pub fn place(
    anchor: (Rect, Rect),
    size: (f32, f32),
    window: (f32, f32),
    column: Option<(f32, f32)>,
    align: Align,
    above: bool,
) -> (f32, f32) {
    place_at_gap(anchor, size, window, column, align, above, GAP)
}

pub fn place_at_gap(
    (first, last): (Rect, Rect),
    (width, height): (f32, f32),
    (window_width, window_height): (f32, f32),
    column: Option<(f32, f32)>,
    align: Align,
    above: bool,
    gap: f32,
) -> (f32, f32) {
    let left = match (align, column) {
        (Align::Column, Some((column_start, _))) => column_start,
        (Align::Start | Align::Column, _) => first.x - 6.0,
        (Align::End, _) => last.x + last.width + 6.0 - width,
    };
    let (mut start, mut end) = (16.0, window_width - 16.0);
    let mut left = left;
    if let Some((column_start, column_end)) = column {
        let (column_start, column_end) =
            ((column_start - 6.0).max(start), (column_end + 6.0).min(end));
        if column_end - column_start >= width {
            (start, end) = (column_start, column_end);
        } else {
            left = left.clamp(column_end - width, column_start);
        }
    }
    let left = left.min(end - width).max(start);
    let (top_limit, bottom_limit) = (TOOLBAR_HEIGHT, window_height - FOOTER_HEIGHT);
    let below = last.y + last.height + gap;
    let over = first.y - gap - height;
    let fits_below = below + height <= bottom_limit;
    let fits_over = over >= top_limit;
    let top = match (above, fits_over, fits_below) {
        (true, true, _) => over,
        (false, _, true) => below,
        (true, false, true) => below,
        (false, true, false) => over,
        _ => (bottom_limit - height).max(top_limit),
    };
    (left, top)
}

const ROW_PAD: f32 = 5.0;
const ROW_GAP: f32 = 4.0;
const PRIVATE_PAD: f32 = 7.0;
const ICON_BUTTON: f32 = 28.0;
const VSEP_WIDTH: f32 = 9.0;
const BUTTON_TEXT: (f32, f32) = (12.5, 500.0);

fn dots_width() -> f32 {
    let count = HighlightColor::ALL.len() as f32;
    count * 28.0 + (count - 1.0) * ROW_GAP
}

fn plain_width(label: f32) -> f32 {
    label + 2.0 * (10.0 + 1.0)
}

fn row_width(parts: &[f32]) -> f32 {
    2.0 * ROW_PAD + parts.iter().sum::<f32>() + ROW_GAP * parts.len().saturating_sub(1) as f32
}

fn selection_width(private: bool, look_up: bool, label: f32) -> f32 {
    let mut parts = if private {
        vec![label + PRIVATE_PAD, VSEP_WIDTH]
    } else {
        vec![dots_width(), VSEP_WIDTH, plain_width(label)]
    };
    if look_up {
        parts.push(ICON_BUTTON);
    }
    parts.extend([ICON_BUTTON; 3]);
    row_width(&parts)
}

fn highlight_width(add_note: f32, copy: f32) -> f32 {
    row_width(&[
        dots_width(),
        VSEP_WIDTH,
        plain_width(add_note),
        plain_width(copy),
        ICON_BUTTON,
    ])
}

impl ReaderView {
    fn dots(&self, current: HighlightColor, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let hover = t.colors.hover;
        let all = HighlightColor::ALL;
        let at = all.iter().position(|c| *c == current).unwrap_or(0);
        let next = all[(at + 1) % all.len()];
        let previous = all[(at + all.len() - 1) % all.len()];
        let mut row = div()
            .key_context(super::COLOURS_CONTEXT)
            .on_action(
                cx.listener(move |view, _: &super::NextColour, _, cx| view.pick_color(next, cx)),
            )
            .on_action(cx.listener(move |view, _: &super::PreviousColour, _, cx| {
                view.pick_color(previous, cx)
            }))
            .a11y(gpui::A11y::labeled(
                gpui::Role::RadioGroup,
                text!("reader-highlight-colour"),
            ))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.));
        let count = all.len();
        for (index, colour) in HighlightColor::ALL.into_iter().enumerate() {
            let on = colour == current;
            row = row.child(
                div()
                    .id(("swatch", colour as usize))
                    .a11y(
                        gpui::A11y::labeled(gpui::Role::RadioButton, colour.label())
                            .toggled(on)
                            .position(index + 1, count),
                    )
                    .when(on, |d| d.track_focus(&self.note.popover_focus))
                    .when(!on, |d| d.no_tab())
                    .debug_selector(move || format!("swatch {}", colour as usize))
                    .flex_none()
                    .size(px(28.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .when(on, |d| d.border_2().border_color(color(t.colors.ink)))
                    .when(!on, |d| d.hover(move |s| s.bg(color(hover))))
                    .child(
                        div()
                            .size(px(15.))
                            .rounded_full()
                            .bg(color(t.colors.swatch(colour))),
                    )
                    .on_click(cx.listener(move |view, _, _, cx| view.pick_color(colour, cx))),
            );
        }
        row
    }

    fn plain(&self, id: &'static str, label: &'static str) -> Stateful<Div> {
        ui::button(id, Kind::Ghost)
            .size(Size::Small)
            .label(label)
            .build(self.theme)
            .debug_selector(move || id.into())
    }

    fn plain_icon(
        &self,
        id: &'static str,
        glyph: Icon,
        tip: impl Into<SharedString>,
    ) -> Stateful<Div> {
        ui::button(id, Kind::Ghost)
            .size(Size::Small)
            .icon(glyph)
            .tooltip(tip)
            .build(self.theme)
            .debug_selector(move || id.into())
    }

    fn pop(&self, id: &'static str) -> Stateful<Div> {
        let t = self.theme;
        div()
            .id(id)
            .debug_selector(move || id.into())
            .occlude()
            .flex()
            .rounded(px(12.))
            .bg(color(t.colors.panel))
            .shadow(theme::shadows(t.shadow.pop))
            .face(t.text.body.family, 13.5, 400.)
            .line_height(px(20.))
            .text_color(color(t.colors.ink))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
    }

    fn highlight_card(&self, description: String) -> Stateful<Div> {
        let a11y = gpui::A11y::labeled(gpui::Role::Dialog, text!("reader-highlight-popover"))
            .description(description);
        self.pop("highlight-popover")
            .a11y(a11y)
            .tab_trap()
            .key_context(super::PANEL_CONTEXT)
    }

    fn note_field(&self, max: f32, focused: bool) -> Stateful<Div> {
        let t = self.theme;
        div()
            .id("note-field")
            .debug_selector(|| "note-field".into())
            .w_full()
            .min_h(px(NOTE_FIELD_MIN))
            .max_h(px(max))
            .overflow_y_scroll()
            .track_scroll(&self.note.note_scroll)
            .px(px(10.))
            .py(px(NOTE_FIELD_PAD_Y))
            .rounded(px(8.))
            .border(px(NOTE_FIELD_EDGE))
            .border_color(color(if focused {
                t.colors.accent
            } else {
                t.colors.ctrl_line
            }))
            .when(focused, |d| {
                d.shadow(theme::shadows(&[theme::Shadow::new(
                    0.,
                    0.,
                    0.,
                    3.,
                    t.colors.accent_wash,
                )]))
            })
            .bg(color(t.colors.well))
            .text_size(px(13.5))
            .line_height(px(21.))
            .text_color(color(t.colors.ink))
            .child(self.note.note_input.clone())
    }

    pub(super) fn popover_anchor(&self, measure: &dyn Measure) -> Option<(Rect, Rect)> {
        let (chapter, text) = self.bar_text()?;
        let range = match &self.model.marks.popover {
            // Under the paragraph that ends the highlight, so that the popover covers no more of
            // its text.
            Some(_) => {
                let last = text.end.saturating_sub(1).max(text.start);
                let end = self
                    .model
                    .pages
                    .chapters
                    .get(&chapter)
                    .and_then(|render| ryn_view::reader::structure::block_around(render, last))
                    .map_or(text.end, |block| block.end.max(text.end));
                text.start..end
            }
            None if self.popovers.selection_open => text,
            None => return None,
        };
        let rects = self.shown_rects(chapter, range, measure);
        Some((*rects.first()?, *rects.last()?))
    }

    fn bar_text(&self) -> Option<(u32, std::ops::Range<u32>)> {
        let Some(popover) = &self.model.marks.popover else {
            return Some((self.text_chapter(), self.model.marks.selection.clone()?));
        };
        let chapter = self.model.chapter_of_highlight(&popover.id)?;
        let highlight = self.model.pages.placed_highlight(chapter, &popover.id)?;
        Some((chapter, highlight.start..highlight.end))
    }

    /// A bar over another page deletes a highlight that nobody sees.
    pub(super) fn close_lost_bar(
        &mut self,
        geometry: Geometry,
        measure: &dyn Measure,
        cx: &mut Context<Self>,
    ) {
        for chapter in self.model.take_closed_gone() {
            self.follow_chapter(chapter, cx);
        }
        let open = self.model.marks.popover.is_some() || self.popovers.selection_open;
        if !open || self.model.place.turn.is_some() || !self.model.shows_spread() {
            return;
        }
        let shows = self.bar_text().is_some_and(|(chapter, range)| {
            let on_page = self
                .shown_pages()
                .iter()
                .any(|shown| shown.chapter == chapter && highlights::range_on(&range, &shown.page));
            if !geometry.scroll || !on_page {
                return on_page;
            }
            let top = self.bars_room().0;
            let bottom = top + geometry.view_height;
            let rects = self.shown_rects(chapter, range, measure);
            rects.is_empty() || rects.iter().any(|r| r.y < bottom && r.y + r.height > top)
        });
        if !shows {
            self.leave_popovers(cx);
            cx.notify();
        }
    }

    pub(super) fn range_anchor(
        &self,
        range: std::ops::Range<u32>,
        measure: &dyn Measure,
    ) -> Option<(Rect, Rect)> {
        let rects = self.shown_rects(self.text_chapter(), range, measure);
        Some((*rects.first()?, *rects.last()?))
    }

    fn shown_rects(
        &self,
        chapter: u32,
        range: std::ops::Range<u32>,
        measure: &dyn Measure,
    ) -> Vec<Rect> {
        let mut rects = Vec::new();
        for shown in self.shown_pages() {
            if shown.chapter != chapter {
                continue;
            }
            rects.extend(
                layout::range_rects(&shown.page, range.clone(), measure)
                    .into_iter()
                    .map(|r| Rect {
                        x: shown.left + r.x,
                        y: shown.top + r.y,
                        ..r
                    }),
            );
        }
        rects
    }

    pub(super) fn render_popover(
        &self,
        anchor: Option<(Rect, Rect)>,
        viewport: gpui::Size<gpui::Pixels>,
        note_focused: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if anchor.is_none() && !self.model.shows_spread() {
            return None;
        }
        let Some(popover) = self.model.marks.popover.clone() else {
            return self.render_selection_popover(anchor, viewport, window, cx);
        };
        let t = self.theme;
        let note_max = (f32::from(viewport.height) - TOOLBAR_HEIGHT - FOOTER_HEIGHT - 140.0)
            .clamp(NOTE_FIELD_MIN, 280.0);
        let trash = |cx: &mut Context<Self>| {
            self.plain_icon(
                "delete-highlight",
                Icon::Trash,
                text!("reader-highlight-delete"),
            )
            .on_click(cx.listener(|view, _, _, cx| view.delete_highlight(cx)))
        };
        let copy = |cx: &mut Context<Self>| {
            self.plain("highlight-copy", text!("reader-highlight-copy"))
                .on_click(cx.listener(|view, _, _, cx| view.copy_selection(cx)))
        };
        let (card, size) = if popover.editing {
            let note = self.note.note_input.read(cx).text();
            // The description of the dialog says the hint, so the hint is no node of its own: Orca
            // would say it twice.
            let card = self
                .highlight_card(editor_description())
                .w(px(NOTE_EDITOR_WIDTH))
                .flex_col()
                .gap(px(10.))
                .p(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .child(self.dots(popover.color, cx))
                        .child(div().flex_1())
                        .child(trash(cx)),
                )
                .child(self.note_field(note_max, note_focused))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .a11y_hidden()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(11.5))
                                .line_height(px(16.))
                                .text_color(color(t.colors.ink_2))
                                .child(text!(
                                    "reader-note-new-line",
                                    shortcut = crate::keys::label_in_text("⇧Return")
                                )),
                        )
                        .child(
                            ui::button("cancel-note", Kind::Normal)
                                .size(Size::Small)
                                .label(text!("reader-note-cancel"))
                                .build(t)
                                .a11y(
                                    gpui::A11y::labeled(
                                        gpui::Role::Button,
                                        text!("reader-note-cancel"),
                                    )
                                    .description(text!("reader-note-cancel-spoken-tip")),
                                )
                                .on_click(cx.listener(|view, _, _, cx| view.cancel_note(cx))),
                        )
                        .child(
                            ui::button("save-note", Kind::Primary)
                                .size(Size::Small)
                                .label(text!("reader-note-save"))
                                .build(t)
                                .debug_selector(|| "save-note".into())
                                .a11y(
                                    gpui::A11y::labeled(
                                        gpui::Role::Button,
                                        text!("reader-note-save"),
                                    )
                                    .description(text!("reader-note-save-spoken-tip")),
                                )
                                .on_click(cx.listener(|view, _, _, cx| view.save_note(cx))),
                        ),
                );
            let height = EDITOR_CHROME + editor_note_height(&note).min(note_max);
            (card, (NOTE_EDITOR_WIDTH, height))
        } else if let Some(note) = &popover.note {
            let card = self
                .highlight_card(way_out())
                .w(px(NOTE_POPOVER_WIDTH))
                .flex_col()
                .gap(px(6.))
                .p(px(6.))
                .child(
                    div()
                        .id("popover-note")
                        .debug_selector(|| "popover-note".into())
                        .flex()
                        .items_start()
                        .gap(px(10.))
                        .max_h(px(128.))
                        .overflow_y_scroll()
                        .px(px(12.))
                        .py(px(10.))
                        .rounded(px(10.))
                        .bg(color(t.colors.well))
                        .cursor_text()
                        .child(div().flex_none().mt(px(2.)).child(icon(
                            Icon::Note,
                            14.,
                            color(t.colors.icon),
                        )))
                        .child(div().flex_1().min_w_0().child(note.clone()))
                        .tooltip(|_, cx| {
                            cx.new(|_| ui::Tooltip(text!("reader-highlight-edit-note-tip").into()))
                                .into()
                        })
                        .on_click(cx.listener(|view, _, window, cx| view.edit_note(window, cx))),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(self.dots(popover.color, cx))
                        .child(ui::vsep(t))
                        .child(
                            self.plain("edit-note", text!("reader-highlight-edit-note"))
                                .on_click(
                                    cx.listener(|view, _, window, cx| view.edit_note(window, cx)),
                                ),
                        )
                        .child(copy(cx))
                        .child(div().flex_1())
                        .child(trash(cx)),
                );
            (card, (NOTE_POPOVER_WIDTH, 52.0 + note_height(note)))
        } else {
            let card = self
                .highlight_card(way_out())
                .items_center()
                .gap(px(4.))
                .p(px(5.))
                .child(self.dots(popover.color, cx))
                .child(ui::vsep(t))
                .child(
                    self.plain("edit-note", text!("reader-highlight-add-note"))
                        .on_click(cx.listener(|view, _, window, cx| view.edit_note(window, cx))),
                )
                .child(copy(cx))
                .child(trash(cx));
            let (size, weight) = BUTTON_TEXT;
            let family = t.text.body.family;
            let width = highlight_width(
                ui::text_width(
                    window,
                    text!("reader-highlight-add-note"),
                    family,
                    size,
                    weight,
                ),
                ui::text_width(window, text!("reader-highlight-copy"), family, size, weight),
            );
            (card, (width.ceil(), 38.0))
        };
        let align = if popover.editing {
            Align::Start
        } else {
            Align::Column
        };
        Some(self.placed(card, anchor, size, viewport, align, false))
    }

    fn render_selection_popover(
        &self,
        anchor: Option<(Rect, Rect)>,
        viewport: gpui::Size<gpui::Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.popovers.selection_open || self.model.marks.selection.is_none() {
            return None;
        }
        let t = self.theme;
        let look_up = self.model.selection_look_up(self.text_chapter());
        let private_label: SharedString = if self.model.doc.file.is_some() {
            source::OutsideFile::selection().into()
        } else {
            text!("reader-selection-private").into()
        };
        let card = self
            .pop("selection-popover")
            .key_context(super::BAR_CONTEXT)
            .items_center()
            .gap(px(4.))
            .p(px(5.))
            .when(!self.model.doc.private, |row| {
                row.child(self.dots(self.model.marks.new_color, cx))
                    .child(ui::vsep(t))
                    .child(
                        self.plain("selection-note", text!("reader-selection-add-note"))
                            .on_click(
                                cx.listener(|view, _, window, cx| view.edit_note(window, cx)),
                            ),
                    )
            })
            .when(self.model.doc.private, |row| {
                row.child(
                    div()
                        .debug_selector(|| "selection-private".into())
                        .pl(px(PRIVATE_PAD))
                        .text_size(px(12.5))
                        .line_height(px(17.))
                        .text_color(color(t.colors.ink_2))
                        .whitespace_nowrap()
                        .child(private_label.clone()),
                )
                .child(ui::vsep(t))
            })
            .children(look_up.map(|offset| {
                self.plain_icon(
                    "selection-look-up",
                    Icon::Book,
                    text!("reader-selection-look-up"),
                )
                .on_click(cx.listener(move |view, _, _, cx| view.look_up_at(offset, cx)))
            }))
            .child(
                self.plain_icon(
                    "selection-copy",
                    Icon::Copy,
                    text!(
                        "reader-selection-copy-tip",
                        shortcut = crate::keys::label("⌘C")
                    ),
                )
                .on_click(cx.listener(|view, _, _, cx| view.copy_selection(cx))),
            )
            .child(
                self.plain_icon(
                    "selection-find",
                    Icon::Search,
                    text!("reader-selection-find"),
                )
                .on_click(cx.listener(|view, _, _, cx| view.find_selection(cx))),
            )
            .child(
                self.plain_icon(
                    "selection-listen",
                    Icon::Headphones,
                    text!("reader-selection-listen"),
                )
                .on_click(cx.listener(|view, _, _, cx| view.listen_from_selection(cx))),
            );
        let private = self.model.doc.private;
        let family = t.text.body.family;
        let label = if private {
            ui::text_width(window, &private_label, family, 12.5, 400.0)
        } else {
            let (size, weight) = BUTTON_TEXT;
            ui::text_width(
                window,
                text!("reader-selection-add-note"),
                family,
                size,
                weight,
            )
        };
        let width = selection_width(private, look_up.is_some(), label).ceil();
        Some(self.placed(card, anchor, (width, 38.0), viewport, Align::Start, true))
    }

    fn column_of(&self, at: Rect) -> Option<(f32, f32)> {
        let width = self.model.pages.geometry?.text_width();
        self.shown_pages()
            .into_iter()
            .map(|shown| (shown.left, shown.left + width))
            .find(|(start, end)| at.x >= start - 1.0 && at.x <= end + 1.0)
    }

    fn placed(
        &self,
        card: impl IntoElement,
        anchor: Option<(Rect, Rect)>,
        size: (f32, f32),
        viewport: gpui::Size<gpui::Pixels>,
        align: Align,
        above: bool,
    ) -> AnyElement {
        let window = (f32::from(viewport.width), f32::from(viewport.height));
        match anchor {
            Some(anchor) => {
                let column = self.column_of(anchor.0);
                let editing = self.model.marks.popover.as_ref().is_some_and(|p| p.editing);
                let gap = if editing { NOTE_EDITOR_GAP } else { GAP };
                let (left, top) = place_at_gap(anchor, size, window, column, align, above, gap);
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .child(card)
                    .into_any_element()
            }
            None => div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(FOOTER_HEIGHT + 24.0))
                .flex()
                .justify_center()
                .child(card)
                .into_any_element(),
        }
    }

    pub(super) fn open_footnote(
        &mut self,
        link: &ryn_api::LinkTarget,
        label: String,
        at: Option<Rect>,
        cx: &mut Context<Self>,
    ) {
        let Some(note) = &link.footnote else {
            return;
        };
        self.popovers.footnote = Some(note.clone());
        self.popovers.footnote_ref = Some(FootnoteRef {
            label,
            chapter: link.chapter,
            offset: link.offset,
            at,
            formulas: link.note_formulas.clone(),
        });
        cx.notify();
    }

    pub(super) fn render_footnote(
        &self,
        viewport: gpui::Size<gpui::Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let note = self.popovers.footnote.clone()?;
        let t = self.theme;
        let reference = self.popovers.footnote_ref.clone();
        let drawn = reference
            .as_ref()
            .filter(|r| !r.formulas.is_empty())
            .map(|r| self.note_page(&note, &r.formulas, window));
        let text_height = drawn.as_ref().map(|page| page.height);
        let window = (f32::from(viewport.width), f32::from(viewport.height));
        let room = window.1 - (FOOTER_HEIGHT + 24.0) - (TOOLBAR_HEIGHT + GAP);
        let title =
            ryn_view::reader::place::footnote_title(reference.as_ref().map(|r| r.label.as_str()));
        let target = reference.as_ref().map(|r| (r.chapter, r.offset));
        let card = self
            .pop("footnote")
            .debug_selector(|| "footnote-card".into())
            .a11y(gpui::A11y::labeled(gpui::Role::Dialog, title.clone()).modal())
            .tab_trap()
            .key_context(super::PANEL_CONTEXT)
            .flex_col()
            .gap(px(8.))
            .w(px(FOOTNOTE_WIDTH))
            .max_h(px(room.max(120.)))
            .px(px(FOOTNOTE_PAD))
            .py(px(14.))
            .child(
                div()
                    .flex_none()
                    .text_size(px(12.))
                    .font_weight(gpui::FontWeight(600.))
                    .text_color(color(t.colors.ink_2))
                    .child(title),
            )
            .child(
                div()
                    .id("footnote-text")
                    .debug_selector(|| "footnote-text".into())
                    .track_focus(&self.popovers.footnote_focus)
                    // Not the role of a footnote: Orca would say "footnote." after the note, as if
                    // it were a word of the note.
                    .a11y(gpui::A11y::labeled(gpui::Role::Paragraph, note.clone()))
                    .flex_shrink()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.popovers.footnote_scroll)
                    .font_family(crate::theme::ty::PROSE.family)
                    .text_size(px(note::TEXT_SIZE))
                    .line_height(px(note::LINE_HEIGHT))
                    .child(match drawn {
                        Some(page) => self.drawn_note(page),
                        None => div().a11y_hidden().child(note),
                    }),
            )
            .children(target.map(|(chapter, offset)| {
                div().flex().flex_none().ml(px(-6.)).child(
                    ui::button("footnote-go", Kind::Link)
                        .size(Size::Small)
                        .label(text!("reader-footnote-go-to-note"))
                        .build(t)
                        .debug_selector(|| "footnote-go".into())
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.go_to_note(chapter, offset, cx);
                        })),
                )
            }));
        let height = {
            let lines = (self
                .popovers
                .footnote
                .as_deref()
                .unwrap_or("")
                .chars()
                .count() as f32
                / 40.0)
                .ceil()
                .max(1.0);
            let text = text_height.unwrap_or(lines * note::LINE_HEIGHT);
            (28.0 + 16.0 + 8.0 + text + 36.0).min(room.max(120.))
        };
        let placed = match reference.and_then(|r| r.at) {
            Some(at) => {
                let (left, top) = place(
                    (at, at),
                    (FOOTNOTE_WIDTH, height),
                    window,
                    self.column_of(at),
                    Align::End,
                    false,
                );
                div().absolute().left(px(left)).top(px(top)).child(card)
            }
            None => div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(FOOTER_HEIGHT + 24.0))
                .flex()
                .justify_center()
                .child(card),
        };
        Some(placed.id("footnote").into_any_element())
    }

    fn note_page(
        &self,
        note: &str,
        formulas: &[ryn_api::Formula],
        window: &Window,
    ) -> layout::Page {
        let measure = canvas::GpuiMeasure::new(window, crate::theme::ty::PROSE.family);
        note::page(
            note,
            formulas,
            FOOTNOTE_WIDTH - 2.0 * FOOTNOTE_PAD,
            &measure,
        )
    }

    /// The paragraph around it has the words for a screen reader.
    fn drawn_note(&self, page: layout::Page) -> Div {
        let ink = color(self.theme.colors.ink);
        div()
            .a11y_hidden()
            .debug_selector(|| "footnote-formulas".into())
            .h(px(page.height))
            .child(PageCanvas {
                page: Arc::new(page),
                family: SharedString::from(crate::theme::ty::PROSE.family),
                colors: PageColors {
                    text: ink,
                    link: ink,
                    rule: ink,
                },
                marks: Vec::new(),
                spacing: layout::Spacing::NONE,
                focus: None,
                selection: None,
                shapes: self.paint.shapes.clone(),
                structure: None,
                links: Vec::new(),
                a11y: canvas_a11y::PageA11y::Elsewhere,
                scrolls: false,
                place: None,
            })
    }
}

fn way_out() -> String {
    text!("reader-highlight-popover-spoken").to_owned()
}

fn editor_description() -> String {
    text!(
        "reader-note-editor-spoken",
        shortcut = crate::keys::label("⇧Return").as_str(),
        back = crate::keys::label("⇧Tab").as_str()
    )
}

#[cfg(test)]
#[path = "popover_tests.rs"]
mod tests;
