use gpui::{AnyElement, Pixels};
use ryn_api::reading_place::{chapter_ticks, place_at_share};
use ryn_view::reader::footer::footer_percent;

use super::*;

/// Orca says the description of the focused node each time it changes, so there the page says the
/// place and not the footer. VoiceOver does not.
pub(super) const FOCUS_SAYS_ITS_DESCRIPTION: bool = cfg!(all(unix, not(target_os = "macos")));

pub const LABELS_WIDTH: f32 = 1000.0;
pub const TITLE_WIDTH: f32 = 720.0;
pub(crate) const TITLE_LEAST: f32 = 100.0;
/// The gap of `bar::top_bar`.
pub(crate) const BAR_GAP: f32 = 4.0;
pub const FIND_CENTERED_WIDTH: f32 = 1216.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarLayout {
    pub labels: bool,
    pub chapter_title: bool,
}

pub fn bar_layout(width: f32) -> BarLayout {
    BarLayout {
        labels: width >= LABELS_WIDTH,
        chapter_title: width >= TITLE_WIDTH,
    }
}

pub use ryn_view::reader::footer::saved_place_text;

pub use super::bar::TrackBounds;

pub(crate) fn bar_button(
    t: &Theme,
    id: &'static str,
    lead: AnyElement,
    label: Option<&'static str>,
    tooltip: Option<impl Into<SharedString>>,
    open: bool,
) -> Stateful<Div> {
    let tooltip: Option<SharedString> = tooltip.map(Into::into);
    let hover = t.colors.hover;
    let mut b = div()
        .id(id)
        .debug_selector(move || id.into())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .h(px(32.))
        .rounded(px(8.))
        .cursor_pointer()
        .whitespace_nowrap()
        .face(t.text.body.family, 13.5, 500.)
        .text_color(color(t.colors.ink))
        .hover(move |s| s.bg(color(hover)))
        .child(lead);
    b = match label {
        Some(label) => b.px(px(13.)).child(label),
        None => b.w(px(32.)),
    };
    if open {
        b = b.bg(color(hover));
    }
    let spoken: Option<SharedString> = match (label, &tooltip) {
        (Some(label), _) => Some(label.into()),
        (None, Some(text)) => Some(spoken_tip(text).into()),
        (None, None) => None,
    };
    let mut a11y = gpui::A11y::new(gpui::Role::Button);
    if open {
        a11y = a11y.expanded(true);
    }
    if let Some(spoken) = spoken {
        a11y = a11y.label(spoken);
    }
    b = b.a11y(a11y);
    if let Some(text) = tooltip {
        b = b.tooltip(move |_, cx| cx.new(|_| ui::Tooltip(text.clone())).into());
    }
    crate::chrome::claim(b)
}

pub(super) fn spoken_tip(tip: &str) -> String {
    tip.split(" · ").next().unwrap_or(tip).to_owned()
}

fn panel_button_a11y(name: &'static str, holds: &'static str, open: bool) -> gpui::A11y {
    gpui::A11y::labeled(gpui::Role::Button, name)
        .description(holds)
        .expanded(open)
}

impl ReaderView {
    fn private_pill(&self) -> Stateful<Div> {
        bar::pill(
            self.theme,
            bar::Pill {
                id: "reader-private",
                glyph: Icon::EyeOff,
                glyph_size: 14.,
                text: text!("reader-private"),
                tip: text!("reader-private-spoken"),
            },
        )
    }

    pub fn chapter_title(&self) -> Option<String> {
        self.model.chapter_title()
    }

    fn drawn_buttons(&self, window: &Window, (wide, narrow): (f32, f32)) -> (f32, f32) {
        let labels: f32 = [
            text!("reader-contents"),
            text!("reader-find"),
            text!("reader-text"),
            text!("reader-listen"),
        ]
        .into_iter()
        .map(|label| bar::label_width(self.theme, window, label) + bar::LABEL_ROOM)
        .sum();
        let drawn = source::READER_BUTTONS_DRAWN;
        (wide.max(wide - drawn.0 + drawn.1 + labels), narrow)
    }

    fn find_button_width(&self, window: &Window, labels: bool) -> f32 {
        let label = if labels {
            bar::label_width(self.theme, window, text!("reader-find")) + bar::LABEL_ROOM
        } else {
            0.0
        };
        32.0 + BAR_GAP + label
    }

    fn middle_least(&self, window: &Window, title: bool) -> f32 {
        let title = if title && self.chapter_title().is_some() {
            TITLE_LEAST
        } else {
            0.0
        };
        if self.model.doc.private {
            let pill = bar::pill_width(self.theme, window, text!("reader-private"), 14.);
            title + pill + BAR_GAP * 2.0
        } else {
            title
        }
    }

    pub(super) fn render_top_bar(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let width = f32::from(window.viewport_size().width);
        let bar = bar_layout(width);
        let ink_icon = color(t.colors.icon);
        let chrome = crate::chrome::Chrome::of(window, cx);
        let back_a11y = if self.model.doc.file.is_some() {
            gpui::A11y::labeled(gpui::Role::Button, text!("reader-back-library-tip"))
        } else {
            gpui::A11y::labeled(
                gpui::Role::Button,
                text!(
                    "reader-back-book-spoken",
                    title = self.model.doc.book.title.as_str()
                ),
            )
            .description(text!("reader-back-book-spoken-tip"))
        };
        let (back_title, back_tip) = if self.model.doc.file.is_some() {
            (
                text!("reader-back-library").to_owned(),
                text!("reader-back-library-tip"),
            )
        } else {
            (
                self.model.doc.book.title.clone(),
                text!("reader-back-book-tip"),
            )
        };
        let back_least = if self.model.doc.file.is_none() && self.model.find.is_none() {
            bar::back_least(t, window, &back_title)
        } else {
            bar::BACK_MIN
        };
        let back = bar::back_button(t, "reader-close", "reader-title", back_title, back_tip)
            .a11y(back_a11y)
            .on_click(cx.listener(|view, _, _, cx| {
                view.popovers.footnote = None;
                view.panels.panel = None;
                view.close(cx)
            }));
        let lead = chrome.bar_lead(window.zoom());
        let left = bar::bar_left(crate::chrome::claim(back), lead, back_least);
        let controls = chrome.end_width();
        let drawn = self.drawn_buttons(window, source::READER_BUTTONS_DRAWN);
        let (wide, narrow) = self.drawn_buttons(window, source::reader_buttons(controls));
        let file_middle = self.model.doc.file.as_ref().map(|_| {
            source::FileMiddle::of(
                t,
                window,
                &self.model.doc.book.title,
                text!("reader-back-library"),
                lead,
            )
        });
        let labels = bar.labels
            && match (&self.model.doc.file, file_middle) {
                (Some(file), Some(middle)) => {
                    let chip = middle.chip.max(source::CHIP);
                    source::labels_fit(width, (wide, narrow), controls, file, chip)
                }
                _ => {
                    width
                        - 2.0 * bar::TOP_BAR_RIGHT
                        - 2.0 * BAR_GAP
                        - (lead + back_least)
                        - (drawn.0 + super::full_screen::BUTTON_ROOM + controls)
                        >= self.middle_least(window, bar.chapter_title)
                }
            };
        let file_room = match (&self.model.doc.file, file_middle) {
            (Some(file), Some(middle)) => {
                let buttons = if labels { wide } else { narrow };
                source::file_room(width, buttons, controls, file, middle)
            }
            _ => source::FileRoom {
                middle: (width * 0.44).max(0.),
                right: None,
            },
        };
        let center_room = file_room.middle;
        let chip = file_middle.map_or(source::CHIP, |middle| middle.chip);
        let file_title = bar.chapter_title && source::title_fits(center_room);
        let title_width = file_middle.filter(|_| file_title).map_or(0.0, |m| m.title);
        let file_chip = source::chip_fits(center_room, chip, title_width);
        let center: Option<Div> = match self.render_find_bar(window, cx) {
            Some(find) => Some(find),
            None => {
                let title = self.chapter_title().filter(|_| bar.chapter_title);
                let title = if self.model.doc.file.is_some() {
                    None
                } else {
                    title
                };
                (title.is_some() || self.model.doc.private).then(|| {
                    bar::bar_center(center_room)
                        .children(title.map(|title| bar::bar_title(t, "reader-chapter", title)))
                        .when(
                            self.model.doc.private && self.model.doc.file.is_none(),
                            |d| d.child(self.private_pill()),
                        )
                        .when(self.model.doc.file.is_some(), |d| {
                            d.when(file_title, |d| {
                                d.child(source::title(t, &self.model.doc.book.title))
                            })
                            .when(file_chip, |d| d.child(source::pill(t)))
                        })
                })
            }
        };
        let aa = |size: f32| {
            div()
                .a11y_hidden()
                .font_family(crate::theme::ty::PROSE.family)
                .text_size(px(size))
                .line_height(px(20.))
                .font_weight(gpui::FontWeight::NORMAL)
                .text_color(ink_icon)
                .child(text!("reader-aa"))
                .into_any_element()
        };
        let open = |panel| self.panels.panel == Some(panel);
        let glyph = |i: Icon| icon(i, 15., color(t.colors.ink)).into_any_element();
        let contents = bar_button(
            t,
            "reader-contents",
            glyph(Icon::Contents),
            labels.then_some(text!("reader-contents")),
            (!labels).then_some(text!("reader-contents")),
            open(ReaderPanel::Contents),
        )
        .a11y(panel_button_a11y(
            text!("reader-contents"),
            text!("reader-contents-holds"),
            open(ReaderPanel::Contents),
        ))
        .on_click(cx.listener(|view, event: &gpui::ClickEvent, _, cx| {
            view.toggle_contents(cx);
            if event.is_keyboard() && view.panels.panel == Some(ReaderPanel::Contents) {
                view.panels.focus_contents = true;
                view.note.focus_pages = false;
            }
        }));
        let find = self.model.find.is_none().then(|| {
            bar_button(
                t,
                "reader-search",
                glyph(Icon::Search),
                labels.then_some(text!("reader-find")),
                Some(text!(
                    "reader-find-tip",
                    shortcut = crate::keys::label("⌘F")
                )),
                false,
            )
            .on_click(cx.listener(|view, _, window, cx| view.open_find(window, cx)))
        });
        let text = bar_button(
            t,
            "reader-settings",
            aa(15.),
            labels.then_some(text!("reader-text")),
            Some(text!("reader-text-tip")),
            open(ReaderPanel::Settings),
        )
        .a11y(panel_button_a11y(
            if labels {
                text!("reader-text")
            } else {
                text!("reader-text-tip")
            },
            text!("reader-text-holds"),
            open(ReaderPanel::Settings),
        ))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|view, _, _, _| view.pointer.own_card = Some(OwnCard::Text)),
        )
        .on_click(cx.listener(|view, _, _, cx| view.toggle_panel(ReaderPanel::Settings, cx)));
        let right = if self.model.doc.file.is_some() {
            bar::bar_right_of_file().when_some(file_room.right, |d, right| d.min_w(px(right)))
        } else if self.model.find.is_some()
            && !chrome.windows
            && f32::from(window.viewport_size().width) >= FIND_CENTERED_WIDTH
        {
            // Not beside the caption buttons of Windows: they leave the flow of the bar with a
            // negative margin.
            bar::bar_right().min_w(gpui::Length::Auto)
        } else {
            // The right part grows from no width, so the layout does not take its minimum from the
            // buttons.
            let buttons = if labels { drawn.0 } else { drawn.1 };
            let find = if self.model.find.is_some() {
                self.find_button_width(window, labels)
            } else {
                0.0
            };
            bar::bar_right().min_w(px(buttons - find
                + super::full_screen::BUTTON_ROOM
                + controls))
        };
        let right = right
            .children(self.render_add_button(cx))
            .child(contents)
            .children(find)
            .child(text)
            .child(self.render_listen_button(labels, cx))
            .child(self.render_bookmark_button(cx))
            // The chip of a file needs the room of the button of full screen. The key still works.
            .children(self.model.doc.file.is_none().then(|| {
                super::full_screen::button(t, "reader-full-screen", self.full_screen.on()).on_click(
                    cx.listener(|view, _, window, cx| view.toggle_full_screen(window, cx)),
                )
            }))
            .children(crate::chrome::bar_controls_at(
                t,
                chrome,
                crate::chrome::Set::All,
                bar::TOP_BAR_RIGHT,
            ));
        Self::closes_cards(bar::top_bar(t, left, center, right), cx).key_context(BAR_CONTEXT)
    }

    pub(super) fn closes_cards<E: gpui::InteractiveElement>(area: E, cx: &mut Context<Self>) -> E {
        crate::chrome::on_press_in(
            area,
            cx.listener(|view, on_control: &bool, _, cx| {
                if *on_control {
                    view.leave_cards(cx);
                } else {
                    view.dismiss(cx);
                }
            }),
        )
    }

    pub(super) fn full_screen_holds(&self, window: &Window, cx: &gpui::App) -> (bool, bool) {
        if !self.full_screen.on() {
            return (false, false);
        }
        let keyboard = window.focus_visible()
            && self.focus.contains_focused(window, cx)
            && !self.focus.is_focused(window)
            && self.focused_link(window).is_none()
            && self.model.marks.popover.is_none()
            && self.popovers.footnote.is_none()
            && self.popovers.word_menu.is_none()
            && self.popovers.voice_picker.is_none()
            && self.popovers.picture.open.is_none();
        let add_menu = self.model.doc.file.as_ref().is_some_and(|f| f.menu);
        let top = keyboard || self.panels.panel.is_some() || self.model.find.is_some() || add_menu;
        let bottom = keyboard || self.popovers.go_to_page.is_some() || self.pointer.scrub.is_some();
        (top, bottom)
    }

    pub(super) fn toggle_full_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let on = self.full_screen.toggle(window);
        self.note.focus_pages = true;
        self.model.say(if on {
            super::full_screen::spoken_start()
        } else {
            text!("reader-full-screen-left").to_owned()
        });
        cx.notify();
    }

    pub(super) fn leave_full_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.close_open(cx) {
            return;
        }
        self.full_screen.leave(window);
        self.model.say(text!("reader-full-screen-left"));
        cx.notify();
    }

    pub(super) fn spoken_place(&self) -> String {
        let share = self
            .pointer
            .scrub
            .unwrap_or_else(|| self.model.percent_share());
        ryn_view::reader::folio::spoken_place(
            self.model.pages(),
            &ryn_text::percent(footer_percent(share)),
        )
    }

    /// A turn of the voice, or a new layout that keeps the place, is no news: otherwise "Page 1,
    /// 0%" is heard when the contents panel opens.
    pub(super) fn footer_place(&mut self, window: &Window) -> (String, bool) {
        if let Some(quiet) = &self.model.place.quiet_place {
            return (quiet.clone(), false);
        }
        let percent = self.footer_percent_text();
        let (pages, at) = self.model.spoken_pages();
        let (words, news) = self.model.place.spoken.words_at(pages, &percent, at);
        let listening = self.model.listen.bar_shows();
        let relaid = self.model.place.relaid.is_some();
        (
            words,
            news && !self.page_says_place(window) && !listening && !relaid,
        )
    }

    fn page_says_place(&self, window: &Window) -> bool {
        FOCUS_SAYS_ITS_DESCRIPTION && self.focus.is_focused(window)
    }

    pub(super) fn document_place(&self) -> String {
        if self.place_paused() {
            return String::new();
        }
        self.model.document_place(&self.footer_percent_text())
    }

    fn footer_percent_text(&self) -> String {
        let share = self
            .pointer
            .scrub
            .unwrap_or_else(|| self.model.percent_share());
        ryn_text::percent(footer_percent(share))
    }

    pub(super) fn render_footer(&self, place: (String, bool), cx: &mut Context<Self>) -> Div {
        let (spoken, live) = place;
        let t = self.theme;
        let share = self
            .pointer
            .scrub
            .unwrap_or_else(|| self.model.percent_share());
        let percent = footer_percent(share);
        let back = self.model.back_item();
        let page_line = self.page_line();
        let right = self.model.footer_end_text(back.is_some());
        let start = match &back {
            Some(back) => Some(self.render_back(back.label(), cx).into_any_element()),
            None => page_line.clone().map(|p| self.render_page_button(p, cx)),
        };
        let line = bar::footer_line(
            t,
            bar::FooterLine {
                line: "reader-footer",
                start,
                percent: ("reader-percent", ryn_text::percent(percent)),
                spoken,
                live,
                end: ("reader-time-left", right),
                end_is_address: self.model.place.link_address.is_some(),
            },
        );
        let ticks = chapter_ticks(
            &self.model.doc.book.toc,
            &self.model.doc.book.chapter_lengths,
        );
        let track = self.render_track(share, &ticks, back.map(|back| back.share), cx);
        Self::closes_cards(bar::footer(t, FOOTER_HEIGHT, track, line), cx)
            .key_context(BAR_CONTEXT)
            .when(self.scrolls(), |d| {
                d.on_scroll_wheel(
                    cx.listener(|view, event: &ScrollWheelEvent, _, cx| view.scroll(event, cx)),
                )
            })
    }

    fn render_track(
        &self,
        share: f32,
        ticks: &[f32],
        was: Option<f32>,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let mut marks: Vec<AnyElement> = ticks
            .iter()
            .map(|tick| {
                div()
                    .absolute()
                    .left(bar::track_at(*tick))
                    .top(px(4.))
                    .w(px(1.))
                    .h(px(8.))
                    .bg(color(t.colors.ctrl_line))
                    .into_any_element()
            })
            .collect();
        marks.push(bar::track_fill(t, share).left_0().into_any_element());
        marks.extend(was.map(|was| {
            div()
                .debug_selector(|| "reader-place-tick".into())
                .absolute()
                .left(bar::track_at(was))
                .ml(px(-1.))
                .top(px(2.))
                .w(px(2.))
                .h(px(12.))
                .rounded(px(1.))
                .bg(color(t.colors.reader_ink))
                .into_any_element()
        }));
        bar::track(
            t,
            bar::Track {
                id: "reader-track",
                thumb_selector: "reader-thumb",
                share,
                thumb: share,
                grows_left: false,
                marks,
                bounds: self.pointer.track_bounds.clone(),
                name: ryn_text::text!("reader-track").into(),
            },
            cx.listener(|view, event: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                view.leave_cards(cx);
                view.scrub_to(event.position, cx);
            }),
        )
    }

    pub(super) fn scrub_to(&mut self, position: gpui::Point<Pixels>, cx: &mut Context<Self>) {
        let Some(bounds) = self.pointer.track_bounds.get() else {
            return;
        };
        self.pointer.scrub = Some(bar::share_under(bounds, position));
        cx.notify();
    }

    pub(super) fn end_scrub(&mut self, cx: &mut Context<Self>) {
        if let Some(share) = self.pointer.scrub.take() {
            let (chapter, offset) = place_at_share(share, &self.model.doc.book.chapter_lengths);
            self.go_to(chapter, offset, cx);
        }
    }

    pub(super) fn render_turn_buttons(
        &self,
        geometry: Geometry,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        if !geometry.turn_buttons {
            return Vec::new();
        }
        let t = self.theme;
        let gap = if geometry.pages == 2 { 16.0 } else { 12.0 };
        let top = geometry.page_height / 2.0 - 20.0;
        let first = self.model.at_first_spread();
        let last = self.at_last_spread();
        let button = |id, label, flip| bar::turn_button(t, id, label, flip, top);
        let mut buttons = Vec::new();
        if !first {
            buttons.push(
                button("reader-previous", text!("reader-previous-page"), true)
                    .left(px(geometry.left - gap - 40.0))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|view, _, _, cx| {
                            cx.stop_propagation();
                            view.leave_cards(cx);
                            view.previous_page(cx);
                        }),
                    )
                    .into_any_element(),
            );
        }
        if !last {
            buttons.push(
                button("reader-next", text!("reader-next-page"), false)
                    .left(px(geometry.left + geometry.spread_width() + gap))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|view, _, _, cx| {
                            cx.stop_propagation();
                            view.leave_cards(cx);
                            view.next_page(cx);
                        }),
                    )
                    .into_any_element(),
            );
        }
        buttons
    }
}

#[cfg(test)]
#[path = "bars_tests.rs"]
mod tests;
